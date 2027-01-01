//! Sidecar tests for captured scoped client exits and start rejections.

use super::*;
use crate::scope_accounting_command_outcome::ScopeProgramOutput;
use serde_json::Value;
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::time::Duration;

/// Read the captured program-exit fixture.
fn fixture_json() -> Value {
    let fixture_path: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/scope-accounting/program-exit.json");
    let bytes: Vec<u8> = std::fs::read(&fixture_path).expect("program-exit fixture is readable");
    return serde_json::from_slice(&bytes).expect("program-exit fixture is valid JSON");
}

/// The disposable scratch parent under the package build directory.
fn build_directory() -> PathBuf {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&parent).expect("package target directory is created");
    return parent;
}

/// Find the `node` program on this process's search path.
fn node_program_path() -> PathBuf {
    let search_path: String = env::var("PATH").unwrap_or_default();
    for directory in search_path.split(':') {
        if directory.is_empty() {
            continue;
        }
        let candidate: PathBuf = PathBuf::from(directory).join("node");
        if candidate.is_file() {
            return candidate;
        }
    }
    return PathBuf::from("node");
}

/// Convert a captured argument array into owned strings.
fn arguments_from_value(value: &Value) -> Vec<String> {
    let items: &Vec<Value> = value.as_array().expect("args are a list");
    let mut arguments: Vec<String> = Vec::new();
    for item in items {
        arguments.push(item.as_str().expect("argument is a string").to_string());
    }
    return arguments;
}

/// Convert a captured environment object into an ordered environment map.
fn environment_from_value(value: Option<&Value>) -> Option<BTreeMap<String, String>> {
    let object = value.and_then(Value::as_object)?;
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    for (name, field_value) in object {
        if let Some(text) = field_value.as_str() {
            environment.insert(name.clone(), text.to_string());
        }
    }
    return Some(environment);
}

#[test]
fn start_scope_client_matches_every_captured_case() {
    let fixture: Value = fixture_json();
    let cases: &Vec<Value> = fixture["cases"].as_array().expect("cases are a list");
    let node_path: PathBuf = node_program_path();
    let parent: PathBuf = build_directory();
    let scratch = tempfile::tempdir_in(&parent).expect("scratch directory is created");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let input: &Value = &test_case["input"];
        let program_text: &str = input["program"].as_str().expect("program is a string");
        let program_name: String = if program_text == "node" {
            node_path.to_string_lossy().into_owned()
        } else {
            program_text.to_string()
        };
        let arguments: Vec<String> = arguments_from_value(&input["args"]);
        let deadline_milliseconds: u64 = input["deadlineMilliseconds"]
            .as_u64()
            .expect("deadline is a number");
        let environment: Option<BTreeMap<String, String>> =
            environment_from_value(input.get("environment"));
        let working_text: Option<&str> = input["workingDirectory"].as_str();
        let case_directory =
            tempfile::tempdir_in(scratch.path()).expect("working-directory fixture is created");
        let working_directory: Option<&Path> = match working_text {
            Some(_placeholder) => Some(case_directory.path()),
            None => None,
        };
        let exited: ScopeProgramExit = start_scope_client(StartScopeClientInput {
            program: program_name.as_str(),
            args: arguments.as_slice(),
            deadline: Duration::from_millis(deadline_milliseconds),
            environment: environment.as_ref(),
            working_directory,
        });
        let output: ScopeProgramOutput = exited.output();
        let expected: &Value = &test_case["outcome"];
        let normalized_working: bool = working_text == Some("<working-directory>");
        let actual_stdout: String = if normalized_working {
            let expected_directory: String = case_directory.path().to_string_lossy().into_owned();
            assert_eq!(output.stdout, expected_directory, "{name}");
            String::from("<working-directory>")
        } else {
            output.stdout
        };
        let normalized_problem: Value = match exited.problem.as_deref() {
            None => Value::Null,
            Some(text) if input["normalizeProblem"].as_bool() == Some(true) => {
                assert!(!text.is_empty(), "{name}: start problem is present");
                Value::String(String::from("<start-error>"))
            }
            Some(text) => Value::String(text.to_string()),
        };
        let mut actual = serde_json::Map::new();
        actual.insert(String::from("status"), Value::from(exited.status));
        actual.insert(String::from("timedOut"), Value::Bool(exited.timed_out));
        actual.insert(String::from("problem"), normalized_problem);
        actual.insert(String::from("stdout"), Value::String(actual_stdout));
        actual.insert(String::from("stderr"), Value::String(output.stderr));
        assert_eq!(Value::Object(actual), expected.clone(), "{name}");
    }
}

#[test]
fn a_missing_program_answers_status_minus_one_with_a_problem_and_empty_streams() {
    let exited: ScopeProgramExit = start_scope_client(StartScopeClientInput {
        program: "definitely-not-a-real-program-for-scope-accounting-rust-fixture",
        args: &[],
        deadline: Duration::from_millis(1_000),
        environment: None,
        working_directory: None,
    });
    assert_eq!(exited.status, -1);
    assert!(!exited.timed_out);
    assert!(exited.problem.is_some());
    let output: ScopeProgramOutput = exited.output();
    assert!(output.stdout.is_empty());
    assert!(output.stderr.is_empty());
}
