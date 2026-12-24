//! The gate's Git line and its refusal,
//! from answers given by hand.

use git_policy_cli_container_tests::gate_git_release_line::gate_git_line_of;

#[test]
fn a_release_with_a_platform_suffix_is_named_by_its_three_numbers() {
    // A stand-in in the form Git for Windows prints; the second release is MINIMUM_GIT_VERSION.
    let line = gate_git_line_of("image", Some(0), "git version 2.98.0.windows.1\n", "");
    assert_eq!(line.as_deref(), Ok("GATE-GIT=2.98.0 MINIMUM_GIT_VERSION=2.56.0"));
}

#[test]
fn a_failed_command_is_refused_even_when_it_printed_a_release() {
    let refusal = gate_git_line_of("image", Some(1), "git version 2.98.0\n", "").expect_err("refused");
    assert!(refusal.contains("status 1"), "{refusal}");
}

#[test]
fn a_signal_or_unreadable_output_is_refused() {
    let signalled = gate_git_line_of("image", None, "", "").expect_err("refused");
    assert!(signalled.contains("status none"), "{signalled}");
    let unreadable = gate_git_line_of("image", Some(0), "stand-in\n", "").expect_err("refused");
    assert!(unreadable.contains("\"stand-in\""), "{unreadable}");
}
