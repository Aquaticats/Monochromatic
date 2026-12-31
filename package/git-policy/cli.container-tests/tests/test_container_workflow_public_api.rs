//! What:
//!  Controls for the workflow's public argument parser over captured cases.
//! Why:
//!  Callers can use `parse_test_container_workflow_arguments` without the binary,
//!  and its decisions must match the captured stdout prefix and refusal sentences of the TypeScript.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // parseContainerLimitOptions + gateTestFilterOf + gateLimitsFrom
//! ```

use monochromatic_empty_home as _;

/// Import the public parser and its outcome record.
use git_policy_cli_container_tests::test_container_workflow_arguments::{
    TestContainerWorkflowArguments,
    parse_test_container_workflow_arguments,
};
/// Import the workflow error type.
use git_policy_cli_container_tests::test_container_workflow_error::TestContainerWorkflowError;
use serde_json::Value;
/// Import path and JSON types for the small fixture reader.
use std::path::PathBuf;

/// Read the committed corpus JSON.
fn read_fixture_json(name: &str) -> Value {
    let path: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/test-container-workflow")
        .join(name);
    let text: String = std::fs::read_to_string(path).expect("fixture JSON is readable");
    return serde_json::from_str(text.as_str()).expect("fixture JSON is valid");
}

/// Read one JSON string array as owned strings.
fn string_list(value: &Value) -> Vec<String> {
    let mut strings: Vec<String> = Vec::new();
    for item in value.as_array().expect("value is an array") {
        strings.push(item.as_str().expect("array item is a string").to_string());
    }
    return strings;
}

/// Find one named case in the corpus.
fn case_named<'corpus>(
    corpus: &'corpus Value,
    name: &str,
) -> &'corpus Value {
    for case in corpus["cases"].as_array().expect("cases array") {
        if case["name"].as_str() == Some(name) {
            return case;
        }
    }
    panic!("fixture case {name} is present");
}

/// Check every captured option refusal returns the captured class and sentence.
#[test]
fn captured_option_refusals_match_the_public_parser() {
    let corpus: serde_json::Value = read_fixture_json("cases.json");
    let cases: &Vec<serde_json::Value> = corpus["cases"].as_array().expect("cases array");
    let mut checked: usize = 0;
    for case in cases {
        let expected = &case["expected"];
        let error = &expected["error"];
        if !error.is_object() {
            continue;
        }
        let calls = expected["calls"].as_array().expect("calls array");
        if !calls.is_empty() {
            continue;
        }
        let arguments: Vec<String> = string_list(&case["input"]["args"]);
        let result: Result<TestContainerWorkflowArguments, TestContainerWorkflowError> =
            parse_test_container_workflow_arguments(arguments.as_slice());
        match result {
            Ok(_parsed) => {
                panic!("case {} should have been refused", case["name"]);
            }
            Err(workflow_error) => {
                let expected_name: &str = error["name"].as_str().expect("error name");
                let expected_message: &str = error["message"].as_str().expect("error message");
                assert_eq!(workflow_error.name(), expected_name, "case error name");
                assert_eq!(
                    workflow_error.message(),
                    expected_message,
                    "case error message"
                );
            }
        }
        assert_eq!(
            expected["stdout"].as_str(),
            Some(""),
            "captured refused case printed no stdout"
        );
        checked += 1;
    }
    assert!(checked > 0, "corpus holds option refusal cases");
}

/// Check an accepted case exposes its parsed filter and initial memory lines.
#[test]
fn accepted_case_exposes_filter_and_initial_lines() {
    let corpus: serde_json::Value = read_fixture_json("cases.json");
    let case = case_named(
        &corpus,
        "accepted-filter-limits-seccomp-derived-cached-base",
    );
    let arguments: Vec<String> = string_list(&case["input"]["args"]);
    let parsed: TestContainerWorkflowArguments =
        parse_test_container_workflow_arguments(arguments.as_slice())
            .expect("accepted arguments parse");
    let expected_filter: &str = arguments
        .windows(2)
        .find(|pair| return pair[0] == "--test-filter")
        .map(|pair| return pair[1].as_str())
        .expect("accepted case passes a filter");
    assert_eq!(
        parsed.filter.as_deref(),
        Some(expected_filter),
        "parsed filter"
    );
    assert!(!parsed.printed_lines.is_empty(), "memory lines are printed");
    let captured_stdout: &str = case["expected"]["stdout"]
        .as_str()
        .expect("stdout is a string");
    let mut expected_prefix: String = String::new();
    for line in parsed.printed_lines.as_slice() {
        expected_prefix.push_str(line.as_str());
        expected_prefix.push('\n');
    }
    assert!(
        captured_stdout.starts_with(expected_prefix.as_str()),
        "printed lines start the captured stdout"
    );
}
