//! Replays the gate caps fixture cases.

use git_policy_cli_container_tests::gate_arguments_caps::{
    GateCaps,
    MAXIMUM_UNIT_IO_WEIGHT,
    checked_gate_caps,
    default_gate_caps,
    gate_caps_problems,
    text_cap_problem,
    whole_cap_problem,
};
use git_policy_cli_container_tests::gate_arguments_error::NativeGateError;
use serde_json::Value;

use super::gate_arguments_fixture_support::{
    gate_caps_of,
    gate_caps_value,
    gate_error_outcome,
    object_of,
    ok_outcome,
    string_array,
    text_at,
    whole_number_value,
};

/// Replay one gate caps case.
pub fn actual_of(
    operation: &str,
    input: &Value,
    _id: &str,
) -> Option<Value> {
    match operation {
        "constants" => {
            return Some(object_of(vec![
                (
                    "defaultGateCaps",
                    gate_caps_value(&default_gate_caps()),
                ),
                (
                    "maximumUnitIoWeight",
                    whole_number_value(MAXIMUM_UNIT_IO_WEIGHT),
                ),
            ]));
        }
        "textCapProblem" => {
            let problems: Vec<String> = text_cap_problem(
                text_at(input, "value"),
                text_at(input, "name"),
            );
            return Some(string_array(problems.as_slice()));
        }
        "wholeCapProblem" => {
            let value: f64 = input["value"]
                .as_f64()
                .expect("the fixture cap value is a number");
            let problems: Vec<String> =
                whole_cap_problem(value, text_at(input, "name"));
            return Some(string_array(problems.as_slice()));
        }
        "gateCapsProblems" => {
            let caps: GateCaps = gate_caps_of(&input["caps"]);
            let problems: Vec<String> = gate_caps_problems(&caps);
            return Some(string_array(problems.as_slice()));
        }
        "checkedGateCaps" => {
            let caps: GateCaps = gate_caps_of(&input["caps"]);
            let outcome: Result<GateCaps, NativeGateError> = checked_gate_caps(caps);
            return Some(match outcome {
                Ok(chosen) => ok_outcome(gate_caps_value(&chosen)),
                Err(error) => gate_error_outcome(&error),
            });
        }
        _ => return None,
    }
}
