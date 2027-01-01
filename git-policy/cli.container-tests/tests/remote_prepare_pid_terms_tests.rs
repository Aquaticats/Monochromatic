//! TypeScript PID-namespace control unit-test terms,
//! checked in Rust.

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::remote_prepare_pid_control_words::{
    ACCOUNT_CONTROL_PROGRAM,
    CONTROL_DEADLINE_MILLISECONDS,
    PID_NAMESPACE_CONTROLS,
    RAN_ELSEWHERE_VARIABLE,
    ROOT_CONTROL_PROGRAM,
    control_program_words_of,
    step_environment_words,
};
use git_policy_cli_container_tests::rented_options_rented_machine_error::RentedMachineError;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
fn repository_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("crate sits three folders below repository root")
        .to_path_buf();
}

#[test]
fn pid_namespace_controls_match_the_unit_terms() {
    assert_eq!(PID_NAMESPACE_CONTROLS.len(), 4);
    let mut library_count: usize = 0;
    let mut binary_count: usize = 0;
    for row in &PID_NAMESPACE_CONTROLS {
        let words = control_program_words_of(row, true);
        assert_eq!(words.args.last().expect("filter"), row.control);
        let target: String = row.target_words.join(" ");
        if target == "--lib" {
            library_count += 1;
        }
        if target == "--test native_binary" {
            binary_count += 1;
        }
    }
    assert_eq!(library_count, 3);
    assert_eq!(binary_count, 1);
    let root: PathBuf = repository_root();
    let statements: String = fs::read_to_string(
        root.join("package/git-policy-test-fixtures/core-rust/src/the_fixtures_a_git_policy_test_starts/the_statements_of_the_run.rs"),
    )
    .expect("statement file");
    for row in &PID_NAMESPACE_CONTROLS {
        assert!(statements.contains(&format!("\"{}\"", row.control)));
    }
}

#[test]
fn pid_control_program_words_match_the_unit_terms() {
    let row = &PID_NAMESPACE_CONTROLS[0];
    let as_root = control_program_words_of(row, true);
    assert_eq!(as_root.program, ROOT_CONTROL_PROGRAM);
    assert_eq!(
        &as_root.args[0..4],
        &[
            String::from("--user"),
            String::from("ubuntu"),
            String::from("--"),
            String::from(ACCOUNT_CONTROL_PROGRAM)
        ]
    );
    let as_account = control_program_words_of(row, false);
    assert_eq!(as_account.program, ACCOUNT_CONTROL_PROGRAM);
    assert!(!as_account.args.contains(&String::from("--user")));
    assert!(
        !as_account
            .args
            .contains(&String::from(ACCOUNT_CONTROL_PROGRAM))
    );
    let separator: usize = as_root
        .args
        .iter()
        .position(|word| return word == "--")
        .expect("separator")
        + 1;
    assert_eq!(as_root.args[separator], ACCOUNT_CONTROL_PROGRAM);
    assert!(as_root.args.contains(&String::from("cargo")));
    let unset_at: usize = as_root
        .args
        .iter()
        .position(|word| return word == RAN_ELSEWHERE_VARIABLE)
        .expect("variable");
    assert!(unset_at > 0);
    assert_eq!(as_root.args[unset_at - 1], "--unset");
    let named: Vec<String> = step_environment_words();
    for prefix in [
        "HOME=/home/ubuntu",
        "CARGO_HOME=/home/ubuntu/.cargo",
        "CLI_GIT_TEST_ROOT=",
        "CARGO_TARGET_DIR=/home/ubuntu/git-policy-cli-rented/target",
    ] {
        assert!(named.iter().any(|entry| return entry.starts_with(prefix)));
    }
    let features_at: usize = as_root
        .args
        .iter()
        .position(|word| return word == "--features")
        .expect("features");
    assert_eq!(as_root.args[features_at + 1], "test-only-switches");
    assert!(as_root.args.contains(&String::from("--locked")));
    assert!(as_root.args.contains(&String::from("--offline")));
    assert_eq!(CONTROL_DEADLINE_MILLISECONDS, 1_800_000);
}

#[test]
fn pid_control_refusal_type_keeps_its_class_name() {
    let error: RentedMachineError = RentedMachineError::new("refused");
    assert_eq!(error.name(), "RentedMachineError");
    assert_eq!(error.message(), "refused");
}
