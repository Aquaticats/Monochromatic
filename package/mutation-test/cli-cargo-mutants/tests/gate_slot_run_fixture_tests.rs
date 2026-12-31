//! What:
//!  Replays the captured `runInSlot` outcomes.
//! Why:
//!  Running a command inside a slot must hold the claim and kernel lock and release both.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(await runInSlot({ options, runCommand, write, now })).toBe(expected);
//! ```

use monochromatic_empty_home as _;

#[path = "gate_slot_support/gate_slot_fixture_load.rs"]
mod gate_slot_fixture_load;
#[path = "gate_slot_support/gate_slot_json_values.rs"]
mod gate_slot_json_values;
#[path = "gate_slot_support/gate_slot_normalize.rs"]
mod gate_slot_normalize;
#[path = "gate_slot_support/gate_slot_pending_watch.rs"]
mod gate_slot_pending_watch;
#[path = "gate_slot_support/gate_slot_run_fixture_cases.rs"]
mod gate_slot_run_fixture_cases;
#[path = "gate_slot_support/gate_slot_tree.rs"]
mod gate_slot_tree;

use crate::gate_slot_run_fixture_cases::run_case;
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_claims::{
    ClaimOutcome,
    live_owner_of,
    take_claim,
};
use serde_json::Value;
use tempfile::TempDir;
/// Every captured `runInSlot` fixture case matches.
#[tokio::test]
async fn captured_run_in_slot_cases_match() {
    let fixture: Value = gate_slot_fixture_load::load_fixture("gate-slot-ownership.json");
    assert_eq!(
        gate_slot_fixture_load::text(&fixture, "sourceCommit"),
        "392d0f685a746ea3fcd5407dd1d0f78d623cc1c1"
    );
    let cases: &Vec<Value> = fixture
        .get("cases")
        .and_then(Value::as_array)
        .expect("ownership cases");
    for row in cases {
        let operation: &str = gate_slot_fixture_load::text(row, "operation");
        if operation != "runInSlot" {
            continue;
        }
        let id: &str = gate_slot_fixture_load::text(row, "id");
        let expected: Value = row["expected"]["value"].clone();
        let temp: TempDir = gate_slot_tree::disposable_tree("gate-slot-run-");
        let actual: Value = run_case(id, temp.path()).await;
        assert_eq!(actual, expected, "{id}: runInSlot outcome");
    }
}

/// Releasing a claim twice is idempotent and leaves the newest generation released.
#[tokio::test]
async fn releasing_a_claim_twice_is_idempotent() {
    let temp: TempDir = gate_slot_tree::disposable_tree("gate-slot-release-");
    let root_text: String = temp.path().to_string_lossy().into_owned();
    let outcome = take_claim(root_text.as_str(), "slot-1.owner").expect("claim taken");
    let ClaimOutcome::Held {
        claim,
    } = outcome
    else {
        panic!("expected held claim");
    };
    claim.release().expect("first release");
    claim.release().expect("second release");
    let owner = live_owner_of(root_text.as_str(), "slot-1.owner").expect("owner lookup");
    assert!(owner.is_none());
}
