//! What:
//!  The pure scenario report of the latency benchmark:
//!  statistic records for both sides,
//!  paired rounds,
//!  raw samples and the failures a run must keep.
//! Why:
//!  The benchmark's report JSON and human lines share these shapes,
//!  and tests can build a report from recorded samples without starting Git.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { scenarioReport, type ScenarioReport } from './native-perf-measure.ts';
//! ```

/// What:
///  The pure statistics the scenario report summarizes.
/// Why:
///  Both sides of one scenario and its paired deltas are computed by this one owner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { median, pairedDeltas, pairedDeltaSummary, pairedRounds, percentile95, summary, type RoundSample } from './native-perf-statistics.ts';
/// ```
use crate::latency_statistics::{
    PairedDeltaSummary,
    PairedRound,
    RoundSample,
    SampleSetError,
    SampleSummary,
    paired_delta_summary,
    paired_deltas,
    paired_rounds,
    summary,
};
/// What:
///  `serde` derives the JSON reader and writer for the report records.
///  Its sibling `std::fmt::Display` would print a different shape.
/// Why:
///  The report JSON and the fixture corpus name the fields in camelCase.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Serialize, Deserialize } from 'serde';
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///  `ScenarioKind` says which latency requirement applies:
///  `Forwarded` is judged by the added p95 and `Commit` by each paired round's own bound.
/// Why:
///  The judge and the human report line both branch on this one classification.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScenarioKind = 'forwarded' | 'commit';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScenarioKind {
    /// What:
    ///  A forwarded Git command that has no paired commit requirement.
    /// Why:
    ///  Its report line omits the paired-delta figures and the judge uses the added p95.
    Forwarded,
    /// What:
    ///  A commit arm whose every paired round has its own allowed added time.
    /// Why:
    ///  Its report line prints the paired-delta spread and the judge checks each round.
    Commit,
}

/// What:
///  `SampleFailure` records one sample whose Git command exited nonzero.
///       `scenario` and `stderr` are owned `String` buffers (siblings `&str`);
///  `wrapped` is a `bool`,
///  `sample` an `i64` round number,
///  and `status` an optional `i64` exit code.
/// Why:
///  The verdict names every failed square after the run,
///  and the report JSON keeps the failures in scenario order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SampleFailure = { readonly scenario: string; readonly wrapped: boolean; readonly sample: number; readonly status?: number; readonly stderr: string };
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SampleFailure {
    /// Scenario name the failed sample belongs to.
    pub scenario: String,
    /// Whether the wrapped arm failed;
    /// false means the direct arm.
    pub wrapped: bool,
    /// Round number the sample was taken in.
    pub sample: i64,
    /// Exit code when the command produced one;
    /// absent when it exited nonzero without a code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<i64>,
    /// Standard error text the failed command printed.
    pub stderr: String,
}

/// What:
///  `ScenarioReport` holds one scenario's statistics,
///  paired rounds and raw samples in the report's exact field shape.
///       Its lists are owned `Vec` buffers (siblings `&[T]`),
///  and its numbers are `f64` so fractional milliseconds survive.
/// Why:
///  The JSON output and the fixture corpus use this single record shape,
///  and the judge reads its paired rounds rather than the deltas alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScenarioReport = { readonly scenario: string; readonly kind: ScenarioKind; readonly direct: Summary; readonly wrapped: Summary; readonly addedMedianMilliseconds: number; readonly addedP95Milliseconds: number; readonly pairedDelta: PairedDeltaSummary; readonly pairedRounds: readonly PairedRound[]; readonly rawDirect: readonly number[]; readonly rawWrapped: readonly number[]; readonly rawPairedDeltas: readonly number[] };
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScenarioReport {
    /// Scenario name the report describes.
    pub scenario: String,
    /// Which latency requirement applies to this scenario.
    pub kind: ScenarioKind,
    /// Statistics of the direct side's successful samples.
    pub direct: SampleSummary,
    /// Statistics of the wrapped side's successful samples.
    pub wrapped: SampleSummary,
    /// Difference between the wrapped and direct medians.
    pub added_median_milliseconds: f64,
    /// Difference between the wrapped and direct p95 values.
    pub added_p95_milliseconds: f64,
    /// Spread and maximum of the paired deltas.
    pub paired_delta: PairedDeltaSummary,
    /// Rounds in which both sides succeeded,
    /// in wrapped order.
    pub paired_rounds: Vec<PairedRound>,
    /// Direct elapsed milliseconds in input order.
    pub raw_direct: Vec<f64>,
    /// Wrapped elapsed milliseconds in input order.
    pub raw_wrapped: Vec<f64>,
    /// Wrapped-minus-direct milliseconds in paired-round order.
    pub raw_paired_deltas: Vec<f64>,
}

