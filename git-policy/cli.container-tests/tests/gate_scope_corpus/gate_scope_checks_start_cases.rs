//! Captured checks-beside-gate cases for the gate scope port.

use std::fs;
use std::path::Path;

use crate::gate_scope_fixture_support::{
    NormalizeContext,
    case_name,
    entries_if_exists,
    fixture_cases,
    normalize_value,
    prepare_base,
    read_fixture,
    read_if_exists,
    replace_root,
    scratch_dir,
};
use crate::gate_scope_json_support::{
    capture_json,
    gate_check_answers_json,
    object,
    scope_caps_from_value,
    scope_caps_json,
    started_checks_json,
    text,
    text_list,
};
use crate::gate_scope_launcher_support::FakeUnitLauncher;

use git_policy_cli_container_tests::gate_scope_checks_start::{
    CHECKS_START_DEADLINE_MILLISECONDS,
    CHECKS_TASK,
    checks_unit_arguments,
    default_checks_unit_caps,
    start_checks_beside_gate_with_launcher,
};
use git_policy_cli_container_tests::gate_verdict_check_answer_names::answers_directory_of;
use git_policy_cli_container_tests::gate_verdict_check_answer_read::read_gate_check_answers;
use git_policy_cli_container_tests::gate_verdict_constants::RECORDED_CHECK_TASKS;
use serde_json::Value;

#[test]
fn checks_start_fixture_cases_match() {
    let fixture: Value = read_fixture("checks-start.json");
    for case in fixture_cases(&fixture) {
        let name: &str = case_name(case);
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        match case["operation"].as_str().expect("operation is text") {
            "checks-start-constants" => {
                let tasks: Vec<String> = RECORDED_CHECK_TASKS
                    .iter()
                    .map(|task| return task.to_string())
                    .collect();
                let actual = object(vec![
                    ("checksTask", text(CHECKS_TASK)),
                    (
                        "defaultChecksUnitCaps",
                        scope_caps_json(&default_checks_unit_caps()),
                    ),
                    (
                        "checksStartDeadlineMilliseconds",
                        Value::from(CHECKS_START_DEADLINE_MILLISECONDS),
                    ),
                    ("recordedCheckTasks", text_list(tasks.as_slice())),
                ]);
                assert_eq!(expected, &actual, "{name}");
            }
            "checks-unit-arguments" => {
                let caps = scope_caps_from_value(&input["caps"]);
                let arguments: Vec<String> = checks_unit_arguments(
                    input["unit"].as_str().expect("unit"),
                    input["worktree"].as_str().expect("worktree"),
                    input["log"].as_str().expect("log"),
                    input["answersDirectory"]
                        .as_str()
                        .expect("answersDirectory"),
                    &caps,
                );
                assert_eq!(
                    expected["arguments"],
                    text_list(arguments.as_slice()),
                    "{name}"
                );
            }
            "start-checks-beside-gate" => {
                let scratch = scratch_dir("checks-start");
                prepare_base(scratch.path());
                let gate_unit: &str = input["gateUnit"].as_str().expect("gateUnit");
                let gate_log: String =
                    replace_root(input["gateLog"].as_str().expect("gateLog"), scratch.path());
                let commit: &str = input["commit"].as_str().expect("commit");
                let worktree_path: String = replace_root(
                    input["worktreePath"].as_str().expect("worktreePath"),
                    scratch.path(),
                );
                fs::create_dir_all(worktree_path.as_str()).expect("worktree folder is made");
                let failure: bool = input["failure"].as_bool().unwrap_or(false);
                let mut launcher: FakeUnitLauncher = if failure {
                    FakeUnitLauncher::refusing()
                } else {
                    FakeUnitLauncher::accepting()
                };
                let mut printed: Vec<String> = Vec::new();
                let mut print = |line: &str| {
                    printed.push(line.to_string());
                };
                let checked = default_checks_unit_caps();
                let result = start_checks_beside_gate_with_launcher(
                    gate_unit,
                    gate_log.as_str(),
                    commit,
                    worktree_path.as_str(),
                    &checked,
                    &mut print,
                    &mut launcher,
                );
                let (result_json, error_json) = match &result {
                    Ok(started) => (
                        started_checks_json(
                            started.unit.as_str(),
                            started.log.as_str(),
                            started.answers_directory.as_str(),
                        ),
                        Value::Null,
                    ),
                    Err(error) => (
                        Value::Null,
                        object(vec![
                            ("name", text(error.name())),
                            ("message", text(error.message())),
                        ]),
                    ),
                };
                let printed_json: Vec<Value> = printed
                    .iter()
                    .map(|line| return text(line.as_str()))
                    .collect();
                let captured = object(vec![
                    ("result", result_json),
                    ("error", error_json),
                    ("printed", Value::Array(printed_json)),
                ]);
                let answers_directory: String = answers_directory_of(gate_log.as_str());
                let started_path = Path::new(answers_directory.as_str()).join("started.json");
                let started_text: Value = match read_if_exists(started_path.as_path()) {
                    Some(value) => text(value.as_str()),
                    None => Value::Null,
                };
                let log_directory = Path::new(gate_log.as_str())
                    .parent()
                    .expect("gate log has a parent")
                    .to_path_buf();
                let read_answers: Value = capture_json(
                    read_gate_check_answers(gate_log.as_str())
                        .map(|answers| return gate_check_answers_json(&answers)),
                );
                let actual = object(vec![
                    ("captured", captured),
                    (
                        "starts",
                        Value::Array(
                            launcher
                                .starts
                                .iter()
                                .map(|entry| return text_list(entry))
                                .collect(),
                        ),
                    ),
                    ("startedRecordText", started_text),
                    (
                        "logDirectoryEntries",
                        text_list(entries_if_exists(log_directory.as_path()).as_slice()),
                    ),
                    (
                        "answersDirectoryEntries",
                        text_list(
                            entries_if_exists(Path::new(answers_directory.as_str())).as_slice(),
                        ),
                    ),
                    ("readAnswers", read_answers),
                ]);
                let context = NormalizeContext::root(scratch.path());
                assert_eq!(expected, &normalize_value(&actual, &context), "{name}");
            }
            other => panic!("checks-start fixture operation {other} is unknown"),
        }
    }
}
