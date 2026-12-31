use monochromatic_empty_home as _;

mod check_results_answers_support;
mod check_results_support;
mod check_results_tree_support;

use check_results_answers_support::{
    answers_value,
    assert_write_round_trip_cases,
    checks_from_value,
};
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
use git_policy_cli_container_tests::check_results_answers::{
    ANSWERS_DIRECTORY_SUFFIX,
    CHECK_ANSWERS_SCHEMA_VERSION,
    CheckAnswer,
    ENDED_ANSWER_FILE_NAME,
    RECORDED_CHECK_TASKS,
    STARTED_ANSWER_FILE_NAME,
    answer_file_name_of,
    answers_directory_of,
    checks_log_path_of,
    checks_unit_name_of,
    named_checks,
    scope_label_of_task,
    write_check_answer_file,
};
use git_policy_cli_container_tests::check_results_answers_reading::read_gate_check_answers;
use git_policy_cli_container_tests::remote_prepare_gate_script_words::check_source_name_of;
use serde_json::Value;
use std::fs;
use std::path::Path;

#[test]
fn scope_label_of_task_matches_every_captured_case() {
    let fixture: Value = read_fixture("answers.json");
    let cases = fixture["cases"]["scopeLabelOfTask"]
        .as_array()
        .expect("scope label cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is text");
        let task: &str = test_case["input"]["task"].as_str().expect("task is text");
        let outcome: &Value = &test_case["outcome"];
        match scope_label_of_task(task) {
            Ok(label) => {
                assert_eq!(outcome["kind"], text_value("label"), "{name}");
                assert_eq!(
                    label,
                    outcome["label"].as_str().expect("label is text"),
                    "{name}"
                );
            }
            Err(error) => {
                assert_eq!(outcome["kind"], text_value("refused"), "{name}");
                assert_eq!(
                    error.message(),
                    outcome["message"].as_str().expect("message is text"),
                    "{name}"
                );
            }
        }
    }
}

#[test]
fn named_checks_match_every_captured_case() {
    let fixture: Value = read_fixture("answers.json");
    let cases = fixture["cases"]["namedChecks"]
        .as_array()
        .expect("named check cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is text");
        let tasks: Vec<String> = strings(&test_case["input"]["tasks"]);
        let outcome: &Value = &test_case["outcome"];
        match named_checks(tasks.as_slice()) {
            Ok(checks) => {
                assert_eq!(outcome["kind"], text_value("checks"), "{name}");
                assert_eq!(checks, checks_from_value(&outcome["checks"]), "{name}");
            }
            Err(error) => {
                assert_eq!(outcome["kind"], text_value("refused"), "{name}");
                assert_eq!(
                    error.message(),
                    outcome["message"].as_str().expect("message is text"),
                    "{name}"
                );
            }
        }
    }
}

#[test]
fn exported_constants_match_the_captured_values() {
    let fixture: Value = read_fixture("answers.json");
    let cases: &Value = &fixture["cases"];
    assert_eq!(
        RECORDED_CHECK_TASKS
            .iter()
            .map(|task| return task.to_string())
            .collect::<Vec<String>>(),
        strings(&cases["recordedCheckTasks"])
    );
    assert_eq!(
        CHECK_ANSWERS_SCHEMA_VERSION,
        cases["checkAnswersSchemaVersion"]
            .as_u64()
            .expect("schema version is a number")
    );
    assert_eq!(
        ANSWERS_DIRECTORY_SUFFIX,
        cases["answersDirectorySuffix"]
            .as_str()
            .expect("suffix is text")
    );
    assert_eq!(
        STARTED_ANSWER_FILE_NAME,
        cases["startedAnswerFileName"]
            .as_str()
            .expect("started name is text")
    );
    assert_eq!(
        ENDED_ANSWER_FILE_NAME,
        cases["endedAnswerFileName"]
            .as_str()
            .expect("ended name is text")
    );
}

#[test]
fn answer_path_helpers_match_every_captured_case() {
    let fixture: Value = read_fixture("answers.json");
    let cases: &Value = &fixture["cases"];
    for test_case in cases["answersDirectoryOf"]
        .as_array()
        .expect("directory cases are a list")
    {
        let input_log: &str = test_case["input"]["logPath"]
            .as_str()
            .expect("log path is text");
        assert_eq!(
            answers_directory_of(input_log),
            test_case["output"].as_str().expect("directory is text"),
            "{}",
            test_case["name"].as_str().expect("case name is text")
        );
    }
    for test_case in cases["checksLogPathOf"]
        .as_array()
        .expect("checks log cases are a list")
    {
        let input_log: &str = test_case["input"]["logPath"]
            .as_str()
            .expect("log path is text");
        assert_eq!(
            checks_log_path_of(input_log),
            test_case["output"]
                .as_str()
                .expect("checks log path is text"),
            "{}",
            test_case["name"].as_str().expect("case name is text")
        );
    }
    for test_case in cases["checksUnitNameOf"]
        .as_array()
        .expect("unit name cases are a list")
    {
        let gate_unit: &str = test_case["input"]["gateUnit"]
            .as_str()
            .expect("gate unit is text");
        assert_eq!(
            checks_unit_name_of(gate_unit),
            test_case["output"].as_str().expect("unit name is text"),
            "{}",
            test_case["name"].as_str().expect("case name is text")
        );
    }
    for test_case in cases["answerFileNameOf"]
        .as_array()
        .expect("file name cases are a list")
    {
        let label: &str = test_case["input"]["label"].as_str().expect("label is text");
        assert_eq!(
            answer_file_name_of(label),
            test_case["output"].as_str().expect("file name is text"),
            "{}",
            test_case["name"].as_str().expect("case name is text")
        );
    }
}

