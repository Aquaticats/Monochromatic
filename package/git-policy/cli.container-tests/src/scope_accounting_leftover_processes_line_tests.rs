//! Sidecar tests for captured leftover process names,
//! lines and labels.

use super::*;
use crate::scope_accounting_process_labels::process_label_of;
use serde_json::Value;
use std::path::{
    Path,
    PathBuf,
};

/// Read the captured leftover-process fixture.
fn fixture_json() -> Value {
    let fixture_path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/scope-accounting/leftover-processes.json");
    let bytes: Vec<u8> = std::fs::read(&fixture_path).expect("leftover fixture is readable");
    return serde_json::from_slice(&bytes).expect("leftover fixture is valid JSON");
}

/// Convert one captured process list into typed leftover records.
fn processes_from_value(value: &Value) -> Vec<ScopeLeftoverProcess> {
    let items: &Vec<Value> = value.as_array().expect("processes are a list");
    let mut processes: Vec<ScopeLeftoverProcess> = Vec::new();
    for item in items {
        let pid: u64 = item["pid"].as_u64().expect("process pid is a number");
        let program: String = item["program"]
            .as_str()
            .expect("process program is a string")
            .to_string();
        processes.push(ScopeLeftoverProcess {
            pid,
            program,
        });
    }
    return processes;
}

#[test]
fn leftover_pure_functions_match_the_captured_cases() {
    let fixture: Value = fixture_json();
    let program_cases: &Vec<Value> = fixture["pure"]["programNames"]
        .as_array()
        .expect("program name cases are a list");
    for test_case in program_cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let processes: Vec<ScopeLeftoverProcess> =
            processes_from_value(&test_case["input"]["processes"]);
        let expected: &str = test_case["output"].as_str().expect("output is a string");
        assert_eq!(leftover_program_names_of(&processes), expected, "{name}");
    }
    let line_cases: &Vec<Value> = fixture["pure"]["lines"]
        .as_array()
        .expect("line cases are a list");
    for test_case in line_cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let input: &Value = &test_case["input"];
        let task: &str = input["task"].as_str().expect("task is a string");
        let processes: Vec<ScopeLeftoverProcess> = processes_from_value(&input["processes"]);
        let outcome: &Value = &test_case["outcome"];
        let actual: LeftoverProcessesLine = leftover_processes_line(task, &processes);
        if outcome["kind"].as_str() == Some("no-leftover") {
            assert_eq!(actual, LeftoverProcessesLine::NoLeftover, "{name}");
        } else {
            let expected: &str = outcome["line"].as_str().expect("line outcome holds text");
            assert_eq!(
                actual,
                LeftoverProcessesLine::Line(expected.to_string()),
                "{name}"
            );
        }
    }
}

#[test]
fn process_labels_match_the_captured_argument_arrays() {
    let fixture: Value = fixture_json();
    let cases: &Vec<Value> = fixture["processLabels"]
        .as_array()
        .expect("label cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is a string");
        let argv_values: &Vec<Value> = test_case["input"]["argv"]
            .as_array()
            .expect("argv is a list");
        let mut argv: Vec<String> = Vec::new();
        for value in argv_values {
            argv.push(value.as_str().expect("argument is a string").to_string());
        }
        let actual: Option<String> = process_label_of(&argv);
        let outcome: &Value = &test_case["outcome"];
        if outcome["kind"].as_str() == Some("no-label") {
            assert_eq!(actual, None, "{name}");
        } else {
            assert_eq!(
                actual,
                Some(
                    outcome["label"]
                        .as_str()
                        .expect("label is a string")
                        .to_string()
                ),
                "{name}"
            );
        }
    }
}

/// What:
///  A program spelled with only slashes has no last component,
///  as Node's `path.posix.basename` answers.
/// Why:
///  The standard path's file name would keep the slashes as the label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(processLabelOf({ argv: ["//"] })).toBe("");
/// ```
#[test]
fn process_label_of_slashes_only_program_matches_node_basename() {
    // Node.js v26.15.1: path.posix.basename("//") is "".
    let argv: Vec<String> = vec![String::from("//")];
    assert_eq!(process_label_of(&argv), Some(String::new()));
}
