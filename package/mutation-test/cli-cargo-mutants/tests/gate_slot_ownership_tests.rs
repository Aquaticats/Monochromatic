//! What:
//!  Replays the captured gate slot ownership cases.
//! Why:
//!  Taking a free slot,
//!  reporting holders and refusing foreign slot paths decide whether gates share slots safely.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(await takeAnySlot({ options })).toEqual(expected);
//! ```

use monochromatic_empty_home as _;

#[path = "gate_slot_support/gate_slot_attempt_values.rs"]
mod gate_slot_attempt_values;
#[path = "gate_slot_support/gate_slot_fixture_load.rs"]
mod gate_slot_fixture_load;
#[path = "gate_slot_support/gate_slot_json_values.rs"]
mod gate_slot_json_values;
#[path = "gate_slot_support/gate_slot_live_process.rs"]
mod gate_slot_live_process;
#[path = "gate_slot_support/gate_slot_normalize.rs"]
mod gate_slot_normalize;
#[path = "gate_slot_support/gate_slot_old_holder.rs"]
mod gate_slot_old_holder;
#[path = "gate_slot_support/gate_slot_ownership_fixture_cases.rs"]
mod gate_slot_ownership_fixture_cases;
#[path = "gate_slot_support/gate_slot_ownership_refusal_case.rs"]
mod gate_slot_ownership_refusal_case;
#[path = "gate_slot_support/gate_slot_tree.rs"]
mod gate_slot_tree;

use crate::gate_slot_ownership_fixture_cases::run_case;
use serde_json::Value;
use tempfile::TempDir;

/// Every captured ownership case matches the Rust port.
#[test]
fn captured_ownership_cases_match() {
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
        if operation != "takeAnySlot" {
            continue;
        }
        let id: &str = gate_slot_fixture_load::text(row, "id");
        let expected: Value = row["expected"]["value"].clone();
        let temp: TempDir = gate_slot_tree::disposable_tree("gate-slot-owner-");
        let actual: Value = run_case(id, temp.path());
        assert_eq!(actual, expected, "{id}: ownership outcome");
    }
}
