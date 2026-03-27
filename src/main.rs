use std::{collections::HashSet, fs, path::Path};

use minify_js::{Session, TopLevelMode, minify};

fn deps_from_script(content: &str) -> HashSet<String> {
    let mut deps = HashSet::new();

    for marker in ["from \"", "from '", "import \"", "import '"] {
        let mut rest = content;

        while let Some(start) = rest.find(marker) {
            let after_start = &rest[start + marker.len()..];
            let end_marker = if marker.ends_with('"') { '"' } else { '\'' };

            if let Some(end) = after_start.find(end_marker) {
                deps.insert(after_start[..end].to_string());
                rest = &after_start[end + 1..];
            } else {
                break;
            }
        }
    }

    deps
}

fn sorted_modules(file: impl AsRef<Path>) -> Vec<String> {
    fn visit(file: &Path, seen: &mut HashSet<String>, sorted: &mut Vec<String>) {
        let file = file.to_string_lossy().to_string();

        // Читаем текущий модуль и смотрим, какие модули он импортирует.
        // На этом этапе нас интересует только граф зависимостей, без
        // какой-либо трансформации кода.
        let content = fs::read_to_string(&file).unwrap();
        for dep in deps_from_script(&content) {
            // `seen` защищает от повторного обхода одного и того же модуля.
            // Это нужно даже в маленьком учебном bundler:
            // один и тот же файл могут импортировать из нескольких мест.
            if seen.insert(dep.clone()) {
                // Сначала идем в зависимость, и только потом вернемся
                // к текущему модулю. За счет этого в итоговом списке
                // зависимости окажутся раньше импортера.
                visit(Path::new(&dep), seen, sorted);
            }
        }

        // Добавляем модуль в результат после обхода всех его зависимостей.
        // Это и есть postorder-часть DFS, которая здесь дает нам
        // простую топологическую сортировку.
        sorted.push(file);
    }

    let mut seen = HashSet::new();
    let mut sorted = Vec::new();

    // Entry тоже сразу помечаем как посещенный, чтобы случайно не зайти
    // в него повторно, если где-то в графе появится обратная ссылка.
    seen.insert(file.as_ref().to_string_lossy().to_string());

    // Стартуем обход графа с entry-модуля.
    visit(file.as_ref(), &mut seen, &mut sorted);

    // В результате получаем порядок вида:
    // dependencies first, importer later.
    // Для bundler без runtime это именно тот порядок, который нам нужен
    // для плоской склейки модулей в один файл.
    sorted
}

fn exported_names(content: &str) -> Vec<String> {
    let mut names = Vec::new();

    for line in content.lines() {
        let trimmed = line.trim();

        if let Some(rest) = trimmed.strip_prefix("export const ") {
            names.push(rest.split('=').next().unwrap().trim().to_string());
        }

        if let Some(rest) = trimmed.strip_prefix("export function ") {
            names.push(rest.split('(').next().unwrap().trim().to_string());
        }
    }

    names
}

fn module_prefix(module: &str) -> String {
    let mut result = String::from("__");

    for ch in module.chars() {
        if ch.is_ascii_alphanumeric() {
            result.push(ch);
        } else {
            result.push('_');
        }
    }

    result.push('_');
    result
}

fn parse_import_specifiers(specifiers: &str) -> Vec<(String, String)> {
    specifiers
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(|part| {
            if let Some((imported, local)) = part.split_once(" as ") {
                (imported.trim().to_string(), local.trim().to_string())
            } else {
                (part.to_string(), part.to_string())
            }
        })
        .collect()
}

fn replace_identifiers(content: &str, replacements: &[(String, String)]) -> String {
    let mut result = String::new();
    let chars = content.chars().collect::<Vec<_>>();
    let mut index = 0;

    while index < chars.len() {
        let ch = chars[index];

        if ch.is_ascii_alphabetic() || ch == '_' || ch == '$' {
            let start = index;
            index += 1;

            while index < chars.len() {
                let next = chars[index];
                if next.is_ascii_alphanumeric() || next == '_' || next == '$' {
                    index += 1;
                } else {
                    break;
                }
            }

            let word = chars[start..index].iter().collect::<String>();
            if let Some((_, replacement)) = replacements.iter().find(|(name, _)| name == &word) {
                result.push_str(replacement);
            } else {
                result.push_str(&word);
            }
        } else {
            result.push(ch);
            index += 1;
        }
    }

    result
}

