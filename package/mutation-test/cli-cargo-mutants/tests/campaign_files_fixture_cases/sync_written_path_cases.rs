//! What:
//!  Replay of the sync-written-path reference cases.
//! Why:
//!  Sync success,
//!  status,
//!  spawn and timeout diagnostics are captured before the Rust port.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) replay(testCase);
//! ```

/// Import the fixture driver and input helpers.
use super::fixture_context_and_tree::CaseContext;
use super::fixture_driver::{
    OperationOutcome,
    replay_fixture,
};
use super::fixture_value_helpers::{
    input_i64,
    input_string,
};
/// Import the sync functions and runner types.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_files_sync::{
    ProgramResult,
    SYNC_DEADLINE_MILLISECONDS,
    SyncRunFailure,
    sync_written_path,
    sync_written_path_with_runner,
};
/// Import ordered JSON values for returned fixture values.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::{
    JsObject,
    JsValue,
};
use serde_json::Value;

/// What:
///  `replay()` runs every committed sync-written-path case.
/// Why:
///  The fixture test calls this one entry point for the module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayFixture(fixture, operations);
/// ```
pub fn replay() {
    replay_fixture(
        include_str!("../../fixtures/campaign-file-lifecycle/sync-written-path.json"),
        &[
            ("syncConstants", constants),
            ("syncWrittenPath", sync_path),
            ("syncWrittenPathWithRunner", sync_with_runner),
        ],
    );
}

/// Returns the exported sync deadline constant.
fn constants(
    _input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let mut record = JsObject::new();
    record.set(
        String::from("SYNC_DEADLINE_MILLISECONDS"),
        JsValue::number_from_integer(SYNC_DEADLINE_MILLISECONDS as i64),
    );
    return OperationOutcome::Value(JsValue::object(record));
}

/// Replays one production sync call on a disposable path.
fn sync_path(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let path: String = input_string(input, "path");
    return match sync_written_path(path.as_str()) {
        Ok(()) => OperationOutcome::Value(JsValue::Null),
        Err(error) => OperationOutcome::Error(error),
    };
}

/// Replays one sync call through the injected runner shape.
fn sync_with_runner(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let path: String = input_string(input, "path");
    let runner_value = input.get("runner").expect("runner case holds a runner");
    let kind: String = runner_value
        .get("kind")
        .and_then(Value::as_str)
        .expect("runner kind is text")
        .to_owned();
    let mut runner = move |_path: &str,
                           _deadline: std::time::Duration|
          -> Result<ProgramResult, SyncRunFailure> {
        return match kind.as_str() {
            "success" => Ok(ProgramResult {
                status: 0,
                stderr: String::new(),
            }),
            "nonzero" => {
                let status: i32 = input_i64(runner_value, "status") as i32;
                let stderr: String = input_string(runner_value, "stderr");
                Ok(ProgramResult {
                    status,
                    stderr,
                })
            }
            "throwError" => {
                let message: String = input_string(runner_value, "message");
                Err(SyncRunFailure::Error {
                    message,
                })
            }
            "throwTooling" => {
                let message: String = input_string(runner_value, "message");
                Err(SyncRunFailure::Tooling {
                    message,
                })
            }
            other => panic!("unknown runner kind {other}"),
        };
    };
    return match sync_written_path_with_runner(path.as_str(), &mut runner) {
        Ok(()) => OperationOutcome::Value(JsValue::Null),
        Err(error) => OperationOutcome::Error(error),
    };
}