#[test]
fn write_round_trip_matches_the_captured_records() {
    let fixture: Value = read_fixture("answers.json");
    assert_write_round_trip_cases(
        fixture["cases"]["writeRoundTrip"]
            .as_array()
            .expect("write cases are a list")
            .as_slice(),
    );
}

#[test]
fn read_gate_check_answers_matches_every_captured_case() {
    let fixture: Value = read_fixture("answers.json");
    let cases = fixture["cases"]["readGateCheckAnswers"]
        .as_array()
        .expect("read cases are a list");
    for test_case in cases {
        let name: &str = test_case["name"].as_str().expect("case name is text");
        let input: &Value = &test_case["input"];
        let expected: &Value = &test_case["expected"];
        let scratch = scratch_dir("answers-read-");
        let root: &Path = scratch.path();
        materialize(root, input);
        let log_path: String =
            case_path(root, input["logPath"].as_str().expect("log path is text"));
        let result = read_gate_check_answers(log_path.as_str());
        if expected["kind"] == text_value("refused") {
            match result {
                Ok(_) => panic!("{name} must be refused"),
                Err(error) => {
                    assert_error_text(
                        error.message(),
                        expected["message"]
                            .as_str()
                            .expect("refusal message is text"),
                        root,
                    );
                }
            }
            continue;
        }
        let actual: Value = answers_value(
            result.unwrap_or_else(|error| panic!("{name} failed: {}", error.message())),
        );
        assert_eq!(actual, expected.clone(), "{name}");
    }
}

/// What:
///  two checks whose target is `lint.types` in different packages write different marks and answer files.
/// Why:
///  the wrapper and its sidecars each run a `lint.types` check,
///  and a name that drops the package would let one answer overwrite the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(new Set(labels).size).toBe(labels.length);
/// ```
#[test]
fn two_checks_named_lint_types_get_distinct_marks_and_answer_files() {
    // `lint_types_tasks` holds every recorded check whose target ends in `:lint.types`.
    let lint_types_tasks: Vec<String> = RECORDED_CHECK_TASKS
        .iter()
        .filter(|task| return task.ends_with(":lint.types"))
        .map(|task| return (*task).to_string())
        .collect();
    assert!(
        lint_types_tasks.len() >= 2,
        "the wrapper and its sidecars name lint.types checks: {lint_types_tasks:?}"
    );
    // `checks` pairs every task with its unique answer-file label.
    let checks = named_checks(lint_types_tasks.as_slice()).expect("lint.types tasks name checks");
    // `scratch` holds the answer files this control writes.
    let scratch = scratch_dir("lint-types-answers-");
    // `directory` is the answers folder as text.
    let directory: String = scratch.path().to_string_lossy().into_owned();
    let mut marks: Vec<String> = Vec::new();
    let mut labels: Vec<String> = Vec::new();
    for (index, check) in checks.iter().enumerate() {
        let mark: String = check_source_name_of(check.task.as_str());
        assert!(
            !marks.contains(&mark),
            "two checks share the mark {mark}: {marks:?}"
        );
        marks.push(mark);
        assert!(
            !labels.contains(&check.label),
            "two checks share the label {}: {labels:?}",
            check.label
        );
        labels.push(check.label.clone());
        let answer = CheckAnswer {
            task: check.task.clone(),
            scope: format!("scope-{index}"),
            passed: true,
            lines: vec![format!("line-{index}")],
        };
        write_check_answer_file(directory.as_str(), check.label.as_str(), &answer)
            .expect("answer record is written");
    }
    for (index, check) in checks.iter().enumerate() {
        let path = Path::new(directory.as_str()).join(answer_file_name_of(check.label.as_str()));
        let text: String =
            fs::read_to_string(path.as_path()).expect("each answer file kept its own text");
        assert!(
            text.contains(&format!("\"task\": \"{}\"", check.task)),
            "{text}"
        );
        assert!(text.contains(&format!("line-{index}")), "{text}");
    }
    let files: usize = fs::read_dir(directory.as_str())
        .expect("the answers folder reads")
        .count();
    assert_eq!(files, checks.len(), "one answer file per lint.types check");
}
