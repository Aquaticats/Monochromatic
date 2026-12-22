//! What:
//!  Replay and unit controls for starting one transient unit.
//! Why:
//!  The captured rows pin the exact systemd-run call and the started or error line.

#[path = "mutation_units_support/fixture_basics.rs"]
mod fixture_basics;
#[path = "mutation_units_support/string_reader.rs"]
mod string_reader;
#[path = "mutation_units_support/number_reader.rs"]
mod number_reader;
#[path = "mutation_units_support/scripted_command_runner.rs"]
mod scripted_command_runner;

use fixture_basics::{
    load_fixture,
    text_field,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_command::CapturedResult;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_start::start_unit;
use number_reader::unsigned_field;
use scripted_command_runner::ScriptedCommandRunner;
use serde_json::Value;
use string_reader::string_list;

/// Every captured start case matches the Rust starter.
#[tokio::test]
async fn captured_start_cases_match_the_fixture() {
    // What: Load the committed start corpus.
    // Why: Every row pins the call record and outcome.
    let root: Value = load_fixture("start-units.json");
    // What: Read every case row.
    // Why: Each row supplies one stand-in response.
    let cases = root
        .get("cases")
        .and_then(Value::as_array)
        .expect("start fixture cases");
    for row in cases {
        let id: &str = text_field(row, "id");
        let input: &Value = row.get("input").expect("start row input");
        let response = input.get("response").expect("start response");
        // What: Build the inert captured result from the fixture response.
        // Why: Only status and stderr drive the start line.
        let captured: CapturedResult = CapturedResult {
            status: i32::try_from(unsigned_field(response, "status"))
                .expect("status fits in i32"),
            signal: String::new(),
            stdout: String::new(),
            stderr: String::from(text_field(response, "stderr")),
        };
        // What: Create a scripted runner with that one response.
        // Why: Tests record the call without starting systemd-run.
        let mut runner = ScriptedCommandRunner {
            calls: Vec::new(),
            responses: vec![captured],
            start_failure: None,
        };
        // What: Read the unit name and arguments from the row.
        // Why: The starter forwards them unchanged.
        let arguments: Vec<String> = string_list(
            input
                .get("systemdRunArguments")
                .expect("start arguments"),
        );
        let outcome = start_unit(
            text_field(input, "unit"),
            arguments.as_slice(),
            &mut runner,
        )
        .await
        .expect("captured start case succeeds");
        // What: Serialize the outcome into the fixture's field shape.
        // Why: The expected object compares unit,
        //  started and line.
        let actual_outcome: Value = serde_json::to_value(&outcome)
            .expect("started unit serializes");
        assert_eq!(
            actual_outcome,
            row["expected"]["value"]["outcome"],
            "{id}: start outcome differs"
        );
        // What: Check the single recorded call.
        // Why: Program,
        //  arguments and capture behavior must match TypeScript.
        assert_eq!(runner.calls.len(), 1, "{id}: one call recorded");
        let call = &runner.calls[0];
        let expected_call = &row["expected"]["value"]["calls"][0];
        assert_eq!(
            call.program.as_str(),
            text_field(expected_call, "program"),
            "{id}: program differs"
        );
        assert_eq!(
            Value::Array(call.args.iter().cloned().map(Value::String).collect()),
            expected_call["args"],
            "{id}: arguments differ"
        );
        assert_eq!(
            call.capture,
            !expected_call["inheritStdio"]
                .as_bool()
                .expect("inheritStdio is a boolean"),
            "{id}: capture flag differs"
        );
        assert!(call.environment.is_none(), "{id}: environment is inherited");
    }
}

/// A runner start failure propagates as an unexpected error.
#[tokio::test]
async fn start_unit_propagates_a_runner_failure() {
    // What: Create a runner configured to fail at program start.
    // Why: This negative path is a defect or host fault, not a tooling refusal.
    let mut runner = ScriptedCommandRunner {
        calls: Vec::new(),
        responses: Vec::new(),
        start_failure: Some(String::from("systemd-run")),
    };
    // What: Call the starter and inspect the failure.
    // Why: The unexpected name and message must pass through unchanged.
    let failure = start_unit("u", &[], &mut runner)
        .await
        .expect_err("start failure propagates");
    assert!(failure.tooling_error().is_none());
}
