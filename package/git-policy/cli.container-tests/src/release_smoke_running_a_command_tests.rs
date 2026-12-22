//! Sidecar tests for the command outcome summary and the bounded start.
//! These hold the answer quoting every refusal and archive message uses.

use super::*;
use std::time::Duration;

/// A failed start,
/// stdout and stderr are joined with a bar in that order.
#[test]
fn the_answer_summary_orders_problem_then_trimmed_streams() {
    let outcome: CommandOutcome = CommandOutcome {
        status: -1,
        stdout: String::from(" out \n"),
        stderr: String::from(" err \n"),
        timed_out: false,
        problem: Some(String::from("the start was refused")),
    };
    assert_eq!(
        answer_text_of(&outcome),
        "the start was refused | out | err"
    );
}

/// Empty and whitespace-only answers are reported as printing nothing.
#[test]
fn an_empty_answer_is_named_as_printing_nothing() {
    let outcome: CommandOutcome = CommandOutcome {
        status: 0,
        stdout: String::from(" \n\n"),
        stderr: String::new(),
        timed_out: false,
        problem: None,
    };
    assert_eq!(answer_text_of(&outcome), "it printed nothing");
}

/// A bounded start of a fixed program that prints one word returns status zero and its stdout.
#[test]
fn a_short_program_returns_its_status_and_output() {
    let arguments: Vec<String> = vec![String::from("hello")];
    let outcome: CommandOutcome =
        run_command("/bin/echo", arguments.as_slice(), Duration::from_secs(10));
    assert_eq!(outcome.status, 0);
    assert_eq!(outcome.stdout, "hello\n");
    assert_eq!(outcome.stderr, "");
    assert!(!outcome.timed_out);
    assert_eq!(outcome.problem, None);
}

/// A fixed program that exits nonzero reports its exit status and no start problem.
#[test]
fn a_nonzero_program_reports_its_status_without_a_start_problem() {
    let outcome: CommandOutcome = run_command("/bin/false", &[], Duration::from_secs(10));
    assert_eq!(outcome.status, 1);
    assert!(!outcome.timed_out);
    assert_eq!(outcome.problem, None);
}

/// A missing program reports status minus one and a start problem sentence.
#[test]
fn a_missing_program_reports_a_start_problem() {
    let outcome: CommandOutcome = run_command(
        "/no/such/release-smoke-program",
        &[],
        Duration::from_secs(10),
    );
    assert_eq!(outcome.status, -1);
    assert!(!outcome.timed_out);
    assert!(outcome.problem.is_some());
}
