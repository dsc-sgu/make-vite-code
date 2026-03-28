use std::{
    collections::{HashMap, HashSet},
    fs,
    path::Path,
};

use minify_js::{Session, TopLevelMode, minify};

// `Module` - это учебное промежуточное представление файла.
// Оно уже богаче, чем просто строка с кодом, но все еще сильно проще AST.
// Этого уровня достаточно, чтобы:
// 1. отдельно хранить imports
// 2. отдельно хранить top-level statements
// 3. позже принимать решение, какие exports/statement'ы можно выкинуть
struct Module {
    id: String,
    imports: Vec<Import>,
    statements: Vec<Statement>,
}

// Один import из конкретного модуля-источника.
// Например:
// import { withTax, price as productPrice } from "js/price.js"
//
// Здесь `dep` будет "js/price.js", а `bindings` опишут,
// какие именно имена мы забираем из этого модуля.
struct Import {
    dep: String,
    bindings: Vec<ImportBinding>,
}

// Одна связь "какое имя импортируем" -> "как оно называется локально".
// Например:
// import { price as productPrice } from "js/price.js"
//
// imported = "price"
// local = "productPrice"
struct ImportBinding {
    imported: String,
    local: String,
}

// `Statement` - это минимальная единица кода, с которой bundler уже может
// работать осмысленно.
//
// Пока мы делим только на несколько простых случаев:
// - top-level код, который всегда оставляем
// - локальные const/function, которые можно выкинуть
// - export const
// - export function
// - import без bindings
//
// Этого уже достаточно для простого tree shaking:
// можно выбрасывать не только неиспользуемые exports,
// но и локальные helper'ы, если они никому не нужны.
enum Statement {
    ImportSideEffect,
    Other(String),
    LocalConst { name: String, code: String },
    LocalFunction { name: String, code: String },
    ExportConst { name: String, code: String },
    ExportFunction { name: String, code: String },
}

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

fn split_top_level_statements(content: &str) -> Vec<String> {
    let mut statements = Vec::new();
    let mut current = Vec::new();
    let mut depth = 0;

    for line in content.lines() {
        if line.trim().is_empty() {
            continue;
        }

        current.push(line.to_string());

        for ch in line.chars() {
            match ch {
                '{' => depth += 1,
                '}' => depth -= 1,
                _ => {}
            }
        }

        if depth == 0 {
            statements.push(current.join("\n"));
            current.clear();
        }
    }

    if !current.is_empty() {
        statements.push(current.join("\n"));
    }

    statements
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

fn identifiers_in(code: &str) -> HashSet<String> {
    let mut identifiers = HashSet::new();
    let chars = code.chars().collect::<Vec<_>>();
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

            identifiers.insert(chars[start..index].iter().collect::<String>());
        } else {
            index += 1;
        }
    }

    identifiers
}

fn statement_name(statement: &Statement) -> Option<&str> {
    // Для tree shaking удобно уметь спросить у statement:
    // "если это объявление binding'а, то как его зовут?"
    //
    // Это объединяет локальные helper'ы и exports под одной моделью:
    // и `function subtotal() {}`, и `export function buildReceipt() {}`
    // дальше можно обрабатывать одинаково.
    match statement {
        Statement::LocalConst { name, .. }
        | Statement::LocalFunction { name, .. }
        | Statement::ExportConst { name, .. }
        | Statement::ExportFunction { name, .. } => Some(name),
        Statement::ImportSideEffect | Statement::Other(_) => None,
    }
}

fn statement_code(statement: &Statement) -> Option<&str> {
    // Аналогично: tree shaking работает не с "типом statement" сам по себе,
    // а с его именем и кодом.
    // Эта функция достает текст объявления, если он у statement есть.
    match statement {
        Statement::Other(code)
        | Statement::LocalConst { code, .. }
        | Statement::LocalFunction { code, .. }
        | Statement::ExportConst { code, .. }
        | Statement::ExportFunction { code, .. } => Some(code),
        Statement::ImportSideEffect => None,
    }
}

