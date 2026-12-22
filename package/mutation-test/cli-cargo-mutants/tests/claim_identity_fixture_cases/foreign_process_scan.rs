//! What:
//!  Replay the committed foreign process scan corpus.
//! Why:
//!  Status parsing and every scan standing must match captured behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

/// Import shared replay helpers.
use crate::comparison::{
    json_string,
    json_u64,
    replay_fixture,
    symbol_value,
};
/// Import the prepared case helper.
use crate::support::PreparedCase;
/// Import the shared failure type.
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_errors::ClaimIdentityError;
/// Import the scan functions under test.
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_foreign_process_scan::{
    ForeignStanding,
    inner_pid_from_status,
    scan_for_owner_with,
};
/// Import the claim record shape.
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_record::ClaimRecord;
/// Import JSON values.
use serde_json::Value;
/// Import owned paths.
use std::path::PathBuf;

/// Renders one standing as its captured literal word.
fn standing_text(standing: ForeignStanding) -> &'static str {
    return match standing {
        ForeignStanding::Alive => "alive",
        ForeignStanding::Gone => "gone",
        ForeignStanding::Unknown => "unknown",
    };
}

/// Runs one foreign process scan fixture operation.
fn evaluate(
    prepared: &PreparedCase,
    operation: &str,
    input: &Value,
) -> Result<Value, ClaimIdentityError> {
    if operation == "innerPidFromStatus" {
        let status: &str = input["status"].as_str().expect("status is text");
        return Ok(match inner_pid_from_status(status) {
            Some(pid) => json_u64(pid),
            None => symbol_value("noInnerPid"),
        });
    }
    if operation == "scanForOwner" {
        let record: ClaimRecord = serde_json::from_value(input["record"].clone())
            .expect("fixture record has the claim record shape");
        let proc_root: PathBuf =
            PathBuf::from(input["procRoot"].as_str().expect("procRoot is text"));
        let standing: ForeignStanding =
            scan_for_owner_with(prepared.files(), &record, proc_root.as_path())?;
        return Ok(json_string(standing_text(standing)));
    }
    panic!("unknown foreign-process-scan fixture operation {operation}");
}

/// Every captured foreign process scan case matches the Rust port.
#[test]
fn replays_foreign_process_scan_fixture() {
    replay_fixture("foreign-process-scan.json", evaluate);
}
