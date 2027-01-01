//! Sidecar tests for the scope stop timeout branch.

use super::*;
use crate::scope_accounting_command_outcome::ScopeCommandOutcome;
use std::collections::BTreeMap;

#[test]
fn a_stop_that_times_out_reports_the_program_and_bound() {
    let environment: BTreeMap<String, String> = BTreeMap::new();
    let mut runner = |_program: &str,
                      _arguments: &[String],
                      _deadline: u64,
                      _environment: &BTreeMap<String, String>|
     -> ScopeCommandOutcome {
        return ScopeCommandOutcome {
            status: -1,
            stdout: String::new(),
            stderr: String::new(),
            timed_out: true,
            problem: None,
        };
    };
    let stop: ScopeStop = end_capped_scope_with(
        EndCappedScopeInput {
            name: "gpc-check-timed-out",
            program: Some("/fixture/systemctl"),
            environment: Some(&environment),
        },
        &environment,
        1_234,
        &mut runner,
    );
    assert!(!stop.ended);
    assert_eq!(
        stop.detail,
        "/fixture/systemctl --user kill did not answer within 1234 ms"
    );
}

#[test]
fn stop_arguments_name_the_signal_and_unit() {
    let arguments: Vec<String> = scope_stop_arguments("gpc-check-unit-test");
    assert_eq!(
        arguments,
        vec![
            String::from("--user"),
            String::from("kill"),
            String::from("--signal=SIGKILL"),
            String::from("--kill-whom=all"),
            String::from("gpc-check-unit-test.scope"),
        ]
    );
}
