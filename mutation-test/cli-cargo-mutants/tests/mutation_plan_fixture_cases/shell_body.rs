//! Replay of the captured shell body cases.

use monochromatic_mutation_test_cli_cargo_mutants::mutation_plan_shell_body::{
    ShellBodyInput,
    build_shell_body,
};
use serde_json::Value;

use super::replay_support::{
    assert_error,
    cases_of,
    strings,
    text,
};

pub fn replay() {
    let cases: Vec<Value> = cases_of(include_str!("../../fixtures/mutation-plan/shell-body.json"));
    for case in &cases {
        let id: &str = text(case, "id");
        assert_eq!(
            text(case, "operation"),
            "buildShellBody",
            "operation in {id}"
        );
        let input: &Value = &case["input"];
        let gate_slot_arguments: Vec<String> = strings(&input["gateSlotArguments"]);
        let task_arguments: Vec<String> = strings(&input["taskArguments"]);
        let attempts: f64 = input["attempts"]
            .as_f64()
            .expect("attempts is a JSON number");
        let body_input: ShellBodyInput<'_> = ShellBodyInput {
            log_base: text(input, "logBase"),
            attempts,
            retry_marker: text(input, "retryMarker"),
            gate_slot_path: text(input, "gateSlotPath"),
            gate_slot_arguments: &gate_slot_arguments,
            task: text(input, "task"),
            task_arguments: &task_arguments,
        };
        match build_shell_body(&body_input) {
            Ok(body) => {
                assert_eq!(
                    Value::String(body),
                    case["expected"]["value"],
                    "value differs in {id}"
                );
            }
            Err(error) => {
                assert_error(
                    id,
                    error.name(),
                    None,
                    error.message(),
                    &case["expected"],
                    None,
                );
            }
        }
    }
}
