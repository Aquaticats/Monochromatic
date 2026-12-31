use monochromatic_empty_home as _;

pub mod commit_helper_fixture_runner;

use commit_helper_fixture_runner::{
    FIXTURE_COMMAND_CEILING,
    ProgramOutcome,
    ProgramRequest,
    assert_result_matches,
    behavior_fixture,
    fresh_scratch,
    prepare_environment_root,
    read_markers,
    read_text_optional,
    scripted_editor_binary,
    string_list,
    wait_for_path,
};
use git_policy_cli_e2e::commit_helper_editor_that_marks_two_points::run_scripted_editor_with_clock;
use git_policy_cli_e2e::commit_helper_program_environment::HelperEnvironment;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use serde_json::Value;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::mpsc;
use std::sync::{
    Arc,
    atomic::{
        AtomicBool,
        Ordering,
    },
};
use std::time::Duration;

fn prepare_scripted_case(
    fixture: &Value
) -> (
    tempfile::TempDir,
    PathBuf,
    PathBuf,
    PathBuf,
    PathBuf,
    Vec<String>,
) {
    let name: &str = fixture["name"].as_str().expect("case name");
    let scratch = fresh_scratch("commit-helper-scripted-");
    let root: PathBuf = prepare_environment_root(scratch.path());
    let case_root: PathBuf = root.join("scripted-editor-cases").join(name);
    let markers: PathBuf = case_root.join("markers");
    let work: PathBuf = case_root.join("work");
    fs::create_dir_all(&markers).expect("markers directory is made");
    fs::create_dir_all(&work).expect("work directory is made");
    let arguments: Vec<String> = string_list(&fixture["args"]);
    if arguments.first().map(String::as_str) == Some("COMMIT_EDITMSG") {
        let initial: &str = fixture["initialMessage"]
            .as_str()
            .expect("captured initial message");
        fs::write(work.join("COMMIT_EDITMSG"), initial).expect("initial message is written");
    }
    if let Value::Object(expected_markers) = &fixture["markers"] {
        for marker_name in expected_markers.keys() {
            if marker_name.ends_with(".hold") {
                fs::write(markers.join(marker_name), "").expect("the hold file is written");
            }
        }
    }
    return (scratch, root, markers, work, case_root, arguments);
}

fn environment_for(
    case: &Value,
    markers: &Path,
    work: &Path,
) -> HelperEnvironment {
    let env: &Value = &case["env"];
    let text = |name: &str| -> Option<String> {
        return match env.as_object().and_then(|map| return map.get(name)) {
            Some(Value::String(value)) => Some(value.clone()),
            _ => None,
        };
    };
    let token: Option<String> = if env
        .as_object()
        .and_then(|map| return map.get("E2E_TOKEN"))
        .is_some()
    {
        text("E2E_TOKEN")
    } else {
        Some("tok".to_owned())
    };
    return HelperEnvironment {
        token,
        marker_directory: Some(markers.to_path_buf()),
        log_directory: None,
        index_file: None,
        work_tree: None,
        hook_mode: None,
        editor_trailer: text("E2E_EDITOR_TRAILER"),
        editor_max_milliseconds: None,
        current_directory: work.to_path_buf(),
    };
}

#[test]
fn scripted_editor_cases_match_captured_behavior() {
    let root_fixture: Value = behavior_fixture();
    let cases: &Vec<Value> = root_fixture["scriptedEditorProgram"]["cases"]
        .as_array()
        .expect("scripted editor cases");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name");
        let (_scratch, root, markers, work, _case_root, arguments) = prepare_scripted_case(case);
        let timeout_case: bool =
            name == "editor-open-barrier-timeout" || name == "editor-written-barrier-timeout";
        let async_case: bool = name == "holds-at-editor-open" || name == "holds-at-editor-written";
        let outcome: ProgramOutcome = if timeout_case {
            let environment = environment_for(case, &markers, &work);
            let mut now_calls: u64 = 0;
            let mut now = || {
                now_calls += 1;
                return now_calls * 1_000_000;
            };
            let mut sleep = |_: Duration| panic!("the timeout must end before sleeping");
            let message_file: Option<PathBuf> = arguments.first().map(PathBuf::from);
            let mut stderr_text = String::new();
            let error = run_scripted_editor_with_clock(
                message_file.as_deref(),
                &environment,
                &mut now,
                &mut sleep,
            )
            .expect_err("the injected clock reaches the deadline");
            stderr_text.push_str(&format!("{error}\n"));
            let expected_exit: i64 = case["result"]["exitCode"]
                .as_i64()
                .expect("captured timeout exit");
            assert_eq!(expected_exit, 1);
            assert_eq!(
                stderr_text,
                case["result"]["stderr"]
                    .as_str()
                    .expect("captured timeout stderr")
            );
            ProgramOutcome {
                exit_code: 1,
                stdout: String::new(),
                stderr: stderr_text,
            }
        } else {
            let request = ProgramRequest {
                program: scripted_editor_binary(),
                arguments: arguments.clone(),
                working_directory: work.clone(),
                environment_root: root.clone(),
                marker_directory: markers.clone(),
                log_directory: root.join("logs"),
                defaults: vec![("E2E_TOKEN".to_owned(), "tok".to_owned())],
                overrides: case["env"].clone(),
            };
            if async_case {
                let point: &str = if name == "holds-at-editor-open" {
                    "editor-open"
                } else {
                    "editor-written"
                };
                let marker_path: PathBuf = markers.join(format!("tok.{point}"));
                let release_path: PathBuf = markers.join(format!("tok.{point}.release"));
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
                assert_eq!(
                    read_markers(&markers),
                    case["markersWhileHeld"],
                    "case {name} held markers"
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
                request.run().expect("the scripted editor binary runs")
            }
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
                "nonexistent-message-file" => {
                    assert!(outcome.stderr.to_ascii_lowercase().contains("no such file"))
                }
                other => panic!("unexpected rejected scripted case {other}"),
            }
        }
    }
}
