//! Compare detached guest script starts against the captured cases.

use git_policy_cli_container_tests::guest_script_backend_words::GuestScriptBackendWords;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_detached_start::start_detached_guest_script;
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_script_text::GuestNameCheck;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use git_policy_cli_container_tests::guest_script_shared_folder::ensure_the_guest_shared_folder;
use git_policy_cli_container_tests::guest_script_shared_folder::shared_folder_command_argument_words;
use git_policy_cli_container_tests::guest_script_step_ending::GuestQuietCommandRequest;
use git_policy_cli_container_tests::guest_script_step_ending::GuestStepCommandRequest;
use git_policy_cli_container_tests::guest_script_step_ending::run_required_step_command;
use serde_json::Value;
use std::cell::Cell;
use std::cell::RefCell;
use std::fs;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::path::PathBuf;

fn make_case_dir() -> tempfile::TempDir {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&parent).expect("target directory exists");
    let scratch = tempfile::tempdir_in(&parent).expect("scratch directory is created");
    fs::create_dir_all(scratch.path().join("logs")).expect("logs directory is created");
    return scratch;
}

fn name_check_from_text(text: &str) -> GuestNameCheck {
    return match text {
        "launcher" => GuestNameCheck::Launcher,
        "step" => GuestNameCheck::Step,
        "none" => GuestNameCheck::None,
        other => panic!("unknown name check {other}"),
    };
}

fn next_answer_status(
    answers: &[Value],
    index: &Cell<usize>,
) -> i32 {
    let at: usize = index.get();
    let answer: &Value = answers
        .get(at)
        .expect("scripted answer exists for this call");
    index.set(at + 1);
    return crate::support::integer(answer, "status") as i32;
}

#[test]
fn start_detached_cases_match_written_files_calls_and_refusals() {
    let fixture: Value = crate::support::load_fixture("detached-start.json");
    for test_case in crate::support::cases(&fixture) {
        let name: &str = crate::support::field(test_case, "name");
        let scratch: tempfile::TempDir = make_case_dir();
        let case_dir: &Path = scratch.path();
        let input: Value = crate::support::materialize(&test_case["input"], case_dir);
        let expected: &Value = &test_case["expected"];
        let backend: GuestScriptBackendWords =
            crate::support::backend_from_value(&input["backend"]);
        let chosen: GuestChosen = crate::support::chosen_from_value(&input["chosen"]);
        let script: String = crate::support::field(&input, "script").to_owned();
        let log: String = crate::support::field(&input, "log").to_owned();
        let timeout: i64 = crate::support::integer(&input, "timeoutMilliseconds");
        let name_check: GuestNameCheck =
            name_check_from_text(crate::support::field(&input, "nameCheck"));
        let answers: &Vec<Value> = input["answers"].as_array().expect("answers list");
        let answer_index: Cell<usize> = Cell::new(0);
        let mut prepared: PreparedGuests = PreparedGuests::new();
        let calls: RefCell<Vec<Vec<String>>> = RefCell::new(Vec::new());
        let outcome: Result<(), GuestScriptRefusal> = start_detached_guest_script(
            &chosen,
            script.as_str(),
            log.as_str(),
            timeout,
            name_check,
            &backend,
            |ensure_chosen: &GuestChosen, ensure_backend: &GuestScriptBackendWords| {
                return ensure_the_guest_shared_folder(
                    &mut prepared,
                    ensure_backend,
                    ensure_chosen.name.as_str(),
                    |command: &[String]| {
                        calls
                            .borrow_mut()
                            .push(shared_folder_command_argument_words(
                                ensure_backend,
                                ensure_chosen.name.as_str(),
                                command,
                            ));
                        return next_answer_status(answers, &answer_index);
                    },
                    || return String::new(),
                );
            },
            |request: &GuestStepCommandRequest| {
                calls.borrow_mut().push(request.argument_words.clone());
                let status: i32 = next_answer_status(answers, &answer_index);
                let log_path: String =
                    join_posix(&[request.log_directory.clone(), request.log.clone()]);
                if let Some(parent) = Path::new(&log_path).parent() {
                    fs::create_dir_all(parent).expect("step log folder exists");
                }
                let mut options = fs::OpenOptions::new();
                options.write(true).create(true).truncate(true).mode(0o600);
                let file = options.open(&log_path).expect("step log is opened");
                drop(file);
                return run_required_step_command(
                    request.log_directory.as_str(),
                    request.program.as_str(),
                    &request.argument_words,
                    request.log.as_str(),
                    request.timeout_milliseconds,
                    |_nested| return Ok(status),
                );
            },
            |request: &GuestQuietCommandRequest| {
                calls.borrow_mut().push(request.argument_words.clone());
                return Ok(next_answer_status(answers, &answer_index));
            },
        );
        crate::support::assert_void_result_normalized(outcome, &expected["outcome"], case_dir);
        assert_eq!(
            crate::support::normalize(&crate::support::calls_value(&calls.into_inner()), case_dir),
            expected["calls"],
            "{name} calls"
        );
        assert_eq!(
            crate::support::list_script_files(case_dir),
            expected["files"],
            "{name} files"
        );
    }
}
