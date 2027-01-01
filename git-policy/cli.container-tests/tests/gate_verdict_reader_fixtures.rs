use monochromatic_empty_home as _;

mod support;

use std::cell::Cell;
use std::cell::RefCell;

use git_policy_cli_container_tests::gate_verdict_arguments::{
    GateOptions,
    is_whole_number_text,
    number_option,
    parse_gate_options,
    repeated_flags,
    text_option,
    whole_number,
};
use git_policy_cli_container_tests::gate_verdict_check_answer_names::{
    answer_file_name_of,
    answers_directory_of,
    checks_log_path_of,
    checks_unit_name_of,
    named_checks,
    scope_label_of_task,
};
use git_policy_cli_container_tests::gate_verdict_constants::{
    ANSWERS_DIRECTORY_SUFFIX,
    CAMPAIGN_PREFIX,
    CHECK_ANSWERS_SCHEMA_VERSION,
    CHECK_FAILED_EXIT_CODE,
    DEFAULT_VERDICT_POLL_MILLISECONDS,
    ENDED_ANSWER_FILE_NAME,
    GATE_CONTAINER_LIMITS,
    GATE_EXIT_STATUS_MARKER,
    GATE_REFUSAL_EXIT_CODE,
    NO_CHECKS_STARTED_SENTENCE,
    NO_VERDICT_TAIL_LINES,
    RECORDED_CHECK_TASKS,
    STARTED_ANSWER_FILE_NAME,
    VERDICT_LINE_LIMIT,
};
use git_policy_cli_container_tests::gate_verdict_error::NativeGateError;
use git_policy_cli_container_tests::gate_verdict_lines::{
    is_interesting_line,
    tail_lines_of,
    verdict_lines_of,
};
use git_policy_cli_container_tests::gate_verdict_log::read_gate_log;
use git_policy_cli_container_tests::gate_verdict_wait::{
    StillRunningCheck,
    VerdictNoneReason,
    VerdictOutcome,
    WaitParameters,
    wait_for_gate_verdict,
};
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

fn number_value(value: u64) -> Value {
    return Value::Number(serde_json::Number::from(value));
}

fn object_value(entries: Vec<(&str, Value)>) -> Value {
    let mut map = serde_json::Map::new();
    for (key, value) in entries {
        map.insert(key.to_string(), value);
    }
    return Value::Object(map);
}

struct FixtureStillRunning<'a> {
    states: Option<&'a [bool]>,
    index: Cell<usize>,
    calls: &'a Cell<usize>,
}

impl StillRunningCheck for FixtureStillRunning<'_> {
    fn is_still_running(&mut self) -> Result<bool, NativeGateError> {
        self.calls.set(self.calls.get() + 1);
        match self.states {
            Some(states) => {
                if states.is_empty() {
                    return Ok(false);
                }
                let index: usize = self.index.get().min(states.len() - 1);
                self.index.set(self.index.get() + 1);
                return Ok(states[index]);
            }
            None => {
                return Ok(true);
            }
        }
    }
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

#[test]
fn verdict_constants_match_the_captured_fixture() {
    let fixture: Value = read_fixture("constants.json");
    let expected: &Value = &fixture_cases(&fixture)[0]["expected"];
    assert_eq!(
        expected["gateExitStatusMarker"],
        text_value(GATE_EXIT_STATUS_MARKER)
    );
    assert_eq!(
        expected["defaultVerdictPollMilliseconds"],
        number_value(DEFAULT_VERDICT_POLL_MILLISECONDS)
    );
    assert_eq!(
        expected["verdictLineLimit"],
        number_value(VERDICT_LINE_LIMIT as u64)
    );
    assert_eq!(
        expected["noVerdictTailLines"],
        number_value(NO_VERDICT_TAIL_LINES as u64)
    );
    assert_eq!(
        expected["noChecksStartedSentence"],
        text_value(NO_CHECKS_STARTED_SENTENCE)
    );
    assert_eq!(
        expected["recordedCheckTasks"],
        Value::Array(
            RECORDED_CHECK_TASKS
                .iter()
                .map(|task| {
                    return text_value(task);
                })
                .collect()
        )
    );
    assert_eq!(
        expected["answersDirectorySuffix"],
        text_value(ANSWERS_DIRECTORY_SUFFIX)
    );
    assert_eq!(
        expected["startedAnswerFileName"],
        text_value(STARTED_ANSWER_FILE_NAME)
    );
    assert_eq!(
        expected["endedAnswerFileName"],
        text_value(ENDED_ANSWER_FILE_NAME)
    );
    assert_eq!(
        expected["checkAnswersSchemaVersion"],
        number_value(CHECK_ANSWERS_SCHEMA_VERSION)
    );
    assert_eq!(expected["campaignPrefix"], text_value(CAMPAIGN_PREFIX));
    assert_eq!(
        expected["gateRefusalExitCode"],
        number_value(GATE_REFUSAL_EXIT_CODE as u64)
    );
    assert_eq!(
        expected["checkFailedExitCode"],
        number_value(CHECK_FAILED_EXIT_CODE as u64)
    );
    assert_eq!(
        expected["gateContainerLimits"],
        object_value(vec![
            ("memory", text_value(GATE_CONTAINER_LIMITS.memory)),
            ("cpus", number_value(GATE_CONTAINER_LIMITS.cpus)),
            ("pidsLimit", number_value(GATE_CONTAINER_LIMITS.pids_limit)),
        ])
    );
}

