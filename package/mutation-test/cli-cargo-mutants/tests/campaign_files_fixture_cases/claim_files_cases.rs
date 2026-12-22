//! What:
//!  Replay of the claim-files reference cases.
//! Why:
//!  Private files,
//!  exclusive publication,
//!  tombstones,
//!  reads and sync-failure cleanup are captured before the Rust port.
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
/// Import the claim file operations.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_files_claim_files::{
    ClaimFileLookup,
    publish_new,
    publish_new_with_runner,
    read_claim_record,
    remove_generations,
    rewrite_as_released,
    write_private,
    write_private_with_runner,
};
/// Import the sync runner and deadline types.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_files_sync::{
    ProgramResult,
    SYNC_DEADLINE_MILLISECONDS,
    SyncRunFailure,
};
/// Import ordered JSON values for returned fixture values.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::{
    JsObject,
    JsValue,
};
/// Import the claim record shape used by input records and returned records.
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_record::ClaimRecord;
use serde_json::Value;
use std::time::Duration;

/// What:
///  `replay()` runs every committed claim-files case.
/// Why:
///  The fixture test calls this one entry point for the module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayFixture(fixture, operations);
/// ```
pub fn replay() {
    replay_fixture(
        include_str!("../../fixtures/campaign-file-lifecycle/claim-files.json"),
        &[
            ("publishNew", publish_new_case),
            ("writePrivate", write_private_case),
            ("rewriteAsReleased", rewrite_released_case),
            ("readClaimRecord", read_record_case),
            ("removeGenerations", remove_generations_case),
            ("publishNewWithSyncFailure", publish_sync_failure_case),
            ("writePrivateStall", write_private_stall_case),
        ],
    );
}

/// Converts one fixture JSON record object into the typed claim record.
fn claim_record_from_value(value: &Value) -> ClaimRecord {
    let kind: String = input_string(value, "kind");
    if kind == "released" {
        return ClaimRecord::Released;
    }
    let pid: u64 = super::fixture_value_helpers::input_u64(value, "pid");
    let birth: String = input_string(value, "birth");
    let namespace: Option<String> = value
        .get("namespace")
        .and_then(Value::as_str)
        .map(str::to_owned);
    return ClaimRecord::Owned {
        pid,
        birth,
        namespace,
    };
}

/// Builds the fixture JSON value of one decoded claim record.
fn claim_record_value(record: &ClaimRecord) -> JsValue {
    let mut object = JsObject::new();
    match record {
        ClaimRecord::Released => {
            object.set(String::from("kind"), JsValue::string("released"));
        }
        ClaimRecord::Owned {
            pid,
            birth,
            namespace,
        } => {
            object.set(String::from("kind"), JsValue::string("owned"));
            object.set(
                String::from("pid"),
                JsValue::number_from_integer(*pid as i64),
            );
            object.set(String::from("birth"), JsValue::string(birth.as_str()));
            if let Some(namespace_text) = namespace {
                object.set(
                    String::from("namespace"),
                    JsValue::string(namespace_text.as_str()),
                );
            }
        }
    }
    return JsValue::object(object);
}

/// Replays one `publishNew` case.
fn publish_new_case(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let directory: String = input_string(input, "directory");
    let target: String = input_string(input, "target");
    let record = claim_record_from_value(input.get("record").expect("record field"));
    return match publish_new(directory.as_str(), target.as_str(), &record) {
        Ok(created) => OperationOutcome::Value(JsValue::Bool(created)),
        Err(error) => OperationOutcome::Error(error),
    };
}

/// Replays one `writePrivate` case.
fn write_private_case(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let directory: String = input_string(input, "directory");
    let record = claim_record_from_value(input.get("record").expect("record field"));
    return match write_private(directory.as_str(), &record) {
        Ok(path) => OperationOutcome::Value(JsValue::string(path.as_str())),
        Err(error) => OperationOutcome::Error(error),
    };
}

