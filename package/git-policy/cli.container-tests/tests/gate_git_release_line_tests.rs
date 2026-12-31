//! The gate's Git line and its refusal,
//! from answers given by hand.

use monochromatic_empty_home as _;

use git_policy_cli_container_tests::gate_git_release_line::gate_git_line_of;
use git_policy_cli_container_tests::remote_verdict_production_program::SystemProgramOperations;
use git_policy_cli_container_tests::remote_verdict_program_operations::{
    ProgramCommandRequest,
    RemoteGateProgramOperations,
};

#[test]
fn a_release_with_a_platform_suffix_is_named_by_its_three_numbers() {
    // A stand-in in the form Git for Windows prints; the second release is MINIMUM_GIT_VERSION.
    let line = gate_git_line_of("image", Some(0), "git version 2.98.0.windows.1\n", "");
    assert_eq!(
        line.as_deref(),
        Ok("GATE-GIT=2.98.0 MINIMUM_GIT_VERSION=2.56.0")
    );
}

#[test]
fn a_failed_command_is_refused_even_when_it_printed_a_release() {
    let refusal =
        gate_git_line_of("image", Some(1), "git version 2.98.0\n", "").expect_err("refused");
    assert!(refusal.contains("status 1"), "{refusal}");
}

#[test]
fn a_signal_or_unreadable_output_is_refused() {
    let signalled = gate_git_line_of("image", None, "", "").expect_err("refused");
    assert!(signalled.contains("status none"), "{signalled}");
    let unreadable = gate_git_line_of("image", Some(0), "stand-in\n", "").expect_err("refused");
    assert!(unreadable.contains("\"stand-in\""), "{unreadable}");
}

/// Check the production operations hand back what a command printed,
/// which the line is made of.
#[test]
fn the_production_operations_answer_what_the_command_printed() {
    let answer = SystemProgramOperations::new()
        .run_command_for_answer(&ProgramCommandRequest {
            program: String::from("printf"),
            // A stand-in for the line a container's `git --version` prints.
            args: vec![String::from("git version 2.98.0\\n")],
            deadline_milliseconds: None,
            capture: true,
            allow_failure: true,
        })
        .expect("printf runs");
    assert_eq!(answer.status, Some(0));
    assert_eq!(answer.stdout, "git version 2.98.0\n");
}
