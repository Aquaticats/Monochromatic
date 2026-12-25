//! What:
//!  Replay `run-captured.json` rows through `bounded_tool_captured`.
//! Why:
//!  The captured rows pin inherited and replacement environments,
//!  separate streams,
//!  signal name and status,
//!  capture off and the rejected start.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const row of cases) assert.deepEqual(runCaptured(row.input), row.expected);
//! ```

/// Import path types for helper and missing programs.
use std::path::PathBuf;
/// Import the captured request and runner under test.
use monochromatic_mutation_test_cli_cargo_mutants::bounded_tool_captured::{
    CapturedRequest,
    run_captured,
};
/// Import fixture readers and comparisons.
use super::support::{
    argument_list,
    bool_field,
    captured_value,
    error_value,
    helper_program,
    load_fixture,
    optional_environment,
    success_value,
    text_field,
};
/// Import JSON values.
use serde_json::Value;

/// What:
///  Replays one captured row against its expectation.
/// Why:
///  Both accepted calls and rejected starts compare exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const actual = outcomeOf(() => runCaptured(input));
/// assert.deepEqual(actual, expected);
/// ```
fn replay_case(row: &Value) {
    let id: &str = text_field(row, "id");
    let input: &Value = row.get("input").expect("row input");
    let helper: PathBuf = helper_program();
    let declared_program: &str = text_field(input, "program");
    let program: PathBuf = if declared_program == "<PROGRAM>" {
        helper.clone()
    } else {
        PathBuf::from(declared_program)
    };
    let request = CapturedRequest {
        program: program.into_os_string(),
        arguments: argument_list(input, "args"),
        capture: bool_field(input, "capture"),
        environment: optional_environment(input, "environment"),
    };
    let actual: Value = match run_captured(&request) {
        Ok(result) => success_value(captured_value(result)),
        Err(error) => error_value(&error, helper.as_path()),
    };
    let expected: &Value = row.get("expected").expect("row expected");
    assert_eq!(actual, *expected, "{id}");
}

/// What:
///  Replays every captured `runCaptured` row.
/// Why:
///  The inherited-environment row needs the marker variable set in this test process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.RUN_CAPTURED_INHERITED = 'inherited'; cases.forEach(replayCase); delete process.env.RUN_CAPTURED_INHERITED;
/// ```
#[test]
fn captured_captured_cases_match_the_fixture() {
    // SAFETY: nextest runs one test per process, and this thread has started no other worker before these variables change.
    unsafe {
        std::env::set_var("RUN_CAPTURED_INHERITED", "inherited");
        std::env::remove_var("RUN_CAPTURED_PROBE");
    }
    let root: Value = load_fixture("run-captured.json");
    let cases: &Vec<Value> = root
        .get("cases")
        .and_then(Value::as_array)
        .expect("run-captured fixture cases");
    for row in cases {
        replay_case(row);
    }
    // SAFETY: this test still owns its process and starts no other worker after the cleanup.
    unsafe {
        std::env::remove_var("RUN_CAPTURED_INHERITED");
    }
}
