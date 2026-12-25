//! What:
//!  Replay `run-program.json` rows through `bounded_tool_program`.
//! Why:
//!  The captured TypeScript unit rows pin status,
//!  exact standard error,
//!  no-shell arguments,
//!  signal status,
//!  missing-program rejection and deadline refusal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const row of runProgramCases) assert.equal(runProgram(row), row.expected);
//! ```

/// Import the path type for the helper and missing programs.
use std::path::PathBuf;
/// Import the program request and runner under test.
use monochromatic_mutation_test_cli_cargo_mutants::bounded_tool_program::{
    ProgramRequest,
    run_program,
};
/// Import fixture readers and comparisons.
use super::support::{
    argument_list,
    bool_field,
    error_value,
    helper_program,
    load_fixture,
    optional_millis,
    program_value,
    success_value,
    text_field,
};
/// Import JSON values.
use serde_json::Value;

/// What:
///  Replays one row and compares its outcome with the captured expectation.
/// Why:
///  Every success and rejection row passes through the same exact JSON comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const actual = outcomeOf(() => runProgram(request));
/// assert.deepEqual(actual, row.expected);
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
    let request = ProgramRequest {
        program: program.into_os_string(),
        arguments: argument_list(input, "args"),
        inherit_stdio: bool_field(input, "inheritStdio"),
        deadline: optional_millis(input, "deadlineMilliseconds"),
    };
    let actual: Value = match run_program(&request) {
        Ok(result) => success_value(program_value(result)),
        Err(error) => error_value(&error, helper.as_path()),
    };
    let expected: &Value = row.get("expected").expect("row expected");
    assert_eq!(actual, *expected, "{id}");
}

/// What:
///  Replays every captured program row.
/// Why:
///  One test runs the small set of captured calls without host load.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('runs every captured runProgram case', () => cases.forEach(replayCase));
/// ```
#[test]
fn captured_program_cases_match_the_fixture() {
    let root: Value = load_fixture("run-program.json");
    let cases: &Vec<Value> = root
        .get("cases")
        .and_then(Value::as_array)
        .expect("run-program fixture cases");
    for row in cases {
        replay_case(row);
    }
}
