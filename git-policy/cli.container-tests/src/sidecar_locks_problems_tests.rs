//! Sidecar tests for the captured diagnostic,
//! Pants task and empty-report cases.

use super::*;
use crate::sidecar_locks_types::SidecarLockProblem;
use serde_json::Value;
use std::path::Path;
use std::path::PathBuf;

fn fixture_path(name: &str) -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/sidecar-lock-checks")
        .join(name);
}

fn read_fixture_json(name: &str) -> Value {
    let bytes: Vec<u8> = std::fs::read(fixture_path(name)).expect("fixture file is readable");
    return serde_json::from_slice(&bytes).expect("fixture file is valid JSON");
}

#[test]
fn pants_task_command_of_matches_the_captured_cases() {
    let fixture: Value = read_fixture_json("pure-cases.json");
    let Some(cases) = fixture.get("cases").and_then(Value::as_array) else {
        panic!("fixture holds a cases array");
    };
    let mut seen: usize = 0;
    for case in cases {
        if case.get("operation").and_then(Value::as_str) != Some("pantsTaskCommandOf") {
            continue;
        }
        seen += 1;
        let input = case.get("input").expect("command input");
        let directory: &str = input
            .get("directory")
            .and_then(Value::as_str)
            .expect("directory text");
        let task: &str = input
            .get("task")
            .and_then(Value::as_str)
            .expect("task text");
        let expected: &str = case
            .get("expected")
            .and_then(|expected| -> Option<&Value> {
                return expected.get("value");
            })
            .and_then(Value::as_str)
            .expect("expected command");
        let id: &str = case.get("id").and_then(Value::as_str).expect("case id");
        assert_eq!(pants_task_command_of(directory, task), expected, "{id}");
    }
    assert!(seen > 0, "captured Pants command cases ran");
}

#[test]
fn describe_problem_matches_the_captured_cases() {
    let fixture: Value = read_fixture_json("pure-cases.json");
    let Some(cases) = fixture.get("cases").and_then(Value::as_array) else {
        panic!("fixture holds a cases array");
    };
    let mut seen: usize = 0;
    for case in cases {
        if case.get("operation").and_then(Value::as_str) != Some("describeProblem") {
            continue;
        }
        seen += 1;
        let input = case.get("input").expect("problem input");
        let problem: SidecarLockProblem =
            serde_json::from_value(input.get("problem").cloned().expect("problem value"))
                .expect("problem is typed");
        let package_directory: &str = input
            .get("packageDirectory")
            .and_then(Value::as_str)
            .expect("package directory text");
        let expected: &str = case
            .get("expected")
            .and_then(|expected| -> Option<&Value> {
                return expected.get("value");
            })
            .and_then(Value::as_str)
            .expect("expected description");
        let id: &str = case.get("id").and_then(Value::as_str).expect("case id");
        let actual: String = describe_problem(&problem, Path::new(package_directory))
            .expect("description resolves its subject name");
        assert_eq!(actual, expected, "{id}");
    }
    assert!(seen > 0, "captured description cases ran");
}

#[test]
fn sidecar_locks_report_with_no_sidecars_exits_zero_with_no_diagnostics() {
    let target: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&target).expect("target folder exists");
    let scratch = tempfile::tempdir_in(&target).expect("scratch folder is created");
    let package_directory: PathBuf = scratch.path().join("cli");
    std::fs::create_dir_all(&package_directory).expect("package directory exists");
    std::fs::create_dir_all(scratch.path().join("cli.notes")).expect("sibling directory exists");
    let report = sidecar_locks_report(package_directory.as_path()).expect("report succeeds");
    assert_eq!(report.exit_code, 0);
    assert!(report.problems.is_empty());
    assert!(report.diagnostics.is_empty());
}
