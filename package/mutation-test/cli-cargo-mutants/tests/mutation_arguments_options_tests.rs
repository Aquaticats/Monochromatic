//! Fixture controls for the launcher option parser and its rejections.

use monochromatic_empty_home as _;

use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_launcher_options::{
    Environment,
    LauncherOptions,
    LauncherOptionsError,
    LauncherParseInput,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_options::parse_launcher_options;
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

/// Read an environment object into the parser's typed environment map.
fn environment_of(value: &Value) -> Environment {
    let mut environment: Environment = Environment::new();
    let entries = value.as_object().expect("environment is an object");
    for (name, entry) in entries {
        environment.insert(
            String::from(name.as_str()),
            String::from(entry.as_str().expect("environment value is text")),
        );
    }
    return environment;
}

/// Check one captured launcher options row.
fn check_row(row: &Value) {
    let id: &str = text(row, "id");
    let argv: Vec<String> = strings(&row["argv"]);
    let environment: Environment = environment_of(&row["environment"]);
    let input: LauncherParseInput<'_> = LauncherParseInput {
        argv: &argv,
        environment: &environment,
        home: text(row, "home"),
        package_directory: text(row, "packageDirectory"),
        working_directory: text(row, "workingDirectory"),
    };
    let expected: &Value = row.get("expected").expect("option row expected");
    let actual: Result<LauncherOptions, LauncherOptionsError> = parse_launcher_options(&input);
    if expected["ok"].as_bool() == Some(true) {
        let options: LauncherOptions = match actual {
            Ok(options) => options,
            Err(error) => panic!("{id}: expected acceptance, got {error}"),
        };
        let value: Value = serde_json::to_value(options).expect("launcher options serialize");
        assert_eq!(value, expected["value"], "{id}: launcher options differ");
        return;
    }
    let error: LauncherOptionsError = match actual {
        Ok(_) => panic!("{id}: expected rejection, got accepted options"),
        Err(error) => error,
    };
    let expected_kind: &str = text(expected, "kind");
    assert_eq!(error.kind(), expected_kind, "{id}: error kind differs");
    if expected_kind == "parser_error" {
        assert_eq!(error.name(), "TypeError", "{id}: parser error name");
        let message: &str = error.message();
        assert!(!message.is_empty(), "{id}: parser error message");
        if id == "rejects build timeout without value" {
            assert!(message.contains("--build-timeout"), "{id}: names the flag");
        }
        if id == "rejects examine without value" {
            assert!(message.contains("--examine"), "{id}: names the flag");
        }
        if id == "rejects task without value" {
            assert!(message.contains("--task"), "{id}: names the flag");
        }
        if id == "rejects unknown option" {
            assert!(message.contains("--bogus"), "{id}: names the flag");
        }
        return;
    }
    assert_eq!(
        error.name(),
        text(expected, "name"),
        "{id}: tooling error name differs"
    );
    assert_eq!(
        error.message(),
        text(expected, "message"),
        "{id}: tooling error message differs"
    );
}

#[test]
fn captured_launcher_option_cases_match_the_fixture() {
    let root: Value =
        serde_json::from_str(include_str!("../fixtures/mutation-arguments/options.json"))
            .expect("the launcher options fixture is JSON");
    assert_eq!(
        text(&root, "sourceCommit"),
        "ce365d5d720bc7de3d96568c809fa2a108bbd734"
    );
    let cases: &Vec<Value> = root
        .get("cases")
        .and_then(Value::as_array)
        .expect("launcher option fixture cases");
    for row in cases {
        check_row(row);
    }
}
