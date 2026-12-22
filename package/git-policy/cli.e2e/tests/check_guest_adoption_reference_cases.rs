//! What:
//!  Compares the Rust adoption guest driver and its arm modules against the
//!  committed TypeScript reference corpus case by case.
//! Why:
//!  The corpus is the durable oracle for commands,
//!  logs,
//!  output and rejections.

use git_policy_cli_e2e::check_guest_adoption_fixture;

#[path = "check_guest_adoption_support/check_guest_adoption_support.rs"]
mod support;
#[path = "check_guest_adoption_support/check_guest_adoption_probe.rs"]
mod probe;
#[path = "check_guest_adoption_support/check_guest_adoption_case_arm_runner.rs"]
mod arm_runner;
#[path = "check_guest_adoption_support/check_guest_adoption_case_runner.rs"]
mod runner;

use runner::run_and_check_case;
use support::{
    ReferenceCase,
    read_cases,
};

/// Run the cases whose names one selector picks.
fn run_selected_cases(select: impl Fn(&ReferenceCase) -> bool) -> usize {
    let cases = read_cases();
    let mut count: usize = 0;
    for test_case in &cases {
        if select(test_case) {
            run_and_check_case(test_case);
            count += 1;
        }
    }
    return count;
}

#[test]
fn cli_caller_cases_match_capture() {
    let count: usize = run_selected_cases(|test_case| {
        return test_case.entry == "cli"
            && test_case.name != "cli-no-backend"
            && test_case.name != "cli-unknown-backend";
    });
    assert!(count > 0);
}

#[test]
fn cli_refuses_a_run_that_names_no_backend_or_an_unknown_one() {
    let names: [&str; 2] = ["cli-no-backend", "cli-unknown-backend"];
    let count: usize = run_selected_cases(|test_case| {
        return names.contains(&test_case.name.as_str());
    });
    assert_eq!(count, names.len());
}

#[test]
fn direct_arm_cases_match_capture() {
    let count: usize = run_selected_cases(|test_case| {
        return test_case.entry == "direct";
    });
    assert!(count > 0);
}

#[test]
fn driver_and_whole_run_cases_match_capture() {
    let count: usize = run_selected_cases(|test_case| {
        return test_case.entry == "driver";
    });
    assert!(count > 0);
}
