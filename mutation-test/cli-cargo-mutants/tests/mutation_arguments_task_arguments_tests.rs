//! Fixture controls for task arguments and their parser round trip.

use monochromatic_empty_home as _;

use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_campaign_options::{
    TimeoutRules,
    parse_timeout_and_examine,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_passes::Passes;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_task_arguments::{
    TaskArgumentRequest,
    build_task_arguments,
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

/// Read an optional string field from a JSON object.
fn optional_text(
    object: &Value,
    key: &str,
) -> Option<String> {
    return object.get(key).and_then(Value::as_str).map(String::from);
}

/// Read an optional unsigned number field from a JSON object.
fn optional_unsigned(
    object: &Value,
    key: &str,
) -> Option<u64> {
    return object.get(key).and_then(Value::as_u64);
}

/// Build a request from one fixture input object.
fn request_of(input: &Value) -> TaskArgumentRequest {
    let examine: Vec<String> = input
        .get("examine")
        .and_then(Value::as_array)
        .map(|patterns| {
            return patterns
                .iter()
                .map(|pattern| {
                    return String::from(pattern.as_str().expect("pattern is text"));
                })
                .collect();
        })
        .unwrap_or_default();
    let passes: Option<Passes> = optional_unsigned(input, "passes").map(|number| {
        return match number {
            1 => Passes::One,
            2 => Passes::Two,
            _ => panic!("fixture passes is one or two"),
        };
    });
    return TaskArgumentRequest {
        scope_flag: String::from(text(input, "scopeFlag")),
        scope: String::from(text(input, "scope")),
        timeout_seconds: optional_unsigned(input, "timeoutSeconds")
            .expect("fixture timeout is a number"),
        build_timeout_seconds: optional_unsigned(input, "buildTimeoutSeconds"),
        examine,
        memory: optional_text(input, "memory"),
        cpus: optional_text(input, "cpus"),
        passes,
    };
}

#[test]
fn captured_task_argument_cases_match_the_fixture() {
    let root: Value = serde_json::from_str(include_str!(
        "../fixtures/mutation-arguments/task-arguments.json"
    ))
    .expect("the task arguments fixture is JSON");
    assert_eq!(
        text(&root, "sourceCommit"),
        "ce365d5d720bc7de3d96568c809fa2a108bbd734"
    );
    let cases: &Vec<Value> = root
        .get("cases")
        .and_then(Value::as_array)
        .expect("task argument fixture cases");
    for row in cases {
        let id: &str = text(row, "id");
        let input: &Value = row.get("input").expect("task argument row input");
        let expected: &Value = row.get("expected").expect("task argument row expected");
        let request: TaskArgumentRequest = request_of(input);
        let actual: Vec<String> = build_task_arguments(&request);
        let actual_value: Value =
            serde_json::to_value(actual).expect("task arguments serialize to JSON");
        assert_eq!(
            actual_value, expected["value"],
            "{id}: task arguments differ"
        );
    }
}

#[test]
fn scoped_task_parser_reads_back_task_arguments_and_leaves_the_scope() {
    let patterns: Vec<String> = vec![
        String::from("replace foo|bar::baz"),
        String::from("read_.*file"),
    ];
    let request: TaskArgumentRequest = TaskArgumentRequest {
        scope_flag: String::from("--file"),
        scope: String::from("src/native/a.rs"),
        timeout_seconds: 21,
        build_timeout_seconds: Some(34),
        examine: patterns.clone(),
        memory: None,
        cpus: None,
        passes: None,
    };
    let arguments: Vec<String> = build_task_arguments(&request);
    let rules: TimeoutRules = TimeoutRules {
        default_timeout_seconds: 22,
        maximum_timeout_seconds: 21,
        default_build_timeout_seconds: Some(35),
        maximum_build_timeout_seconds: Some(34),
        accept_passes: false,
    };
    let parsed = parse_timeout_and_examine(&arguments, &rules)
        .expect("forwarded task arguments are accepted");
    assert_eq!(parsed.timeout_seconds, 21);
    assert_eq!(parsed.build_timeout_seconds, 34);
    assert_eq!(parsed.examine, patterns);
    assert_eq!(
        parsed.scope_options,
        vec![String::from("--file"), String::from("src/native/a.rs")]
    );
    assert_eq!(parsed.passes, None);
}
