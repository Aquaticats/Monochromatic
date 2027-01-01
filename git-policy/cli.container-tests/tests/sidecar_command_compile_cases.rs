//! Tests for the captured compile refusal functions and sidecar problem records.

use monochromatic_empty_home as _;

mod sidecar_command_fixture_support;

use git_policy_cli_container_tests::sidecar_command_compile_problem::SidecarCompileProblem;
use git_policy_cli_container_tests::sidecar_command_compile_problem::compile_refusal_line;
use git_policy_cli_container_tests::sidecar_command_compile_problem::describe_compile_problem;
use git_policy_cli_container_tests::sidecar_command_compile_reader::compile_refusal_with_program;
use git_policy_cli_container_tests::sidecar_command_compile_reader::sidecar_compile_problems_with_program;
use serde_json::Value;
use sidecar_command_fixture_support::{
    normalize_text,
    normalized_roots,
    prepare_fixture,
    read_fixture_json,
    read_invocations,
};
use std::collections::BTreeMap;

fn normalize_value(
    value: &Value,
    roots: &[String],
) -> Value {
    match value {
        Value::String(text) => {
            return Value::from(normalize_text(text.as_str(), roots));
        }
        Value::Array(items) => {
            let mut normalized: Vec<Value> = Vec::new();
            for item in items {
                normalized.push(normalize_value(item, roots));
            }
            return Value::Array(normalized);
        }
        Value::Object(members) => {
            let mut normalized: BTreeMap<String, Value> = BTreeMap::new();
            for (key, item) in members {
                normalized.insert(key.clone(), normalize_value(item, roots));
            }
            return Value::Object(normalized.into_iter().collect());
        }
        _ => {
            return value.clone();
        }
    }
}

fn assert_invocations(
    case: &Value,
    expected: &Value,
    record_dir: &std::path::Path,
    roots: &[String],
) {
    let id: &str = case.get("id").and_then(Value::as_str).expect("case id");
    assert_eq!(
        read_invocations(record_dir, roots),
        *expected.get("invocations").expect("expected invocations"),
        "{id}"
    );
}

#[test]
fn compile_cases_match_the_captured_sidecar_compile_behavior() {
    let fixture: Value = read_fixture_json("compile-cases.json");
    let Some(cases) = fixture.get("cases").and_then(Value::as_array) else {
        panic!("fixture holds a cases array");
    };
    let mut seen: usize = 0;
    for case in cases {
        seen += 1;
        let id: &str = case.get("id").and_then(Value::as_str).expect("case id");
        let operation: &str = case
            .get("operation")
            .and_then(Value::as_str)
            .expect("case operation");
        let expected = case.get("expected").expect("case expected");
        match operation {
            "compileRefusalLine" => {
                let input = case.get("input").expect("case input");
                let output: &str = input
                    .get("output")
                    .and_then(Value::as_str)
                    .expect("compile output");
                let expected_value: &str = expected
                    .get("value")
                    .and_then(Value::as_str)
                    .expect("expected refusal line");
                assert_eq!(compile_refusal_line(output), expected_value, "{id}");
            }
            "describeCompileProblem" => {
                let input = case.get("input").expect("case input");
                let problem = serde_json::from_value::<SidecarCompileProblem>(
                    input.get("problem").cloned().expect("problem value"),
                )
                .expect("problem is typed");
                let expected_value: &str = expected
                    .get("value")
                    .and_then(Value::as_str)
                    .expect("expected description");
                assert_eq!(describe_compile_problem(&problem), expected_value, "{id}");
            }
            "compileRefusal" => {
                let tree: &str = case.get("tree").and_then(Value::as_str).expect("case tree");
                let plan = case.get("plan").expect("case plan");
                let prepared = prepare_fixture(tree, plan);
                let roots = normalized_roots(prepared.root.as_path());
                let sidecar_directory = prepared.root.join("package/git-policy/cli.fuzz");
                let refusal = match compile_refusal_with_program(
                    sidecar_directory.as_path(),
                    prepared.standin_path.as_path(),
                ) {
                    Ok(value) => value,
                    Err(error) => {
                        panic!("case {id} expected a refusal string, got error {error}");
                    }
                };
                let expected_value: &str = expected
                    .get("value")
                    .and_then(Value::as_str)
                    .expect("expected refusal");
                assert_eq!(
                    normalize_text(refusal.as_str(), roots.as_slice()),
                    expected_value,
                    "{id}"
                );
                assert_invocations(
                    case,
                    expected,
                    prepared.record_dir.as_path(),
                    roots.as_slice(),
                );
            }
            "sidecarCompileProblems" => {
                let tree: &str = case.get("tree").and_then(Value::as_str).expect("case tree");
                let plan = case.get("plan").expect("case plan");
                let prepared = prepare_fixture(tree, plan);
                let roots = normalized_roots(prepared.root.as_path());
                let package_directory = prepared.root.join("package/git-policy/cli");
                let problems = match sidecar_compile_problems_with_program(
                    package_directory.as_path(),
                    prepared.standin_path.as_path(),
                ) {
                    Ok(value) => value,
                    Err(error) => {
                        panic!("case {id} expected problems, got error {error}");
                    }
                };
                let actual_value: Value =
                    serde_json::to_value(&problems).expect("problems serialize");
                let actual: Value = normalize_value(&actual_value, roots.as_slice());
                assert_eq!(
                    actual,
                    *expected.get("value").expect("expected problems"),
                    "{id}"
                );
                assert_invocations(
                    case,
                    expected,
                    prepared.record_dir.as_path(),
                    roots.as_slice(),
                );
            }
            other => {
                panic!("unknown compile operation {other} in case {id}");
            }
        }
    }
    assert!(seen > 0, "captured compile cases ran");
}
