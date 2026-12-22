//! Controls for the standalone wrapper executable and its live assembled gate.
//!
//! What:
//!  Replays the committed gate assembly corpus through the real check_wrapper binary
//!  with native inert stand-in children and disposable repositories,
//!  and checks the live base and command subcommands return useful results.
//! Why:
//!  The binary must drive the assembled live implementations rather than refusing
//!  every operation,
//!  and each refusal must keep the captured class name and sentence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // spawn check_wrapper with a PATH of inert stand-ins and compare the recorded run.
//! ```

use std::fs;
use std::path::PathBuf;
use std::process::{
    Command,
    Output,
};

use git_policy_cli_container_tests::container_image_base_image_constants::repository_root;
use git_policy_cli_container_tests::container_image_sha256::sha256_hex;
use git_policy_cli_container_tests::gate_checks_wrapper::UNBOUND_LAYER_MESSAGE;
use serde_json::{
    Map,
    Value,
};

#[path = "gate_checks_wrapper_assembly_support/gate_checks_wrapper_assembly_fixture.rs"]
mod fixture;
#[path = "gate_checks_wrapper_assembly_support/gate_checks_wrapper_assembly_normalize.rs"]
mod normalize;
#[path = "gate_checks_wrapper_assembly_support/gate_checks_wrapper_assembly_repository.rs"]
mod repository;

use fixture::{
    case_named,
    fixture_root,
    read_calls,
    read_cases,
    read_index,
    scratch_dir,
};
use repository::{
    install_stand_ins,
    materialize_repository,
    reset_capture_files,
    run_wrapper,
    write_scenario,
};
use normalize::{
    collect_run,
    normalize_calls,
    normalize_evidence,
    normalize_stderr,
    normalize_stdout,
    output_lines,
};

/// Prepare one disposable minimal repository with native inert stand-ins.
fn prepared_root(
    prefix: &str,
    sidecar_stale: bool,
) -> tempfile::TempDir {
    let directory: tempfile::TempDir = scratch_dir(prefix);
    materialize_repository(directory.path(), sidecar_stale);
    install_stand_ins(directory.path());
    reset_capture_files(directory.path());
    return directory;
}

/// Build the binary arguments of one captured pair case.
fn pair_arguments(gate_arguments: &[String]) -> Vec<String> {
    let mut arguments: Vec<String> = vec![String::from("pair")];
    if !gate_arguments.is_empty() {
        arguments.push(String::from("--"));
        arguments.extend(gate_arguments.iter().cloned());
    }
    return arguments;
}

/// Read one expected string array from the corpus.
fn expected_strings(value: &Value) -> Vec<String> {
    let mut strings: Vec<String> = Vec::new();
    for item in value.as_array().expect("expected field is an array") {
        strings.push(item.as_str().expect("expected item is a string").to_owned());
    }
    return strings;
}

/// Render the main failure line the executable writes for a captured error.
fn expected_error_lines(error: &Value) -> Vec<String> {
    if error.is_null() {
        return Vec::new();
    }
    let name: &str = error["name"].as_str().expect("error name is a string");
    let message: &str = error["message"].as_str().expect("error message is a string");
    return output_lines(format!("{name}: {message}\n").as_str());
}

/// Compare one binary run with its captured case record.
fn assert_case_matches(
    root: &std::path::Path,
    output: &Output,
    case: &Value,
) {
    let name: &str = case["name"].as_str().expect("case name is a string");
    let expected: &Value = &case["expected"];
    let status: &str = expected["status"].as_str().expect("status is a string");
    let expected_code: i32 = if status == "accepted" { 0 } else { 1 };
    let raw_stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert_eq!(
        output.status.code(),
        Some(expected_code),
        "{name}: exit status; stderr {raw_stderr:?}"
    );
    let (raw_calls, normalization, evidence) = collect_run(root);
    let actual_stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let actual_stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    let actual_stdout_values: Value = Value::Array(normalize_stdout(actual_stdout.as_str(), &normalization));
    assert_eq!(&actual_stdout_values, &expected["stdout"], "{name}: stdout");
    let mut wanted_stderr: Vec<String> = expected_strings(&expected["stderr"]);
    wanted_stderr.extend(expected_error_lines(&expected["error"]));
    let actual_stderr_lines: Vec<String> = normalize_stderr(actual_stderr.as_str(), &normalization);
    assert_eq!(actual_stderr_lines, wanted_stderr, "{name}: stderr");
    let actual_calls: Value = Value::Array(normalize_calls(raw_calls.as_slice(), &normalization));
    assert_eq!(&actual_calls, &expected["calls"], "{name}: calls");
    let actual_evidence: Value = normalize_evidence(evidence.as_ref(), &normalization);
    assert_eq!(&actual_evidence, &expected["evidenceFiles"], "{name}: evidence");
    let leftover: Vec<Value> = fixture::leftover_contexts(root)
        .into_iter()
        .map(Value::String)
        .collect();
    assert_eq!(
        Value::Array(leftover),
        expected["leftoverContexts"],
        "{name}: leftover contexts"
    );
}

