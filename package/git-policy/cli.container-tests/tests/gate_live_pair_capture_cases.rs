//! What:
//!  Replay every committed TypeScript gate live pair reference case against the Rust port,
//!  with separate controls for the suite,
//!  Clippy,
//!  both failures and deadline termination.
//! Why:
//!  The captured corpus is the durable oracle for the live pair contract,
//!  and the focused controls prove each failure branch reaches the real runner.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // The captured native-gate-checks and native-gate-container unit tests around the live pair.
//! ```

use monochromatic_empty_home as _;

/// Import the shared corpus helpers.
#[path = "gate_live_pair_fixture_support/gate_live_pair_support_common.rs"]
mod gate_live_pair_support_common;

/// Import the case replay implementation.
#[path = "gate_live_pair_fixture_support/gate_live_pair_support_replay.rs"]
mod gate_live_pair_support_replay;

/// Import the observed replay record.
use gate_live_pair_support_common::ReplayOutput;
/// Import the corpus readers and replay function.
use gate_live_pair_support_common::case_named;
use gate_live_pair_support_common::load_corpus;
use gate_live_pair_support_replay::replay_case;
/// Import JSON values for fixture comparisons.
use serde_json::Value;
/// Import durations for the deadline timing control.
use std::time::Duration;

/// Wall time margin allowed past the fixed 1200 ms deadline in tests.
const DEADLINE_TEST_MARGIN: Duration = Duration::from_secs(20);

/// Replay one named case and compare its whole observed shape with the fixture.
async fn assert_named_case_matches(name: &str) -> ReplayOutput {
    let corpus: Value = load_corpus();
    let case: &Value = case_named(&corpus, name);
    let output: ReplayOutput = replay_case(case).await;
    assert_eq!(
        output.actual, case["expected"],
        "live pair case {name} matches the captured TypeScript result"
    );
    return output;
}

/// Replay every captured case and compare the whole observed JSON shape.
#[tokio::test]
async fn captured_live_pair_cases_match_the_reference_corpus() {
    let corpus: Value = load_corpus();
    let cases: &Vec<Value> = corpus["cases"].as_array().expect("corpus cases array");
    let mut replayed: usize = 0;
    for case in cases {
        let name: &str = case["name"].as_str().expect("case name is a string");
        assert_named_case_matches(name).await;
        replayed += 1;
    }
    assert!(replayed > 0, "the corpus holds at least one replayed case");
}

/// Check the successful no-filter pair generates both commands and records IDs.
#[tokio::test]
async fn accepted_no_filter_pair_matches_command_generation_and_manifest() {
    let output: ReplayOutput = assert_named_case_matches("accepted-both-pass-no-filter").await;
    assert!(
        !output.elapsed.is_zero(),
        "the pair call took measurable time"
    );
}

/// Check the filter changes only the suite command after the image.
#[tokio::test]
async fn accepted_filter_pair_matches_suite_command_only() {
    let _output: ReplayOutput = assert_named_case_matches("accepted-both-pass-with-filter").await;
}

/// Check a suite failure alone names the test run and nothing else.
#[tokio::test]
async fn rejected_suite_failure_names_the_test_run() {
    let _output: ReplayOutput = assert_named_case_matches("rejected-suite-failure").await;
}

/// Check a Clippy failure alone quotes its captured diagnostic.
#[tokio::test]
async fn rejected_clippy_failure_names_clippy_and_quotes_capture() {
    let _output: ReplayOutput = assert_named_case_matches("rejected-clippy-failure").await;
}

/// Check both failing checks are named in the refusal order.
#[tokio::test]
async fn rejected_both_failures_name_both_checks() {
    let _output: ReplayOutput = assert_named_case_matches("rejected-both-fail").await;
}

/// Check a suite deadline termination stops the client and removes its container.
#[tokio::test]
async fn rejected_suite_deadline_terminates_and_records_timing() {
    let corpus: Value = load_corpus();
    let case: &Value = case_named(&corpus, "rejected-suite-stops-at-deadline");
    let deadline: u64 = case["input"]["deadlineMilliseconds"]
        .as_u64()
        .expect("deadline input is a whole number");
    let output: ReplayOutput = replay_case(case).await;
    assert_eq!(output.actual, case["expected"], "suite deadline case");
    assert!(
        output.elapsed >= Duration::from_millis(deadline),
        "the suite deadline was reached before the call answered"
    );
    assert!(
        output.elapsed < Duration::from_millis(deadline) + DEADLINE_TEST_MARGIN,
        "the suite deadline call returned inside the test margin"
    );
}

/// Check a Clippy deadline termination stops the client and removes its container.
#[tokio::test]
async fn rejected_clippy_deadline_terminates_and_records_timing() {
    let corpus: Value = load_corpus();
    let case: &Value = case_named(&corpus, "rejected-clippy-stops-at-deadline");
    let deadline: u64 = case["input"]["deadlineMilliseconds"]
        .as_u64()
        .expect("deadline input is a whole number");
    let output: ReplayOutput = replay_case(case).await;
    assert_eq!(output.actual, case["expected"], "clippy deadline case");
    assert!(
        output.elapsed >= Duration::from_millis(deadline),
        "the Clippy deadline was reached before the call answered"
    );
    assert!(
        output.elapsed < Duration::from_millis(deadline) + DEADLINE_TEST_MARGIN,
        "the Clippy deadline call returned inside the test margin"
    );
}
