//! Shared support for replaying the source move model fixture cases.

use self::source_move_model_corpus_operations::run_operation;
use git_policy_cli_container_tests::source_move_model_error::SourceFolderMoveRefusalError;
use git_policy_cli_container_tests::source_move_model_error::SourceMoveError;
use serde_json::Map;
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

mod source_move_model_corpus_operations;
mod source_move_model_corpus_path_operations;
mod source_move_model_corpus_pure_operations;
mod source_move_model_corpus_reader_operations;
mod source_move_model_corpus_shapes;
mod source_move_model_corpus_values;

/// One operation failure in the shape captured outcomes record.
pub struct OutcomeError {
    /// The TypeScript error class name.
    pub name: String,
    /// The exact sentence before root normalization.
    pub message: String,
}

/// Build one operation failure from its class name and sentence.
pub fn outcome_error(
    name: impl Into<String>,
    message: impl Into<String>,
) -> OutcomeError {
    return OutcomeError {
        name: name.into(),
        message: message.into(),
    };
}

/// Lift an operating-system error into a captured outcome failure.
impl From<std::io::Error> for OutcomeError {
    /// Use the standard error class name and sentence.
    fn from(error: std::io::Error) -> Self {
        return OutcomeError {
            name: "Error".to_string(),
            message: error.to_string(),
        };
    }
}

/// Lift a shared mover error into a captured outcome failure.
impl From<SourceMoveError> for OutcomeError {
    /// Use the error's own class name and sentence.
    fn from(error: SourceMoveError) -> Self {
        return OutcomeError {
            name: error.name().to_string(),
            message: error.message(),
        };
    }
}

/// Lift a mover refusal into a captured outcome failure.
impl From<SourceFolderMoveRefusalError> for OutcomeError {
    /// Use the refusal class name and sentence.
    fn from(error: SourceFolderMoveRefusalError) -> Self {
        return OutcomeError {
            name: error.name().to_string(),
            message: error.message().to_string(),
        };
    }
}

/// Build a JSON object from its key and value pairs without an unwrapping macro.
pub fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

/// Build a JSON array of strings.
pub fn string_array(values: &[String]) -> Value {
    let mut items: Vec<Value> = Vec::new();
    for value in values {
        items.push(Value::String(value.clone()));
    }
    return Value::Array(items);
}

/// The root holding the committed source move model fixtures.
fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/source-move-model");
}

/// Copy one directory tree into a disposable fixture directory,
/// stripping `.fixture`.
fn copy_tree(
    from: &Path,
    to: &Path,
) {
    let entries = fs::read_dir(from).expect("fixture directory is readable");
    for entry_result in entries {
        let entry = entry_result.expect("fixture entry is readable");
        let path: PathBuf = entry.path();
        // Rust and manifest inputs retain bytes as `.fixture` files.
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

/// Replace the disposable root in a refusal sentence with the corpus marker.
pub fn normalize_root(
    message: &str,
    root: &Path,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    return message.replace(&root_text, "<crate>");
}

/// Whether one operation runs against the fixture crate base.
fn needs_crate_base(operation: &str) -> bool {
    return matches!(
        operation,
        "read-target-blocks"
            | "files-standing-beside"
            | "read-group"
            | "read-layout"
            | "refuse-rows-that-place-nothing"
            | "read-placement"
            | "read-placement-with"
            | "read-files-leaving"
            | "files-leaving-with"
            | "the-paths-of-a-move"
    );
}

/// Run one capture case from the committed corpus.
pub fn run_case(case_name: &str) {
    let case_root: PathBuf = fixture_root().join("cases").join(case_name);
    let case_text: String = fs::read_to_string(case_root.join("case.json"))
        .expect("case file is readable");
    let case: Value = serde_json::from_str(&case_text).expect("case file is valid JSON");
    let request: &Value = &case["request"];
    let operation: &str = request["operation"]
        .as_str()
        .expect("operation is a string");
    let temp = tempfile::tempdir_in(scratch_parent())
        .expect("disposable fixture directory is created");
    if needs_crate_base(operation) {
        copy_tree(&fixture_root().join("bases/crate"), temp.path());
    }
    let overlay: PathBuf = case_root.join("files");
    if overlay.is_dir() {
        copy_tree(&overlay, temp.path());
    }
    let actual: Value = match run_operation(operation, request, temp.path()) {
        Ok(value) => object_of(vec![
            ("ok", Value::Bool(true)),
            ("value", value),
        ]),
        Err(error) => object_of(vec![
            ("ok", Value::Bool(false)),
            (
                "error",
                object_of(vec![
                    ("name", Value::String(error.name)),
                    (
                        "message",
                        Value::String(normalize_root(error.message.as_str(), temp.path())),
                    ),
                ]),
            ),
        ]),
    };
    let expected: &Value = &case["expected"];
    assert_eq!(
        &actual,
        expected,
        "case {case_name} differs from the captured TypeScript outcome\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(&actual).expect("actual serializes"),
        serde_json::to_string_pretty(expected).expect("expected serializes")
    );
}
