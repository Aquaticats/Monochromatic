mod check_results_support;
mod check_results_tree_support;

use check_results_support::{
    read_fixture,
    scratch_dir,
    strings,
};
use check_results_tree_support::{
    assert_error_text,
    case_path,
    materialize,
    text_value,
};
use git_policy_cli_container_tests::check_results_ran_what_it_says::{
    RanLines,
    UNIT_TEST_FILE_PATTERN,
    ran_what_it_says_of,
    suite_pass_count_of,
    unit_test_files_of,
};
use serde_json::Value;
use std::path::Path;

#[test]
fn unit_test_file_pattern_matches_the_captured_value() {
    let fixture: Value = read_fixture("ran-what-it-says.json");
    assert_eq!(
        UNIT_TEST_FILE_PATTERN,
        fixture["cases"]["unitTestFilePattern"]
            .as_str()
            .expect("pattern is text")
    );
}

#[test]
fn unit_test_file_discovery_matches_every_captured_case() {
    let fixture: Value = read_fixture("ran-what-it-says.json");
    let cases = fixture["cases"]["unitTestFilesOf"]
        .as_array()
        .expect("discovery cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is text");
        let input: &Value = &test_case["input"];
        let scratch = scratch_dir("ran-glob-");
        let root: &Path = scratch.path();
        materialize(root, input);
        let package_directory: String = case_path(
            root,
            input["packageDirectory"]
                .as_str()
                .expect("package directory is text"),
        );
        let expected: &Value = &test_case["expected"];
        match unit_test_files_of(package_directory.as_str()) {
            Ok(files) => {
                assert_eq!(
                    expected["kind"],
                    text_value("files"),
                    "{name} expected kind"
                );
                assert_eq!(files, strings(&expected["files"]), "{name}");
            }
            Err(error) => {
                assert_eq!(
                    expected["kind"],
                    text_value("refused"),
                    "{name} expected kind"
                );
                assert_error_text(
                    error.message(),
                    expected["message"]
                        .as_str()
                        .expect("refusal message is text"),
                    root,
                );
            }
        }
    }
}

#[test]
fn suite_pass_count_matches_every_captured_case() {
    let fixture: Value = read_fixture("ran-what-it-says.json");
    let cases = fixture["cases"]["suitePassCountOf"]
        .as_array()
        .expect("suite count cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is text");
        let output: &str = test_case["input"]["output"]
            .as_str()
            .expect("output is text");
        let expected: usize = test_case["output"]
            .as_u64()
            .expect("expected count is a number") as usize;
        assert_eq!(suite_pass_count_of(output), expected, "{name}");
    }
}

#[test]
fn ran_what_it_says_matches_every_captured_case() {
    let fixture: Value = read_fixture("ran-what-it-says.json");
    let cases = fixture["cases"]["ranWhatItSaysOf"]
        .as_array()
        .expect("ran cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is text");
        let input: &Value = &test_case["input"];
        let expected: &Value = &test_case["expected"];
        let scratch = scratch_dir("ran-what-");
        let root: &Path = scratch.path();
        materialize(root, input);
        let worktree: String =
            case_path(root, input["worktree"].as_str().expect("worktree is text"));
        let task: &str = input["task"].as_str().expect("task is text");
        let output: &str = input["output"].as_str().expect("output is text");
        let result = ran_what_it_says_of(task, output, worktree.as_str());
        if expected["kind"] == text_value("refused") {
            match result {
                Ok(_) => panic!("{name} must be refused"),
                Err(error) => assert_error_text(
                    error.message(),
                    expected["message"]
                        .as_str()
                        .expect("refusal message is text"),
                    root,
                ),
            }
            continue;
        }
        let ran: RanLines =
            result.unwrap_or_else(|error| panic!("{name} failed: {}", error.message()));
        let lines: Vec<String> = ran
            .lines
            .iter()
            .map(|line| return line.replace(root.to_string_lossy().as_ref(), "<case>"))
            .collect();
        assert_eq!(lines, strings(&expected["lines"]), "{name} lines");
        assert_eq!(
            ran.refused,
            expected["refused"].as_bool().expect("refused is a boolean"),
            "{name} refused"
        );
    }
}

#[test]
fn unit_test_file_discovery_refuses_an_unreadable_folder() {
    let scratch = scratch_dir("ran-glob-absent-");
    let package_directory = scratch.path().join("absent");
    match unit_test_files_of(package_directory.to_string_lossy().as_ref()) {
        Ok(_) => panic!("an absent package folder must be refused"),
        Err(error) => assert!(error.message().contains("could not be read")),
    }
}

#[test]
fn expectation_refuses_a_path_lookup_with_a_nul_byte() {
    let result =
        git_policy_cli_container_tests::check_results_ran_expectations::expectation_of_task(
            "//bad\0package:test.unit",
            "/repo",
        );
    assert!(result.is_err());
}
