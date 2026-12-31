//! Replay every captured TypeScript case through the Rust library entry and the native stand-in programs.

use monochromatic_empty_home as _;

mod check_guest_settling_fixture_support;

use check_guest_settling_fixture_support::{
    fixture_cases,
    run_fixture_case,
};
use serde_json::Value;

/// The captured corpus is non-empty and each case's observed record matches the TypeScript capture.
#[test]
fn settling_command_cases_match_captured_records() {
    let cases: Vec<Value> = fixture_cases();
    assert!(!cases.is_empty(), "the captured corpus holds cases");
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name is a string");
        let actual: Value = run_fixture_case(&case);
        assert_eq!(actual, case["expected"], "case {name}");
    }
}
