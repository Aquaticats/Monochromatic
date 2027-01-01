//! What:
//!  Replay and unit controls for running Podman without a shell.
//! Why:
//!  The captured corpus pins the captured result,
//!  the failure sentence,
//!  the signal text and the capture flag.

use monochromatic_empty_home as _;

#[path = "mutation_units_support/fixture_basics.rs"]
mod fixture_basics;
#[path = "mutation_units_support/mutation_error_assert.rs"]
mod mutation_error_assert;
#[path = "mutation_units_support/number_reader.rs"]
mod number_reader;
#[path = "mutation_units_support/scripted_command_runner.rs"]
mod scripted_command_runner;
#[path = "mutation_units_support/string_reader.rs"]
mod string_reader;

use fixture_basics::{
    load_fixture,
    text_field,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_command::CapturedResult;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_podman::run_podman;
use mutation_error_assert::assert_mutation_error;
use number_reader::unsigned_field;
use scripted_command_runner::ScriptedCommandRunner;
use serde_json::Value;
use string_reader::string_list;

/// Read a required boolean member of a fixture object.
fn bool_field(
    object: &Value,
    key: &str,
) -> bool {
    return object
        .get(key)
        .and_then(Value::as_bool)
        .expect("fixture boolean field exists");
}

/// Build an inert captured result from a fixture response object.
fn captured_result_of(value: &Value) -> CapturedResult {
    return CapturedResult {
        status: i32::try_from(unsigned_field(value, "status")).expect("status fits in i32"),
        signal: String::from(text_field(value, "signal")),
        stdout: String::from(text_field(value, "stdout")),
        stderr: String::from(text_field(value, "stderr")),
    };
}

/// Render a captured result in the fixture object shape.
fn captured_json(result: &CapturedResult) -> Value {
    let mut object = serde_json::Map::new();
    object.insert(
        String::from("status"),
        Value::Number(serde_json::Number::from(i64::from(result.status))),
    );
    object.insert(String::from("signal"), Value::String(result.signal.clone()));
    object.insert(String::from("stdout"), Value::String(result.stdout.clone()));
    object.insert(String::from("stderr"), Value::String(result.stderr.clone()));
    return Value::Object(object);
}

/// Every captured Podman case matches the Rust wrapper.
#[tokio::test]
async fn captured_podman_cases_match_the_fixture() {
    // What: Load the committed Podman corpus.
    // Why: Every row pins one result or failure message.
    let root: Value = load_fixture("podman.json");
    // What: Read every case row.
    // Why: Each row scripts one inert response through the runner.
    let cases = root
        .get("cases")
        .and_then(Value::as_array)
        .expect("podman fixture cases");
    for row in cases {
        // What: Read the row identity and inputs.
        // Why: Arguments,
        //  capture and allowFailure drive the wrapper.
        let id: &str = text_field(row, "id");
        let input: &Value = row.get("input").expect("podman row input");
        let arguments: Vec<String> = string_list(input.get("args").expect("podman arguments"));
        let capture: bool = bool_field(input, "capture");
        let allow_failure: bool = bool_field(input, "allowFailure");
        // What: Build the scripted runner with the raw response.
        // Why: The response was captured from TypeScript with allowFailure true.
        let response = captured_result_of(input.get("response").expect("podman response"));
        let mut runner = ScriptedCommandRunner {
            calls: Vec::new(),
            responses: vec![response],
            start_failure: None,
        };
        // What: Run the wrapper and compare its result or rejection.
        // Why: The message includes status,
        //  signal and raw stderr.
        let outcome = run_podman(arguments.as_slice(), capture, allow_failure, &mut runner).await;
        let expected: &Value = row.get("expected").expect("podman row expected");
        match outcome {
            Ok(result) => {
                assert_eq!(
                    expected["ok"],
                    Value::Bool(true),
                    "{id}: expected rejection"
                );
                assert_eq!(
                    captured_json(&result),
                    expected["value"],
                    "{id}: result differs"
                );
            }
            Err(error) => {
                assert_mutation_error(&error, expected, id);
            }
        }
        // What: Check the single recorded call.
        // Why: The program,
        //  arguments,
        //  capture flag and inherited environment must match.
        assert_eq!(runner.calls.len(), 1, "{id}: one Podman call");
        let call = &runner.calls[0];
        assert_eq!(call.program.as_str(), "podman", "{id}: program");
        assert_eq!(call.args, arguments, "{id}: arguments");
        assert_eq!(call.capture, capture, "{id}: capture flag");
        assert!(call.environment.is_none(), "{id}: environment is inherited");
    }
}
