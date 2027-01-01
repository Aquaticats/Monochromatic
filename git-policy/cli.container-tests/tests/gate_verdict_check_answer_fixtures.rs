use monochromatic_empty_home as _;

mod support;

use std::cell::Cell;
use std::fs;
use std::path::PathBuf;

use git_policy_cli_container_tests::gate_verdict_check_answer_names::named_checks;
use git_policy_cli_container_tests::gate_verdict_check_answer_read::read_gate_check_answers;
use git_policy_cli_container_tests::gate_verdict_check_answer_types::{
    AnswersEnd,
    CheckAnswer,
    GateCheckAnswers,
};
use git_policy_cli_container_tests::gate_verdict_check_answer_write::{
    write_answers_ended,
    write_answers_started,
    write_check_answer_file,
};
use git_policy_cli_container_tests::gate_verdict_check_lines::CheckVerdictLines;
use git_policy_cli_container_tests::gate_verdict_check_lines::check_verdict_lines_of;
use git_policy_cli_container_tests::gate_verdict_error::NativeGateError;
use serde_json::Value;
use support::absolute_path;
use support::assert_refusal_message;
use support::fixture_cases;
use support::materialize_input;
use support::read_fixture;
use support::scratch_dir;
use support::strings;

fn text_value(value: &str) -> Value {
    return Value::String(value.to_string());
}

fn number_value(value: i64) -> Value {
    return Value::Number(serde_json::Number::from(value));
}

fn bool_value(value: bool) -> Value {
    return Value::Bool(value);
}

