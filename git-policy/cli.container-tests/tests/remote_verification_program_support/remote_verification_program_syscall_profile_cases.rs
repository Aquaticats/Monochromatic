//! Replay of the seccomp profile reference cases.

use std::fs;
use std::path::{
    Path,
    PathBuf,
};

use git_policy_cli_container_tests::remote_verdict_error::RemoteVerdictError;
use git_policy_cli_container_tests::remote_verdict_program_operations::RemoteGateProgramOperations;
use git_policy_cli_container_tests::remote_verdict_program_operations::SyscallProfile;
use serde_json::Value;

use crate::fixture_support::{
    copy_input,
    normalize_string,
    normalize_value,
    normalized_calls,
    object_value,
    scratch_dir,
};
use crate::layers_support::build_layers;
use crate::runner_support::{
    environment_pairs,
    link_stand_in,
    write_scenario,
};

/// Read the evidence files the profile writer may have created.
fn evidence_files_value(evidence: &Path) -> Value {
    let mut files: serde_json::Map<String, Value> = serde_json::Map::new();
    for name in ["host-seccomp.json", "gate-container-seccomp.json"] {
        let path: PathBuf = evidence.join(name);
        if let Ok(text) = fs::read_to_string(path.as_path()) {
            files.insert(name.to_string(), Value::String(text));
        }
    }
    return Value::Object(files);
}

/// Build a typed error result value with optional evidence files.
fn profile_error_value(
    error: &RemoteVerdictError,
    evidence: &Path,
    roots: &[(PathBuf, &'static str)],
) -> Value {
    let mut object: serde_json::Map<String, Value> = serde_json::Map::new();
    object.insert(String::from("kind"), Value::String(String::from("error")));
    object.insert(
        String::from("name"),
        Value::String(String::from(error.name())),
    );
    object.insert(
        String::from("message"),
        Value::String(normalize_string(error.message(), roots)),
    );
    object.insert(
        String::from("evidenceFiles"),
        evidence_files_value(evidence),
    );
    return Value::Object(object);
}

/// Replay one syscall profile case.
fn replay_syscall_profile(
    input: &Value,
    expected: &Value,
) {
    let scratch = scratch_dir("syscall-profile");
    let case_root: &Path = scratch.path();
    let bin_dir: PathBuf = case_root.join("bin");
    link_stand_in(bin_dir.as_path(), "podman");
    let evidence: PathBuf = case_root.join("evidence");
    fs::create_dir_all(evidence.as_path()).expect("evidence folder is made");
    let report_text: String;
    if let Some(profile_input) = input["profileInput"].as_str() {
        let profile_path: PathBuf = case_root.join("host-profile.json");
        copy_input(profile_input, profile_path.as_path());
        let report = object_value(vec![
            ("seccompEnabled", Value::Bool(true)),
            (
                "seccompProfilePath",
                Value::String(profile_path.to_string_lossy().into_owned()),
            ),
        ]);
        report_text = format!(
            "{}\n",
            serde_json::to_string(&report).expect("report serializes")
        );
    } else {
        report_text = input["reportStdout"]
            .as_str()
            .expect("reportStdout")
            .to_string();
    }
    let scenario: Value = object_value(vec![(
        "podman",
        Value::Array(vec![object_value(vec![
            ("kind", Value::String(String::from("static"))),
            ("status", Value::from(0)),
            ("stdout", Value::String(report_text)),
            ("stderr", Value::String(String::new())),
        ])]),
    )]);
    write_scenario(&case_root.join("scenario.json"), &scenario);
    fs::write(case_root.join("calls.jsonl"), "").expect("call log starts empty");
    let crate_dir: PathBuf = case_root.join("crate");
    fs::create_dir_all(crate_dir.as_path()).expect("crate folder is made");
    let pairs = environment_pairs(case_root, bin_dir.as_path(), false);
    let fixture = build_layers(
        bin_dir.as_path(),
        case_root,
        crate_dir.as_path(),
        pairs.as_slice(),
        None,
        false,
    );
    let roots = vec![(case_root.to_path_buf(), "<root>")];
    let result: Result<SyscallProfile, RemoteVerdictError> =
        fixture.operations.syscall_profile(evidence.as_path());
    let actual_result: Value = match result {
        Ok(profile) => object_value(vec![
            ("kind", Value::String(String::from("ok"))),
            (
                "value",
                object_value(vec![
                    (
                        "profile",
                        object_value(vec![
                            (
                                "arguments",
                                Value::Array(
                                    profile
                                        .arguments
                                        .iter()
                                        .map(|word| return Value::String(word.clone()))
                                        .collect(),
                                ),
                            ),
                            (
                                "lines",
                                Value::Array(
                                    profile
                                        .lines
                                        .iter()
                                        .map(|line| return Value::String(line.clone()))
                                        .collect(),
                                ),
                            ),
                        ]),
                    ),
                    ("evidenceFiles", evidence_files_value(evidence.as_path())),
                ]),
            ),
        ]),
        Err(error) => profile_error_value(&error, evidence.as_path(), roots.as_slice()),
    };
    let normalized_result: Value = normalize_value(&actual_result, roots.as_slice());
    assert_eq!(normalized_result, expected["result"]);
    let calls: Value = normalized_calls(&case_root.join("calls.jsonl"), roots.as_slice(), false);
    assert_eq!(calls, expected["calls"]);
    assert_eq!(expected["stdout"], "");
    assert_eq!(expected["stderr"], "");
    assert!(fixture.lines.borrow().is_empty());
    assert!(fixture.warnings.borrow().is_empty());
}

/// Replay one syscall profile case,
/// answering whether it was handled.
pub fn replay(
    operation: &str,
    input: &Value,
    expected: &Value,
) -> bool {
    if operation != "syscallProfile" {
        return false;
    }
    replay_syscall_profile(input, expected);
    return true;
}
