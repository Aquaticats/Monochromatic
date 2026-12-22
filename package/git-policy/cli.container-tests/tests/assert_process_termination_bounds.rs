//! Behavior controls for the process termination bounds asserted by
//! `package/git-policy/cli/bin/native-verification-process.unit.test.ts`.

mod assert_process_termination_bounds_support;

use assert_process_termination_bounds_support::EscapedChild;
use assert_process_termination_bounds_support::fixture_args;
use assert_process_termination_bounds_support::fixture_case;
use assert_process_termination_bounds_support::inherited_environment_with;
use assert_process_termination_bounds_support::load_fixture;
use assert_process_termination_bounds_support::node_program;
use assert_process_termination_bounds_support::normalize_node_message;
use assert_process_termination_bounds_support::process_group_of;
use assert_process_termination_bounds_support::scratch_dir;
use git_policy_cli_container_tests::base_image_command_process::CommandRequest;
use git_policy_cli_container_tests::base_image_command_process::PODMAN_BUILD_TEMP_DIRECTORY;
use git_policy_cli_container_tests::base_image_command_process::TMPDIR_VARIABLE;
use git_policy_cli_container_tests::base_image_command_process::process_environment_with;
use git_policy_cli_container_tests::base_image_command_process::run_command;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::time::Duration;
use std::time::Instant;

/// The deadline refusal names the error and step and ends within the elapsed bound.
#[test]
fn deadline_stop_bounds_elapsed_and_names_the_error_and_step() {
    let fixture: Value = load_fixture();
    let case: &Value = fixture_case(&fixture, "deadline-stop-elapsed-and-error");
    let node: PathBuf = node_program();
    let node_text: String = node.to_string_lossy().into_owned();
    let arguments: Vec<String> = fixture_args(case);
    let deadline_milliseconds: u64 = case["deadlineMilliseconds"]
        .as_u64()
        .expect("deadline milliseconds");
    let request = CommandRequest {
        program: node_text.as_str(),
        args: arguments.as_slice(),
        capture: case["capture"].as_bool().expect("capture flag"),
        allow_failure: case["allowFailure"].as_bool().expect("allowFailure flag"),
        environment: None,
        deadline: Some(Duration::from_millis(deadline_milliseconds)),
    };
    let started: Instant = Instant::now();
    let error = run_command(&request).expect_err("a held command ends at its deadline");
    let elapsed: Duration = started.elapsed();
    let expected: &Value = &case["expected"];
    assert_eq!(
        error.name(),
        expected["name"].as_str().expect("expected error name"),
        "deadline error class"
    );
    assert!(error.was_stopped_at_deadline(), "deadline flag is set");
    assert_eq!(
        normalize_node_message(node.as_path(), error.message()),
        expected["message"]
            .as_str()
            .expect("expected deadline sentence"),
        "deadline error sentence"
    );
    let max_elapsed_milliseconds: u64 = expected["maxElapsedMilliseconds"]
        .as_u64()
        .expect("elapsed bound");
    assert!(
        elapsed < Duration::from_millis(max_elapsed_milliseconds),
        "held command ended in {elapsed:?}, which is not under {max_elapsed_milliseconds} ms"
    );
}

