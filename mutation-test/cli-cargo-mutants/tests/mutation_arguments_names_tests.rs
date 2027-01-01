//! Fixture controls for unit names,
//! log paths and image tags.

use monochromatic_empty_home as _;

use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_names::{
    build_image_tag,
    build_log_base,
    build_unit_name,
    stem_of,
};
use serde_json::Value;

/// Read a required string field from a JSON object.
fn text<'a>(
    object: &'a Value,
    key: &str,
) -> &'a str {
    return object
        .get(key)
        .and_then(Value::as_str)
        .expect("fixture text field exists");
}

/// Read a required unsigned number from a JSON object.
fn unsigned(
    object: &Value,
    key: &str,
) -> u64 {
    return object
        .get(key)
        .and_then(Value::as_u64)
        .expect("fixture unsigned field exists");
}

/// The outcome one name builder produced for a fixture row.
enum BuilderOutcome {
    /// Built text.
    Built(String),
    /// Rejected with the tooling error.
    Rejected(CargoMutantsToolingError),
}

/// Run the name builder named by a fixture row.
fn run_builder(
    function: &str,
    row: &Value,
) -> BuilderOutcome {
    if function == "stemOf" {
        return BuilderOutcome::Built(stem_of(text(row, "file")));
    }
    let input: &Value = row.get("input").expect("builder row input");
    if function == "buildLogBase" {
        return BuilderOutcome::Built(build_log_base(
            text(input, "directory"),
            text(input, "prefix"),
            text(input, "label"),
            text(input, "file"),
        ));
    }
    let built: Result<String, CargoMutantsToolingError> = if function == "buildUnitName" {
        build_unit_name(
            text(input, "prefix"),
            text(input, "label"),
            text(input, "file"),
        )
    } else if function == "buildImageTag" {
        build_image_tag(
            text(input, "template"),
            text(input, "label"),
            unsigned(input, "index"),
        )
    } else {
        panic!("unknown fixture builder {function}")
    };
    return match built {
        Ok(value) => BuilderOutcome::Built(value),
        Err(error) => BuilderOutcome::Rejected(error),
    };
}

/// Assert that a fixture row's expected outcome matches the actual outcome.
fn assert_outcome(
    id: &str,
    actual: BuilderOutcome,
    expected: &Value,
) {
    let expected_ok: bool = expected
        .get("ok")
        .and_then(Value::as_bool)
        .expect("fixture row has an ok boolean");
    if expected_ok {
        let actual_text: String = match actual {
            BuilderOutcome::Built(value) => value,
            BuilderOutcome::Rejected(error) => {
                panic!("{id}: expected acceptance, got error {}", error.message())
            }
        };
        assert_eq!(
            actual_text,
            text(expected, "value"),
            "{id}: built text differs"
        );
        return;
    }
    let actual_error: CargoMutantsToolingError = match actual {
        BuilderOutcome::Built(value) => {
            panic!("{id}: expected rejection, got accepted {value}")
        }
        BuilderOutcome::Rejected(error) => error,
    };
    assert_eq!(
        actual_error.name(),
        text(expected, "name"),
        "{id}: error name differs"
    );
    assert_eq!(
        actual_error.message(),
        text(expected, "message"),
        "{id}: error message differs"
    );
}

#[test]
fn captured_name_builder_cases_match_the_fixture() {
    let root: Value =
        serde_json::from_str(include_str!("../fixtures/mutation-arguments/names.json"))
            .expect("the names fixture is JSON");
    assert_eq!(
        text(&root, "sourceCommit"),
        "ce365d5d720bc7de3d96568c809fa2a108bbd734"
    );
    let cases: &Vec<Value> = root
        .get("cases")
        .and_then(Value::as_array)
        .expect("names fixture cases");
    for row in cases {
        let id: &str = text(row, "id");
        let function: &str = text(row, "function");
        let expected: &Value = row.get("expected").expect("names row expected");
        let actual: BuilderOutcome = run_builder(function, row);
        assert_outcome(id, actual, expected);
    }
}
