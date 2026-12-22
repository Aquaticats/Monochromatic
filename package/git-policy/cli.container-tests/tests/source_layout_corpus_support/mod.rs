//! Shared runner and result normalization for the captured source-layout cases.

mod copy_tree;
mod source_layout_corpus_operations;

use copy_tree::copy_fixture_tree;
use copy_tree::materialize_tree;
use serde_json::Map;
use serde_json::Value;
use source_layout_corpus_operations::outcome_of;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

/// Build a JSON object from key and value pairs without an unwrapping macro.
pub(super) fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        let _ = map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

/// The captured success outcome object.
pub(super) fn success_outcome(value: Value) -> Value {
    return object_of(vec![
        ("ok", Value::Bool(true)),
        ("value", value),
    ]);
}

/// The captured error outcome object.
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

/// The root holding the committed source-layout fixtures.
fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/source-layout");
}

/// The repository root the live repair cases read.
fn repository_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
}

/// The disposable fixture parent under the package build directory.
fn scratch_parent() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("source-layout-fixture-cases");
    fs::create_dir_all(&parent).expect("fixture scratch parent is created");
    return parent;
}

// Normalize one output string the same way the corpus capture did.
fn normalize_string(
    text: &str,
    root: &Path,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    let mut normalized: String = text.replace(root_text.as_str(), "<root>");
    normalized = normalized.replace(
        "No such file or directory (os error 2)",
        "<os-error>",
    );
    let parse_prefix: &str = "The configuration cannot be read as JSON with comments: ";
    if let Some(at) = normalized.find(parse_prefix) {
        let head_end: usize = at + parse_prefix.len();
        let head: String = normalized[..head_end].to_string();
        let tail: String = normalized[head_end..].to_string();
        let kept: String = if tail == "the configuration is not an array of blocks" {
            tail
        } else {
            "<json-error>".to_string()
        };
        normalized = format!("{head}{kept}");
    }
    return normalized;
}

// Normalize one JSON value recursively.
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
            let mut out: Map<String, Value> = Map::new();
            for (key, held) in map {
                let _ = out.insert(key.clone(), normalize_value(held, root));
            }
            Value::Object(out)
        }
        other => other.clone(),
    };
}

/// Run one captured case from the committed corpus.
pub fn run_case(case_name: &str) {
    let case_dir: PathBuf = fixture_root().join("cases").join(case_name);
    let case_text: String = fs::read_to_string(case_dir.join("case.json"))
        .expect("case file is readable");
    let case: Value = serde_json::from_str(case_text.as_str()).expect("case file is valid JSON");
    let request: &Value = &case["request"];
    let operation: &str = request["operation"]
        .as_str()
        .expect("operation is a string");
    let child: &Value = &request["childRequest"];
    let temp = tempfile::Builder::new()
        .prefix("source-layout-case-")
        .tempdir_in(scratch_parent())
        .expect("disposable fixture folder is created");
    if let Some(base) = request.get("base").and_then(Value::as_str) {
        let base_path: PathBuf = fixture_root().join("bases").join(base);
        if base_path.is_dir() {
            copy_fixture_tree(base_path.as_path(), temp.path());
        }
    }
    if let Some(tree) = request.get("tree") {
        materialize_tree(tree, temp.path());
    }
    let overlay: PathBuf = case_dir.join("files");
    if overlay.is_dir() {
        copy_fixture_tree(overlay.as_path(), temp.path());
    }
    let actual: Value = normalize_value(
        &outcome_of(
            operation,
            child,
            temp.path(),
            repository_root().as_path(),
        ),
        temp.path(),
    );
    let expected: &Value = &case["expected"];
    if operation == "repairLibraryTestFiles" || operation == "repairLiveLibraryTests" {
        assert_eq!(
            actual["value"]["names"],
            expected["value"]["names"],
            "case {case_name} names differ: {}",
            serde_json::to_string_pretty(&actual).expect("actual serializes")
        );
        assert_eq!(
            actual["value"]["testFiles"],
            expected["value"]["testFiles"],
            "case {case_name} testFiles differ"
        );
        return;
    }
    assert_eq!(
        &actual,
        expected,
        "case {case_name} differs from the captured TypeScript outcome\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(&actual).expect("actual serializes"),
        serde_json::to_string_pretty(expected).expect("expected serializes")
    );
}
