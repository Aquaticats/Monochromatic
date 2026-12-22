//! What:
//!  Shared reading of the complete measurement control fixture JSON documents.
//! Why:
//!  The baseline replay,
//!  derived judge cases and judge-to-line chain select cases and typed expectations
//!  through one reader so a missing or renamed case fails every caller.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function loadFixture(text: string): Fixture { return JSON.parse(text); }
//! ```

/// The requirement violation record compared across fixtures.
use git_policy_cli_bench::latency_judging::BoundViolation;
/// The scenario report and statistic records compared across fixtures.
use git_policy_cli_bench::latency_scenario_report::ScenarioReport;
/// The sample,
/// summary and paired delta records compared across fixtures.
use git_policy_cli_bench::latency_statistics::{
    PairedDeltaSummary,
    SampleSummary,
};
/// The JSON value tree and deserialization traits typed cases need.
use serde::{
    Deserialize,
    de::DeserializeOwned,
};
/// The parsed JSON document type.
use serde_json::Value;

/// Greatest difference allowed between a timing value captured through JSON and
/// the same value rebuilt in Rust.
///
/// The committed fixture stores TypeScript decimal numbers.
/// The dependency set
/// parses JSON without the exact float round-trip feature,
/// so a fractional timing
/// value can land one adjacent double away from the same decimal parsed by another
/// reader.
/// A difference under a picosecond is this serialization boundary,
/// while every verdict,
/// round number,
/// label and printed line still compares exactly.
pub const FLOAT_TOLERANCE_MILLISECONDS: f64 = 1.0e-9;

/// The byte-identical copy of the checked-in native latency baseline.
pub const BASELINE_FIXTURE: &str =
    include_str!("../../fixtures/complete-measurement-controls/native-latency-2026-10-20.json");

/// One scenario of the recorded baseline,
/// as `perf/native-latency-*.json` stores it.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordedScenario {
    /// Scenario name the report describes.
    pub scenario: String,
    /// Direct elapsed milliseconds in recorded order.
    pub raw_direct: Vec<f64>,
    /// Wrapped elapsed milliseconds in recorded order.
    pub raw_wrapped: Vec<f64>,
}

/// The recorded baseline document with its report list.
#[derive(Debug, Deserialize)]
pub struct RecordedBaseline {
    /// Every scenario the baseline run recorded.
    pub report: Vec<RecordedScenario>,
}

/// Read the recorded baseline copy into its typed scenario list.
pub fn load_baseline() -> RecordedBaseline {
    return serde_json::from_str::<RecordedBaseline>(BASELINE_FIXTURE)
        .expect("the recorded baseline fixture parses");
}

/// Read the fixture text into one JSON value.
pub fn load_fixture(source: &str) -> Value {
    return serde_json::from_str(source).expect("the committed fixture is valid JSON");
}

/// What:
///  Return the fixture's `cases` array.
/// Why:
///  Every captured fixture stores one case per captured input and expected result.
pub fn cases(fixture: &Value) -> &[Value] {
    let Some(array) = fixture.get("cases").and_then(Value::as_array) else {
        panic!("fixture holds a cases array");
    };
    return array.as_slice();
}

/// What:
///  Return one case's operation name.
/// Why:
///  Tests select only the captured cases belonging to the operation they exercise.
pub fn operation(case: &Value) -> &str {
    let Some(text) = case.get("operation").and_then(Value::as_str) else {
        panic!("fixture case holds an operation string");
    };
    return text;
}

/// What:
///  Return one case's stable identifier.
/// Why:
///  Assertion messages name the case that failed.
pub fn case_id(case: &Value) -> &str {
    let Some(text) = case.get("id").and_then(Value::as_str) else {
        panic!("fixture case holds an id string");
    };
    return text;
}

/// What:
///  Return one case selected by its stable identifier.
/// Why:
///  A missing case must fail instead of silently skipping a proof.
pub fn case_by_id<'a>(
    fixture: &'a Value,
    wanted: &str,
) -> &'a Value {
    for case in cases(fixture) {
        if case_id(case) == wanted {
            return case;
        }
    }
    panic!("fixture holds case {wanted}");
}

/// What:
///  Deserialize one case's input into a typed Rust value.
/// Why:
///  Tests call the production functions with the same shape the corpus recorded.
pub fn input_as<T: DeserializeOwned>(case: &Value) -> T {
    let Some(value) = case.get("input") else {
        panic!("fixture case {} holds an input", case_id(case));
    };
    return serde_json::from_value(value.clone())
        .expect("fixture input matches the operation type");
}