/// Process group leadership follows the deadline for both capture modes.
#[test]
fn process_group_membership_follows_deadline_for_each_capture_mode() {
    let fixture: Value = load_fixture();
    let case: &Value = fixture_case(&fixture, "process-group-matrix");
    let node: PathBuf = node_program();
    let node_text: String = node.to_string_lossy().into_owned();
    let script: &str = fixture["processGroupReporterScript"]
        .as_str()
        .expect("process group reporter script");
    let deadline_milliseconds: u64 = case["deadlineMilliseconds"]
        .as_u64()
        .expect("group case deadline");
    let caller_group: u32 = process_group_of(std::process::id());
    let scratch = scratch_dir("process-groups-");
    let rows: &Vec<Value> = case["expected"].as_array().expect("group expectation rows");
    for row in rows {
        let capture: bool = row["capture"].as_bool().expect("row capture flag");
        let has_deadline: bool = row["deadline"].as_bool().expect("row deadline flag");
        let group_file: PathBuf = scratch
            .path()
            .join(format!("group-{capture}-{has_deadline}.txt"));
        let group_file_text: String = group_file.to_string_lossy().into_owned();
        let environment: BTreeMap<String, String> =
            inherited_environment_with("PROCESS_GROUP_FILE", group_file_text.as_str());
        let arguments: Vec<String> = vec![String::from("--eval"), script.to_owned()];
        let request = CommandRequest {
            program: node_text.as_str(),
            args: arguments.as_slice(),
            capture,
            allow_failure: false,
            environment: Some(&environment),
            deadline: match has_deadline {
                true => Some(Duration::from_millis(deadline_milliseconds)),
                false => None,
            },
        };
        let outcome = run_command(&request).expect("process group reporter succeeds");
        assert_eq!(
            outcome.status,
            Some(0),
            "capture {capture} deadline {has_deadline} status"
        );
        let reported: String =
            std::fs::read_to_string(group_file.as_path()).expect("group record is readable");
        let parts: Vec<&str> = reported.trim().split(' ').collect();
        let own: u32 = parts[0].parse::<u32>().expect("owned process number");
        let group: u32 = parts[1].parse::<u32>().expect("group process number");
        let leads_own_group: bool = group == own;
        let shares_caller_group: bool = group == caller_group;
        assert_eq!(
            leads_own_group,
            row["leadsOwnGroup"].as_bool().expect("expected leadership"),
            "capture {capture} deadline {has_deadline} own group"
        );
        assert_eq!(
            shares_caller_group,
            row["sharesCallerGroup"]
                .as_bool()
                .expect("expected caller group sharing"),
            "capture {capture} deadline {has_deadline} caller group"
        );
    }
}

/// A command that answers inside its deadline keeps its captured standard output.
#[test]
fn deadline_allows_successful_captured_output() {
    let fixture: Value = load_fixture();
    let case: &Value = fixture_case(&fixture, "deadline-success-captured");
    let node: PathBuf = node_program();
    let node_text: String = node.to_string_lossy().into_owned();
    let arguments: Vec<String> = fixture_args(case);
    let deadline_milliseconds: u64 = case["deadlineMilliseconds"]
        .as_u64()
        .expect("deadline milliseconds");
    let request = CommandRequest {
        program: node_text.as_str(),
        args: arguments.as_slice(),
        capture: case["capture"].as_bool().expect("capture flag"),
        allow_failure: case["allowFailure"].as_bool().expect("allowFailure flag"),
        environment: None,
        deadline: Some(Duration::from_millis(deadline_milliseconds)),
    };
    let outcome = run_command(&request).expect("a command inside its deadline answers");
    let expected: &Value = &case["expected"];
    assert_eq!(
        outcome.status,
        Some(expected["status"].as_i64().expect("expected status") as i32),
        "captured status"
    );
    assert_eq!(outcome.signal, None, "captured signal is absent");
    assert_eq!(
        outcome.stdout,
        expected["stdout"].as_str().expect("expected stdout"),
        "captured stdout"
    );
    assert_eq!(
        outcome.stderr,
        expected["stderr"].as_str().expect("expected stderr"),
        "captured stderr"
    );
}

/// A command inside its deadline keeps captured nonzero status and stderr for the caller.
#[test]
fn deadline_keeps_nonzero_captured_status_and_stderr() {
    let fixture: Value = load_fixture();
    let case: &Value = fixture_case(&fixture, "deadline-nonzero-allowed");
    let node: PathBuf = node_program();
    let node_text: String = node.to_string_lossy().into_owned();
    let arguments: Vec<String> = fixture_args(case);
    let deadline_milliseconds: u64 = case["deadlineMilliseconds"]
        .as_u64()
        .expect("deadline milliseconds");
    let request = CommandRequest {
        program: node_text.as_str(),
        args: arguments.as_slice(),
        capture: case["capture"].as_bool().expect("capture flag"),
        allow_failure: case["allowFailure"].as_bool().expect("allowFailure flag"),
        environment: None,
        deadline: Some(Duration::from_millis(deadline_milliseconds)),
    };
    let outcome = run_command(&request).expect("allowed nonzero status is returned");
    let expected: &Value = &case["expected"];
    assert_eq!(
        outcome.status,
        Some(expected["status"].as_i64().expect("expected status") as i32),
        "captured nonzero status"
    );
    assert_eq!(outcome.signal, None, "captured signal is absent");
    assert_eq!(
        outcome.stdout,
        expected["stdout"].as_str().expect("expected stdout"),
        "captured stdout"
    );
    assert_eq!(
        outcome.stderr,
        expected["stderr"].as_str().expect("expected stderr"),
        "captured stderr"
    );
}