/// Read one named case's gate arguments.
fn gate_arguments_of(case: &Value) -> Vec<String> {
    return expected_strings(&case["input"]["gateArguments"]);
}

/// Run one named captured case through a fresh disposable repository.
fn run_named_case(
    cases: &Value,
    name: &str,
) -> (tempfile::TempDir, Output) {
    let case: &Value = case_named(cases, name);
    let stale: bool = case["input"]["sidecarStale"].as_bool().unwrap_or(false);
    let root: tempfile::TempDir = prepared_root(name, stale);
    write_scenario(root.path(), &case["input"]["scenario"]);
    let arguments: Vec<String> = pair_arguments(gate_arguments_of(case).as_slice());
    let output: Output = run_wrapper(root.path(), arguments.as_slice());
    return (root, output);
}

#[test]
fn fixture_index_digests_match_sources_and_committed_files() {
    let index: Value = read_index();
    let cases: Value = read_cases();
    assert_eq!(index["sourceCommit"], cases["captureRevision"]);
    let sources: &Vec<Value> = index["sourceFiles"].as_array().expect("sourceFiles array");
    let repository: PathBuf = repository_root();
    assert!(!sources.is_empty(), "index lists source files");
    for entry in sources {
        let path: &str = entry["path"].as_str().expect("source path");
        let bytes: Vec<u8> = fs::read(repository.join(path)).expect("source file reads");
        assert_eq!(bytes.len() as u64, entry["bytes"].as_u64().expect("bytes"), "{path}");
        assert_eq!(sha256_hex(bytes.as_slice()), entry["sha256"].as_str().expect("digest"), "{path}");
    }
    let files: &Vec<Value> = index["fixtureFiles"].as_array().expect("fixtureFiles array");
    assert!(!files.is_empty(), "index lists fixture files");
    for entry in files {
        let path: &str = entry["path"].as_str().expect("fixture path");
        let bytes: Vec<u8> = fs::read(fixture_root().join(path)).expect("fixture file reads");
        assert_eq!(bytes.len() as u64, entry["bytes"].as_u64().expect("bytes"), "{path}");
        assert_eq!(sha256_hex(bytes.as_slice()), entry["sha256"].as_str().expect("digest"), "{path}");
    }
    let total: usize = cases["cases"].as_array().expect("cases array").len();
    assert_eq!(index["caseCounts"]["total"].as_u64(), Some(total as u64));
}

#[test]
fn captured_gate_assembly_cases_match_the_live_binary() {
    let cases: Value = read_cases();
    let list: &Vec<Value> = cases["cases"].as_array().expect("cases array");
    let mut replayed: usize = 0;
    for case in list {
        let name: &str = case["name"].as_str().expect("case name");
        let (root, output) = run_named_case(&cases, name);
        assert_case_matches(root.path(), &output, case);
        replayed += 1;
    }
    assert!(replayed > 0, "the corpus holds at least one replayed case");
}

#[test]
fn accepted_default_run_writes_manifest_and_passed_record() {
    let cases: Value = read_cases();
    let (root, output) = run_named_case(&cases, "accepted-defaults");
    let case: &Value = case_named(&cases, "accepted-defaults");
    assert_case_matches(root.path(), &output, case);
    assert_eq!(output.status.code(), Some(0));
    let evidence = fixture::find_evidence(root.path()).expect("evidence directory exists");
    let _files: Vec<(String, String)> = fixture::read_evidence_files(evidence.0.as_path());
    let passed: String = fs::read_to_string(evidence.0.join("passed.json")).expect("passed.json reads");
    assert!(passed.contains("\"tests\":true"));
    assert!(passed.contains("\"clippy\":true"));
}

