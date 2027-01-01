//! What:
//!  Replay the captured native mutation option cases against the Rust module.
//! Why:
//!  Every accepted value and every rejection sentence from `native-mutation-options.ts` is a durable oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

/// Import the shared fixture field readers and rejection comparison.
use crate::support::{
    assert_tooling_rejection,
    strings,
    text,
};
/// Import the option helpers under test and their skip variable.
use git_policy_cli_mutation::git_mutation_options::{
    BASELINE_SKIP_VARIABLE,
    baseline_skip_arguments,
    baseline_skip_arguments_from_environment,
    parse_scopes,
    parse_timeout,
};
/// Import the shared mutation tooling error type.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError;
/// Import the parsed JSON value type.
use serde_json::Value;
/// Import the environment map used by the baseline skip helper.
use std::collections::BTreeMap;

/// Compare one accepted or rejected timeout-and-examine result.
fn check_timeout_case(
    id: &str,
    input: &Value,
    expected: &Value,
) {
    let options: Vec<String> = strings(&input["options"]);
    match parse_timeout(options.as_slice()) {
        Ok(parsed) => {
            assert_eq!(
                expected["ok"].as_bool(),
                Some(true),
                "{id}: expected rejection came back accepted"
            );
            let value: Value =
                serde_json::to_value(parsed).expect("parsed timeout options serialize to JSON");
            assert_eq!(value, expected["value"], "{id}: timeout options differ");
        }
        Err(error) => {
            assert_eq!(
                expected["ok"].as_bool(),
                Some(false),
                "{id}: expected acceptance came back rejected: {}",
                error.message()
            );
            assert_tooling_rejection(id, error.name(), error.message(), expected);
        }
    }
}

/// Compare one accepted or rejected scope result.
fn check_scope_case(
    id: &str,
    input: &Value,
    expected: &Value,
) {
    let options: Vec<String> = strings(&input["options"]);
    match parse_scopes(options.as_slice()) {
        Ok(scopes) => {
            assert_eq!(
                expected["ok"].as_bool(),
                Some(true),
                "{id}: expected rejection came back accepted"
            );
            let value: Value = serde_json::to_value(scopes).expect("scopes serialize to JSON");
            assert_eq!(value, expected["value"], "{id}: scopes differ");
        }
        Err(error) => {
            assert_eq!(
                expected["ok"].as_bool(),
                Some(false),
                "{id}: expected acceptance came back rejected: {}",
                error.message()
            );
            assert_tooling_rejection(id, error.name(), error.message(), expected);
        }
    }
}

/// Compare both baseline skip entry points with one captured outcome.
fn check_baseline_case(
    id: &str,
    input: &Value,
    expected: &Value,
) {
    let value: Option<&str> = match input.get("environmentValue") {
        Some(Value::String(found)) => Some(found.as_str()),
        Some(Value::Null) => None,
        _ => panic!("{id}: environmentValue is a string or null"),
    };
    let direct: Result<Vec<String>, CargoMutantsToolingError> = baseline_skip_arguments(value);
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    if let Some(found) = value {
        environment.insert(String::from(BASELINE_SKIP_VARIABLE), String::from(found));
    }
    let from_map: Result<Vec<String>, CargoMutantsToolingError> =
        baseline_skip_arguments_from_environment(&environment);
    match direct {
        Ok(arguments) => {
            assert_eq!(
                expected["ok"].as_bool(),
                Some(true),
                "{id}: expected rejection came back accepted"
            );
            let as_json: Value =
                serde_json::to_value(arguments).expect("skip arguments serialize to JSON");
            assert_eq!(as_json, expected["value"], "{id}: baseline skip differs");
            let map_arguments: Vec<String> =
                from_map.expect("the environment form accepts the same value");
            assert_eq!(
                serde_json::to_value(map_arguments).expect("skip arguments serialize to JSON"),
                expected["value"],
                "{id}: environment baseline skip differs"
            );
        }
        Err(error) => {
            assert_eq!(
                expected["ok"].as_bool(),
                Some(false),
                "{id}: expected acceptance came back rejected"
            );
            assert_tooling_rejection(id, error.name(), error.message(), expected);
            let map_error: CargoMutantsToolingError =
                from_map.expect_err("the environment form rejects the same value");
            assert_tooling_rejection(id, map_error.name(), map_error.message(), expected);
        }
    }
}

/// Replay every captured option case.
#[test]
fn git_mutation_options_cases_match_the_typescript_capture() {
    let fixture: Value = serde_json::from_str(include_str!(
        "../../fixtures/git-mutation-options/options.json"
    ))
    .expect("the options fixture is JSON");
    let cases: &Vec<Value> = fixture
        .get("cases")
        .and_then(Value::as_array)
        .expect("the options fixture holds cases");
    for test_case in cases {
        let id: &str = text(test_case, "id");
        let group: &str = text(test_case, "group");
        let input: &Value = &test_case["input"];
        let expected: &Value = &test_case["expected"];
        match group {
            "parseTimeout" => check_timeout_case(id, input, expected),
            "parseScopes" => check_scope_case(id, input, expected),
            "baselineSkipArguments" => check_baseline_case(id, input, expected),
            _ => panic!("{id}: unknown options case group {group}"),
        }
    }
}
