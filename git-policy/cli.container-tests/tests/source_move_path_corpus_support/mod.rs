//! Shared fixture copying and outcome helpers for the source-move path corpus.

mod ops_files;
mod ops_rewrites;
mod parse;

use serde_json::Map;
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

/// Build a JSON object from key and value pairs without an unwrapping macro.
pub(super) fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

/// Build the captured success outcome object.
pub(super) fn success_outcome(value: Value) -> Value {
    return object_of(vec![("ok", Value::Bool(true)), ("value", value)]);
}

/// Build the captured error outcome object.
pub(super) fn error_outcome(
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

/// The root holding the committed source-move path fixtures.
fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/source-move-paths");
}

/// Copy one fixture tree into a disposable directory,
/// stripping the `.fixture` suffix only from the copied files.
fn copy_tree(
    from: &Path,
    to: &Path,
) {
    let entries = fs::read_dir(from).expect("fixture directory is readable");
    for entry_result in entries {
        let entry = entry_result.expect("fixture entry is readable");
        let path: PathBuf = entry.path();
        let target: PathBuf = if path.extension().is_some_and(|ext| return ext == "fixture") {
            to.join(path.file_stem().expect("input filename before .fixture"))
        } else {
            to.join(entry.file_name())
        };
        let file_type = entry.file_type().expect("fixture entry type is readable");
        if file_type.is_dir() {
            fs::create_dir_all(&target).expect("fixture subdirectory is created");
            copy_tree(&path, &target);
        } else if file_type.is_file() {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).expect("fixture parent directory is created");
            }
            let bytes = fs::read(&path).expect("fixture file is readable");
            fs::write(&target, bytes).expect("fixture file is written");
        }
    }
}

/// The disposable fixture parent under the package build directory.
fn scratch_parent() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&parent).expect("package target directory is created");
    return parent;
}

/// Replace the disposable root in paths and refusal sentences with the corpus marker.
pub(super) fn normalize_root(
    message: &str,
    root: &Path,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    return message.replace(&root_text, "<crate>");
}

/// Run one capture case from the committed source-move path corpus.
pub fn run_case(case_name: &str) {
    let case_root: PathBuf = fixture_root().join("cases").join(case_name);
    let case_text: String =
        fs::read_to_string(case_root.join("case.json")).expect("case file is readable");
    let case: Value = serde_json::from_str(&case_text).expect("case file is valid JSON");
    let request: &Value = &case["request"];
    let base: Option<&str> = request["base"].as_str();
    let temp =
        tempfile::tempdir_in(scratch_parent()).expect("disposable fixture directory is created");
    if let Some(base_name) = base {
        copy_tree(&fixture_root().join("bases").join(base_name), temp.path());
    }
    let overlay: PathBuf = case_root.join("files");
    if overlay.is_dir() {
        copy_tree(&overlay, temp.path());
    }
    let operation: &str = request["operation"]
        .as_str()
        .expect("operation is a string");
    let raw: Value = match ops_rewrites::outcome_of(operation, request, temp.path()) {
        Some(outcome) => outcome,
        None => ops_files::outcome_of(operation, request, temp.path()),
    };
    let actual: Value = normalize_value(raw, temp.path());
    let expected: &Value = &case["expected"];
    assert_eq!(
        &actual,
        expected,
        "case {case_name} differs from the captured TypeScript outcome\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(&actual).expect("actual serializes"),
        serde_json::to_string_pretty(expected).expect("expected serializes")
    );
}

// Normalize every string inside one JSON outcome value.
fn normalize_value(
    value: Value,
    root: &Path,
) -> Value {
    return match value {
        Value::String(text) => Value::String(normalize_root(&text, root)),
        Value::Array(items) => {
            let mut out: Vec<Value> = Vec::new();
            for item in items {
                out.push(normalize_value(item, root));
            }
            Value::Array(out)
        }
        Value::Object(map) => {
            let mut out: Map<String, Value> = Map::new();
            for (key, item) in map {
                out.insert(key, normalize_value(item, root));
            }
            Value::Object(out)
        }
        other => other,
    };
}
