//! Replay the captured controls-only command cases against the Rust port.

#[path = "planted_controls_command_support/planted_controls_command_fixture.rs"]
mod planted_controls_command_fixture;

#[path = "planted_controls_command_support/planted_controls_command_guard_host.rs"]
mod planted_controls_command_guard_host;

#[path = "planted_controls_command_support/planted_controls_command_host.rs"]
mod planted_controls_command_host;

#[path = "planted_controls_command_support/planted_controls_command_observe.rs"]
mod planted_controls_command_observe;

use crate::planted_controls_command_fixture::{
    cases,
    fixture,
    string_list,
    text,
};
use crate::planted_controls_command_observe::{
    ObservedCase,
    observe_binary,
    observe_operation,
    observed_value,
};
use git_policy_cli_mutation::planted_evidence_record::controls_key_of;
use git_policy_cli_mutation::planted_guards_controls::planted_controls;
use serde_json::{
    Map,
    Value,
};

/// Cases whose proof diagnostics the existing ensure module writes to process stdout.
///
/// What:
///  These cases replay through the binary so the captured process stdout is compared.
/// Why:
///  The reusable operation receives a chosen sink while the ensure layer still prints proof diagnostics globally.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const binaryOnlyCases = [...];
/// ```
const BINARY_ONLY_CASES: [&str; 4] = [
    "given-image-stale-harness-proof-runs-controls-and-fails-create",
    "given-image-proof-at-larger-limits-runs-controls-and-fails-create",
    "given-image-proof-for-another-controls-set-runs-controls-and-fails-create",
    "given-image-stale-first-directory-then-matching-proof-skips",
];

/// Cases that need the in-process recorded host rather than the native failing binary stand-in.
const OPERATION_ONLY_CASES: [&str; 2] = [
    "all-controls-noticed-with-image-inspect-and-new-record",
    "given-image-proof-for-another-image-runs-controls-and-fails-create",
];

/// Compare one observed run with a captured expectation.
fn assert_case_matches(
    case_name: &str,
    observed: &ObservedCase,
    expected: &Value,
    compare_calls: bool,
) {
    let expected_status: i64 = expected["status"]
        .as_i64()
        .expect("expected status is a whole number");
    let expected_stdout: String = text(expected, "stdout");
    let expected_stderr: String = text(expected, "stderr");
    assert_eq!(
        observed.status, expected_status,
        "case {case_name}: exit status differs"
    );
    assert_eq!(
        observed.stdout, expected_stdout,
        "case {case_name}: stdout differs"
    );
    assert_eq!(
        observed.stderr, expected_stderr,
        "case {case_name}: stderr differs"
    );
    let actual_value: Value = observed_value(observed);
    assert_eq!(
        actual_value["tree"], expected["tree"],
        "case {case_name}: tree differs"
    );
    let expected_files: &Value = &expected["files"];
    let actual_files: Map<String, Value> = match actual_value["files"].as_object() {
        Some(found) => found.clone(),
        None => panic!("case {case_name}: observed files are an object"),
    };
    assert_eq!(
        Value::Object(actual_files),
        *expected_files,
        "case {case_name}: files differ"
    );
    if compare_calls {
        assert_eq!(
            actual_value["calls"], expected["calls"],
            "case {case_name}: Podman calls differ"
        );
    }
}

/// Replay every operation-safe case through the library adapter and inert host.
#[test]
fn planted_controls_command_operation_matches_captured_cases() {
    let fixture_value: Value = fixture();
    let all_cases: &Vec<Value> = cases(&fixture_value);
    assert!(!all_cases.is_empty(), "the command fixture holds cases");
    let mut replayed: usize = 0;
    for case in all_cases.iter() {
        let case_name: String = text(case, "name");
        if BINARY_ONLY_CASES.contains(&case_name.as_str()) {
            continue;
        }
        let observed: ObservedCase = observe_operation(case);
        assert_case_matches(case_name.as_str(), &observed, &case["expected"], true);
        replayed += 1;
    }
    assert_eq!(
        replayed,
        all_cases.len() - BINARY_ONLY_CASES.len(),
        "every operation case is replayed"
    );
}

/// Replay every binary-safe case through the real command binary.
#[test]
fn planted_controls_command_binary_matches_offline_cases() {
    let fixture_value: Value = fixture();
    let all_cases: &Vec<Value> = cases(&fixture_value);
    let mut replayed: usize = 0;
    for case in all_cases.iter() {
        let case_name: String = text(case, "name");
        if OPERATION_ONLY_CASES.contains(&case_name.as_str()) {
            continue;
        }
        let observed: ObservedCase = observe_binary(case);
        assert_case_matches(case_name.as_str(), &observed, &case["expected"], false);
        replayed += 1;
    }
    assert_eq!(
        replayed,
        all_cases.len() - OPERATION_ONLY_CASES.len(),
        "every binary case is replayed"
    );
}

/// Check that the captured constants name the real Rust control table and limits.
#[test]
fn planted_controls_command_fixture_matches_the_control_table() {
    let fixture_value: Value = fixture();
    let constants: &Value = &fixture_value["constants"];
    let controls = planted_controls();
    let key = controls_key_of(controls.as_slice());
    assert_eq!(
        text(constants, "controlsSha256"),
        key.sha256,
        "captured controls digest matches the Rust table"
    );
    let count: u64 = constants["controlsCount"]
        .as_u64()
        .expect("controls count is a number");
    assert_eq!(
        count,
        controls.len() as u64,
        "captured controls count matches the Rust table"
    );
    assert_eq!(
        string_list(&constants["defaultLimits"]),
        vec![
            String::from("--init"),
            String::from("--network=none"),
            String::from("--memory=2g"),
            String::from("--cpus=2"),
            String::from("--pids-limit=512"),
        ],
        "captured default limits match the adapter"
    );
    assert_eq!(
        text(constants, "recordName"),
        "planted-controls-passed.json",
        "captured record name matches the record reader"
    );
}
