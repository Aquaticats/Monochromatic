//! What:
//!  One committed case replayed against the Rust program dependency readers.
//! Why:
//!  Each case carries one operation and its normalized expected outcome,
//!  and the runner compares the Rust answer with it including rejection paths.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(await readBothLines(root)).toEqual(expected);
//! ```

/// Import the fixture materializer and mode restorer.
use super::split_program_dependencies_fixture_tree::{
    materialize_case,
    restore_modes,
};
/// Import the normalization and comparison helpers.
use super::split_program_dependencies_normalization::{
    compare_envelope,
    normalize_value,
    object_of,
};
/// Import the public program dependency readers.
use git_policy_cli_container_tests::split_program_dependencies::{
    SplitProgramDependenciesError,
    dependency_lines_the_program_keeps,
    files_of_the_two_sides,
    round_thirteen,
};
/// Import the shared reading context and source reader.
use git_policy_cli_container_tests::split_placement_inputs::{
    ReadingContext,
    read_crate_sources,
};
/// Import JSON values for outcome envelopes.
use serde_json::Value;
/// Import the borrowed path type.
use std::path::Path;

// The two libraries whose fixture packages stand in the base tree.
const TAKING_LIBRARY: &str = "disposable-test-folders";
const NAMED_LIBRARY: &str = "parallel-work-within-a-budget";

// The outcome envelope for a successful value.
fn success_outcome(value: Value) -> Value {
    return object_of(vec![("ok", Value::Bool(true)), ("value", value)]);
}

// The outcome envelope for one typed refusal.
fn error_outcome(
    error: &SplitProgramDependenciesError
) -> Value {
    // The error's TypeScript class name.
    let name: &str = error.name();
    // The error record built for this refusal.
    let mut record: Vec<(&str, Value)> = vec![("name", Value::String(name.to_string()))];
    if name == "SyntaxError" {
        record.push(("message", Value::String("<json-parse-error>".to_string())));
    } else {
        record.push(("message", Value::String(error.message())));
        if let Some(code) = error.code() {
            record.push(("code", Value::String(code.to_string())));
        }
        if let Some(path) = error.path() {
            record.push((
                "path",
                Value::String(path.to_string_lossy().into_owned()),
            ));
        }
    }
    return object_of(vec![
        ("ok", Value::Bool(false)),
        ("error", object_of(record)),
    ]);
}

// Run one case operation over a materialized root.
fn outcome_of(
    operation: &str,
    root: &Path,
) -> Value {
    // The reading context over the disposable repository root.
    let context: ReadingContext = ReadingContext::new(root.to_path_buf());
    return match operation {
        "roundThirteen" => match round_thirteen(&context, None) {
            Ok(reading) => success_outcome(
                serde_json::to_value(reading).expect("round reading serializes as JSON"),
            ),
            Err(error) => error_outcome(&error),
        },
        "twoSides" => match read_crate_sources(&context) {
            Ok(sources) => match files_of_the_two_sides(&context, &sources, &[]) {
                Ok(sides) => success_outcome(
                    serde_json::to_value(sides).expect("two sides serialize as JSON"),
                ),
                Err(error) => error_outcome(&error),
            },
            Err(error) => {
                let wrapped = SplitProgramDependenciesError::from(error);
                error_outcome(&wrapped)
            }
        },
        "dependencyLines" => match read_crate_sources(&context) {
            Ok(sources) => {
                // The lifted libraries in the fixture's lift order.
                let lifted: [String; 2] = [
                    TAKING_LIBRARY.to_string(),
                    NAMED_LIBRARY.to_string(),
                ];
                match dependency_lines_the_program_keeps(
                    &context,
                    &lifted,
                    &[],
                    Some(&sources),
                ) {
                    Ok(reading) => success_outcome(
                        serde_json::to_value(reading)
                            .expect("dependency lines reading serializes as JSON"),
                    ),
                    Err(error) => error_outcome(&error),
                }
            }
            Err(error) => {
                let wrapped = SplitProgramDependenciesError::from(error);
                error_outcome(&wrapped)
            }
        },
        other => panic!("unknown operation {other}"),
    };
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
    let materialized = materialize_case(case_name);
    let operation: &str = materialized.case_json["operation"]
        .as_str()
        .expect("case operation is text");
    let raw: Value = outcome_of(operation, materialized.root.as_path());
    restore_modes(materialized.root.as_path(), &materialized.case_json);
    let root_text: String = materialized.root.to_string_lossy().into_owned();
    let actual: Value = normalize_value(&raw, root_text.as_str());
    let expected: &Value = match operation {
        "roundThirteen" => match materialized.case_json["expected"].get("thirteen") {
            Some(found) => found,
            None => &materialized.case_json["expected"],
        },
        _ => &materialized.case_json["expected"],
    };
    compare_envelope(&actual, expected, case_name);
    drop(materialized.temporary);
}
