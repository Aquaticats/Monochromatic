//! Captured TypeScript cases for the forced-act driver and its pure helpers.
//!
//! What:
//!  Replays the committed arm script,
//!  artifact and CLI cases against the Rust port over disposable fixtures and native stand-ins.
//! Why:
//!  The TypeScript behavior recorded before the port is the durable oracle for script text,
//!  artifact errors,
//!  command order,
//!  paths,
//!  log files and output.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const one of cases) expect(actual).toEqual(one.expected);
//! ```

use monochromatic_empty_home as _;

mod check_guest_forced_act_support;

use crate::check_guest_forced_act_support::arm_script_cases;
use crate::check_guest_forced_act_support::artifact_cases;
use crate::check_guest_forced_act_support::cli_cases;
use crate::check_guest_forced_act_support::list_log_files;
use crate::check_guest_forced_act_support::normalize_text;
use crate::check_guest_forced_act_support::recorded_calls;
use crate::check_guest_forced_act_support::run_cli_case;
use git_policy_cli_e2e::check_guest_forced_act_arm_scripts::{
    arm_script,
    release_arm_script,
};
use git_policy_cli_e2e::check_guest_forced_act_cli_options::default_log_dir;
use git_policy_cli_e2e::check_guest_forced_act_cli_options::forced_act_options;
use git_policy_cli_e2e::check_guest_forced_act_cli_options::parse_forced_act_command;
use git_policy_cli_e2e::check_guest_forced_act_constants::DEFAULT_NAME;
use git_policy_cli_e2e::check_guest_forced_act_libtest_artifact::executable_of;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

/// Assert one captured arm-script case matches the Rust script builder.
#[test]
fn every_captured_arm_script_case_matches() {
    let cases: Vec<Value> = arm_script_cases();
    assert!(!cases.is_empty(), "the arm-script fixture carries cases");
    for case in cases {
        let kind: &str = case["kind"].as_str().expect("the case kind is text");
        let input: &Value = &case["input"];
        let name: &str = input["name"].as_str().expect("the case name is text");
        let mut markers: Vec<String> = Vec::new();
        for marker in input["markers"]
            .as_array()
            .expect("the markers are an array")
        {
            markers.push(marker.as_str().expect("a marker is text").to_owned());
        }
        let marker_refs: Vec<&str> = markers.iter().map(String::as_str).collect();
        let actual: String = match kind {
            "armScript" => arm_script(name, marker_refs.as_slice()),
            "releaseArmScript" => release_arm_script(name, marker_refs.as_slice()),
            other => panic!("unknown arm-script case kind {other}"),
        };
        let expected: &str = case["expected"]["script"]
            .as_str()
            .expect("the expected script is text");
        assert_eq!(actual, expected, "case kind {kind} name {name}");
    }
}

/// Assert one captured artifact case matches the Rust artifact reader.
#[test]
fn every_captured_libtest_artifact_case_matches() {
    let cases: Vec<Value> = artifact_cases();
    assert!(!cases.is_empty(), "the artifact fixture carries cases");
    for case in cases {
        let input: &Value = &case["input"];
        let build_log: &str = input["buildLog"].as_str().expect("buildLog is text");
        let log_name: &str = input["logName"].as_str().expect("logName is text");
        let expected: &Value = &case["expected"];
        let actual = executable_of(build_log, log_name);
        if let Some(ok) = expected.get("ok").and_then(Value::as_str) {
            assert_eq!(actual.expect("artifact is found"), ok, "log {log_name}");
        } else {
            let error = actual.expect_err("artifact must be refused");
            assert_eq!(error.name(), "GuestDriverError", "error name");
            assert_eq!(
                error.message(),
                expected["error"]["message"]
                    .as_str()
                    .expect("error message is text"),
                "error message"
            );
        }
    }
}

/// Assert one captured CLI case matches the Rust driver binary.
#[test]
fn every_captured_driver_cli_case_matches() {
    let cases: Vec<Value> = cli_cases();
    assert!(!cases.is_empty(), "the CLI fixture carries cases");
    for case in &cases {
        assert_cli_case(case);
    }
}

