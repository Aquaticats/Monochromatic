//! What:
//!  Tests for the disposable tree cases of the split placement input corpus.
//! Why:
//!  Every source walk,
//!  path question and decided row tree runs against the
//!  committed fixture and compares each operation's exact expected envelope,
//!  including the rejection paths.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const one of treeCases) assert.deepEqual(runTree(one), one.expected);
//! ```

/// Import the shared reader contracts under test.
use git_policy_cli_container_tests::split_placement_inputs::{
    ReadingContext,
    decided_rows_of,
    exists,
    is_directory,
    manifest_stands,
    read_crate_sources,
    read_text,
    source_root_of,
};
/// Import JSON values for operation records and results.
use serde_json::Value;
/// Import paths for the materialized root.
use std::path::Path;

use super::split_placement_inputs_fixture_tree::materialize_tree;
use super::split_placement_inputs_normalization::{
    compare_envelope,
    error_envelope,
    success_envelope,
};

// Run one tree operation against its materialized root.
fn run_operation(
    operation: &str,
    input: &Value,
    root: &Path,
) -> Value {
    // The root text every success value normalizes.
    let root_text: String = root.to_string_lossy().into_owned();
    let context: ReadingContext = ReadingContext::new(root.to_path_buf());
    match operation {
        "sourceRootOf" => {
            let path = source_root_of(&context);
            return success_envelope(
                Value::String(path.to_string_lossy().into_owned()),
                root_text.as_str(),
            );
        }
        "readText" => {
            let path = root.join(input["path"].as_str().expect("read path is text"));
            return match read_text(path.as_path()) {
                Ok(text) => success_envelope(Value::String(text), root_text.as_str()),
                Err(error) => error_envelope(&error, root_text.as_str()),
            };
        }
        "exists" => {
            let path = root.join(input["path"].as_str().expect("exists path is text"));
            return success_envelope(Value::Bool(exists(path.as_path())), root_text.as_str());
        }
        "isDirectory" => {
            let path = root.join(input["path"].as_str().expect("isDirectory path is text"));
            return success_envelope(
                Value::Bool(is_directory(path.as_path())),
                root_text.as_str(),
            );
        }
        "manifestStands" => {
            let path = root.join(input["path"].as_str().expect("manifest path is text"));
            return match manifest_stands(path.as_path()) {
                Ok(stands) => success_envelope(Value::Bool(stands), root_text.as_str()),
                Err(error) => error_envelope(&error, root_text.as_str()),
            };
        }
        "readCrateSources" => {
            return match read_crate_sources(&context) {
                Ok(sources) => {
                    // The source record as arrays and ordered text pairs.
                    let files: Vec<Value> = sources
                        .files
                        .iter()
                        .map(|path| return Value::String(path.to_string_lossy().into_owned()))
                        .collect();
                    let sources_list: Vec<Value> = sources
                        .sources
                        .iter()
                        .map(|path| return Value::String(path.to_string_lossy().into_owned()))
                        .collect();
                    let mut texts: Vec<Value> = Vec::new();
                    for source in &sources.sources {
                        let text: &String = sources
                            .texts
                            .get(source)
                            .expect("every source has its text");
                        texts.push(Value::Array(vec![
                            Value::String(source.to_string_lossy().into_owned()),
                            Value::String(text.clone()),
                        ]));
                    }
                    let mut record = serde_json::Map::new();
                    let _ = record.insert("files".to_string(), Value::Array(files));
                    let _ = record.insert("sources".to_string(), Value::Array(sources_list));
                    let _ = record.insert("texts".to_string(), Value::Array(texts));
                    success_envelope(Value::Object(record), root_text.as_str())
                }
                Err(error) => error_envelope(&error, root_text.as_str()),
            };
        }
        "decidedRowsOf" => {
            return match decided_rows_of(&context) {
                Ok(rows) => {
                    // The sorted map converted to ordered key and row pairs.
                    let mut pairs: Vec<Value> = Vec::new();
                    for (key, row) in rows {
                        pairs.push(Value::Array(vec![
                            Value::String(key),
                            serde_json::to_value(&row).expect("decided row serializes"),
                        ]));
                    }
                    success_envelope(Value::Array(pairs), root_text.as_str())
                }
                Err(error) => error_envelope(&error, root_text.as_str()),
            };
        }
        _ => panic!("unknown tree operation {operation}"),
    }
}

// Run the named operations of one tree case and compare each expectation.
fn check_case_operations(
    case_name: &str,
    operations: &[&str],
) {
    let (_temporary, root, case) = materialize_tree(case_name);
    let recorded: &Vec<Value> = case["operations"]
        .as_array()
        .expect("operations are a list");
    // Operations that matched the filter.
    let mut seen: usize = 0;
    for op in recorded {
        let operation: &str = op["operation"].as_str().expect("operation is text");
        if !operations.contains(&operation) {
            continue;
        }
        let name: &str = op["name"].as_str().expect("operation name is text");
        let label: String = format!("{case_name}: {name}");
        let actual: Value = run_operation(operation, &op["input"], root.as_path());
        compare_envelope(actual, &op["expected"], label.as_str());
        seen += 1;
    }
    assert!(seen > 0, "case {case_name} has a matching operation");
}

#[test]
fn source_tree_path_and_file_questions_match_the_capture() {
    check_case_operations(
        "sources-tree",
        &["sourceRootOf", "exists", "isDirectory", "manifestStands"],
    );
}

#[test]
fn source_tree_read_text_cases_match_the_capture() {
    check_case_operations("sources-tree", &["readText"]);
}

#[test]
fn source_tree_read_crate_sources_matches_the_capture() {
    check_case_operations("sources-tree", &["readCrateSources"]);
}

#[test]
fn source_tree_missing_and_file_source_roots_are_refused() {
    check_case_operations("sources-missing-src", &["readCrateSources"]);
    check_case_operations("sources-src-is-file", &["readCrateSources"]);
}

#[test]
fn decided_rows_valid_and_missing_cases_match_the_capture() {
    check_case_operations("decided-missing", &["decidedRowsOf"]);
    check_case_operations("decided-folder-is-file", &["decidedRowsOf"]);
    check_case_operations("decided-valid", &["decidedRowsOf"]);
}

#[test]
fn decided_rows_rejections_match_the_capture() {
    check_case_operations("decided-not-object", &["decidedRowsOf"]);
    check_case_operations("decided-not-object-text", &["decidedRowsOf"]);
    check_case_operations("decided-invalid-json", &["decidedRowsOf"]);
    check_case_operations("decided-read-error", &["decidedRowsOf"]);
}
