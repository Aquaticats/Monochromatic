//! Compare detached guest log commands against the captured cases.

use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_detached_log_files::discard_guest_log;
use git_policy_cli_container_tests::guest_script_detached_log_files::last_line_from_the_guest;
use git_policy_cli_container_tests::guest_script_detached_log_files::pull_guest_log;
use git_policy_cli_container_tests::guest_execution_program_runner::GuestHostCommandOutcome;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_step_ending::GuestHostCommandRequest;
use git_policy_cli_container_tests::guest_script_step_ending::GuestQuietCommandRequest;
use git_policy_cli_container_tests::guest_script_step_ending::GuestStepCommandRequest;
use serde_json::Value;
use std::cell::Cell;
use std::cell::RefCell;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

fn make_case_dir() -> tempfile::TempDir {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&parent).expect("target directory exists");
    let scratch = tempfile::tempdir_in(&parent).expect("scratch directory is created");
    fs::create_dir_all(scratch.path().join("logs")).expect("logs directory is created");
    return scratch;
}

fn answer_status(
    answers: &[Value],
    index: &Cell<usize>,
) -> i32 {
    let at: usize = index.get();
    let answer: &Value = answers.get(at).expect("scripted answer exists");
    index.set(at + 1);
    return crate::support::integer(answer, "status") as i32;
}

#[test]
fn last_line_cases_match_arguments_output_and_status_independence() {
    let fixture: Value = crate::support::load_fixture("guest-log-files.json");
    for test_case in crate::support::cases(&fixture) {
        if crate::support::field(test_case, "operation") != "lastLineFromTheGuest" {
            continue;
        }
        let name: &str = crate::support::field(test_case, "name");
        let scratch: tempfile::TempDir = make_case_dir();
        let case_dir: &Path = scratch.path();
        let input: Value = crate::support::materialize(&test_case["input"], case_dir);
        let expected: &Value = &test_case["expected"];
        let backend: GuestScriptBackendWords =
            crate::support::backend_from_value(&input["backend"]);
        let chosen: GuestChosen = crate::support::chosen_from_value(&input["chosen"]);
        let file: String = crate::support::field(&input, "file").to_owned();
        let answers: &Vec<Value> = input["answers"].as_array().expect("answers list");
        let calls: RefCell<Vec<Vec<String>>> = RefCell::new(Vec::new());
        let answer_index: Cell<usize> = Cell::new(0);
        let mut now = || return 0;
        let outcome: Result<String, GuestScriptRefusal> = last_line_from_the_guest(
            &chosen,
            file.as_str(),
            &backend,
            |request: &GuestHostCommandRequest| {
                assert_eq!(request.program, "mvm");
                calls.borrow_mut().push(request.args.clone());
                let at: usize = answer_index.get();
                let answer: &Value = answers.get(at).expect("scripted answer exists");
                answer_index.set(at + 1);
                return Ok(GuestHostCommandOutcome {
                    status: crate::support::integer(answer, "status") as i32,
                    stdout: answer["stdout"].as_str().unwrap_or("").to_owned(),
                    stderr: String::new(),
                    timed_out: false,
                    problem: None,
                });
            },
            &mut now,
        );
        crate::support::assert_string_result_normalized(outcome, &expected["outcome"], case_dir);
        let recorded = calls.into_inner();
        assert_eq!(
            crate::support::normalize(&crate::support::calls_value(&recorded), case_dir),
            expected["calls"],
            "{name} calls"
        );
    }
}

#[test]
fn pull_cases_match_arguments_copies_probes_and_refusals() {
    let fixture: Value = crate::support::load_fixture("guest-log-files.json");
    for test_case in crate::support::cases(&fixture) {
        if crate::support::field(test_case, "operation") != "pullGuestLog" {
            continue;
        }
        let name: &str = crate::support::field(test_case, "name");
        let scratch: tempfile::TempDir = make_case_dir();
        let case_dir: &Path = scratch.path();
        let input: Value = crate::support::materialize(&test_case["input"], case_dir);
        let expected: &Value = &test_case["expected"];
        let backend: GuestScriptBackendWords =
            crate::support::backend_from_value(&input["backend"]);
        let chosen: GuestChosen = crate::support::chosen_from_value(&input["chosen"]);
        let file: String = crate::support::field(&input, "file").to_owned();
        let log: String = crate::support::field(&input, "log").to_owned();
        let answers: &Vec<Value> = input["answers"].as_array().expect("answers list");
        let calls: RefCell<Vec<Vec<String>>> = RefCell::new(Vec::new());
        let answer_index: Cell<usize> = Cell::new(0);
        let outcome: Result<String, GuestScriptRefusal> = pull_guest_log(
            &chosen,
            file.as_str(),
            log.as_str(),
            &backend,
            |request: &GuestStepCommandRequest| {
                assert_eq!(request.program, "mvm");
                assert_eq!(request.log, log);
                calls.borrow_mut().push(request.argument_words.clone());
                let at: usize = answer_index.get();
                let answer: &Value = answers.get(at).expect("scripted pull answer");
                answer_index.set(at + 1);
                if let Some(copied) = answer.get("copy_to_last").and_then(Value::as_str) {
                    let target: &String = request
                        .argument_words
                        .last()
                        .expect("pull has a destination argument");
                    if let Some(parent) = Path::new(target).parent() {
                        fs::create_dir_all(parent).expect("pull destination folder exists");
                    }
                    fs::write(target, copied).expect("pulled log is written");
                }
                return Ok(crate::support::integer(answer, "status") as i32);
            },
            |request: &GuestQuietCommandRequest| {
                calls.borrow_mut().push(request.argument_words.clone());
                return Ok(answer_status(answers, &answer_index));
            },
        );
        crate::support::assert_string_result_normalized(outcome, &expected["outcome"], case_dir);
        let recorded = calls.into_inner();
        assert_eq!(
            crate::support::normalize(&crate::support::calls_value(&recorded), case_dir),
            expected["calls"],
            "{name} calls"
        );
    }
}

#[test]
fn discard_cases_match_arguments_and_refusals() {
    let fixture: Value = crate::support::load_fixture("guest-log-files.json");
    for test_case in crate::support::cases(&fixture) {
        if crate::support::field(test_case, "operation") != "discardGuestLog" {
            continue;
        }
        let name: &str = crate::support::field(test_case, "name");
        let scratch: tempfile::TempDir = make_case_dir();
        let case_dir: &Path = scratch.path();
        let input: Value = crate::support::materialize(&test_case["input"], case_dir);
        let expected: &Value = &test_case["expected"];
        let backend: GuestScriptBackendWords =
            crate::support::backend_from_value(&input["backend"]);
        let chosen: GuestChosen = crate::support::chosen_from_value(&input["chosen"]);
        let file: String = crate::support::field(&input, "file").to_owned();
        let answers: &Vec<Value> = input["answers"].as_array().expect("answers list");
        let calls: RefCell<Vec<Vec<String>>> = RefCell::new(Vec::new());
        let answer_index: Cell<usize> = Cell::new(0);
        let outcome: Result<(), GuestScriptRefusal> = discard_guest_log(
            &chosen,
            file.as_str(),
            &backend,
            |request: &GuestQuietCommandRequest| {
                calls.borrow_mut().push(request.argument_words.clone());
                return Ok(answer_status(answers, &answer_index));
            },
        );
        crate::support::assert_void_result_normalized(outcome, &expected["outcome"], case_dir);
        let recorded = calls.into_inner();
        assert_eq!(
            crate::support::normalize(&crate::support::calls_value(&recorded), case_dir),
            expected["calls"],
            "{name} calls"
        );
    }
}
