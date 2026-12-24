//! Replays the gate test-filter fixture cases.

use git_policy_cli_container_tests::container_image_containerfile::RUN_ARGUMENTS;
use git_policy_cli_container_tests::gate_arguments_error::NativeVerificationError;
use git_policy_cli_container_tests::gate_arguments_test_filter::{
    ACCEPTED_GATE_OPTIONS,
    GateTestFilter,
    SuiteCommandChoice,
    TEST_FILTER_OPTION,
    gate_test_filter_of,
    suite_command_of,
    unknown_option_refusal,
};
use serde_json::Value;

use super::gate_arguments_fixture_support::{
    object_of,
    string_array,
    string_list,
    verification_error_outcome,
};

/// Render one test filter record for the fixture shape.
fn filter_value(filter: &GateTestFilter) -> Value {
    let mut pairs: Vec<(&str, Value)> = Vec::new();
    if let Some(chosen) = filter.filter.as_ref() {
        pairs.push(("filter", Value::String(chosen.clone())));
    }
    pairs.push(("unknown", string_array(filter.unknown.as_slice())));
    return object_of(pairs);
}

/// Replay one test filter case.
pub fn actual_of(
    operation: &str,
    input: &Value,
    _id: &str,
) -> Option<Value> {
    match operation {
        "constants" => {
            let mut arguments: Vec<String> = Vec::new();
            for argument in RUN_ARGUMENTS {
                arguments.push(argument.to_string());
            }
            return Some(object_of(vec![
                (
                    "testFilterOption",
                    Value::String(TEST_FILTER_OPTION.to_string()),
                ),
                (
                    "acceptedGateOptions",
                    Value::String(ACCEPTED_GATE_OPTIONS.to_string()),
                ),
                ("runArguments", string_array(arguments.as_slice())),
            ]));
        }
        "gateTestFilterOf" => {
            let options: Vec<String> = string_list(&input["options"]);
            let result: Result<GateTestFilter, NativeVerificationError> =
                gate_test_filter_of(options.as_slice());
            return Some(match result {
                Ok(chosen) => {
                    let rendered: Value = filter_value(&chosen);
                    object_of(vec![
                        ("kind", Value::String(String::from("ok"))),
                        ("value", rendered),
                    ])
                }
                Err(error) => verification_error_outcome(&error),
            });
        }
        "unknownOptionRefusal" => {
            let unknown: Vec<String> = string_list(&input["unknown"]);
            return Some(Value::String(unknown_option_refusal(unknown.as_slice())));
        }
        "suiteCommandOf" => {
            let choice_value: &Value = &input["choice"];
            let filter: Option<&str> = match choice_value.get("filter") {
                Some(field) => Some(field.as_str().expect("the fixture filter is a string")),
                None => None,
            };
            let choice = SuiteCommandChoice {
                filter,
            };
            let words: Vec<String> = suite_command_of(&choice);
            return Some(string_array(words.as_slice()));
        }
        _ => return None,
    }
}