#[test]
fn rejected_suite_failure_keeps_manifest_and_returns_useful_status() {
    let cases: Value = read_cases();
    let (root, output) = run_named_case(&cases, "rejected-suite-failure");
    let case: &Value = case_named(&cases, "rejected-suite-failure");
    assert_case_matches(root.path(), &output, case);
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(stderr.starts_with("NativeVerificationError: the test run failed:"));
    let evidence = fixture::find_evidence(root.path()).expect("evidence directory exists");
    assert!(evidence.0.join("manifest.json").is_file(), "manifest remains after failure");
    assert!(!evidence.0.join("passed.json").is_file(), "no passed record after failure");
}

#[test]
fn live_ensure_test_base_command_drives_real_layers() {
    let cases: Value = read_cases();
    let case: &Value = case_named(&cases, "accepted-defaults");
    let root: tempfile::TempDir = prepared_root("live-ensure-test-base", false);
    let mut scenario: Map<String, Value> = case["input"]["scenario"]
        .as_object()
        .expect("scenario object")
        .clone();
    scenario.insert(String::from("basePresent"), Value::Bool(true));
    write_scenario(root.path(), &Value::Object(scenario));
    let arguments: Vec<String> = vec![
        String::from("ensure-test-base"),
        String::from("--memory"),
        String::from("3g"),
    ];
    let output: Output = run_wrapper(root.path(), arguments.as_slice());
    let failure_stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert_eq!(
        output.status.code(),
        Some(0),
        "ensure-test-base succeeds; stderr {failure_stderr:?}"
    );
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    assert!(stdout.contains("localhost/git-policy-native-test-base:"));
    assert!(!stdout.contains(UNBOUND_LAYER_MESSAGE));
    let calls: Vec<Value> = read_calls(root.path());
    let mut saw_pull: bool = false;
    for call in &calls {
        if call["program"].as_str() == Some("podman") {
            let args: Vec<&str> = call["args"]
                .as_array()
                .expect("args array")
                .iter()
                .map(|item| return item.as_str().expect("arg"))
                .collect();
            if args.first() == Some(&"pull") {
                saw_pull = true;
            }
        }
    }
    assert!(saw_pull, "the base layer ran the podman pull");
}

#[test]
fn live_start_checks_command_drives_real_command_layer() {
    let cases: Value = read_cases();
    let case: &Value = case_named(&cases, "accepted-defaults");
    let root: tempfile::TempDir = prepared_root("live-start-checks", false);
    write_scenario(root.path(), &case["input"]["scenario"]);
    fs::create_dir_all(root.path().join("logs")).expect("logs folder exists");
    fs::create_dir_all(root.path().join("w")).expect("worktree folder exists");
    let log_path: String = root
        .path()
        .join("logs/gpc-gate-fixture.log")
        .to_string_lossy()
        .into_owned();
    let worktree_path: String = root.path().join("w").to_string_lossy().into_owned();
    let arguments: Vec<String> = vec![
        String::from("start-checks"),
        String::from("--gate-unit"),
        String::from("gpc-gate-fixture"),
        String::from("--gate-log"),
        log_path,
        String::from("--commit"),
        String::from("0123456789"),
        String::from("--worktree-path"),
        worktree_path,
    ];
    let output: Output = run_wrapper(root.path(), arguments.as_slice());
    assert_eq!(output.status.code(), Some(0), "start-checks succeeds");
    let calls: Vec<Value> = read_calls(root.path());
    assert_eq!(calls.len(), 1, "one systemd-run command runs");
    assert_eq!(calls[0]["program"].as_str(), Some("systemd-run"));
}

#[test]
fn live_pass_one_refusal_names_the_real_tooling_error() {
    let root: tempfile::TempDir = prepared_root("live-pass-one", false);
    let missing_crate: String = root
        .path()
        .join("missing-crate")
        .to_string_lossy()
        .into_owned();
    let arguments: Vec<String> = vec![
        String::from("pass-one"),
        String::from("--crate-directory"),
        missing_crate,
        String::from("--scope"),
        String::from("src/*.rs"),
        String::from("--"),
        String::from("cargo"),
        String::from("mutants"),
        String::from("--"),
    ];
    let output: Output = run_wrapper(root.path(), arguments.as_slice());
    assert_eq!(output.status.code(), Some(1));
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(stderr.contains("CargoMutantsToolingError: --passes 2 needs literal --file paths"));
    assert!(!stderr.contains(UNBOUND_LAYER_MESSAGE));
}

#[test]
fn malformed_pair_option_is_refused_by_clap() {
    let output: Output = Command::new(env!("CARGO_BIN_EXE_check_wrapper"))
        .args(["pair", "--deadline-milliseconds", "not-a-number"])
        .output()
        .expect("check_wrapper starts");
    assert_eq!(output.status.code(), Some(2));
}
