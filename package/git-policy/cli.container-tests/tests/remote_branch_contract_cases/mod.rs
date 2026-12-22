//! Contract checks beyond the captured oracle:
//! task argument construction,
//! unsupported pattern refusal and the runnable CLI boundary.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(taskWords).toEqual([...]);
//! expect(() => new RegExp('[', 'u')).toThrow();
//! ```

use crate::remote_branch_fixture_support::{
    materialize_placeholders, object_of, scratch_root, value_of_strings,
};
use git_policy_cli_container_tests::guest_options_backend::{
    guest_backend_of, GuestBackendKind,
};
use git_policy_cli_container_tests::remote_branch_commands::{
    BranchEnvironment, MachineSlot, RentedTaskRequest,
};
use git_policy_cli_container_tests::remote_branch_error::RemoteBranchError;
use git_policy_cli_container_tests::remote_branch_pattern::KnownPattern;
use git_policy_cli_container_tests::remote_branch_task::{
    rented_task_args, step_log_name_of, task_manifest_path,
};
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::Command;

fn task_request_of(worktree: &Path) -> RentedTaskRequest {
    return RentedTaskRequest {
        worktree: worktree.to_string_lossy().into_owned(),
        backend: guest_backend_of(GuestBackendKind::LocalBeamGcloud),
        action: String::from("test:binary"),
        slot: MachineSlot::R1,
        machine: String::from("qa-r1"),
        filter_words: vec![String::from("a_filter")],
        environment: BranchEnvironment::empty(),
    };
}

#[test]
fn task_words_follow_the_rented_machine_script_line() {
    let temp = scratch_root("task-words");
    let request = task_request_of(temp.path());
    let words: Vec<String> = rented_task_args(
        request.worktree.as_str(),
        request.action.as_str(),
        request.backend.mvm_argument_words.as_slice(),
        request.machine.as_str(),
        request.filter_words.as_slice(),
    );
    let expected_manifest: String = task_manifest_path(request.worktree.as_str());
    assert!(expected_manifest.ends_with("package/git-policy/cli.container-tests/Cargo.toml"));
    let start: usize = words
        .iter()
        .position(|word| return word == "--")
        .expect("Cargo's words end before the program's own");
    let (cargo_words, program_words): (&[String], &[String]) = words.split_at(start + 1);
    assert_eq!(
        cargo_words.to_vec(),
        [
            "run",
            "--locked",
            "--offline",
            "--quiet",
            "--manifest-path",
            expected_manifest.as_str(),
            "--bin",
            "manage_remote_machine",
            "--",
        ]
    );
    assert_eq!(
        program_words.to_vec(),
        ["test-binary", "--backend", "local-beam-gcloud", "qa-r1", "a_filter"]
    );
    assert_eq!(step_log_name_of("ovh", "qa", "r2", "test", &[String::new()]), "ovh-qa-r2-test-.log");
}

#[test]
fn unsupported_pattern_construct_is_refused() {
    let error: RemoteBranchError = KnownPattern::compile("^a.*b$").expect_err("unsupported regex");
    assert_eq!(error.name(), "RentedMachineError");
    assert!(error.message().starts_with("Invalid regular expression: /^a.*b$/u:"));
    let invalid: RemoteBranchError = KnownPattern::compile("[").expect_err("invalid regex");
    assert!(invalid.message().contains("Unterminated character class"));
}

#[test]
fn binary_refuses_missing_and_unreadable_settings() {
    let temp = scratch_root("binary-boundary");
    let absent: String = temp.path().join("absent.json").to_string_lossy().into_owned();
    let missing = Command::new(env!("CARGO_BIN_EXE_check_remote_branch"))
        .output()
        .expect("binary starts");
    assert_eq!(missing.status.code(), Some(1));
    let missing_stderr: String = String::from_utf8_lossy(&missing.stderr).into_owned();
    assert!(missing_stderr.contains("RentedMachineError: usage: native:rented:branch -- <settings.json>"));
    let unreadable = Command::new(env!("CARGO_BIN_EXE_check_remote_branch"))
        .arg(absent.as_str())
        .output()
        .expect("binary starts with settings");
    assert_eq!(unreadable.status.code(), Some(1));
    let unreadable_stderr: String = String::from_utf8_lossy(&unreadable.stderr).into_owned();
    assert!(unreadable_stderr.contains("RentedMachineError: the settings file"));
    assert!(unreadable_stderr.contains("could not be read"));
}

/// Keep the shared JSON helpers exercised in this module.
#[test]
fn shared_value_helpers_keep_recorded_shapes() {
    let temp = scratch_root("shared-values");
    let words: Vec<String> = vec![String::from("a"), String::from("b")];
    let value: Value = object_of(vec![("words", value_of_strings(words.as_slice()))]);
    assert_eq!(value["words"][1], Value::String(String::from("b")));
    let materialized: String = materialize_placeholders("<root>/x", temp.path().to_string_lossy().as_ref());
    assert!(materialized.ends_with("/x"));
    assert!(!Path::new(materialized.as_str()).exists());
    assert_eq!(fs::read_dir(temp.path()).expect("temp readable").count(), 0);
}
