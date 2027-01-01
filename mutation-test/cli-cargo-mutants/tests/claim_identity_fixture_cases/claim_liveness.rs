//! What:
//!  Replay the committed claim liveness corpus.
//! Why:
//!  Visible,
//!  foreign,
//!  nameless,
//!  earlier-boot and failure cases must match captured behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

/// Import shared replay helpers.
use crate::comparison::{
    json_u64,
    replay_fixture,
    symbol_value,
};
/// Import the prepared case helper.
use crate::support::PreparedCase;
/// Import the liveness function under test.
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_claim_liveness::live_owner_pid_with;
/// Import the shared failure type.
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_errors::ClaimIdentityError;
/// Import the claim record shape.
use monochromatic_mutation_test_cli_cargo_mutants::claim_identity_record::ClaimRecord;
/// Import JSON values.
use serde_json::Value;
/// Import owned paths.
use std::path::PathBuf;

/// Inert own process id used by the fixture.
const FIXTURE_OWN_PID: u64 = 9001;

/// Runs one claim liveness fixture operation.
fn evaluate(
    prepared: &PreparedCase,
    operation: &str,
    input: &Value,
) -> Result<Value, ClaimIdentityError> {
    if operation == "liveOwnerPid" {
        let record: ClaimRecord = serde_json::from_value(input["record"].clone())
            .expect("fixture record has the claim record shape");
        let claim_path: &str = input["path"].as_str().expect("path is text");
        let proc_root: PathBuf = match input.get("procRoot").and_then(Value::as_str) {
            Some(text) => PathBuf::from(text),
            None => prepared.system_proc().to_path_buf(),
        };
        let boot_path: PathBuf = prepared.boot_id_path();
        let found: Option<u64> = live_owner_pid_with(
            prepared.files(),
            &record,
            claim_path,
            FIXTURE_OWN_PID,
            proc_root.as_path(),
            boot_path.as_path(),
        )?;
        return Ok(match found {
            Some(pid) => json_u64(pid),
            None => symbol_value("noLiveOwner"),
        });
    }
    panic!("unknown claim-liveness fixture operation {operation}");
}

/// Every captured claim liveness case matches the Rust port.
#[test]
fn replays_claim_liveness_fixture() {
    replay_fixture("claim-liveness.json", evaluate);
}
