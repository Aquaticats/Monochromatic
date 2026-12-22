//! Replay the captured planted controls unit state cases.
//!
//! What:
//!  Checks whether a unit state is the exact running invocation a campaign deferred to.
//! Why:
//!  Every running,
//!  inactive,
//!  unknown and mismatched state must match the TypeScript answer.

use crate::planted_units_fixture_io::{
    fixture_cases,
    load_fixture,
    string_field,
};
use git_policy_cli_container_tests::gate_verdict_unit_running::UnitState;
use git_policy_cli_mutation::planted_units_control_unit::is_invocation_running;

#[test]
fn planted_units_unit_state_cases_match_the_captured_answers() {
    let fixture = load_fixture("unit-state");
    let cases = fixture_cases(&fixture);
    assert!(!cases.is_empty(), "unit-state fixture holds cases");
    for case in cases.iter() {
        let name: String = string_field(case, "name");
        let operation: String = string_field(case, "operation");
        assert_eq!(operation, "is-invocation-running", "case {name}");
        let input = &case["input"];
        let state: UnitState = UnitState {
            state: string_field(&input["state"], "state"),
            invocation: string_field(&input["state"], "invocation"),
        };
        let invocation: String = string_field(input, "invocation");
        let actual: bool = is_invocation_running(&state, invocation.as_str());
        assert_eq!(
            serde_json::Value::Bool(actual),
            case["expected"],
            "case {name}: invocation running answer differs"
        );
    }
}
