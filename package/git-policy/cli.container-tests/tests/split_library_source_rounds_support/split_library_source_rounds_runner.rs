//! What:
//!  One committed case replayed against the Rust split library source rounds.
//! Why:
//!  Each case carries one operation and its normalized expected outcome,
//!  and the runner compares the Rust answer with it including rejection paths.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(runCase(caseName)).toEqual(expected);
//! ```

/// Import the materializer and normalization helpers.
use super::split_library_source_rounds_fixture_tree::materialize_case;
use super::split_library_source_rounds_normalization::{
    compare_envelope,
    error_envelope,
    success_envelope,
};
/// Import the shared reader contracts under test.
use git_policy_cli_container_tests::split_library_source_rounds::{
    lifted_library_files_of,
    read_lifted_library_sources,
    round_one,
    round_six,
    round_twelve,
};
/// Import the shared reading context reader.
use git_policy_cli_container_tests::split_placement_inputs::{
    ReadingContext,
    read_crate_sources,
};
/// Import JSON values and maps for building outcomes without a macro.
use serde_json::{
    Map,
    Value,
};
/// Import path types for materialized roots and paths.
use std::path::Path;

// One path as JSON text.
fn path_text(path: &Path) -> String {
    return path.to_string_lossy().into_owned();
}

// One string list as JSON.
fn string_list(items: &[String]) -> Value {
    return Value::Array(
        items
            .iter()
            .map(|item| return Value::String(item.clone()))
            .collect(),
    );
}

// One JSON object from key and value pairs.
fn object_of(pairs: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in pairs {
        let _ = map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

// The JSON value of the lifted library reading operation.
fn lifted_reading_value(
    context: &ReadingContext
) -> Result<Value, git_policy_cli_container_tests::split_placement_inputs::SplitPlacementInputsError> {
    // Every lifted library's sources.
    let libraries = read_lifted_library_sources(context)?;
    // The files the filter answers for those libraries.
    let files = lifted_library_files_of(&libraries);
    // Each library record serialized with ordered text pairs.
    let mut library_values: Vec<Value> = Vec::new();
    for one in &libraries {
        let mut file_paths: Vec<String> = Vec::new();
        for path in &one.files {
            file_paths.push(path_text(path));
        }
        let mut source_paths: Vec<String> = Vec::new();
        let mut texts: Vec<Value> = Vec::new();
        for source in &one.sources {
            let source_text: String = path_text(source);
            let text: String = one
                .texts
                .get(source)
                .cloned()
                .unwrap_or_default();
            source_paths.push(source_text.clone());
            texts.push(Value::Array(vec![
                Value::String(source_text),
                Value::String(text),
            ]));
        }
        library_values.push(object_of(vec![
            ("library", Value::String(one.library.clone())),
            ("packageFolder", Value::String(path_text(&one.package_folder))),
            ("sourceFolder", Value::String(path_text(&one.source_folder))),
            ("files", string_list(&file_paths)),
            ("sources", string_list(&source_paths)),
            ("texts", Value::Array(texts)),
        ]));
    }
    // Each file record serialized.
    let mut file_values: Vec<Value> = Vec::new();
    for file in &files {
        file_values.push(object_of(vec![
            ("library", Value::String(file.library.clone())),
            ("file", Value::String(path_text(&file.file))),
            ("text", Value::String(file.text.clone())),
        ]));
    }
    return Ok(object_of(vec![
        ("libraries", Value::Array(library_values)),
        ("files", Value::Array(file_values)),
    ]));
}

// Run one case operation over a materialized root and answer its envelope.
fn run_operation(
    operation: &str,
    root: &Path,
) -> Value {
    let context: ReadingContext = ReadingContext::new(root.to_path_buf());
    // The root text every outcome normalizes.
    let root_text: String = root.to_string_lossy().into_owned();
    if operation == "liftedReading" {
        return match lifted_reading_value(&context) {
            Ok(value) => success_envelope(value, root_text.as_str()),
            Err(error) => error_envelope(&error, root_text.as_str()),
        };
    }
    // The crate's own sources,
    // read before any round operation.
    let sources = match read_crate_sources(&context) {
        Ok(found) => found,
        Err(error) => return error_envelope(&error, root_text.as_str()),
    };
    match operation {
        "roundOne" => {
            let reading = round_one(&sources);
            let value: Value =
                serde_json::to_value(&reading).expect("round reading serializes as JSON");
            return success_envelope(value, root_text.as_str());
        }
        "roundSix" => {
            return match round_six(&context, &sources) {
                Ok(reading) => {
                    let value: Value = serde_json::to_value(&reading)
                        .expect("round reading serializes as JSON");
                    success_envelope(value, root_text.as_str())
                }
                Err(error) => error_envelope(&error, root_text.as_str()),
            };
        }
        "roundTwelve" => {
            return match round_twelve(&context, &sources) {
                Ok(reading) => {
                    let value: Value = serde_json::to_value(&reading)
                        .expect("round reading serializes as JSON");
                    success_envelope(value, root_text.as_str())
                }
                Err(error) => error_envelope(&error, root_text.as_str()),
            };
        }
        _ => panic!("unknown operation {operation}"),
    }
}

/// What:
///  Replay one committed fixture case and compare its normalized outcome.
/// Why:
///  Each captured case is the durable oracle for one behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it({ name: caseName, fn() { expect(rustAnswer()).toEqual(expected); } });
/// ```
pub fn run_case(case_name: &str) {
    let (temporary, root, case_json) = materialize_case(case_name);
    let operation: &str = case_json["operation"]
        .as_str()
        .expect("case operation is text");
    let actual: Value = run_operation(operation, root.as_path());
    let normalized: Value =
        super::split_library_source_rounds_normalization::normalize_root_value(&actual, root.to_string_lossy().as_ref());
    compare_envelope(normalized, &case_json["expected"], case_name);
    drop(temporary);
}