/// What:
///  Deserialize one case's expected `value` into a typed Rust value.
/// Why:
///  A successful result is compared against the recorded output through its own type.
pub fn expected_value<T: DeserializeOwned>(case: &Value) -> T {
    let Some(expected) = case.get("expected").and_then(|value| { return value.get("value"); }) else {
        panic!("fixture case {} expects a value", case_id(case));
    };
    return serde_json::from_value(expected.clone())
        .expect("fixture expected value matches the operation type");
}

/// Assert two timing values agree inside the JSON serialization tolerance.
pub fn assert_milliseconds_match(
    actual: f64,
    expected: f64,
    context: &str,
) {
    assert!(
        (actual - expected).abs() <= FLOAT_TOLERANCE_MILLISECONDS,
        "{context}: actual {actual} differs from expected {expected}"
    );
}

/// Assert two sample summaries agree field by field.
fn assert_summary_matches(
    actual: &SampleSummary,
    expected: &SampleSummary,
    context: &str,
) {
    assert_milliseconds_match(actual.median, expected.median, context);
    assert_milliseconds_match(actual.p95, expected.p95, context);
    assert_milliseconds_match(
        actual.median_absolute_deviation,
        expected.median_absolute_deviation,
        context,
    );
}

/// Assert two paired delta summaries agree field by field.
fn assert_paired_delta_matches(
    actual: &PairedDeltaSummary,
    expected: &PairedDeltaSummary,
    context: &str,
) {
    assert_milliseconds_match(actual.median, expected.median, context);
    assert_milliseconds_match(actual.p95, expected.p95, context);
    assert_milliseconds_match(actual.maximum, expected.maximum, context);
}

/// Assert two number lists agree at every position.
fn assert_values_match(
    actual: &[f64],
    expected: &[f64],
    context: &str,
) {
    assert_eq!(actual.len(), expected.len(), "{context}: value count");
    for (position, value) in actual.iter().enumerate() {
        assert_milliseconds_match(*value, expected[position], context);
    }
}

/// Assert two scenario reports agree at every recorded field.
pub fn assert_report_matches(
    actual: &ScenarioReport,
    expected: &ScenarioReport,
    context: &str,
) {
    assert_eq!(actual.scenario, expected.scenario, "{context}: scenario name");
    assert_eq!(actual.kind, expected.kind, "{context}: scenario kind");
    assert_summary_matches(&actual.direct, &expected.direct, context);
    assert_summary_matches(&actual.wrapped, &expected.wrapped, context);
    assert_milliseconds_match(
        actual.added_median_milliseconds,
        expected.added_median_milliseconds,
        context,
    );
    assert_milliseconds_match(
        actual.added_p95_milliseconds,
        expected.added_p95_milliseconds,
        context,
    );
    assert_paired_delta_matches(&actual.paired_delta, &expected.paired_delta, context);
    assert_eq!(
        actual.paired_rounds.len(),
        expected.paired_rounds.len(),
        "{context}: paired round count"
    );
    for (position, round) in actual.paired_rounds.iter().enumerate() {
        let expected_round = expected.paired_rounds[position];
        assert_eq!(round.round, expected_round.round, "{context}: round number");
        assert_milliseconds_match(round.direct, expected_round.direct, context);
        assert_milliseconds_match(round.wrapped, expected_round.wrapped, context);
    }
    assert_values_match(&actual.raw_direct, &expected.raw_direct, context);
    assert_values_match(&actual.raw_wrapped, &expected.raw_wrapped, context);
    assert_values_match(&actual.raw_paired_deltas, &expected.raw_paired_deltas, context);
}

/// Assert two violation lists agree in order and every field.
pub fn assert_violations_match(
    actual: &[BoundViolation],
    expected: &[BoundViolation],
    context: &str,
) {
    assert_eq!(actual.len(), expected.len(), "{context}: violation count");
    for (position, violation) in actual.iter().enumerate() {
        let expected_violation: &BoundViolation = &expected[position];
        assert_eq!(
            violation.scenario, expected_violation.scenario,
            "{context}: scenario"
        );
        assert_eq!(
            violation.statistic, expected_violation.statistic,
            "{context}: statistic"
        );
        assert_milliseconds_match(violation.value, expected_violation.value, context);
        assert_milliseconds_match(violation.limit, expected_violation.limit, context);
        assert_eq!(violation.round, expected_violation.round, "{context}: round");
        match (violation.native_milliseconds, expected_violation.native_milliseconds) {
            (Some(actual_native), Some(expected_native)) => {
                assert_milliseconds_match(actual_native, expected_native, context);
            }
            (actual_native, expected_native) => {
                assert_eq!(actual_native, expected_native, "{context}: native time");
            }
        }
    }
}