fn transform_module(module: &str, content: &str, exported_bindings: &[(String, String)]) -> String {
    let mut transformed = Vec::new();
    // `replacements` - это таблица "локальное имя -> имя в итоговом бандле".
    // Сюда заранее приходят экспорты текущего модуля:
    // `withTax -> __js_price_js_withTax`.
    // Ниже мы добавим сюда и импортированные имена:
    // `TAX -> __js_constants_js_TAX`.
    //
    // В конце мы одним проходом заменим идентификаторы в коде по этой таблице.
    let mut replacements = exported_bindings.to_vec();

    for line in content.lines() {
        let trimmed = line.trim();

        if let Some(imports) = trimmed.strip_prefix("import { ") {
            // Именованный import не должен попасть в итоговый бандл как строка.
            // Вместо этого мы запоминаем, что локальное имя ссылается на binding
            // из другого модуля:
            //
            // import { TAX } from "js/constants.js"
            //
            // превращается не в код, а в правило замены:
            // TAX -> __js_constants_js_TAX
            //
            // После этого саму строку import можно выбросить.
            let (imports, dep) = imports.split_once(" } from ").unwrap();
            let dep = dep.trim_end_matches(';').trim();
            let dep = dep.trim_matches('"').trim_matches('\'');

            for (imported, local) in parse_import_specifiers(imports) {
                let dep_prefix = module_prefix(dep);
                replacements.push((local, format!("{dep_prefix}{imported}")));
            }
            continue;
        }

        if trimmed.starts_with("import ") {
            // Здесь тот же принцип для import без named bindings.
            // В учебной версии нам нечего вставлять вместо такой строки,
            // потому что все нужные модули уже окажутся в общем бандле
            // за счет topological order.
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("export const ") {
            // Экспортируемое объявление остается объявлением, но имя должно стать
            // уникальным внутри общего файла. Иначе два модуля могут экспортировать
            // `value`, и после склейки будет конфликт.
            //
            // Было:
            // export const cart = ...
            //
            // Станет:
            // const __js_cart_js_cart = ...
            //
            // Сначала убираем слово `export`, а правило переименования добавляем
            // в таблицу `replacements`.
            let name = rest.split('=').next().unwrap().trim();
            let renamed = format!("{}{}", module_prefix(module), name);
            replacements.push((name.to_string(), renamed.clone()));
            transformed.push(line.replacen("export const ", "const ", 1));
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("export function ") {
            // Для export function логика такая же: функция остается функцией,
            // но ее имя потом будет заменено на уникальное имя бандла.
            //
            // Было:
            // export function withTax(price) { ... }
            //
            // Станет:
            // function __js_price_js_withTax(price) { ... }
            let name = rest.split('(').next().unwrap().trim();
            let renamed = format!("{}{}", module_prefix(module), name);
            replacements.push((name.to_string(), renamed.clone()));
            transformed.push(line.replacen("export function ", "function ", 1));
            continue;
        }

        // Любая строка, которая не является import/export-директивой,
        // пока переносится как есть. Переименование идентификаторов
        // произойдет позже на всем модуле целиком.
        transformed.push(line.to_string());
    }

    // Здесь происходит главный шаг bundling без runtime:
    // мы берем уже очищенный от import/export текст и подставляем вместо
    // обычных локальных имен "склеенные" имена итогового файла.
    //
    // Важно, что это делается в самом конце, когда у нас уже собрана полная
    // таблица замен и для импортов, и для экспортов текущего модуля.
    replace_identifiers(&transformed.join("\n"), &replacements)
}

fn make_bundle(modules: Vec<String>) -> String {
    let mut bundle = Vec::new();

    for module in &modules {
        let content = fs::read_to_string(module).unwrap();
        let exported_bindings = exported_names(&content)
            .into_iter()
            .map(|name| (name.clone(), format!("{}{}", module_prefix(module), name)))
            .collect::<Vec<_>>();
        let content = transform_module(module, &content, &exported_bindings);
        bundle.push(content);
    }

    bundle.join("\n\n")
}

fn minify_bundle(content: &str) -> Vec<u8> {
    let mut result = Vec::new();
    minify(
        &Session::new(),
        TopLevelMode::Global,
        content.as_bytes(),
        &mut result,
    )
    .unwrap();
    result
}

fn main() {
    let entrypoint = std::env::args().nth(1).expect("entrypoint is required");

    let modules = sorted_modules(&entrypoint);
    let bundle = make_bundle(modules);
    let bundle = minify_bundle(&bundle);

    fs::create_dir_all("dist").unwrap();
    fs::write("dist/bundle.js", bundle).unwrap();
}
