//! Answer record JSON conversion and file collection helpers for the answer tests.

use crate::check_results_support::{
    scratch_dir,
    strings,
};
use crate::check_results_tree_support::{
    case_path,
    text_value,
};
use git_policy_cli_container_tests::check_results_answers::{
    CheckAnswer,
    NamedCheck,
    answers_directory_of,
    named_checks,
    write_answers_ended,
    write_answers_started,
    write_check_answer_file,
};
use git_policy_cli_container_tests::check_results_answers_reading::{
    AnswersEnd,
    GateCheckAnswers,
    read_gate_check_answers,
};
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

/// Build a JSON number value from a whole number.
pub fn number_value(value: i64) -> Value {
    return Value::Number(serde_json::Number::from(value));
}

/// Build a JSON boolean value.
pub fn bool_value(value: bool) -> Value {
    return Value::Bool(value);
}

/// Build a JSON object value from ordered field pairs.
pub fn object_value(entries: Vec<(&str, Value)>) -> Value {
    let mut map = serde_json::Map::new();
    for (key, value) in entries {
        map.insert(key.to_owned(), value);
    }
    return Value::Object(map);
}

/// Collect every regular file's text below one folder,
/// keyed by POSIX relative path.
pub fn collect_file_texts(root: &Path) -> BTreeMap<String, String> {
    let mut collected: BTreeMap<String, String> = BTreeMap::new();
    let mut stack: Vec<(PathBuf, String)> = vec![(root.to_path_buf(), String::new())];
    while let Some((directory, relative_directory)) = stack.pop() {
        let entries = fs::read_dir(directory.as_path()).expect("fixture folder is readable");
        for entry_result in entries {
            let entry = entry_result.expect("fixture entry is readable");
            let name: String = entry.file_name().to_string_lossy().into_owned();
            let relative_path: String = if relative_directory.is_empty() {
                name
            } else {
                join_posix(&[relative_directory.clone(), name])
            };
            if entry
                .file_type()
                .expect("fixture entry type is readable")
                .is_dir()
            {
                stack.push((entry.path(), relative_path));
                continue;
            }
            let text: String = fs::read_to_string(entry.path()).expect("fixture file is readable");
            collected.insert(relative_path, text);
        }
    }
    return collected;
}

/// Convert one reader answer into the fixture's JSON shape.
pub fn answers_value(answers: GateCheckAnswers) -> Value {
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
                    ("status", number_value(status)),
                ]),
            };
            let mut seen: BTreeMap<String, bool> = BTreeMap::new();
            let mut answers_json: Vec<Value> = Vec::new();
            for check in &checks {
                if seen.contains_key(check.task.as_str()) {
                    continue;
                }
                seen.insert(check.task.clone(), true);
                if let Some(answer) = answer_map.get(check.task.as_str()) {
                    answers_json.push(object_value(vec![
                        ("task", text_value(answer.task.as_str())),
                        ("scope", text_value(answer.scope.as_str())),
                        ("passed", bool_value(answer.passed)),
                        (
                            "lines",
                            Value::Array(
                                answer
                                    .lines
                                    .iter()
                                    .map(|line| return text_value(line.as_str()))
                                    .collect(),
                            ),
                        ),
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

/// Convert a JSON check array into the typed named check list.
pub fn checks_from_value(value: &Value) -> Vec<NamedCheck> {
    let mut checks: Vec<NamedCheck> = Vec::new();
    for entry in value.as_array().expect("checks are an array") {
        checks.push(NamedCheck {
            task: entry["task"].as_str().expect("task is text").to_owned(),
            label: entry["label"].as_str().expect("label is text").to_owned(),
        });
    }
    return checks;
}

/// Replay every captured write round trip case through the writers and reader.
pub fn assert_write_round_trip_cases(cases: &[Value]) {
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is text");
        let input: &Value = &test_case["input"];
        let scratch = scratch_dir("answers-write-");
        let root: &Path = scratch.path();
        let log_path: String =
            case_path(root, input["logPath"].as_str().expect("log path is text"));
        let directory: String = answers_directory_of(log_path.as_str());
        let started: &Value = &input["started"];
        let tasks: Vec<String> = strings(&started["tasks"]);
        let checks: Vec<NamedCheck> =
            named_checks(tasks.as_slice()).expect("fixture tasks name checks");
        write_answers_started(
            directory.as_str(),
            started["gate"].as_str().expect("gate is text"),
            started["unit"].as_str().expect("unit is text"),
            started["commit"].as_str().expect("commit is text"),
            started["worktree"].as_str().expect("worktree is text"),
            checks.as_slice(),
        )
        .expect("start record is written");
        for (index, answer_value) in input["answers"]
            .as_array()
            .expect("answers are a list")
            .iter()
            .enumerate()
        {
            let answer = CheckAnswer {
                task: answer_value["task"]
                    .as_str()
                    .expect("task is text")
                    .to_owned(),
                scope: answer_value["scope"]
                    .as_str()
                    .expect("scope is text")
                    .to_owned(),
                passed: answer_value["passed"]
                    .as_bool()
                    .expect("passed is a boolean"),
                lines: strings(&answer_value["lines"]),
            };
            write_check_answer_file(directory.as_str(), checks[index].label.as_str(), &answer)
                .expect("answer record is written");
        }
        write_answers_ended(
            directory.as_str(),
            input["endedStatus"]
                .as_i64()
                .expect("end status is a number"),
        )
        .expect("end record is written");
        let actual_files = collect_file_texts(&root.join("logs"));
        let expected_files = test_case["expected"]["files"]
            .as_object()
            .expect("expected files are an object");
        assert_eq!(
            actual_files.len(),
            expected_files.len(),
            "{name} file count"
        );
        for (relative, text) in expected_files {
            let expected_text: &str = text.as_str().expect("file text is a string");
            assert_eq!(
                actual_files.get(relative).map(String::as_str),
                Some(expected_text),
                "{name}: {relative}"
            );
        }
        let read: Value = answers_value(
            read_gate_check_answers(log_path.as_str()).expect("written records read back"),
        );
        assert_eq!(read, test_case["expected"]["read"], "{name} read back");
    }
}
