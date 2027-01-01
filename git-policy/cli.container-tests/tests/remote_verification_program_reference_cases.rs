//! Replays every committed TypeScript case of `fixtures/remote-verification-program` against the
//! Rust production layer adapters with native inert stand-in programs.

use monochromatic_empty_home as _;

#[path = "remote_verification_program_support/remote_verification_program_support_fixture.rs"]
mod fixture_support;

#[path = "remote_verification_program_support/remote_verification_program_support_runners.rs"]
mod runner_support;

#[path = "remote_verification_program_support/remote_verification_program_support_layers.rs"]
mod layers_support;

#[path = "remote_verification_program_support/remote_verification_program_host_command_cases.rs"]
mod host_command_cases;

#[path = "remote_verification_program_support/remote_verification_program_control_and_scratch_cases.rs"]
mod control_and_scratch_cases;

#[path = "remote_verification_program_support/remote_verification_program_base_image_cases.rs"]
mod base_image_cases;

#[path = "remote_verification_program_support/remote_verification_program_build_image_cases.rs"]
mod build_image_cases;

#[path = "remote_verification_program_support/remote_verification_program_syscall_profile_cases.rs"]
mod syscall_profile_cases;

#[path = "remote_verification_program_support/remote_verification_program_clippy_toolchain_cases.rs"]
mod clippy_toolchain_cases;

use git_policy_cli_container_tests::remote_verdict_program_operations::{
    ProgramCommandRequest,
    RemoteGateProgramOperations,
};
use serde_json::Value;

/// Replay every case whose operation is one of the named operations.
fn replay_operations(operations: &[&str]) -> usize {
    let corpus: Value = fixture_support::load_corpus();
    let cases: &Vec<Value> = corpus["cases"].as_array().expect("cases list");
    let mut replayed: usize = 0;
    for case in cases {
        let operation: &str = case["operation"].as_str().expect("case operation");
        if !operations.contains(&operation) {
            continue;
        }
        let id: &str = case["id"].as_str().expect("case id");
        let input: &Value = &case["input"];
        let expected: &Value = &case["expected"];
        let handled_flags: [bool; 6] = [
            host_command_cases::replay(operation, input, expected),
            control_and_scratch_cases::replay(operation, input, expected),
            base_image_cases::replay(operation, input, expected),
            build_image_cases::replay(operation, input, expected),
            syscall_profile_cases::replay(operation, input, expected),
            clippy_toolchain_cases::replay(operation, input, expected),
        ];
        let handled: usize = handled_flags
            .into_iter()
            .filter(|flag| return *flag)
            .count();
        assert_eq!(
            handled, 1,
            "case {id}: exactly one replay module must handle {operation}"
        );
        replayed += 1;
    }
    return replayed;
}

/// The corpus records the captured revision and its case count.
#[test]
fn remote_verification_program_corpus_schema_is_the_captured_reference() {
    let corpus: Value = fixture_support::load_corpus();
    assert_eq!(corpus["schemaVersion"].as_u64(), Some(1));
    assert_eq!(
        corpus["captureCommit"].as_str(),
        Some("879c2d54de180254dbb6ec76b9501a296f7b9bf3")
    );
    let cases: &Vec<Value> = corpus["cases"].as_array().expect("cases list");
    assert_eq!(cases.len(), 32);
}

/// The host command cases match their captured program calls,
/// streams and refusals.
#[test]
fn remote_verification_program_host_command_cases_match_captured_typescript() {
    assert_eq!(replay_operations(&["runCommand"]), 6);
}

/// The PID-namespace control cases match their captured lines and calls.
#[test]
fn remote_verification_program_pid_namespace_control_cases_match_captured_typescript() {
    assert_eq!(replay_operations(&["pidNamespaceControls"]), 2);
}

/// The program scratch cases match their captured folders and source guard.
#[test]
fn remote_verification_program_program_scratch_cases_match_captured_typescript() {
    assert_eq!(replay_operations(&["programScratch"]), 2);
}

/// The pulled base cases match their captured calls,
/// warnings and refusals.
#[test]
fn remote_verification_program_pull_base_cases_match_captured_typescript() {
    assert_eq!(replay_operations(&["pullBase"]), 4);
}

/// The derived base cases match their captured builds and refusals.
#[test]
fn remote_verification_program_ensure_base_cases_match_captured_typescript() {
    assert_eq!(replay_operations(&["ensureBase"]), 3);
}

/// The test image cases match their captured context,
/// builds and refusals.
#[test]
fn remote_verification_program_build_test_image_cases_match_captured_typescript() {
    assert_eq!(replay_operations(&["buildTestImage"]), 3);
}

/// The seccomp profile cases match their captured arguments,
/// files and refusals.
#[test]
fn remote_verification_program_syscall_profile_cases_match_captured_typescript() {
    assert_eq!(replay_operations(&["syscallProfile"]), 7);
}

/// The Clippy toolchain cases match their captured lookups and refusals.
#[test]
fn remote_verification_program_clippy_toolchain_cases_match_captured_typescript() {
    assert_eq!(replay_operations(&["clippyToolchain"]), 5);
}

/// The production operations select the stand-in program and report its allowed or refused exit.
#[test]
fn remote_verification_program_system_operations_run_command_uses_stand_in_selection() {
    let scratch = fixture_support::scratch_dir("system-command");
    let case_root: &std::path::Path = scratch.path();
    let bin_dir: std::path::PathBuf = case_root.join("bin");
    runner_support::link_stand_in(bin_dir.as_path(), "fixture-program");
    let scenario: Value = fixture_support::object_value(vec![(
        "fixture-program",
        Value::Array(vec![runner_support::static_answer(7, "out\n", "err\n")]),
    )]);
    runner_support::write_scenario(&case_root.join("scenario.json"), &scenario);
    std::fs::write(case_root.join("calls.jsonl"), "").expect("call log starts empty");
    let pairs = runner_support::environment_pairs(case_root, bin_dir.as_path(), false);
    let fixture = layers_support::build_layers(
        bin_dir.as_path(),
        case_root,
        case_root,
        pairs.as_slice(),
        None,
        false,
    );
    let request = ProgramCommandRequest {
        program: String::from("fixture-program"),
        args: vec![String::from("echo"), String::from("two words")],
        deadline_milliseconds: Some(5000),
        capture: true,
        allow_failure: true,
    };
    assert_eq!(
        fixture
            .operations
            .run_command(&request)
            .expect("allowed exit"),
        7
    );
    let refused = fixture
        .operations
        .run_command(&ProgramCommandRequest {
            allow_failure: false,
            ..request
        })
        .expect_err("refused exit");
    assert_eq!(refused.name(), "NativeVerificationError");
    assert_eq!(
        refused.message(),
        "fixture-program echo failed (status 7, signal none). err\n"
    );
    let roots = vec![(case_root.to_path_buf(), "<root>")];
    let calls: Value =
        fixture_support::normalized_calls(&case_root.join("calls.jsonl"), roots.as_slice(), false);
    let items: &Vec<Value> = calls.as_array().expect("calls list");
    assert_eq!(items.len(), 2);
    assert_eq!(items[0]["program"], "fixture-program");
    assert_eq!(
        items[0]["args"],
        Value::Array(vec![
            Value::String(String::from("echo")),
            Value::String(String::from("two words")),
        ])
    );
}
