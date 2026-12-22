//! Compares the Rust lost-event driver,
//! arm modules and prebuilt guest test
//! functions against the committed TypeScript reference corpus case by case.

#[path = "check_guest_lost_events_support/check_guest_lost_events_support.rs"]
mod support;
#[path = "check_guest_lost_events_support/check_guest_lost_events_case_folder.rs"]
mod case_folder;
#[path = "check_guest_lost_events_support/check_guest_lost_events_probe.rs"]
mod probe;
#[path = "check_guest_lost_events_support/check_guest_lost_events_direct_runner.rs"]
mod direct_runner;
#[path = "check_guest_lost_events_support/check_guest_lost_events_case_runner.rs"]
mod case_runner;
#[path = "check_guest_lost_events_support/check_guest_lost_events_library_driver.rs"]
mod library_driver;

use case_folder::CaseFolder;
use case_runner::{
    run_and_check_cli_case,
    run_and_check_direct_case,
};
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
            run_and_check_cli_case(test_case);
            count += 1;
        }
    }
    return count;
}

/// Cases that need the backend read before the driver's step dispatch.
const BACKEND_REFUSAL_CASES: [&str; 5] = [
    "cli-no-backend-noncheck",
    "cli-unknown-backend-noncheck",
    "cli-no-words-no-backend",
    "cli-judge-no-backend",
    "cli-all-no-backend",
];

#[test]
fn cli_caller_cases_match_capture() {
    let count: usize = run_selected_cases(|test_case| {
        return test_case.entry == "cli"
            && test_case.name != "cli-default-path-prepare";
    });
    assert!(count > 0);
}

#[test]
fn cli_default_path_matches_capture() {
    let count: usize = run_selected_cases(|test_case| {
        return test_case.name == "cli-default-path-prepare";
    });
    assert_eq!(count, 1);
}

#[test]
fn direct_cases_match_capture() {
    let cases = read_cases();
    let mut count: usize = 0;
    for test_case in &cases {
        if test_case.entry == "direct" {
            run_and_check_direct_case(test_case);
            count += 1;
        }
    }
    assert!(count > 0);
}

#[test]
fn reusable_driver_cases_match_capture() {
    let cases = read_cases();
    let mut count: usize = 0;
    for test_case in &cases {
        if test_case.entry != "cli" {
            continue;
        }
        if test_case.name == "cli-default-path-prepare"
            || BACKEND_REFUSAL_CASES.contains(&test_case.name.as_str())
            || test_case.name.starts_with("cli-virtual-provider-")
        {
            continue;
        }
        let folder = CaseFolder::create(
            "lost-events-driver-",
            test_case.backend.as_deref(),
            &test_case.env,
            &test_case.pre_files,
            &test_case.control_changes,
            false,
        );
        library_driver::run_library_driver_case(test_case, &folder);
        count += 1;
    }
    assert!(count > 1);
}