fn object_value(entries: Vec<(&str, Value)>) -> Value {
    let mut map = serde_json::Map::new();
    for (key, value) in entries {
        map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

fn text_list_value(values: &[String]) -> Value {
    return Value::Array(
        values
            .iter()
            .map(|value| {
                return text_value(value);
            })
            .collect(),
    );
}

fn check_answers_json(answers: &GateCheckAnswers) -> Value {
    return match answers {
        GateCheckAnswers::NotStarted => object_value(vec![("kind", text_value("not-started"))]),
        GateCheckAnswers::Started {
            gate,
            unit,
            commit,
            worktree,
            checks,
            end,
            answers: answer_map,
        } => {
            let checks_json: Vec<Value> = checks
                .iter()
                .map(|check| {
                    return object_value(vec![
                        ("task", text_value(check.task.as_str())),
                        ("label", text_value(check.label.as_str())),
                    ]);
                })
                .collect();
            let end_json: Value = match end {
                AnswersEnd::Running => object_value(vec![("kind", text_value("running"))]),
                AnswersEnd::Ended {
                    status,
                } => object_value(vec![
                    ("kind", text_value("ended")),
                    ("status", number_value(*status)),
                ]),
            };
            let mut answers_json: Vec<Value> = Vec::new();
            for check in checks {
                if let Some(answer) = answer_map.get(check.task.as_str()) {
                    answers_json.push(object_value(vec![
                        ("task", text_value(answer.task.as_str())),
                        ("scope", text_value(answer.scope.as_str())),
                        ("passed", bool_value(answer.passed)),
                        ("lines", text_list_value(answer.lines.as_slice())),
                    ]));
                }
            }
            object_value(vec![
                ("kind", text_value("started")),
                ("gate", text_value(gate.as_str())),
                ("unit", text_value(unit.as_str())),
                ("commit", text_value(commit.as_str())),
                ("worktree", text_value(worktree.as_str())),
                ("checks", Value::Array(checks_json)),
                ("end", end_json),
                ("answers", Value::Array(answers_json)),
            ])
        }
    };
}

#[test]
fn check_answer_fixture_cases_match() {
    let fixture: Value = read_fixture("check-answers.json");
    for case in fixture_cases(&fixture) {
        let name: &str = case["name"].as_str().expect("case name");
        let operation: &str = case["operation"].as_str().expect("case operation");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        match operation {
            "read-gate-check-answers" => {
                let scratch = scratch_dir("check-answers-read");
                materialize_input(scratch.path(), input);
                let log_path: String = absolute_path(
                    scratch.path(),
                    input["logPath"].as_str().expect("logPath input"),
                );
                let result = read_gate_check_answers(log_path.as_str());
                if expected.get("kind").and_then(Value::as_str) == Some("refused") {
                    let error: NativeGateError = result.expect_err("case must refuse");
                    assert_eq!(
                        error.name(),
                        expected["errorName"].as_str().expect("error name"),
                        "fixture {name}"
                    );
                    assert_refusal_message(
                        error.message(),
                        expected["message"].as_str().expect("message expectation"),
                        scratch.path(),
                    );
                    continue;
                }
                let answers: GateCheckAnswers = result.expect("case must read answers");
                assert_eq!(check_answers_json(&answers), *expected, "fixture {name}");
            }
            "check-verdict-lines-of" => {
                let scratch = scratch_dir("check-verdict-lines");
                materialize_input(scratch.path(), input);
                let log_path: String = absolute_path(
                    scratch.path(),
                    input["logPath"].as_str().expect("logPath input"),
                );
                let unit_running: bool = input["unitStillRunning"]
                    .as_bool()
                    .expect("unitStillRunning input");
                let calls = Cell::new(0usize);
                let mut unit_still_running = |_unit: &str| -> Result<bool, NativeGateError> {
                    calls.set(calls.get() + 1);
                    return Ok(unit_running);
                };
                let result = check_verdict_lines_of(log_path.as_str(), &mut unit_still_running);
                if expected.get("kind").and_then(Value::as_str) == Some("refused") {
                    let error: NativeGateError = result.expect_err("case must refuse");
                    assert_eq!(
                        error.name(),
                        expected["errorName"].as_str().expect("error name"),
                        "fixture {name}"
                    );
                    assert_refusal_message(
                        error.message(),
                        expected["message"].as_str().expect("message expectation"),
                        scratch.path(),
                    );
                    continue;
                }
                let lines: CheckVerdictLines = result.expect("case must render lines");
                assert_eq!(
                    lines.lines,
                    strings(&expected["lines"]),
                    "fixture {name} lines"
                );
                assert_eq!(
                    lines.every_check_passed,
                    expected["everyCheckPassed"]
                        .as_bool()
                        .expect("everyCheckPassed expectation"),
                    "fixture {name} everyCheckPassed"
                );
                assert_eq!(
                    calls.get() as u64,
                    expected["unitStillRunningCalls"]
                        .as_u64()
                        .expect("unitStillRunningCalls expectation"),
                    "fixture {name} unitStillRunningCalls"
                );
            }
            "write-check-records" => {
                let scratch = scratch_dir("check-answers-write");
                materialize_input(scratch.path(), input);
                let directory: String = absolute_path(
                    scratch.path(),
                    input["directory"].as_str().expect("directory input"),
                );
                let tasks: Vec<String> = strings(&input["tasks"]);
                let checks = named_checks(tasks.as_slice()).expect("tasks form labels");
                write_answers_started(
                    directory.as_str(),
                    input["gate"].as_str().expect("gate input"),
                    input["unit"].as_str().expect("unit input"),
                    input["commit"].as_str().expect("commit input"),
                    input["worktree"].as_str().expect("worktree input"),
                    checks.as_slice(),
                )
                .expect("started record writes");
                let input_answers: &Vec<Value> = input["answers"]
                    .as_array()
                    .expect("answers input is an array");
                for answer_value in input_answers {
                    let task: &str = answer_value["task"].as_str().expect("answer task");
                    let check = checks
                        .iter()
                        .find(|candidate| {
                            return candidate.task == task;
                        })
                        .expect("answer names a started check");
                    let answer = CheckAnswer {
                        task: task.to_string(),
                        scope: answer_value["scope"]
                            .as_str()
                            .expect("answer scope")
                            .to_string(),
                        passed: answer_value["passed"].as_bool().expect("answer passed"),
                        lines: strings(&answer_value["lines"]),
                    };
                    write_check_answer_file(directory.as_str(), check.label.as_str(), &answer)
                        .expect("answer record writes");
                }
                let ended_status: i64 = input["endedStatus"].as_i64().expect("endedStatus input");
                write_answers_ended(directory.as_str(), ended_status).expect("ended record writes");
                let expected_files = expected["files"].as_object().expect("expected files map");
                let mut actual_names: Vec<String> = Vec::new();
                for entry in fs::read_dir(directory.as_str()).expect("written records list") {
                    let directory_entry = entry.expect("directory entry reads");
                    actual_names.push(directory_entry.file_name().to_string_lossy().into_owned());
                }
                actual_names.sort();
                let mut expected_names: Vec<String> = expected_files.keys().cloned().collect();
                expected_names.sort();
                assert_eq!(actual_names, expected_names, "fixture {name} files");
                for (file_name, text_value) in expected_files {
                    let path: PathBuf = PathBuf::from(directory.as_str()).join(file_name);
                    let actual_text: String =
                        fs::read_to_string(path).expect("written record reads");
                    assert_eq!(
                        actual_text,
                        text_value.as_str().expect("expected file text"),
                        "fixture {name} file {file_name}"
                    );
                }
            }
            _other => {
                panic!("unknown check-answers operation {operation}");
            }
        }
    }
}
