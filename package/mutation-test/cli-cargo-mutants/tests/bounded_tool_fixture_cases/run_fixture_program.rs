//! What:
//!  Replay `run-fixture-program.json` rows through `bounded_tool_run_fixture`.
//! Why:
//!  The rows pin fixture output,
//!  recorded artifacts,
//!  descendant cleanup,
//!  the ceiling refusal and the process-limit diagnostics.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const row of fixture.cases) assert.deepEqual(runInFixture(row.input), row.expected);
//! ```

/// Import path types for the fixture helper.
use std::path::PathBuf;
/// Import durations for descendant cleanup polling.
use std::time::Duration;
/// Import fixture creation and the runner under test.
use monochromatic_mutation_test_cli_cargo_mutants::bounded_tool_fixture_directory::BoundedToolFixture;
use monochromatic_mutation_test_cli_cargo_mutants::bounded_tool_run_fixture::{
    FixtureProgramRequest,
    run_in_fixture,
};
/// Import process cleanup for a control that detects a surviving descendant.
use rustix::process::{
    Pid,
    Signal,
    kill_process,
};
/// Import the fixture readers and comparisons.
use super::support::{
    argument_list,
    environment_map,
    error_value,
    helper_program,
    load_fixture,
    optional_millis,
    script_run_value,
    success_value,
    text_field,
    wait_gone,
};
/// Import JSON values.
use serde_json::Value;

/// What:
///  Adds extra fields to a JSON object outcome.
/// Why:
///  Observed descendant status sits beside the captured outcome fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.assign(outcome, fields);
/// ```
fn with_fields(
    mut value: Value,
    fields: Vec<(&str, Value)>,
) -> Value {
    if let Value::Object(map) = &mut value {
        for (key, item) in fields {
            map.insert(String::from(key), item);
        }
    }
    return value;
}

/// What:
///  Kills one process directly when a cleanup control found it still running.
/// Why:
///  A failing control must not leak its descendant while reporting the failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { process.kill(pid, 'SIGKILL'); } catch {}
/// ```
fn kill_alone(pid: u32) {
    let raw: i32 = match i32::try_from(pid) {
        Ok(value) => value,
        Err(_) => return,
    };
    let Some(process) = Pid::from_raw(raw) else {
        return;
    };
    let _sent: Result<(), rustix::io::Errno> = kill_process(process, Signal::KILL);
}

/// What:
///  Reads a descendant pid written by the fixture helper.
/// Why:
///  Cleanup controls prove that the recorded descendant no longer runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number(readFileSync(join(fixture.directory, 'descendant.pid'), 'utf8'));
/// ```
fn read_descendant_pid(directory: &std::path::Path) -> Option<u32> {
    let text: String = std::fs::read_to_string(directory.join("descendant.pid")).ok()?;
    return text.trim().parse::<u32>().ok();
}

/// What:
///  Replays one ordinary row without descendant observation.
/// Why:
///  Most fixture rows only compare the captured script run or rejection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const actual = outcomeOf(() => runInFixture(request)); assert.deepEqual(actual, expected);
/// ```
fn replay_ordinary(row: &Value) {
    let id: &str = text_field(row, "id");
    let input: &Value = row.get("input").expect("row input");
    let helper: PathBuf = helper_program();
    let extra_environment = environment_map(input, "extraEnvironment");
    let arguments = argument_list(input, "programArguments");
    let fixture: BoundedToolFixture =
        BoundedToolFixture::create().expect("fixture directory");
    let request = FixtureProgramRequest {
        fixture: &fixture,
        program: helper.as_path(),
        arguments: arguments.as_slice(),
        working_directory: None,
        extra_environment: &extra_environment,
        ceiling: optional_millis(input, "ceilingMilliseconds"),
    };
    let actual: Value = match run_in_fixture(request) {
        Ok(result) => success_value(script_run_value(result)),
        Err(error) => error_value(&error, helper.as_path()),
    };
    let expected: &Value = row.get("expected").expect("row expected");
    assert_eq!(actual, *expected, "{id}");
}

/// What:
///  Replays the descendant-gone rows with a real process observation.
/// Why:
///  The rows assert cleanup that the JSON comparison alone cannot see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = await runInFixture(...); const pid = readPid(); assert.equal(processRuns(pid), false);
/// ```
fn replay_descendant(row: &Value) {
    let id: &str = text_field(row, "id");
    let input: &Value = row.get("input").expect("row input");
    let helper: PathBuf = helper_program();
    let extra_environment = environment_map(input, "extraEnvironment");
    let arguments = argument_list(input, "programArguments");
    let ceiling = optional_millis(input, "ceilingMilliseconds");
    let fixture: BoundedToolFixture =
        BoundedToolFixture::create().expect("fixture directory");
    let request = FixtureProgramRequest {
        fixture: &fixture,
        program: helper.as_path(),
        arguments: arguments.as_slice(),
        working_directory: None,
        extra_environment: &extra_environment,
        ceiling,
    };
    let result = run_in_fixture(request);
    let expected: &Value = row.get("expected").expect("row expected");
    if ceiling.is_none() {
        let run = result.expect("normal fixture run succeeds");
        let pid: Option<u32> = read_descendant_pid(fixture.directory.as_path());
        let alive: bool = match pid {
            Some(found) => {
                let ended: bool = wait_gone(found, Duration::from_secs(1));
                if !ended {
                    kill_alone(found);
                }
                !ended
            }
            None => false,
        };
        let value: Value = with_fields(
            script_run_value(run),
            vec![("descendantAliveAfter", Value::Bool(alive))],
        );
        assert_eq!(success_value(value), *expected, "{id}");
        return;
    }
    let error = result.expect_err("ceiling ends the fixture run");
    let pid: Option<u32> = read_descendant_pid(fixture.directory.as_path());
    let seen: bool = pid.is_some();
    let gone: bool = match pid {
        Some(number) => {
            let ended: bool = wait_gone(number, Duration::from_secs(3));
            if !ended {
                kill_alone(number);
            }
            ended
        }
        None => true,
    };
    let actual: Value = with_fields(
        error_value(&error, helper.as_path()),
        vec![
            ("ceilingObserved", Value::Bool(seen)),
            ("descendantGone", Value::Bool(gone)),
        ],
    );
    assert_eq!(actual, *expected, "{id}");
}

/// What:
///  Replays every captured fixture-program row.
/// Why:
///  One test covers ordinary rows plus the two observed descendant controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('runs every captured fixture-program case', () => cases.forEach((row) => row.input.observe ? replayDescendant(row) : replayOrdinary(row)));
/// ```
#[test]
fn captured_fixture_program_cases_match_the_fixture() {
    let root: Value = load_fixture("run-fixture-program.json");
    let cases: &Vec<Value> = root
        .get("cases")
        .and_then(Value::as_array)
        .expect("run-fixture-program fixture cases");
    for row in cases {
        let input: &Value = row.get("input").expect("row input");
        if input.get("observe").is_some() {
            replay_descendant(row);
        } else {
            replay_ordinary(row);
        }
    }
}