fn parse_module(module: &str, content: &str) -> Module {
    // Здесь строковый файл впервые превращается в более полезную структуру.
    // Мы раскладываем модуль на две части:
    // 1. какие bindings он импортирует
    // 2. из каких top-level statements он состоит
    //
    // Это ключевая подготовка к tree shaking: позже можно будет решать,
    // нужен ли конкретный export и нужно ли оставлять конкретный statement.
    let mut imports = Vec::new();
    let mut statements = Vec::new();

    for statement in split_top_level_statements(content) {
        let trimmed = statement.trim();

        if let Some(import_clause) = trimmed.strip_prefix("import { ") {
            let (specifiers, dep) = import_clause.split_once(" } from ").unwrap();
            let dep = dep.trim_end_matches(';').trim();
            let dep = dep.trim_matches('"').trim_matches('\'');
            let bindings = parse_import_specifiers(specifiers)
                .into_iter()
                .map(|(imported, local)| ImportBinding { imported, local })
                .collect();
            imports.push(Import {
                dep: dep.to_string(),
                bindings,
            });
            continue;
        }

        if trimmed.starts_with("import ") {
            statements.push(Statement::ImportSideEffect);
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("export const ") {
            let name = rest.split('=').next().unwrap().trim();
            statements.push(Statement::ExportConst {
                name: name.to_string(),
                code: statement.replacen("export const ", "const ", 1),
            });
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("export function ") {
            let name = rest.split('(').next().unwrap().trim();
            statements.push(Statement::ExportFunction {
                name: name.to_string(),
                code: statement.replacen("export function ", "function ", 1),
            });
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("const ") {
            let name = rest.split('=').next().unwrap().trim();
            statements.push(Statement::LocalConst {
                name: name.to_string(),
                code: statement,
            });
            continue;
        }

        if let Some(rest) = trimmed.strip_prefix("function ") {
            let name = rest.split('(').next().unwrap().trim();
            statements.push(Statement::LocalFunction {
                name: name.to_string(),
                code: statement,
            });
            continue;
        }

        statements.push(Statement::Other(statement));
    }

    Module {
        id: module.to_string(),
        imports,
        statements,
    }
}

fn exported_bindings(module: &Module) -> Vec<(String, String)> {
    let mut bindings = Vec::new();

    for statement in &module.statements {
        match statement {
            Statement::ExportConst { name, .. } | Statement::ExportFunction { name, .. } => {
                bindings.push((
                    name.clone(),
                    format!("{}{}", module_prefix(&module.id), name),
                ));
            }
            Statement::ImportSideEffect
            | Statement::Other(_)
            | Statement::LocalConst { .. }
            | Statement::LocalFunction { .. } => {}
        }
    }

    bindings
}

fn used_imports_in_module(
    module: &Module,
    live_bindings: Option<&HashSet<String>>,
) -> Vec<(String, String)> {
    // Эта функция отвечает на локальный вопрос:
    // "какие import bindings реально используются внутри этого модуля?"
    //
    // Для этого мы смотрим только на код statement'ов, которые реально
    // рендерятся в бандл, собираем все встретившиеся идентификаторы
    // и затем сопоставляем их с локальными именами из `module.imports`.
    //
    // Например, если модуль написал:
    // import { buildReceipt, formatMoney } from "js/lib/shop.js"
    // import { makeSlug } from "js/lib/text.js"
    //
    // и в коде использует только `formatMoney` и `makeSlug`,
    // то функция вернет:
    // - ("js/lib/shop.js", "formatMoney")
    // - ("js/lib/text.js", "makeSlug")
    let mut kept_code = Vec::new();

    for statement in &module.statements {
        match statement {
            Statement::ImportSideEffect => {}
            Statement::Other(code) => kept_code.push(code.clone()),
            Statement::LocalConst { name, code }
            | Statement::LocalFunction { name, code }
            | Statement::ExportConst { name, code }
            | Statement::ExportFunction { name, code } => {
                if live_bindings.is_none_or(|live| live.contains(name)) {
                    kept_code.push(code.clone());
                }
            }
        }
    }

    let identifiers = identifiers_in(&kept_code.join("\n"));
    let mut used = Vec::new();

    for import in &module.imports {
        for binding in &import.bindings {
            if identifiers.contains(&binding.local) {
                used.push((import.dep.clone(), binding.imported.clone()));
            }
        }
    }

    used
}

fn collect_live_bindings(modules: &[Module], entrypoint: &str) -> HashMap<String, HashSet<String>> {
    // Это "mark"-фаза учебного tree shaking.
    // Мы идем не по модулям целиком, а по конкретным binding'ам:
    // если entry использует `buildReceipt`, то помечаем именно его,
    // а затем рекурсивно выясняем, какие еще exports и локальные helper'ы
    // нужны ему самому.
    //
    // Результат функции - карта вида:
    // module id -> множество живых binding names
    //
    // Например:
    // "js/lib/shop.js" -> {"buildReceipt", "subtotal", "lineTotal"}
    //
    // Это уже не "кто кого импортирует", а именно "какие объявления живы".
    let modules_by_id = modules
        .iter()
        .map(|module| (module.id.clone(), module))
        .collect::<HashMap<_, _>>();
    let mut live_bindings: HashMap<String, HashSet<String>> = HashMap::new();
    let mut pending = Vec::new();

    // Сначала собираем локальные зависимости entry-модуля:
    // если top-level код entry использует `order`, то `order` должен остаться.
    //
    // Это важное отличие от предыдущего шага:
    // раньше мы стартовали только с imported exports,
    // теперь нужно уметь сохранять и локальные binding'и самого entry.
    if let Some(entry_module) = modules_by_id.get(entrypoint) {
        let entry_code = entry_module
            .statements
            .iter()
            .filter_map(|statement| match statement {
                Statement::Other(code) => Some(code.clone()),
                Statement::ImportSideEffect
                | Statement::LocalConst { .. }
                | Statement::LocalFunction { .. }
                | Statement::ExportConst { .. }
                | Statement::ExportFunction { .. } => None,
            })
            .collect::<Vec<_>>()
            .join("\n");
        let identifiers = identifiers_in(&entry_code);

        for statement in &entry_module.statements {
            if let Some(name) = statement_name(statement) {
                if identifiers.contains(name) {
                    pending.push((entry_module.id.clone(), name.to_string()));
                }
            }
        }
    }

    // Плюс стартуем с тех imports, которые реально используются в entry-модуле.
    // Именно они становятся входными точками в другие модули.
    if let Some(entry_module) = modules_by_id.get(entrypoint) {
        for (dep, imported) in used_imports_in_module(entry_module, None) {
            pending.push((dep, imported));
        }
    }

    while let Some((module_id, export_name)) = pending.pop() {
        // Если этот binding уже был помечен как живой, второй раз
        // разбирать его зависимости не надо.
        let already_marked = live_bindings
            .entry(module_id.clone())
            .or_default()
            .insert(export_name.clone());

        if !already_marked {
            continue;
        }

        let Some(module) = modules_by_id.get(&module_id) else {
            continue;
        };

        // Находим код конкретного binding'а, который сейчас помечаем.
        // В учебной версии это один top-level statement.
        let code = module.statements.iter().find_map(|statement| {
            match (statement_name(statement), statement_code(statement)) {
                (Some(name), Some(code)) if name == export_name => Some(code),
                _ => None,
            }
        });

        let Some(code) = code else {
            continue;
        };

        // Дальше ищем, от чего зависит этот binding.
        // Если внутри него встречается imported binding, значит нужно
        // пометить соответствующий export в другом модуле.
        let identifiers = identifiers_in(code);

        for import in &module.imports {
            for binding in &import.bindings {
                if identifiers.contains(&binding.local) {
                    pending.push((import.dep.clone(), binding.imported.clone()));
                }
            }
        }

        // Отдельно обрабатываем ссылки на другие binding'и того же модуля.
        // Это и есть шаг, который позволяет вытягивать локальные helper'ы:
        // если живой `buildReceipt` использует локальный `grandTotal`,
        // то `grandTotal` тоже должен остаться в бандле.
        for statement in &module.statements {
            if let Some(name) = statement_name(statement) {
                if name != export_name && identifiers.contains(name) {
                    pending.push((module.id.clone(), name.to_string()));
                }
            }
        }
    }

    live_bindings
}

fn render_module(module: &Module, live_bindings: Option<&HashSet<String>>) -> String {
    // На этом этапе модуль уже не просто строка, а небольшая структура:
    // отдельно лежат imports и отдельно top-level statements.
    // Это важная подготовка к tree shaking, потому что следующий шаг сможет
    // решать судьбу каждого statement по отдельности, а не только модуля целиком.
    let mut replacements = exported_bindings(module);
    let mut rendered = Vec::new();

    // Каждый import не попадает в итоговый код как строка.
    // Вместо этого мы связываем локальное имя с уже "сплющенным" именем
    // binding'а из другого модуля.
    for import in &module.imports {
        let dep_prefix = module_prefix(&import.dep);

        for binding in &import.bindings {
            replacements.push((
                binding.local.clone(),
                format!("{dep_prefix}{}", binding.imported),
            ));
        }
    }

    // Здесь мы превращаем top-level statements модуля в код итогового бандла.
    // `export`-объявления и локальные helper'ы рендерятся только если они живые.
    // `Other`-statements оставляем всегда: это консервативное поведение для
    // кода с возможными side effects на верхнем уровне.
    // `import`-строки исчезают полностью, потому что после topological sort
    // нужные bindings уже окажутся в общем файле раньше.
    for statement in &module.statements {
        match statement {
            Statement::ImportSideEffect => {}
            Statement::Other(code) => rendered.push(code.clone()),
            Statement::LocalConst { name, code }
            | Statement::LocalFunction { name, code }
            | Statement::ExportConst { name, code }
            | Statement::ExportFunction { name, code } => {
                if live_bindings.is_none_or(|live| live.contains(name)) {
                    rendered.push(code.clone());
                }
            }
        }
    }

    replace_identifiers(&rendered.join("\n"), &replacements)
}

fn make_bundle(entrypoint: &str, module_ids: Vec<String>) -> String {
    let modules = module_ids
        .iter()
        .map(|module_id| {
            let content = fs::read_to_string(module_id).unwrap();
            parse_module(module_id, &content)
        })
        .collect::<Vec<_>>();
    let live_bindings = collect_live_bindings(&modules, entrypoint);
    let mut bundle = Vec::new();

    // Теперь между parse и render появилась mark-фаза:
    // сначала находим реально живые binding'и,
    // затем рендерим только их.
    for module in &modules {
        let rendered = render_module(module, live_bindings.get(&module.id));
        if !rendered.trim().is_empty() {
            bundle.push(rendered);
        }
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
    let bundle = make_bundle(&entrypoint, modules);
    let bundle = minify_bundle(&bundle);

    fs::create_dir_all("dist").unwrap();
    fs::write("dist/bundle.js", bundle).unwrap();
}
