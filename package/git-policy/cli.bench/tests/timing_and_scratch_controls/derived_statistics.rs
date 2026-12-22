//! What:
//!  Replays the paired delta cases captured from the current TypeScript
//!  statistics module.
//! Why:
//!  Failed rounds on either side must leave later twins paired and the summary
//!  must keep the median,
//!  p95 and maximum of the deltas.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(pairedDeltas({ direct, wrapped })).toEqual([7, 7]);
//! expect(pairedDeltaSummary([1, 2, 3, 4, 100])).toEqual({ median: 3, p95: 100, maximum: 100 });
//! ```

/// Shared fixture readers.
use crate::fixture_support::{
    case_by_id,
    expected_value,
    input_as,
    load_fixture,
};
/// The pure paired delta calculations under replay.
use git_policy_cli_bench::latency_statistics::{
    PairedDeltaSummary,
    RoundSample,
    paired_delta_summary,
    paired_deltas,
};
/// Typed deserialization of the paired input.
use serde::Deserialize;

/// The captured derived statistics cases.
const STATISTICS_FIXTURE: &str =
    include_str!("../../fixtures/complete-measurement-controls/derived-statistics-cases.json");

/// The input shape of the paired delta case.
#[derive(Debug, Deserialize)]
struct PairedInput {
    /// Direct samples with their rounds.
    direct: Vec<RoundSample>,
    /// Wrapped samples with their rounds.
    wrapped: Vec<RoundSample>,
}

/// A round that failed on one side leaves the later rounds paired with their own twins.
#[test]
fn a_round_that_failed_on_one_side_leaves_the_later_rounds_paired_with_their_own_twins() {
    let fixture = load_fixture(STATISTICS_FIXTURE);
    let case = case_by_id(&fixture, "paired-deltas-failed-sides-pair-later-twins");
    let input: PairedInput = input_as(case);
    let actual: Vec<f64> = paired_deltas(input.direct.as_slice(), input.wrapped.as_slice());
    assert_eq!(actual, expected_value::<Vec<f64>>(case));
}

/// The summary reports the median,
/// p95 and maximum of the deltas.
#[test]
fn the_summary_reports_the_median_p95_and_maximum_of_the_deltas() {
    let fixture = load_fixture(STATISTICS_FIXTURE);
    let case = case_by_id(&fixture, "paired-delta-summary-median-p95-maximum");
    let deltas: Vec<f64> = input_as(case);
    let actual: PairedDeltaSummary = paired_delta_summary(deltas.as_slice())
        .expect("the captured delta list is nonempty");
    assert_eq!(actual, expected_value::<PairedDeltaSummary>(case));
}
