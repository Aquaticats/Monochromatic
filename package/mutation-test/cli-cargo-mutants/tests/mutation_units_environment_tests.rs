//! What:
//!  Replay and unit controls for unit environment and image reference helpers.
//! Why:
//!  The captured corpus pins tag order,
//!  launcher-owned entries,
//!  runtime directory handling and late tag override.

#[path = "mutation_units_support/fixture_basics.rs"]
mod fixture_basics;
#[path = "mutation_units_support/options_reader.rs"]
mod options_reader;

use fixture_basics::{
    load_fixture,
    text_field,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_environment::{
    build_unit_environment,
    image_reference_of,
    inspection_environment,
};
use options_reader::options_of;
use serde_json::{
    Map,
    Value,
};

/// Convert an ordered environment map into a JSON object for fixture comparison.
fn environment_json(environment: &std::collections::BTreeMap<String, String>) -> Value {
    let mut object = Map::new();
    for (name, value) in environment {
        object.insert(name.clone(), Value::String(value.clone()));
    }
    return Value::Object(object);
}

/// Every captured environment case matches the Rust helper.
#[test]
fn captured_environment_cases_match_the_fixture() {
    // What: Load the committed environment corpus.
    // Why: The row outcomes are the durable oracle.
    let root: Value = load_fixture("unit-environment.json");
    // What: Read every case row.
    // Why: Each row names one helper and its inputs.
    let cases = root
        .get("cases")
        .and_then(Value::as_array)
        .expect("environment fixture cases");
    for row in cases {
        let id: &str = text_field(row, "id");
        let function: &str = text_field(row, "function");
        let input: &Value = row.get("input").expect("environment row input");
        let expected: &Value = row
            .get("expected")
            .expect("environment row expected");
        let expected_value: &Value = expected
            .get("value")
            .expect("environment row expected value");
        match function {
            "buildUnitEnvironment" => {
                let options = options_of(
                    input
                        .get("optionsInput")
                        .expect("build environment options input"),
                );
                let actual: Vec<String> = build_unit_environment(
                    &options,
                    text_field(input, "tag"),
                );
                let actual_value: Value = Value::Array(
                    actual
                        .into_iter()
                        .map(Value::String)
                        .collect::<Vec<Value>>(),
                );
                assert_eq!(&actual_value, expected_value, "{id}: entries differ");
            }
            "inspectionEnvironment" => {
                let options = options_of(
                    input
                        .get("optionsInput")
                        .expect("inspection options input"),
                );
                let runtime_directory: Option<&str> = input
                    .get("runtimeDirectory")
                    .and_then(Value::as_str);
                let actual = inspection_environment(
                    &options,
                    text_field(input, "tag"),
                    runtime_directory,
                );
                assert_eq!(
                    environment_json(&actual),
                    *expected_value,
                    "{id}: inspection environment differs"
                );
            }
            "imageReferenceOf" => {
                let actual: String = image_reference_of(
                    text_field(input, "repository"),
                    text_field(input, "tag"),
                );
                assert_eq!(
                    actual.as_str(),
                    expected_value
                        .as_str()
                        .expect("reference expected text"),
                    "{id}: reference differs"
                );
            }
            other => panic!("unknown environment function {other}"),
        }
    }
}
