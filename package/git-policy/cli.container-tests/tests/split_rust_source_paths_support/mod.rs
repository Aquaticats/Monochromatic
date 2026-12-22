//! Helpers for replaying the committed split source path reference cases.
//!
//! Each test copies its chosen base into a disposable folder under the
//! package target directory and applies the case's overlay without touching the committed corpus.

mod outcome;
mod outcome_movers;

use outcome::outcome_of;
use serde_json::Map;
use serde_json::Value;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Build a JSON object from key and value pairs without an unwrapping macro.
/// Why:
///  The fixture writer only needs deterministic object construction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(pairs);
/// ```
pub fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        let _ = map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

/// What:
///  Wrap one successful value in the corpus outcome record.
/// Why:
///  Every captured success object keeps the same two keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: true, value };
/// ```
pub fn success_outcome(value: Value) -> Value {
    return object_of(vec![
        ("ok", Value::Bool(true)),
        ("value", value),
    ]);
}

/// What:
///  Wrap one error name and message in the corpus outcome record.
/// Why:
///  Rejected cases compare the TypeScript class name and normalized sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: false, error: { name, message } };
/// ```
pub fn error_outcome(
    name: &str,
    message: &str,
) -> Value {
    return object_of(vec![
        ("ok", Value::Bool(false)),
        (
            "error",
            object_of(vec![
                ("name", Value::String(name.to_string())),
                ("message", Value::String(message.to_string())),
            ]),
        ),
    ]);
}

/// What:
///  The directory holding the committed split source path fixtures.
/// Why:
///  Every helper resolves its files against this one fixture root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(manifestDir, 'fixtures/split-rust-source-paths');
/// ```
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/split-rust-source-paths");
}

/// What:
///  Copy one fixture folder tree into a disposable folder.
/// Why:
///  Sample manifests and Rust sources keep their bytes in `.fixture` files,
///  and only the disposable copy drops that suffix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// copyFixtureTree(from, to);
/// ```
pub fn copy_fixture_tree(
    from: &Path,
    to: &Path,
) {
    fs::create_dir_all(to).expect("fixture target folder is created");
    let entries = fs::read_dir(from).expect("fixture folder is readable");
    for listed in entries {
        let entry = listed.expect("fixture entry is readable");
        let name: String = entry.file_name().to_string_lossy().into_owned();
        // What: the name in the disposable tree without the fixture suffix.
        let target_name: String = match name.strip_suffix(".fixture") {
            Some(stripped) => stripped.to_string(),
            None => name,
        };
        // What: the source and destination entries for this child.
        let source: PathBuf = entry.path();
        let target: PathBuf = to.join(target_name.as_str());
        let kind = entry.file_type().expect("fixture entry type is readable");
        if kind.is_dir() {
            copy_fixture_tree(source.as_path(), target.as_path());
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).expect("fixture parent folder is created");
        }
        let bytes: Vec<u8> = fs::read(source.as_path()).expect("fixture file reads");
        fs::write(target.as_path(), bytes).expect("fixture file is written");
    }
}

/// What:
///  One output string with the root,
///  OS detail and JSON detail normalized.
/// Why:
///  Node and Rust spell the same kernel or parser failure differently
///  and the disposable root changes every run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// normalizeString(text, root);
/// ```
fn normalize_string(
    text: &str,
    root: &Path,
) -> String {
    // What: the disposable root's path text.
    let root_text: String = root.to_string_lossy().into_owned();
    let mut normalized: String = text.replace(root_text.as_str(), "<root>");
    normalized = normalized.replace(
        "ENOENT: no such file or directory, open",
        "<os-error>: open",
    );
    normalized = normalized.replace(
        "No such file or directory (os error 2)",
        "<os-error>",
    );
    // What: the marker that starts a JSON parse detail.
    let marker: &str = "is not valid JSON: ";
    if let Some(at) = normalized.find(marker) {
        let head_end: usize = at + marker.len();
        let head: String = normalized[..head_end].to_string();
        normalized = format!("{head}<json-error>");
    }
    return normalized;
}

/// What:
///  Normalize every string in one JSON value.
/// Why:
///  Only nondeterministic text is normalized;
///  every other byte keeps its TypeScript value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// normalizeValue(value, root);
/// ```
fn normalize_value(
    value: &Value,
    root: &Path,
) -> Value {
    return match value {
        Value::String(text) => Value::String(normalize_string(text.as_str(), root)),
        Value::Array(items) => Value::Array(
            items
                .iter()
                .map(|item| return normalize_value(item, root))
                .collect(),
        ),
        Value::Object(map) => {
            // What: whether this object is a SyntaxError whose detail is normalized.
            let syntax_error: bool = map
                .get("name")
                .and_then(Value::as_str)
                == Some("SyntaxError");
            let mut out: Map<String, Value> = Map::new();
            for (key, held) in map {
                // What: this member's normalized value.
                let normalized: Value = if key == "message" && syntax_error {
                    Value::String("<json-error>".to_string())
                } else {
                    normalize_value(held, root)
                };
                let _ = out.insert(key.clone(), normalized);
            }
            Value::Object(out)
        }
        other => other.clone(),
    };
}

/// What:
///  The disposable fixture parent under the package build directory.
/// Why:
///  Every case creates its own temporary tree under the crate target folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(manifestDir, 'target/split-rust-source-paths-fixture-cases');
/// ```
fn scratch_parent() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("split-rust-source-paths-fixture-cases");
    fs::create_dir_all(parent.as_path()).expect("fixture scratch parent is created");
    return parent;
}

/// What:
///  Replay one captured case against its temporary fixture tree.
/// Why:
///  The test compares actual output with the committed TypeScript outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runCase(caseName);
/// ```
pub fn run_case(case_name: &str) {
    let case_dir: PathBuf = fixture_root().join("cases").join(case_name);
    let case_text: String =
        fs::read_to_string(case_dir.join("case.json")).expect("case file is readable");
    let case: Value =
        serde_json::from_str(case_text.as_str()).expect("case file is valid JSON");
    let request: &Value = &case["request"];
    let operation: &str = request["operation"]
        .as_str()
        .expect("operation is a string");
    let child: &Value = &request["childRequest"];
    let temp = tempfile::Builder::new()
        .prefix("split-rust-source-paths-case-")
        .tempdir_in(scratch_parent())
        .expect("disposable fixture folder is created");
    if let Some(base) = request.get("base").and_then(Value::as_str) {
        let base_path: PathBuf = fixture_root().join("bases").join(base);
        copy_fixture_tree(base_path.as_path(), temp.path());
    }
    let overlay: PathBuf = case_dir.join("files");
    if overlay.is_dir() {
        copy_fixture_tree(overlay.as_path(), temp.path());
    }
    let actual: Value = normalize_value(
        &outcome_of(operation, child, temp.path()),
        temp.path(),
    );
    let expected: &Value = &case["expected"];
    assert_eq!(
        &actual,
        expected,
        "case {case_name} differs from the captured TypeScript outcome\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(&actual).expect("actual serializes"),
        serde_json::to_string_pretty(expected).expect("expected serializes")
    );
}
