//! What:
//!  Replays `fixtures/latency-statistics/statistics.json` against the pure sample statistics.
//! Why:
//!  The fixture pins finite,
//!  fractional,
//!  empty,
//!  single-sample,
//!  pairing and summary cases.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of statisticsFixture.cases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

/// Shared fixture reading and typed expected values.
use crate::support::{
    case_id,
    cases_with_operation,
    expected_error,
    expected_value,
    input_as,
    load_fixture,
};
/// The pure statistics and records under replay.
use git_policy_cli_bench::latency_statistics::{
    PairedDeltaSummary,
    PairedRound,
    RoundSample,
    SampleSetError,
    SampleSummary,
    median,
    median_absolute_deviation,
    paired_delta_summary,
    paired_deltas,
    paired_rounds,
    percentile95,
    summary,
};
/// The `direct` and `wrapped` sample lists paired operations accept.
use serde::Deserialize;

/// The committed statistics fixture document.
const STATISTICS_FIXTURE: &str = include_str!("../../fixtures/latency-statistics/statistics.json");

/// The input shape of `pairedRounds` and `pairedDeltas`.
#[derive(Debug, Deserialize)]
struct PairedInput {
    /// Successful direct samples with their rounds.
    direct: Vec<RoundSample>,
    /// Successful wrapped samples with their rounds.
    wrapped: Vec<RoundSample>,
}

/// The median of every captured sample set matches or rejects with the captured error.
#[test]
fn median_matches_captured_cases() {
    let fixture = load_fixture(STATISTICS_FIXTURE);
    for case in cases_with_operation(&fixture, "median") {
        let samples: Vec<f64> = input_as(case);
        match median(samples.as_slice()) {
            Ok(actual) => assert_eq!(actual, expected_value::<f64>(case), "{}", case_id(case)),
            Err(error) => assert_error(case, &error),
        }
    }
}

/// The nearest-rank p95 of every captured sample set matches or rejects with the captured error.
#[test]
fn percentile95_matches_captured_cases() {
    let fixture = load_fixture(STATISTICS_FIXTURE);
    for case in cases_with_operation(&fixture, "percentile95") {
        let samples: Vec<f64> = input_as(case);
        match percentile95(samples.as_slice()) {
            Ok(actual) => assert_eq!(actual, expected_value::<f64>(case), "{}", case_id(case)),
            Err(error) => assert_error(case, &error),
        }
    }
}

/// The median absolute deviation matches or rejects with the captured error.
#[test]
fn median_absolute_deviation_matches_captured_cases() {
    let fixture = load_fixture(STATISTICS_FIXTURE);
    for case in cases_with_operation(&fixture, "medianAbsoluteDeviation") {
        let samples: Vec<f64> = input_as(case);
        match median_absolute_deviation(samples.as_slice()) {
            Ok(actual) => assert_eq!(actual, expected_value::<f64>(case), "{}", case_id(case)),
            Err(error) => assert_error(case, &error),
        }
    }
}

/// The summary matches or rejects with the captured error.
#[test]
fn summary_matches_captured_cases() {
    let fixture = load_fixture(STATISTICS_FIXTURE);
    for case in cases_with_operation(&fixture, "summary") {
        let samples: Vec<f64> = input_as(case);
        match summary(samples.as_slice()) {
            Ok(actual) => assert_eq!(
                actual,
                expected_value::<SampleSummary>(case),
                "{}",
                case_id(case)
            ),
            Err(error) => assert_error(case, &error),
        }
    }
}

/// The paired rounds match by sample number and preserve the wrapped order.
#[test]
fn paired_rounds_match_captured_cases() {
    let fixture = load_fixture(STATISTICS_FIXTURE);
    for case in cases_with_operation(&fixture, "pairedRounds") {
        let paired: PairedInput = input_as(case);
        let actual: Vec<PairedRound> =
            paired_rounds(paired.direct.as_slice(), paired.wrapped.as_slice());
        assert_eq!(
            actual,
            expected_value::<Vec<PairedRound>>(case),
            "{}",
            case_id(case)
        );
    }
}

/// The paired deltas match the wrapped-minus-direct values of matched rounds.
#[test]
fn paired_deltas_match_captured_cases() {
    let fixture = load_fixture(STATISTICS_FIXTURE);
    for case in cases_with_operation(&fixture, "pairedDeltas") {
        let paired: PairedInput = input_as(case);
        let actual: Vec<f64> = paired_deltas(paired.direct.as_slice(), paired.wrapped.as_slice());
        assert_eq!(
            actual,
            expected_value::<Vec<f64>>(case),
            "{}",
            case_id(case)
        );
    }
}

/// The paired delta summary matches or rejects with the captured error.
#[test]
fn paired_delta_summary_matches_captured_cases() {
    let fixture = load_fixture(STATISTICS_FIXTURE);
    for case in cases_with_operation(&fixture, "pairedDeltaSummary") {
        let deltas: Vec<f64> = input_as(case);
        match paired_delta_summary(deltas.as_slice()) {
            Ok(actual) => assert_eq!(
                actual,
                expected_value::<PairedDeltaSummary>(case),
                "{}",
                case_id(case)
            ),
            Err(error) => assert_error(case, &error),
        }
    }
}

/// A captured error compared against the Rust error's class name and exact message.
fn assert_error(
    case: &serde_json::Value,
    error: &SampleSetError,
) {
    let (expected_name, expected_message) = expected_error(case);
    assert_eq!(error.name(), expected_name, "{}", case_id(case));
    assert_eq!(error.to_string(), expected_message, "{}", case_id(case));
}