#[test]
fn verdict_line_fixture_cases_match() {
    let fixture: Value = read_fixture("verdict-lines.json");
    for case in fixture_cases(&fixture) {
        let name: &str = case["name"].as_str().expect("case name");
        let operation: &str = case["operation"].as_str().expect("case operation");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        match operation {
            "verdict-lines-of" => {
                let text: &str = input["text"].as_str().expect("text input");
                assert_eq!(
                    verdict_lines_of(text),
                    strings(&expected["lines"]),
                    "fixture {name}"
                );
            }
            "is-interesting-line" => {
                let line: &str = input["line"].as_str().expect("line input");
                assert_eq!(
                    is_interesting_line(line),
                    expected["interesting"]
                        .as_bool()
                        .expect("boolean expectation"),
                    "fixture {name}"
                );
            }
            "tail-lines-of" => {
                let text: &str = input["text"].as_str().expect("text input");
                let count: usize = input["count"].as_u64().expect("count input") as usize;
                assert_eq!(
                    tail_lines_of(text, count),
                    strings(&expected["lines"]),
                    "fixture {name}"
                );
            }
            _other => {
                panic!("unknown verdict-lines operation {operation}");
            }
        }
    }
}

#[test]
fn read_gate_log_fixture_cases_match() {
    let fixture: Value = read_fixture("read-gate-log.json");
    for case in fixture_cases(&fixture) {
        let name: &str = case["name"].as_str().expect("case name");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let scratch = scratch_dir("read-gate-log");
        materialize_input(scratch.path(), input);
        let log_path: String = absolute_path(
            scratch.path(),
            input["logPath"].as_str().expect("logPath input"),
        );
        let outcome = read_gate_log(log_path.as_str());
        match expected.get("kind").and_then(Value::as_str) {
            Some("refused") => {
                let error: NativeGateError = outcome.expect_err("case must refuse");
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
            }
            Some(other) => {
                panic!("fixture {name} has unknown expected kind {other}");
            }
            None => {
                let text: String = outcome.expect("case must read a log");
                assert_eq!(
                    text,
                    expected["text"].as_str().expect("text expectation"),
                    "fixture {name}"
                );
            }
        }
    }
}

