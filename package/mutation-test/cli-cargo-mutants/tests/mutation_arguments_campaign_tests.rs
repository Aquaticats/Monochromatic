//! Fixture controls for the campaign option parsers.

use monochromatic_empty_home as _;

use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_campaign_options::{
    ScopeRules,
    TimeoutAndExamine,
    TimeoutRules,
    baseline_skip_arguments,
    examine_pattern_of,
    parse_file_scopes,
    parse_timeout_and_examine,
    passes_of,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_passes::Passes;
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

/// Read an array of strings from a JSON value.
fn strings(value: &Value) -> Vec<String> {
    return value
        .as_array()
        .expect("fixture string array exists")
        .iter()
        .map(|item| {
            return String::from(item.as_str().expect("fixture array item is text"));
        })
        .collect();
}

/// Read the timeout rules of one fixture row.
fn timeout_rules_of(input: &Value) -> TimeoutRules {
    let rules: &Value = input.get("rules").expect("fixture row rules");
    let accept_passes: bool = rules
        .get("acceptPasses")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    return TimeoutRules {
        default_timeout_seconds: rules
            .get("defaultTimeoutSeconds")
            .and_then(Value::as_u64)
            .expect("default timeout is a number"),
        maximum_timeout_seconds: rules
            .get("maximumTimeoutSeconds")
            .and_then(Value::as_u64)
            .expect("maximum timeout is a number"),
        default_build_timeout_seconds: rules
            .get("defaultBuildTimeoutSeconds")
            .and_then(Value::as_u64),
        maximum_build_timeout_seconds: rules
            .get("maximumBuildTimeoutSeconds")
            .and_then(Value::as_u64),
        accept_passes,
    };
}

/// Read the scope rules of one fixture row.
fn scope_rules_of(input: &Value) -> ScopeRules {
    let rules: &Value = input.get("rules").expect("fixture row rules");
    return ScopeRules {
        prefix: String::from(text(rules, "prefix")),
        suffix: String::from(text(rules, "suffix")),
    };
}

/// Assert that an accepted JSON value matches the fixture.
fn assert_value(
    id: &str,
    actual: Result<Value, String>,
    expected: &Value,
) {
    let value: Value = match actual {
        Ok(value) => value,
        Err(message) => panic!("{id}: expected acceptance, got error {message}"),
    };
    assert_eq!(value, expected["value"], "{id}: value differs");
}

/// Assert that a rejection carries the fixture's tooling error message.
fn assert_error(
    id: &str,
    actual: Result<Value, CargoMutantsToolingError>,
    expected: &Value,
) {
    let error: CargoMutantsToolingError = match actual {
        Ok(value) => panic!("{id}: expected rejection, got accepted {value}"),
        Err(error) => error,
    };
    assert_eq!(error.name(), text(expected, "name"), "{id}: name differs");
    assert_eq!(
        error.message(),
        text(expected, "message"),
        "{id}: message differs"
    );
}

/// Check one examine-pattern fixture row.
fn check_examine(
    id: &str,
    input: &Value,
    expected: &Value,
) {
    let value: Option<&str> = input.get("value").and_then(Value::as_str);
    let outcome: Result<Value, CargoMutantsToolingError> =
        examine_pattern_of(value).map(Value::String);
    if expected["ok"].as_bool() == Some(true) {
        assert_value(
            id,
            outcome.map_err(|error| return error.message().to_string()),
            expected,
        );
    } else {
        assert_error(id, outcome, expected);
    }
}

/// Check one passes fixture row.
fn check_passes(
    id: &str,
    input: &Value,
    expected: &Value,
) {
    let value: Option<&str> = input.get("value").and_then(Value::as_str);
    let outcome: Result<Value, CargoMutantsToolingError> =
        passes_of(value).map(|passes: Passes| return Value::from(u64::from(passes.as_number())));
    if expected["ok"].as_bool() == Some(true) {
        assert_value(
            id,
            outcome.map_err(|error| return error.message().to_string()),
            expected,
        );
    } else {
        assert_error(id, outcome, expected);
    }
}

/// Check one timeout-and-examine fixture row.
fn check_timeout_and_examine(
    id: &str,
    input: &Value,
    expected: &Value,
) {
    let options: Vec<String> = strings(&input["options"]);
    let rules: TimeoutRules = timeout_rules_of(input);
    let outcome: Result<TimeoutAndExamine, CargoMutantsToolingError> =
        parse_timeout_and_examine(&options, &rules);
    let as_value: Result<Value, CargoMutantsToolingError> = outcome.and_then(|parsed| {
        return serde_json::to_value(parsed).map_err(|error| {
            return CargoMutantsToolingError::new(error.to_string());
        });
    });
    if expected["ok"].as_bool() == Some(true) {
        assert_value(
            id,
            as_value.map_err(|error| return error.message().to_string()),
            expected,
        );
    } else {
        assert_error(id, as_value, expected);
    }
}

/// Check one file-scope fixture row.
fn check_file_scopes(
    id: &str,
    input: &Value,
    expected: &Value,
) {
    let options: Vec<String> = strings(&input["options"]);
    let rules: ScopeRules = scope_rules_of(input);
    let outcome: Result<Value, CargoMutantsToolingError> =
        parse_file_scopes(&options, &rules).map(|scopes| {
            return serde_json::to_value(scopes).expect("scopes serialize to JSON");
        });
    if expected["ok"].as_bool() == Some(true) {
        assert_value(
            id,
            outcome.map_err(|error| return error.message().to_string()),
            expected,
        );
    } else {
        assert_error(id, outcome, expected);
    }
}

/// Check one baseline-skip fixture row.
fn check_baseline_skip(
    id: &str,
    input: &Value,
    expected: &Value,
) {
    let variable: &str = text(input, "variable");
    let value: Option<&str> = input.get("value").and_then(Value::as_str);
    let outcome: Result<Value, CargoMutantsToolingError> = baseline_skip_arguments(variable, value)
        .map(|arguments| {
            return serde_json::to_value(arguments).expect("skip arguments serialize to JSON");
        });
    if expected["ok"].as_bool() == Some(true) {
        assert_value(
            id,
            outcome.map_err(|error| return error.message().to_string()),
            expected,
        );
    } else {
        assert_error(id, outcome, expected);
    }
}

#[test]
fn captured_campaign_option_cases_match_the_fixture() {
    let root: Value = serde_json::from_str(include_str!(
        "../fixtures/mutation-arguments/campaign-options.json"
    ))
    .expect("the campaign options fixture is JSON");
    assert_eq!(
        text(&root, "sourceCommit"),
        "ce365d5d720bc7de3d96568c809fa2a108bbd734"
    );
    let cases: &Vec<Value> = root
        .get("cases")
        .and_then(Value::as_array)
        .expect("campaign option fixture cases");
    for row in cases {
        let id: &str = text(row, "id");
        let group: &str = text(row, "group");
        let input: &Value = row.get("input").expect("campaign row input");
        let expected: &Value = row.get("expected").expect("campaign row expected");
        match group {
            "examinePatternOf" => check_examine(id, input, expected),
            "passesOf" => check_passes(id, input, expected),
            "parseTimeoutAndExamine" => check_timeout_and_examine(id, input, expected),
            "parseFileScopes" => check_file_scopes(id, input, expected),
            "baselineSkipArguments" => check_baseline_skip(id, input, expected),
            _ => panic!("unknown fixture group {group}"),
        }
    }
}
