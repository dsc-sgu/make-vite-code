use std::{collections::HashSet, fs, path::Path};

use minify_js::{Session, TopLevelMode, minify};

fn deps_from_script(content: &str) -> HashSet<String> {
    let mut deps = HashSet::new();

    for marker in ["require(\"", "require('"] {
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

fn deps_from_entrypoint(file: impl AsRef<Path>) -> HashSet<String> {
    fn visit(file: &Path, deps: &mut HashSet<String>) {
        let file = file.to_string_lossy().to_string();

        let content = fs::read_to_string(&file).unwrap();
        for dep in deps_from_script(&content) {
            if deps.insert(dep.clone()) {
                visit(Path::new(&dep), deps);
            }
        }
    }

    let mut deps = HashSet::new();
    visit(file.as_ref(), &mut deps);
    deps
}

fn make_bundle<I, S>(entrypoint: impl AsRef<str>, deps: I) -> String
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    let entrypoint = entrypoint.as_ref().to_string();
    let mut modules = deps
        .into_iter()
        .map(|dep| dep.as_ref().to_string())
        .collect::<Vec<_>>();
    modules.push(entrypoint.clone());
    modules.sort();
    modules.dedup();

    let mut bundle = String::from(
        "(function () {\n\
  var modules = {\n",
    );

    for module in modules {
        let content = fs::read_to_string(&module).unwrap();
        bundle.push_str(&format!(
            "    \"{module}\": function (exports, require) {{\n{content}\n    }},\n"
        ));
    }

    bundle.push_str(
        "  }\n\n\
  var cache = {}\n\n\
  function require(id) {\n\
    if (cache[id]) {\n\
      return cache[id]\n\
    }\n\n\
    var exports = {}\n\
    cache[id] = exports\n\
    modules[id](exports, require)\n\
    return exports\n\
  }\n\n",
    );
    bundle.push_str(&format!("  require(\"{entrypoint}\")\n"));
    bundle.push_str("})()\n");

    bundle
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

    let deps = deps_from_entrypoint(&entrypoint);
    let bundle = make_bundle(&entrypoint, deps);
    let bundle = minify_bundle(&bundle);

    fs::create_dir_all("dist").unwrap();
    fs::write("dist/bundle.js", bundle).unwrap();
}
