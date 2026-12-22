pub mod commit_helper_fixture_runner;

use commit_helper_fixture_runner::{
    ProgramRequest,
    assert_common_fields,
    behavior_fixture,
    fresh_scratch,
    hook_binary,
    hook_log_lines,
    log_file_names,
    prepare_environment_root,
    read_markers,
    read_text_optional,
    string_list,
    wait_for_path,
};
use git_policy_cli_e2e::commit_helper_program_environment::HelperEnvironment;
use git_policy_cli_e2e::commit_helper_hook_that_records_and_can_hold::{
    COMMIT_MESSAGE_TRAILER,
    HookInvocation,
    run_hook_with_clock,
};
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use std::sync::mpsc;
use std::sync::{
    Arc,
    atomic::{
        AtomicBool,
        Ordering,
    },
};
use std::time::Duration;

#[test]
fn hook_program_cases_match_captured_behavior() {
    let root_fixture: Value = behavior_fixture();
    let cases: &Vec<Value> = root_fixture["hookProgram"]["cases"]
        .as_array()
        .expect("hook cases");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let scratch = fresh_scratch("commit-helper-hook-");
        let root: PathBuf = prepare_environment_root(scratch.path());
        let case_root: PathBuf = root.join("hook-cases").join(name);
        let markers: PathBuf = case_root.join("markers");
        let logs: PathBuf = case_root.join("logs");
        let work: PathBuf = case_root.join("work");
        fs::create_dir_all(&markers).expect("markers directory is made");
        fs::create_dir_all(&logs).expect("logs directory is made");
        fs::create_dir_all(&work).expect("work directory is made");
        let arguments: Vec<String> = string_list(&case["args"]);
        if arguments.first().map(String::as_str) == Some("commit-msg")
            && arguments.get(1).map(String::as_str) == Some("COMMIT_EDITMSG")
        {
            let expected_message: &str = case["commitMessage"]
                .as_str()
                .expect("commit-msg capture has expected message");
            let initial: &str = expected_message
                .strip_suffix(COMMIT_MESSAGE_TRAILER)
                .expect("expected message ends with the hook trailer");
            fs::write(work.join("COMMIT_EDITMSG"), initial)
                .expect("initial message is written");
        }
        if let Value::Object(expected_markers) = &case["markers"] {
            for marker_name in expected_markers.keys() {
                if (name != "hold-waits-until-release")
                    && (marker_name.ends_with(".hold") || marker_name.ends_with(".release"))
                {
                    fs::write(markers.join(marker_name), "")
                        .expect("a configured hold or release is written");
                }
                else if name == "hold-waits-until-release" && marker_name.ends_with(".hold") {
                    fs::write(markers.join(marker_name), "")
                        .expect("the hold is written");
                }
            }
        }
        if name == "hold-barrier-timeout" {
            let environment = HelperEnvironment {
                token: Some("tok".to_owned()),
                marker_directory: Some(markers.clone()),
                log_directory: Some(logs.clone()),
                index_file: None,
                work_tree: None,
                hook_mode: None,
                editor_trailer: None,
                editor_max_milliseconds: None,
                current_directory: work.clone(),
            };
            let mut now_calls: u64 = 0;
            let mut now = || {
                now_calls += 1;
                return now_calls * 1_000_000;
            };
            let mut sleep = |_: Duration| panic!("the timeout must end before sleeping");
            let invocation = HookInvocation {
                event: "pre-commit".to_owned(),
                arguments: Vec::new(),
            };
            let mut stderr: Vec<u8> = Vec::new();
            let error = run_hook_with_clock(
                &invocation,
                &environment,
                &mut now,
                &mut sleep,
                &mut stderr,
            )
            .expect_err("the injected clock reaches the deadline");
            let expected_error: &str = case["result"]["stderr"]
                .as_str()
                .expect("timeout stderr is captured");
            assert_eq!(
                format!("{error}\n"),
                expected_error,
                "timeout diagnostic"
            );
            assert_eq!(
                read_markers(&markers),
                case["markers"],
                "timeout markers"
            );
            assert_eq!(
                hook_log_lines(&logs, &root),
                string_list(&case["hookLog"]),
                "timeout hook log"
            );
            assert_eq!(
                log_file_names(&logs),
                string_list(&case["logFiles"]),
                "timeout log files"
            );
            assert_eq!(case["result"]["exitCode"], 1);
            continue;
        }
        let request = ProgramRequest {
            program: hook_binary(),
            arguments: arguments.clone(),
            working_directory: work.clone(),
            environment_root: root.clone(),
            marker_directory: markers.clone(),
            log_directory: logs.clone(),
            defaults: vec![("E2E_TOKEN".to_owned(), "tok".to_owned())],
            overrides: case["env"].clone(),
        };
        if name == "hold-waits-until-release" {
            let marker_path: PathBuf = markers.join("tok.pre-commit");
            let release_path: PathBuf = markers.join("tok.pre-commit.release");
            let mut command = request.command();
            let finished: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
            let finished_in_thread = Arc::clone(&finished);
            let (sender, receiver) = mpsc::channel();
            let handle = std::thread::spawn(move || {
                let result = monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound(
                    &mut command,
                    Duration::from_secs(30),
                );
                finished_in_thread.store(true, Ordering::SeqCst);
                let _ = sender.send(result);
            });
            assert!(wait_for_path(&marker_path, Duration::from_secs(10)));
            std::thread::sleep(Duration::from_millis(50));
            assert!(!finished.load(Ordering::SeqCst), "the hook still waits before release");
            assert!(!release_path.exists(), "no release exists before the test writes it");
            fs::write(&release_path, "").expect("the release file is written");
            let output = receiver
                .recv_timeout(Duration::from_secs(10))
                .expect("the released hook finishes")
                .expect("the hook query starts");
            handle.join().expect("the hook thread joins");
            assert_eq!(case["stillRunningBeforeRelease"], true);
            assert_eq!(case["releasePresent"], false);
            let outcome = commit_helper_fixture_runner::ProgramOutcome {
                exit_code: output.status.code().unwrap_or(-1),
                stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
                stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
            };
            assert_common_fields(case, &outcome, &root, &markers, &logs);
            continue;
        }
        let outcome = request.run().expect("the hook binary runs");
        assert_common_fields(case, &outcome, &root, &markers, &logs);
        if let Some(expected_message) = case["commitMessage"].as_str() {
            let message_name: &str = arguments
                .get(1)
                .expect("a commit-msg case names the message file");
            let actual: String = read_text_optional(&work.join(message_name))
                .expect("the commit-msg message file exists");
            assert_eq!(actual, expected_message, "case {name} message");
        }
        if let Value::Object(_) = &case["result"]["stderr"] {
            let lower: String = outcome.stderr.to_ascii_lowercase();
            match name {
                "missing-log-directory-env" => assert!(outcome.stderr.contains("E2E_LOG_DIR")),
                "missing-marker-directory-env" => assert!(outcome.stderr.contains("E2E_MARKER_DIR")),
                "commit-msg-missing-path-argument" => assert!(lower.contains("message file")),
                other => panic!("unexpected rejected hook case {other}"),
            }
        }
    }
}