/// Compare one captured CLI case's exit code,
/// streams,
/// calls and files.
fn assert_cli_case(case: &Value) {
    let name: &str = case["name"].as_str().expect("the case name is text");
    let expected: &Value = &case["expected"];
    let (output, scratch) = run_cli_case(case);
    let case_dir: &Path = scratch.path();
    let stdout: String = normalize_text(
        String::from_utf8_lossy(output.stdout.as_slice()).as_ref(),
        case_dir,
    );
    let stderr: String = normalize_text(
        String::from_utf8_lossy(output.stderr.as_slice()).as_ref(),
        case_dir,
    );
    let exit_code: i32 = output.status.code().expect("the driver exits by code");
    assert_eq!(
        i64::from(exit_code),
        expected["exitCode"].as_i64().expect("exitCode is a number"),
        "case {name} exit code"
    );
    let expected_stdout: &str = expected["stdout"].as_str().expect("stdout is text");
    assert_eq!(stdout, expected_stdout, "case {name} stdout");
    let notice: &str = expected["stderrNotice"]
        .as_str()
        .expect("stderrNotice is text");
    if expected["error"].is_null() {
        assert_eq!(stderr, notice, "case {name} stderr");
    } else {
        let error_name: &str = expected["error"]["name"]
            .as_str()
            .expect("error name is text");
        let error_message: &str = expected["error"]["message"]
            .as_str()
            .expect("error message is text");
        let prefix: String = if notice.is_empty() {
            String::new()
        } else {
            format!("{notice}\n")
        };
        assert_eq!(
            stderr,
            format!("{prefix}{error_name}: {error_message}\n"),
            "case {name} stderr"
        );
    }
    let actual_calls: Value = Value::Array(recorded_calls(case_dir));
    assert_eq!(actual_calls, expected["calls"], "case {name} calls");
    let log_dir: PathBuf = case_dir.join("log");
    let expected_exists: bool = expected["logFolderExists"]
        .as_bool()
        .expect("logFolderExists is a boolean");
    assert_eq!(
        log_dir.is_dir(),
        expected_exists,
        "case {name} log folder presence"
    );
    let mut actual_files: BTreeMap<String, String> = BTreeMap::new();
    if log_dir.is_dir() {
        list_log_files(
            log_dir.as_path(),
            log_dir.as_path(),
            case_dir,
            &mut actual_files,
        );
    }
    let expected_files = expected["files"]
        .as_object()
        .expect("the expected files are an object");
    assert_eq!(
        actual_files.len(),
        expected_files.len(),
        "case {name} file count"
    );
    for (relative, content) in expected_files {
        let expected_text: &str = content.as_str().expect("a fixture file is text");
        assert_eq!(
            actual_files.get(relative).map(String::as_str),
            Some(expected_text),
            "case {name} file {relative}"
        );
    }
}

/// Check the shared CLI defaults and first-occurrence conversion.
#[test]
fn cli_options_keep_shared_defaults_and_first_occurrence() {
    let parsed = parse_forced_act_command(&[
        String::from("run"),
        String::from("--name"),
        String::from("first"),
        String::from("--name"),
        String::from("second"),
        String::from("--image"),
        String::from("img"),
    ])
    .expect("the command parses");
    let options = forced_act_options(&parsed, DEFAULT_NAME, "/default/logs");
    assert_eq!(options.step, "run");
    assert_eq!(options.name, "first");
    assert_eq!(options.log_dir, "/default/logs");
    assert!(!options.keep_guest);
    assert_eq!(options.image, "img");
    assert_eq!(options.kernel_release, "");
    let empty = parse_forced_act_command(&[]).expect("an empty line parses");
    let defaults = forced_act_options(&empty, DEFAULT_NAME, "/default/logs");
    assert_eq!(defaults.step, "");
    assert_eq!(defaults.name, DEFAULT_NAME);
    assert_eq!(defaults.log_dir, "/default/logs");
    assert!(default_log_dir().ends_with("package/git-policy/cli/target/forced-act-guest-logs"));
}

/// Check clap's usage errors through the real binary.
#[test]
fn cli_caller_usage_errors_exit_two() {
    for arguments in [
        vec![String::from("run"), String::from("--no-such-flag")],
        vec![String::from("run"), String::from("--name")],
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_check_guest_forced_act"))
            .args(arguments.as_slice())
            .env_clear()
            .env("MVM_BACKEND", "libvirt")
            .output()
            .expect("the driver starts");
        assert_eq!(output.status.code(), Some(2), "usage refusal exit code");
        assert!(
            output.stdout.is_empty(),
            "usage refusal leaves stdout empty"
        );
        assert!(
            String::from_utf8_lossy(output.stderr.as_slice()).contains("error:"),
            "usage refusal prints a diagnostic"
        );
    }
}
