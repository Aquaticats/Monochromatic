//! Replay the captured planted parallel helper cases.
//!
//! What:
//!  Checks constants,
//!  authoritative variables,
//!  image option parsing,
//!  controls unit planning and the shared inspection environment,
//!  including every rejected input.
//! Why:
//!  The parallel launcher builds the controls unit from these helpers before starting it.

use crate::planted_units_fixture_io::{
    assert_json_matches,
    fixture_cases,
    load_fixture,
    scratch,
    string_field,
    string_list,
};
use crate::planted_units_options_and_records::options_of;
use git_policy_cli_mutation::planted_units_parallel_plan::{
    PLANTED_TASK,
    PlannedControlsUnit,
    SKIP_PLANTED_ENTRY,
    authoritative_variables,
    image_option_of,
    plan_controls_unit,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_environment::inspection_environment;
use serde_json::{
    Map,
    Value,
};
use std::collections::BTreeMap;

/// Build the fixture JSON shape of a plan error.
fn error_object(
    name: &str,
    message: &str,
) -> Value {
    let mut object: Map<String, Value> = Map::new();
    object.insert("kind".to_string(), Value::String("error".to_string()));
    object.insert("name".to_string(), Value::String(name.to_string()));
    object.insert("message".to_string(), Value::String(message.to_string()));
    return Value::Object(object);
}

#[test]
fn planted_units_parallel_helpers_match_the_captured_answers() {
    let fixture: Value = load_fixture("parallel-helpers");
    assert_eq!(
        fixture["constants"]["plantedTask"],
        Value::String(PLANTED_TASK.to_string())
    );
    assert_eq!(
        fixture["constants"]["skipPlantedEntry"],
        Value::String(SKIP_PLANTED_ENTRY.to_string())
    );
    let cases = fixture_cases(&fixture);
    assert!(!cases.is_empty(), "parallel-helpers fixture holds cases");
    for case in cases.iter() {
        let name: String = string_field(case, "name");
        let operation: String = string_field(case, "operation");
        let input = &case["input"];
        let root = scratch("helper-");
        let root_text: String = root.path().to_string_lossy().into_owned();
        match operation.as_str() {
            "authoritative-variables" => {
                let options = options_of(&input["options"], root_text.as_str());
                let actual: Vec<String> = authoritative_variables(&options);
                let mut items: Vec<Value> = Vec::new();
                for item in actual.iter() {
                    items.push(Value::String(item.clone()));
                }
                assert_eq!(
                    Value::Array(items),
                    case["expected"],
                    "case {name}: authoritative variables differ"
                );
            }
            "image-option-of" => {
                let options: Vec<String> = string_list(&input["options"]);
                let actual: Value = match image_option_of(options.as_slice()) {
                    Ok(image) => {
                        let mut object: Map<String, Value> = Map::new();
                        object.insert("kind".to_string(), Value::String("ok".to_string()));
                        let mut items: Vec<Value> = Vec::new();
                        for entry in image.iter() {
                            items.push(Value::String(entry.clone()));
                        }
                        object.insert("image".to_string(), Value::Array(items));
                        Value::Object(object)
                    }
                    Err(error) => error_object(error.name(), error.message()),
                };
                assert_eq!(
                    actual, case["expected"],
                    "case {name}: image option differs"
                );
            }
            "plan-controls-unit" => {
                let options = options_of(&input["options"], root_text.as_str());
                let image: String = string_field(input, "image");
                let tag: String = string_field(input, "tag");
                let taken: Vec<String> = string_list(&input["taken"]);
                let token: String = string_field(input, "launchToken");
                let actual: Value = match plan_controls_unit(
                    &options,
                    image.as_str(),
                    tag.as_str(),
                    taken.as_slice(),
                    token.as_str(),
                ) {
                    Ok(planned) => planned_value(&planned),
                    Err(error) => error_object(error.name(), error.message()),
                };
                assert_json_matches(
                    name.as_str(),
                    root_text.as_str(),
                    &actual,
                    &case["expected"],
                );
            }
            "inspection-environment" => {
                let options = options_of(&input["options"], root_text.as_str());
                let tag: String = string_field(input, "tag");
                let runtime_directory: Option<String> = input
                    .get("runtimeDirectory")
                    .and_then(Value::as_str)
                    .map(String::from);
                let actual_map: BTreeMap<String, String> =
                    inspection_environment(&options, tag.as_str(), runtime_directory.as_deref());
                let mut object: Map<String, Value> = Map::new();
                for (variable, value) in actual_map.iter() {
                    object.insert(variable.clone(), Value::String(value.clone()));
                }
                assert_eq!(
                    Value::Object(object),
                    case["expected"],
                    "case {name}: inspection environment differs"
                );
            }
            other => panic!("case {name}: unknown operation {other}"),
        }
    }
}

/// Render one planned controls unit as its fixture JSON object.
fn planned_value(planned: &PlannedControlsUnit) -> Value {
    let mut object: Map<String, Value> = Map::new();
    object.insert("kind".to_string(), Value::String("ok".to_string()));
    object.insert("unit".to_string(), Value::String(planned.unit.clone()));
    object.insert("log".to_string(), Value::String(planned.log.clone()));
    let mut arguments: Vec<Value> = Vec::new();
    for argument in planned.systemd_run_arguments.iter() {
        arguments.push(Value::String(argument.clone()));
    }
    object.insert("systemdRunArguments".to_string(), Value::Array(arguments));
    return Value::Object(object);
}

#[test]
fn planted_units_plan_tokens_produce_distinct_unit_names() {
    let fixture: Value = load_fixture("parallel-helpers");
    let cases = fixture_cases(&fixture);
    let mut first: String = String::new();
    let mut second: String = String::new();
    for case in cases.iter() {
        let name: String = string_field(case, "name");
        let expected = &case["expected"];
        if expected["kind"] != "ok" {
            continue;
        }
        if name == "plans the default capped controls unit" {
            first = string_field(expected, "unit");
        }
        if name == "draws another unit name for another launch token" {
            second = string_field(expected, "unit");
        }
    }
    assert!(!first.is_empty(), "the default plan case names a unit");
    assert!(
        !second.is_empty(),
        "the second token plan case names a unit"
    );
    assert_ne!(first, second, "two launch tokens give distinct unit names");
    assert!(
        first.contains("aaaaaaaaaaaa"),
        "the unit carries the image prefix"
    );
    assert!(
        second.contains("aaaaaaaaaaaa"),
        "the unit carries the image prefix"
    );
}