#[test]
fn wait_for_verdict_fixture_cases_match() {
    let fixture: Value = read_fixture("wait-for-verdict.json");
    for case in fixture_cases(&fixture) {
        let name: &str = case["name"].as_str().expect("case name");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let reads: Vec<String> = strings(&input["reads"]);
        let marker: String = match input.get("marker").and_then(Value::as_str) {
            Some(text) => text.to_string(),
            None => GATE_EXIT_STATUS_MARKER.to_string(),
        };
        let deadline_milliseconds: u64 = input["deadlineMilliseconds"]
            .as_u64()
            .expect("deadline input");
        let poll_milliseconds: u64 = input["pollMilliseconds"].as_u64().expect("poll input");
        let read_error: Option<String> = input
            .get("readError")
            .and_then(Value::as_str)
            .map(String::from);
        let still_running_states: Option<Vec<bool>> = input
            .get("stillRunning")
            .and_then(Value::as_array)
            .map(|entries| {
                return entries
                    .iter()
                    .map(|entry| {
                        return entry.as_bool().expect("stillRunning entry is boolean");
                    })
                    .collect();
            });
        let read_index = Cell::new(0usize);
        let still_calls = Cell::new(0usize);
        let clock = Cell::new(0u64);
        let sleeps: RefCell<Vec<u64>> = RefCell::new(Vec::new());
        let mut read_log = |_log_path: &str| -> Result<String, NativeGateError> {
            if let Some(message) = &read_error {
                return Err(NativeGateError::new(message.clone()));
            }
            if reads.is_empty() {
                return Ok(String::new());
            }
            let index: usize = read_index.get().min(reads.len() - 1);
            read_index.set(read_index.get() + 1);
            return Ok(reads[index].clone());
        };
        let mut wait = |milliseconds: u64| {
            sleeps.borrow_mut().push(milliseconds);
            clock.set(clock.get() + milliseconds);
        };
        let mut now = || -> u64 {
            return clock.get();
        };
        let mut still_running = FixtureStillRunning {
            states: still_running_states.as_deref(),
            index: Cell::new(0usize),
            calls: &still_calls,
        };
        let parameters = WaitParameters {
            marker: marker.as_str(),
            deadline_milliseconds,
            poll_milliseconds,
        };
        let outcome = wait_for_gate_verdict(
            "/l/gate.log",
            parameters,
            &mut read_log,
            &mut wait,
            &mut now,
            Some(&mut still_running),
        );
        let looks: usize = read_index.get();
        let slept: Vec<u64> = sleeps.borrow().clone();
        let calls: usize = still_calls.get();
        if expected.get("kind").and_then(Value::as_str) == Some("refused") {
            let error: NativeGateError = outcome.expect_err("case must refuse");
            assert_eq!(
                error.name(),
                expected["errorName"].as_str().expect("error name"),
                "fixture {name}"
            );
            assert_eq!(
                error.message(),
                expected["message"].as_str().expect("message expectation"),
                "fixture {name}"
            );
            continue;
        }
        let found: VerdictOutcome = outcome.expect("wait outcome");
        let outcome_json: Value = match &found {
            VerdictOutcome::Verdict {
                lines,
            } => object_value(vec![
                ("kind", text_value("verdict")),
                ("lines", text_list_value(lines)),
            ]),
            VerdictOutcome::NoVerdict {
                reason,
                tail,
            } => {
                let reason_text: &str = match reason {
                    VerdictNoneReason::Deadline => "deadline",
                    VerdictNoneReason::UnitEnded => "unit-ended",
                };
                object_value(vec![
                    ("kind", text_value("none")),
                    ("reason", text_value(reason_text)),
                    ("tail", text_list_value(tail)),
                ])
            }
        };
        assert_eq!(outcome_json, expected["outcome"], "fixture {name} outcome");
        let expected_sleeps: Vec<u64> = expected["sleeps"]
            .as_array()
            .expect("sleeps expectation")
            .iter()
            .map(|entry| {
                return entry.as_u64().expect("sleep entry");
            })
            .collect();
        assert_eq!(slept, expected_sleeps, "fixture {name} sleeps");
        assert_eq!(
            looks as u64,
            expected["looks"].as_u64().expect("looks expectation"),
            "fixture {name} looks"
        );
        assert_eq!(
            calls as u64,
            expected["stillRunningCalls"]
                .as_u64()
                .expect("still running calls expectation"),
            "fixture {name} still running calls"
        );
    }
}

#[test]
fn argument_parser_accepts_and_refuses_command_lines() {
    let known: [&str; 4] = ["--poll-milliseconds", "--marker", "--unit", "--tail-lines"];
    let argv: Vec<String> = vec![
        "--marker=exit=0".to_string(),
        "--poll-milliseconds".to_string(),
        "5000".to_string(),
        "--".to_string(),
        "--not-an-option".to_string(),
    ];
    let parsed: GateOptions = parse_gate_options(&argv, &known).expect("known options parse");
    assert_eq!(text_option(&parsed, "--marker", "fallback"), "exit=0");
    assert_eq!(
        number_option(&parsed, "--poll-milliseconds", 20_000).expect("number option parses"),
        5_000
    );
    assert_eq!(
        number_option(&parsed, "--tail-lines", 30).expect("fallback is used"),
        30
    );
    assert_eq!(parsed.positionals, vec!["--not-an-option".to_string()]);
    let unknown = parse_gate_options(&["--nope".to_string()], &known).expect_err("unknown refuses");
    assert!(unknown.message().contains("Unknown option '--nope'."));
    assert!(unknown.message().contains("--tail-lines"));
    let missing =
        parse_gate_options(&["--marker".to_string()], &known).expect_err("missing value refuses");
    assert!(
        missing
            .message()
            .contains("Option '--marker <value>' argument missing")
    );
    let ambiguous = parse_gate_options(
        &[
            "--marker".to_string(),
            "--poll-milliseconds".to_string(),
            "5".to_string(),
        ],
        &known,
    )
    .expect_err("dash-prefixed value refuses");
    assert!(ambiguous.message().contains("argument is ambiguous"));
    let repeated = parse_gate_options(
        &[
            "--marker".to_string(),
            "a".to_string(),
            "--marker=b".to_string(),
        ],
        &known,
    )
    .expect_err("repeated option refuses");
    assert_eq!(
        repeated.message(),
        "--marker is given twice, so which of the two values names the gate is unknown."
    );
    assert_eq!(
        repeated_flags(
            &[
                "--marker".to_string(),
                "a".to_string(),
                "--".to_string(),
                "--marker".to_string(),
            ],
            &known
        ),
        Vec::<String>::new()
    );
    let dash = parse_gate_options(&["-".to_string()], &known).expect("single dash is positional");
    assert_eq!(dash.positionals, vec!["-".to_string()]);
    assert!(is_whole_number_text("3600"));
    assert!(!is_whole_number_text(""));
    assert!(!is_whole_number_text("1.5"));
    assert!(!is_whole_number_text("-1"));
    assert_eq!(
        whole_number("3600", "the deadline").expect("whole number"),
        3600
    );
    let bad_deadline =
        whole_number("an hour", "the deadline in seconds").expect_err("non-number refuses");
    assert_eq!(
        bad_deadline.message(),
        "the deadline in seconds \"an hour\" is not a whole number from zero."
    );
    let bad_option =
        number_option(&parsed, "--poll-milliseconds", 20_000).expect("given poll is whole");
    assert_eq!(bad_option, 5_000);
    let invalid_argv: Vec<String> = vec!["--poll-milliseconds=many".to_string()];
    let invalid_options = parse_gate_options(&invalid_argv, &known).expect("option parses");
    let invalid_poll = number_option(&invalid_options, "--poll-milliseconds", 1)
        .expect_err("non-number option refuses");
    assert_eq!(
        invalid_poll.message(),
        "--poll-milliseconds \"many\" is not a whole number from zero."
    );
}

