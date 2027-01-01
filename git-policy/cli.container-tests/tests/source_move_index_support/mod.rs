//! What:
//!  Shared fixture loading,
//!  disposable tree materialization and JSON outcome comparison for the source-move index tests.
//! Why:
//!  Each captured case names embedded input files and an expected TypeScript answer,
//!  and every Rust test compares the ported operation against that durable oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const corpus = JSON.parse(await readFile(fixturePath, 'utf8'));
//! ```

/// Import the pure file-list and path-text captured cases.
mod cases_file_list;
/// Import the re-export and index-planning captured cases.
mod cases_reexport_and_indexes;
/// Import the shelf and crate-root captured cases.
mod cases_shelf_and_crate_root;
/// Import the operation dispatch.
mod operations;

/// Import JSON helpers and the placement helpers.
use crate::source_move_index_support::operations::outcome_of;
use serde_json::Map;
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

/// The root holding the committed source-move index fixtures.
fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/source-move-indexes");
}

/// Build a JSON object from its key and value pairs without an unwrapping macro.
pub(crate) fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

/// The disposable fixture parent under the package build directory.
fn scratch_parent() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&parent).expect("package target directory is created");
    return parent;
}

/// Write one case's embedded input files into a disposable folder.
fn write_input_files(
    root: &Path,
    files: &Value,
) {
    let map = match files.as_object() {
        Some(found) => found,
        None => return,
    };
    for (relative, text) in map {
        let content: &str = match text.as_str() {
            Some(found) => found,
            None => continue,
        };
        let target: PathBuf = root.join(relative);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).expect("fixture parent directory is created");
        }
        fs::write(&target, content).expect("fixture file is written");
    }
}

/// The fixture root replaced by the corpus marker in refusal sentences.
fn normalize_root(
    message: &str,
    root: &Path,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    return message.replace(&root_text, "<crate>");
}

/// Run one captured case from the committed corpus against its operation.
pub fn run_case(case_name: &str) {
    let corpus_path: PathBuf = fixture_root().join("source-move-indexes-cases.json");
    let text: String = fs::read_to_string(&corpus_path).expect("fixture corpus is readable");
    let corpus: Value = serde_json::from_str(&text).expect("fixture corpus is valid JSON");
    let cases: &Vec<Value> = corpus["cases"]
        .as_array()
        .expect("fixture cases list is present");
    let mut found: Option<&Value> = None;
    for case in cases {
        if case["name"].as_str() == Some(case_name) {
            found = Some(case);
            break;
        }
    }
    let case: &Value = match found {
        Some(value) => value,
        None => panic!("source-move index corpus lacks case '{case_name}'"),
    };
    let operation: &str = case["operation"]
        .as_str()
        .expect("case operation is a string");
    let input: &Value = &case["input"];
    let expected: &Value = &case["expected"];
    let temp =
        tempfile::tempdir_in(scratch_parent()).expect("disposable fixture directory is created");
    write_input_files(temp.path(), &input["files"]);
    let actual: Value = outcome_of(operation, input, temp.path());
    assert_eq!(
        &actual,
        expected,
        "case {case_name} differs from the captured TypeScript outcome\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(&actual).expect("actual serializes"),
        serde_json::to_string_pretty(expected).expect("expected serializes")
    );
}

/// The normalized failure outcome object.
pub(crate) fn failure_outcome(
    name: &str,
    message: &str,
    root: &Path,
) -> Value {
    return object_of(vec![
        ("ok", Value::Bool(false)),
        (
            "error",
            object_of(vec![
                ("name", Value::String(name.to_string())),
                ("message", Value::String(normalize_root(message, root))),
            ]),
        ),
    ]);
}

/// The captured success outcome object.
pub(crate) fn success_outcome(value: Value) -> Value {
    return object_of(vec![("ok", Value::Bool(true)), ("value", value)]);
}