/// What:
///  `ScenarioMeasurement` is one scenario's failed samples and,
///  when both sides had a paired round,
///  its report.
///       `entry` is an optional owned `ScenarioReport`,
///  absent when there was nothing to judge.
/// Why:
///  The benchmark records both pieces in scenario order and skips a missing report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScenarioMeasurement = { readonly failures: readonly SampleFailure[]; readonly entry?: ScenarioReport };
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScenarioMeasurement {
    /// Failed samples this scenario produced.
    pub failures: Vec<SampleFailure>,
    /// The scenario's report when at least one paired round succeeded.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entry: Option<ScenarioReport>,
}

/// What:
///  Read the elapsed milliseconds out of successful round samples.
/// Why:
///  The report stores the raw millisecond lists in the same order they were measured in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const directMilliseconds = direct.map((entry) => entry.elapsed);
/// ```
fn elapsed_values(samples: &[RoundSample]) -> Vec<f64> {
    // What: `Vec::<f64>::with_capacity` allocates room for exactly one number per sample.
    // Why:  the report keeps every successful sample's elapsed time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const values: number[] = [];
    // ```
    let mut values: Vec<f64> = Vec::<f64>::with_capacity(samples.len());
    for sample in samples {
        // `sample` borrows one record; `elapsed` is a copied `f64`.
        values.push(sample.elapsed);
    }
    return values;
}

/// What:
///  Build one scenario's report from its successful direct and wrapped samples.
/// Why:
///  The benchmark and the fixture corpus use the same pure aggregation,
///  including the error when an empty side or an empty paired set has no statistics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function scenarioReport({ scenario, kind, direct, wrapped }): ScenarioReport
/// ```
pub fn scenario_report(
    scenario: &str,
    kind: ScenarioKind,
    direct: &[RoundSample],
    wrapped: &[RoundSample],
) -> Result<ScenarioReport, SampleSetError> {
    // What: Raw elapsed lists and paired deltas are built before the summaries.
    // Why:  the report stores all three beside the computed statistics.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directMilliseconds = direct.map(elapsedOf);
    // const wrappedMilliseconds = wrapped.map(elapsedOf);
    // const deltas = pairedDeltas({ direct, wrapped });
    // ```
    let direct_milliseconds: Vec<f64> = elapsed_values(direct);
    let wrapped_milliseconds: Vec<f64> = elapsed_values(wrapped);
    let deltas: Vec<f64> = paired_deltas(direct, wrapped);
    // What: The direct summary comes first, then the wrapped summary.
    // Why:  an empty direct or wrapped list rejects with `SampleSetError` at this step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // direct: summary(directMilliseconds), wrapped: summary(wrappedMilliseconds)
    // ```
    let direct_summary: SampleSummary = summary(direct_milliseconds.as_slice())?;
    let wrapped_summary: SampleSummary = summary(wrapped_milliseconds.as_slice())?;
    // What: The added figures are the wrapped median/p95 minus the direct ones.
    // Why:
    //  the forwarded requirement reads the added p95 and the line prints both added figures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // addedMedianMilliseconds: median(wrappedMilliseconds) - median(directMilliseconds),
    // addedP95Milliseconds: percentile95(wrappedMilliseconds) - percentile95(directMilliseconds),
    // ```
    let added_median_milliseconds: f64 = wrapped_summary.median - direct_summary.median;
    let added_p95_milliseconds: f64 = wrapped_summary.p95 - direct_summary.p95;
    // What: `paired_delta_summary` rejects when no round has both sides.
    // Why:  a scenario with no paired round has no commit delta spread to report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pairedDelta: pairedDeltaSummary(deltas)
    // ```
    let paired_delta: PairedDeltaSummary = paired_delta_summary(deltas.as_slice())?;
    // What: Keep the paired rounds in the report beside the raw deltas.
    // Why:  the commit judge needs each round's own direct time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pairedRounds: pairedRounds({ direct, wrapped })
    // ```
    let paired_round_list: Vec<PairedRound> = paired_rounds(direct, wrapped);
    // What: `String::from(scenario)` copies the borrowed scenario name into an owned field.
    // Why:  the report outlives the caller's `&str`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { scenario, kind, direct: direct_summary, wrapped: wrapped_summary, ... };
    // ```
    return Ok(ScenarioReport {
        scenario: String::from(scenario),
        kind,
        direct: direct_summary,
        wrapped: wrapped_summary,
        added_median_milliseconds,
        added_p95_milliseconds,
        paired_delta,
        paired_rounds: paired_round_list,
        raw_direct: direct_milliseconds,
        raw_wrapped: wrapped_milliseconds,
        raw_paired_deltas: deltas,
    });
}

/// Controls for the scenario report stay out of release builds.
#[cfg(test)]
#[path = "latency_scenario_report_tests.rs"]
mod tests;
