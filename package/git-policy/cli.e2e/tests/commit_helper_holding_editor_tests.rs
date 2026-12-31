use monochromatic_empty_home as _;

pub mod commit_helper_fixture_runner;

use commit_helper_fixture_runner::{
    FIXTURE_COMMAND_CEILING,
    ProgramOutcome,
    ProgramRequest,
    assert_result_matches,
    behavior_fixture,
    fresh_scratch,
    holding_editor_binary,
    prepare_environment_root,
    read_markers,
    read_text_optional,
    string_list,
    wait_for_path,
};
use git_policy_cli_e2e::commit_helper_editor_that_holds_until_released::run_holding_editor_with_clock;
use git_policy_cli_e2e::commit_helper_program_environment::HelperEnvironment;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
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
fn holding_editor_cases_match_captured_behavior() {
    let root_fixture: Value = behavior_fixture();
    let cases: &Vec<Value> = root_fixture["holdingEditorProgram"]["cases"]
        .as_array()
        .expect("holding editor cases");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let scratch = fresh_scratch("commit-helper-holding-");
        let root: PathBuf = prepare_environment_root(scratch.path());
        let case_root: PathBuf = root.join("holding-editor-cases").join(name);
        let markers: PathBuf = case_root.join("markers");
        let work: PathBuf = case_root.join("work");
        fs::create_dir_all(&markers).expect("markers directory is made");
        fs::create_dir_all(&work).expect("work directory is made");
        let arguments: Vec<String> = string_list(&case["args"]);
        if arguments.first().map(String::as_str) == Some("COMMIT_EDITMSG") {
            fs::write(work.join("COMMIT_EDITMSG"), "old message\n")
                .expect("initial message is written");
        }
        if let Value::Object(expected_markers) = &case["markers"] {
            for marker_name in expected_markers.keys() {
                if marker_name.ends_with(".release") && name != "waits-until-release" {
                    fs::write(markers.join(marker_name), "")
                        .expect("the present release is written");
                }
            }
        }
        let request = ProgramRequest {
            program: holding_editor_binary(),
            arguments: arguments.clone(),
            working_directory: work.clone(),
            environment_root: root.clone(),
            marker_directory: markers.clone(),
            log_directory: root.join("logs"),
            defaults: vec![
                ("E2E_TOKEN".to_owned(), "tok".to_owned()),
                ("E2E_EDITOR_MAX_MS".to_owned(), "0".to_owned()),
            ],
            overrides: case["env"].clone(),
        };
        let outcome: ProgramOutcome = if name == "injected-clock-deadline-still-writes-message" {
            let environment = HelperEnvironment {
                token: Some("tok".to_owned()),
                marker_directory: Some(markers.clone()),
                log_directory: None,
                index_file: None,
                work_tree: None,
                hook_mode: None,
                editor_trailer: None,
                editor_max_milliseconds: Some("60000".to_owned()),
                current_directory: work.clone(),
            };
            let mut now_calls: u64 = 0;
            let mut now = || {
                now_calls += 1;
                return now_calls * 1_000_000;
            };
            let mut sleep = |_: Duration| panic!("the injected deadline ends the wait");
            run_holding_editor_with_clock(
                Some(std::path::Path::new("COMMIT_EDITMSG")),
                &environment,
                &mut now,
                &mut sleep,
            )
            .expect("the injected clock ends the wait and writes the message");
            ProgramOutcome {
                exit_code: 0,
                stdout: String::new(),
                stderr: String::new(),
            }
        } else if name == "waits-until-release" {
            let marker_path: PathBuf = markers.join("tok.editor");
            let release_path: PathBuf = markers.join("tok.editor.release");
            let mut command = request.command();
            let finished: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
            let finished_in_thread = Arc::clone(&finished);
            let (sender, receiver) = mpsc::channel();
            let handle = std::thread::spawn(move || {
                let result = output_of_within_bound(&mut command, FIXTURE_COMMAND_CEILING);
                finished_in_thread.store(true, Ordering::SeqCst);
                let _ = sender.send(result);
            });
            assert!(wait_for_path(&marker_path, Duration::from_secs(10)));
            std::thread::sleep(Duration::from_millis(50));
            assert!(
                !finished.load(Ordering::SeqCst),
                "the editor still waits before release"
            );
            let held_message: String =
                read_text_optional(&work.join("COMMIT_EDITMSG")).expect("held message exists");
            assert_eq!(
                held_message,
                case["commitMessageWhileHeld"]
                    .as_str()
                    .expect("captured held message")
            );
            fs::write(&release_path, "").expect("the release file is written");
            let output = receiver
                .recv_timeout(Duration::from_secs(10))
                .expect("the released editor finishes")
                .expect("the editor query starts");
            handle.join().expect("the editor thread joins");
            assert_eq!(case["stillRunningBeforeRelease"], true);
            ProgramOutcome {
                exit_code: output.status.code().unwrap_or(-1),
                stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
                stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
            }
        } else {
            request.run().expect("the holding editor binary runs")
        };
        assert_result_matches(&case["result"], &outcome, &root);
        assert_eq!(
            read_markers(&markers),
            case["markers"],
            "case {name} markers"
        );
        if let Some(expected_message) = case["commitMessage"].as_str() {
            let message_name: &str = arguments
                .first()
                .expect("a captured message case names the file");
            let actual: String =
                read_text_optional(&work.join(message_name)).expect("the message file exists");
            assert_eq!(actual, expected_message, "case {name} message");
        }
        if matches!(&case["result"]["stderr"], Value::Object(_)) {
            match name {
                "missing-marker-directory-env" => {
                    assert!(outcome.stderr.contains("E2E_MARKER_DIR"))
                }
                "missing-message-file-argument" => {
                    assert!(outcome.stderr.to_ascii_lowercase().contains("message file"))
                }
                other => panic!("unexpected rejected holding editorial case {other}"),
            }
        }
    }
}