/// Replays one `rewriteAsReleased` case.
fn rewrite_released_case(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let directory: String = input_string(input, "directory");
    let path: String = input_string(input, "path");
    return match rewrite_as_released(directory.as_str(), path.as_str()) {
        Ok(()) => OperationOutcome::Value(JsValue::Null),
        Err(error) => OperationOutcome::Error(error),
    };
}

/// Replays one `readClaimRecord` case.
fn read_record_case(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let path: String = input_string(input, "path");
    return match read_claim_record(path.as_str()) {
        Ok(ClaimFileLookup::Gone) => OperationOutcome::Value(JsValue::string("<gone>")),
        Ok(ClaimFileLookup::Record {
            record,
        }) => OperationOutcome::Value(claim_record_value(&record)),
        Err(error) => OperationOutcome::Error(error),
    };
}

/// Replays one `removeGenerations` case.
fn remove_generations_case(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let directory: String = input_string(input, "directory");
    let prefix: String = input_string(input, "prefix");
    let older_values = input
        .get("older")
        .and_then(Value::as_array)
        .expect("older is an array");
    let mut older: Vec<u64> = Vec::new();
    for value in older_values {
        older.push(value.as_u64().expect("older item is a number"));
    }
    return match remove_generations(directory.as_str(), prefix.as_str(), older.as_slice()) {
        Ok(()) => OperationOutcome::Value(JsValue::Null),
        Err(error) => OperationOutcome::Error(error),
    };
}

/// Replays one publication whose injected sync fails or is absent.
fn publish_sync_failure_case(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let directory: String = input_string(input, "directory");
    let target: String = input_string(input, "target");
    let record = claim_record_from_value(input.get("record").expect("record field"));
    let fail_kind: String = input_string(input, "failKind");
    let mut runner =
        move |path: &str, _deadline: Duration| -> Result<ProgramResult, SyncRunFailure> {
            if fail_kind == "missing" {
                return Err(SyncRunFailure::Spawn {
                    program: String::from("sync"),
                    code: String::from("ENOENT"),
                });
            }
            let is_directory: bool = std::fs::metadata(path)
                .map(|metadata| return metadata.is_dir())
                .unwrap_or(false);
            let kind: &str = if is_directory { "directory" } else { "file" };
            if kind == fail_kind.as_str() {
                return Ok(ProgramResult {
                    status: 1,
                    stderr: format!("fixture rejected {kind} sync\n"),
                });
            }
            return Ok(ProgramResult {
                status: 0,
                stderr: String::new(),
            });
        };
    return match publish_new_with_runner(directory.as_str(), target.as_str(), &record, &mut runner)
    {
        Ok(created) => OperationOutcome::Value(JsValue::Bool(created)),
        Err(error) => OperationOutcome::Error(error),
    };
}

/// Replays one private write whose sync stalls at a shortened test deadline.
fn write_private_stall_case(
    input: &Value,
    _context: &CaseContext,
) -> OperationOutcome {
    let directory: String = input_string(input, "directory");
    let record = claim_record_from_value(input.get("record").expect("record field"));
    let test_deadline_ms: i64 = input_i64(input, "testDeadlineMilliseconds");
    let mut runner = move |_path: &str,
                           deadline: Duration|
          -> Result<ProgramResult, SyncRunFailure> {
        if deadline != Duration::from_millis(SYNC_DEADLINE_MILLISECONDS) {
            panic!("the production deadline was not passed to the runner");
        }
        return Err(SyncRunFailure::Tooling {
            message: format!(
                "sync was still running after {test_deadline_ms} ms; stopped waiting and requested SIGKILL."
            ),
        });
    };
    return match write_private_with_runner(directory.as_str(), &record, &mut runner) {
        Ok(path) => OperationOutcome::Value(JsValue::string(path.as_str())),
        Err(error) => OperationOutcome::Error(error),
    };
}