#[test]
fn check_answer_path_fixture_cases_match() {
    let fixture: Value = read_fixture("check-answer-paths.json");
    for case in fixture_cases(&fixture) {
        let name: &str = case["name"].as_str().expect("case name");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let function_name: &str = input["name"].as_str().expect("function name");
        let expected_error = expected.get("kind").and_then(Value::as_str) == Some("refused");
        match function_name {
            "answersDirectoryOf" => {
                let got: String =
                    answers_directory_of(input["input"]["logPath"].as_str().expect("log path"));
                assert_eq!(
                    got,
                    expected["result"].as_str().expect("result"),
                    "fixture {name}"
                );
            }
            "checksLogPathOf" => {
                let got: String =
                    checks_log_path_of(input["input"]["logPath"].as_str().expect("log path"));
                assert_eq!(
                    got,
                    expected["result"].as_str().expect("result"),
                    "fixture {name}"
                );
            }
            "checksUnitNameOf" => {
                let got: String =
                    checks_unit_name_of(input["input"]["gateUnit"].as_str().expect("gate unit"));
                assert_eq!(
                    got,
                    expected["result"].as_str().expect("result"),
                    "fixture {name}"
                );
            }
            "answerFileNameOf" => {
                let got: String =
                    answer_file_name_of(input["input"]["label"].as_str().expect("label"));
                assert_eq!(
                    got,
                    expected["result"].as_str().expect("result"),
                    "fixture {name}"
                );
            }
            "namedChecks" => {
                let tasks: Vec<String> = strings(&input["input"]["tasks"]);
                let got = named_checks(tasks.as_slice());
                match got {
                    Ok(checks) => {
                        let actual: Value = Value::Array(
                            checks
                                .into_iter()
                                .map(|check| {
                                    return object_value(vec![
                                        ("task", text_value(check.task.as_str())),
                                        ("label", text_value(check.label.as_str())),
                                    ]);
                                })
                                .collect(),
                        );
                        assert_eq!(actual, expected["result"], "fixture {name}");
                    }
                    Err(error) => {
                        assert_eq!(
                            error.name(),
                            expected["errorName"].as_str().expect("error name"),
                            "fixture {name}"
                        );
                        assert_eq!(
                            error.message(),
                            expected["message"].as_str().expect("message expectation"),
                            "fixture {name}"
                        );
                    }
                }
            }
            "scopeLabelOfTask" => {
                let task: &str = input["input"]["task"].as_str().expect("task input");
                match scope_label_of_task(task) {
                    Ok(label) => {
                        assert!(!expected_error, "fixture {name} expected a refusal");
                        assert_eq!(
                            label,
                            expected["result"].as_str().expect("result"),
                            "fixture {name}"
                        );
                    }
                    Err(error) => {
                        assert_eq!(
                            error.name(),
                            expected["errorName"].as_str().expect("error name"),
                            "fixture {name}"
                        );
                        assert_eq!(
                            error.message(),
                            expected["message"].as_str().expect("message expectation"),
                            "fixture {name}"
                        );
                    }
                }
            }
            _other => {
                panic!("unknown path fixture function {function_name}");
            }
        }
    }
}