/// A detached child that holds the command output escapes the stop and the caller still returns.
#[test]
fn detached_output_holder_releases_caller_within_bound() {
    let fixture: Value = load_fixture();
    let case: &Value = fixture_case(&fixture, "detached-output-holder-releases-caller");
    let node: PathBuf = node_program();
    let node_text: String = node.to_string_lossy().into_owned();
    let escaped_script: &str = fixture["escapedChildScript"]
        .as_str()
        .expect("escaped child script");
    let arguments: Vec<String> = fixture_args(case)
        .into_iter()
        .map(|argument| match argument.as_str() {
            "@ESCAPED_CHILD_SCRIPT@" => return escaped_script.to_owned(),
            _ => return argument,
        })
        .collect();
    let scratch = scratch_dir("detached-output-holder-");
    let pid_file: PathBuf = scratch.path().join("escaped.pid");
    let pid_text: String = pid_file.to_string_lossy().into_owned();
    let mut escaped: EscapedChild = EscapedChild::new(pid_file.clone());
    let environment: BTreeMap<String, String> =
        inherited_environment_with("ESCAPED_PID_FILE", pid_text.as_str());
    let deadline_milliseconds: u64 = case["deadlineMilliseconds"]
        .as_u64()
        .expect("deadline milliseconds");
    let request = CommandRequest {
        program: node_text.as_str(),
        args: arguments.as_slice(),
        capture: case["capture"].as_bool().expect("capture flag"),
        allow_failure: case["allowFailure"].as_bool().expect("allowFailure flag"),
        environment: Some(&environment),
        deadline: Some(Duration::from_millis(deadline_milliseconds)),
    };
    let started: Instant = Instant::now();
    let error = run_command(&request).expect_err("the deadline stops the command leader");
    let elapsed: Duration = started.elapsed();
    let expected: &Value = &case["expected"];
    assert_eq!(
        error.name(),
        expected["name"].as_str().expect("expected error name"),
        "detached holder error class"
    );
    assert!(error.was_stopped_at_deadline(), "deadline flag is set");
    assert_eq!(
        normalize_node_message(node.as_path(), error.message()),
        expected["message"]
            .as_str()
            .expect("expected deadline sentence"),
        "detached holder error sentence"
    );
    let max_elapsed_milliseconds: u64 = expected["maxElapsedMilliseconds"]
        .as_u64()
        .expect("elapsed bound");
    assert!(
        elapsed < Duration::from_millis(max_elapsed_milliseconds),
        "detached holder released the caller in {elapsed:?}, which is not under {max_elapsed_milliseconds} ms"
    );
    let escaped_pid: u32 = escaped.read_pid();
    assert!(
        EscapedChild::is_running(escaped_pid),
        "detached child {escaped_pid} still holds the output after the stop"
    );
    escaped.end();
    assert!(
        !EscapedChild::is_running(escaped_pid),
        "detached child {escaped_pid} ended after this control killed it"
    );
}

/// The build environment sets TMPDIR to shared memory and keeps every other variable.
#[test]
fn process_environment_with_sets_tmpdir_and_keeps_other_variables() {
    let fixture: Value = load_fixture();
    let case: &Value = fixture_case(&fixture, "build-environment-keeps-other-variables");
    let expected: &Value = &case["expected"];
    let expected_tmpdir: &str = expected["tmpdir"].as_str().expect("expected tmpdir");
    assert_eq!(
        expected_tmpdir, PODMAN_BUILD_TEMP_DIRECTORY,
        "fixture tmpdir"
    );
    let resolved: BTreeMap<String, String> =
        process_environment_with(TMPDIR_VARIABLE, PODMAN_BUILD_TEMP_DIRECTORY);
    assert_eq!(
        resolved.get(TMPDIR_VARIABLE).map(String::as_str),
        Some(expected_tmpdir),
        "resolved TMPDIR"
    );
    let preserved_names: &Vec<Value> = case["preservedVariables"]
        .as_array()
        .expect("preserved variable names");
    for value in preserved_names {
        let name: &str = value.as_str().expect("preserved variable name");
        let inherited: String =
            std::env::var(name).expect("the control environment carries the preserved variable");
        assert!(
            resolved.get(name).map(String::as_str) == Some(inherited.as_str()),
            "variable {name} survives alongside TMPDIR"
        );
    }
    for (name, value) in std::env::vars() {
        if name == TMPDIR_VARIABLE {
            continue;
        }
        assert!(
            resolved.get(name.as_str()) == Some(&value),
            "environment variable {name} survives alongside TMPDIR"
        );
    }
}
