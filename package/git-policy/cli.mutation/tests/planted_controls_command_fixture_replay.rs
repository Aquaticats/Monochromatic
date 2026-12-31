//! Replay the captured controls-only command cases against the Rust port.

use monochromatic_empty_home as _;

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
    said_by_the_command,
};
use git_policy_cli_mutation::planted_evidence_record::controls_key_of;
use git_policy_cli_mutation::planted_guards_controls::planted_controls;
use serde_json::{
    Map,
    Value,
};
/// Import the sorted map.
///
/// What:
///     `BTreeMap` is the standard library's map that keeps its keys sorted.
///     Its sibling `HashMap` keeps no order.
/// Why:
///     The made-up observed run of the message test needs an empty one,
///     the type the record holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new Map<string, string>(); // built in, nothing to import
/// ```
use std::collections::BTreeMap;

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
        "case {case_name}: exit status differs\nthe command said:\n{}",
        observed.said
    );
    assert_eq!(
        observed.stdout, expected_stdout,
        "case {case_name}: stdout differs\nthe command said:\n{}",
        observed.said
    );
    assert_eq!(
        observed.stderr, expected_stderr,
        "case {case_name}: stderr differs\nthe command said:\n{}",
        observed.said
    );
    let actual_value: Value = observed_value(observed);
    assert_eq!(
        actual_value["tree"], expected["tree"],
        "case {case_name}: tree differs\nthe command said:\n{}",
        observed.said
    );
    let expected_files: &Value = &expected["files"];
    let actual_files: Map<String, Value> = match actual_value["files"].as_object() {
        Some(found) => found.clone(),
        None => panic!("case {case_name}: observed files are an object"),
    };
    assert_eq!(
        Value::Object(actual_files),
        *expected_files,
        "case {case_name}: files differ\nthe command said:\n{}",
        observed.said
    );
    if compare_calls {
        assert_eq!(
            actual_value["calls"], expected["calls"],
            "case {case_name}: Podman calls differ\nthe command said:\n{}",
            observed.said
        );
    }
}

/// What:
///     Gives the comparison a run that failed where success was captured.
///     `#[should_panic(expected = "..")]` makes this test pass only if it panics with a message holding that text.
/// Why:
///     A failure of these cases has to show the status,
///     output and error text together,
///     or a failure nobody can repeat says nothing about its cause.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => assertCaseMatches(failed, succeeded)).toThrow('exit status 1\n...stdout...stderr');
/// ```
#[test]
#[should_panic(
    expected = "exit status 1\n--- stdout ---\nwritten output\n--- stderr ---\nError: EACCES: the reason"
)]
fn a_failed_case_shows_the_status_output_and_error_text_together() {
    // `String::from` copies a literal into an owned `String`, which the record's fields hold.
    let observed: ObservedCase = ObservedCase {
        status: 1,
        stdout: String::from("written output"),
        stderr: String::from("Error: EACCES: <runtime-error>"),
        // `Vec::new()` and `BTreeMap::new()` are an empty array and an empty sorted map.
        tree: Vec::new(),
        files: BTreeMap::new(),
        calls: Vec::new(),
        said: said_by_the_command(1, "written output", "Error: EACCES: the reason"),
    };
    // `from_str` is `JSON.parse`, and `expect` ends the test with these words if the text is not JSON.
    let expected: Value = serde_json::from_str(r#"{"status":0,"stdout":"","stderr":""}"#)
        .expect("the expectation is JSON");
    assert_case_matches("made up", &observed, &expected, false);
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
        let observed: ObservedCase = observe_operation(case);
        assert_case_matches(case_name.as_str(), &observed, &case["expected"], true);
        replayed += 1;
    }
    assert_eq!(
        replayed,
        all_cases.len(),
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

/// What:
///     Replays each captured case that ends by skipping the controls,
///     with a host that refuses to make a build context.
///     A clone of the case carries that order in its stand-in scenario.
/// Why:
///     The build context is made inside a folder of the checkout that every run shares.
///     A skip builds nothing,
///     so it must not fail when that folder cannot be used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const c of cases.filter(skips)) assertCaseMatches(observe({ ...c, context: 'refused' }), c.expected);
/// ```
#[test]
fn planted_controls_command_skip_needs_no_build_context() {
    let fixture_value: Value = fixture();
    let mut replayed: usize = 0;
    for case in cases(&fixture_value).iter() {
        // Only a skipped run is under test: every other case either runs the controls or is refused earlier.
        if !text(&case["expected"], "stdout").starts_with("Planted controls skipped") {
            continue;
        }
        let case_name: String = text(case, "name");
        // What:     `clone()` copies the whole JSON case, so the next line can change the copy.
        // Why:      The captured case itself stays as recorded.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const refused = structuredClone(c);
        // ```
        let mut refused: Value = case.clone();
        refused["input"]["standIn"]["context"] = Value::from("refused");
        let observed: ObservedCase = observe_operation(&refused);
        assert_case_matches(case_name.as_str(), &observed, &case["expected"], true);
        replayed += 1;
    }
    assert!(replayed > 0, "the command fixture holds skipping cases");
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
