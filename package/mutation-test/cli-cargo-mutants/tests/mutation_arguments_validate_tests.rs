//! Fixture controls for the shared mutation argument validators.

use monochromatic_empty_home as _;

use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_validate::{
    environment_entry,
    image_repository_name,
    image_tag_name,
    non_empty_text,
    plain_name,
    positive_whole_number,
    systemd_value,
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

/// The outcome a validator produced for one fixture row.
enum ValidatorOutcome {
    /// Accepted text or number.
    Accepted(Value),
    /// Rejected with the tooling error.
    Rejected(CargoMutantsToolingError),
}

/// Run the validator named by a fixture row.
fn run_validator(
    function: &str,
    input: &Value,
) -> ValidatorOutcome {
    if function == "environmentEntry" {
        return match environment_entry(text(input, "entry")) {
            Ok(value) => ValidatorOutcome::Accepted(Value::String(value)),
            Err(error) => ValidatorOutcome::Rejected(error),
        };
    }
    let value: &str = text(input, "value");
    let named_result: Result<String, CargoMutantsToolingError> = match function {
        "plainName" => plain_name("label", value),
        "systemdValue" => systemd_value("--unit-memory-max", value),
        "nonEmptyText" => non_empty_text("--task", value),
        "imageRepositoryName" => image_repository_name("--image-repository", value),
        "imageTagName" => image_tag_name("--from-tag", value),
        "positiveWholeNumber" => {
            return match positive_whole_number("--timeout", value) {
                Ok(number) => ValidatorOutcome::Accepted(Value::from(number)),
                Err(error) => ValidatorOutcome::Rejected(error),
            };
        }
        _ => panic!("unknown fixture validator {function}"),
    };
    return match named_result {
        Ok(accepted_text) => ValidatorOutcome::Accepted(Value::String(accepted_text)),
        Err(error) => ValidatorOutcome::Rejected(error),
    };
}

/// Assert that a fixture row's expected outcome matches the actual outcome.
fn assert_outcome(
    id: &str,
    actual: ValidatorOutcome,
    expected: &Value,
) {
    let expected_ok: bool = expected
        .get("ok")
        .and_then(Value::as_bool)
        .expect("fixture row has an ok boolean");
    if expected_ok {
        let actual_value: Value = match actual {
            ValidatorOutcome::Accepted(value) => value,
            ValidatorOutcome::Rejected(error) => {
                panic!("{id}: expected acceptance, got error {}", error.message())
            }
        };
        assert_eq!(actual_value, expected["value"], "{id}: value differs");
        return;
    }
    let actual_error: CargoMutantsToolingError = match actual {
        ValidatorOutcome::Accepted(value) => {
            panic!("{id}: expected rejection, got accepted {value}")
        }
        ValidatorOutcome::Rejected(error) => error,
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
fn captured_validator_cases_match_the_fixture() {
    let root: Value =
        serde_json::from_str(include_str!("../fixtures/mutation-arguments/validate.json"))
            .expect("the validator fixture is JSON");
    assert_eq!(
        text(&root, "sourceCommit"),
        "ce365d5d720bc7de3d96568c809fa2a108bbd734"
    );
    let cases: &Vec<Value> = root
        .get("cases")
        .and_then(Value::as_array)
        .expect("validator fixture cases");
    for row in cases {
        let id: &str = text(row, "id");
        let function: &str = text(row, "function");
        let input: &Value = row.get("input").expect("validator row input");
        let expected: &Value = row.get("expected").expect("validator row expected");
        let actual: ValidatorOutcome = run_validator(function, input);
        assert_outcome(id, actual, expected);
    }
}
