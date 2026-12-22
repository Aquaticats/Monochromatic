//! What:
//!  Order statistics of one scenario's latency samples and the paired rounds of a direct-versus-wrapped run.
//! Why:
//!  The benchmark reports a median,
//!  a nearest-rank p95 and a median absolute deviation for each side,
//!  and a commit requirement needs each direct sample beside its wrapped twin.
//!  Keeping these calculations pure lets tests check recorded and fractional values without running Git.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { median, percentile95, medianAbsoluteDeviation, summary, pairedRounds, pairedDeltas, pairedDeltaSummary } from './native-perf-statistics.ts';
//! ```

/// What:
///  `serde` is Rust's data-format library;
///  `Serialize` turns a value into a format's output and `Deserialize` reads one back.
///  Siblings a reader might expect are `std::fmt::Display` and `std::str::FromStr`.
/// Why:
///  The fixture corpus and the benchmark report use the same JSON field names,
///  so the pure records derive their readers and writers instead of duplicating a mapping.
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
///  `HashMap` is a hash table from one key type to one value type.
///  Its sibling `BTreeMap` keeps keys sorted,
///  which the pairing does not need.
/// Why:
///  Direct samples are looked up by their round number while wrapped samples keep their measured order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const directByRound = new Map<number, number>();
/// ```
use std::collections::HashMap;
/// What:
///  `Error` is Rust's trait for a typed failure that formats as a message and can name a cause.
///  A trait is close to a TypeScript interface.
/// Why:
///  An unanswerable sample set is reported through the standard error channel without an extra crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SampleSetError extends Error {}
/// ```
use std::error::Error;
/// What:
///  `fmt` supplies `Display` and `Formatter`,
///  Rust's equivalent of implementing a value's printable text.
/// Why:
///  `SampleSetError` must print the exact sentence the TypeScript error prints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// override toString(): string { return this.message; }
/// ```
use std::fmt;

/// What:
///  `HIGH_PERCENTILE` is the fraction of samples at or below the reported high percentile.
///       `f64` is a 64-bit floating-point number (siblings `f32`,
///  `u64`);
///  measurements keep fractional milliseconds and share JavaScript's double precision.
/// Why:
///  The nearest-rank arithmetic multiplies by this fraction before taking the ceiling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HIGH_PERCENTILE = 0.95;
/// ```
const HIGH_PERCENTILE: f64 = 0.95;

/// What:
///  `SampleSetError` says a statistic was asked of a sample set that cannot answer it,
///  such as an empty set.
/// Why:
///  An empty or unmatched set must fail as its own error class rather than as a silent zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export class SampleSetError extends Error { override name = 'SampleSetError'; }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SampleSetError {
    /// What:
    ///  `IndexOutsideSet` is the only failure:
    ///  a requested position is negative or past the end of the sorted samples.
    ///       `index` is a signed integer (siblings `i32`,
    ///  `u32`,
    ///  `usize`) because an empty set asks for `-1`;
    ///  `sample_count` is a `usize`,
    ///  the list-length type every Rust slice uses (siblings `u32`,
    ///  `u64`).
    /// Why:
    ///  The message names both the requested index and the set length,
    ///  matching the recorded `Sample index -1 is outside a set of 0 samples.` text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new SampleSetError(`Sample index ${String(index)} is outside a set of ${String(sorted.length)} samples.`);
    /// ```
    IndexOutsideSet {
        /// Requested position,
        /// negative when an empty set asks for its upper middle sample.
        index: i64,
        /// Number of sorted samples available in the set.
        sample_count: usize,
    },
}

/// What:
///  `impl SampleSetError` attaches small queries to the error class.
/// Why:
///  Callers classify the failure without parsing its message text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// SampleSetError.name;
/// ```
impl SampleSetError {
    /// What:
    ///  Return the stable error class name the TypeScript error carries.
    /// Why:
    ///  A fixture or log can distinguish an unanswerable statistic from an unrelated error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name; // 'SampleSetError'
    /// ```
    pub fn name(&self) -> &'static str {
        return "SampleSetError";
    }
}

/// What:
///  `impl fmt::Display for SampleSetError` supplies the exact printable sentence.
/// Why:
///  The fixture corpus records the message and a caller's log must match it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return this.message;
/// ```
impl fmt::Display for SampleSetError {
    /// What:
    ///  Write the index and set length into the shared error sentence.
    /// Why:
    ///  `formatter` is borrowed only for this write and returns its formatting result.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return `Sample index ${String(index)} is outside a set of ${String(sample_count)} samples.`;
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        match self {
            SampleSetError::IndexOutsideSet {
                index,
                sample_count,
            } => {
                // What: `write!` writes the interpolated sentence into the formatter.
                // Why:  the caller renders the exact class message.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return `Sample index ${index} is outside a set of ${sample_count} samples.`;
                // ```
                return write!(
                    formatter,
                    "Sample index {index} is outside a set of {sample_count} samples."
                );
            }
        }
    }
}

/// What:
///  `impl Error for SampleSetError` marks the class as a standard typed failure.
/// Why:
///  Callers can propagate it with `?` and print it without converting it to text first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SampleSetError extends Error {}
/// ```
impl Error for SampleSetError {}

/// What:
///  Read one sample from an ascending set,
///  returning the error instead of an absent value when the index is outside it.
///       `&[f64]` borrows a contiguous slice of floating-point samples (siblings `Vec<f64>`,
///  `&[f32]`).
/// Why:
///  Both the median and the percentile request `-1` on an empty set,
///  and the error message must name that index and the set's length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sampleAt({ sorted, index }) { const sample = sorted[index]; if (sample === undefined) throw new SampleSetError(...); return sample; }
/// ```
fn sample_at(
    sorted: &[f64],
    index: i64,
) -> Result<f64, SampleSetError> {
    // What: A negative index or an index at or past `len()` is outside the set.
    // Why:  Rust would panic on a negative slice index, so the check runs before the cast.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (index < 0 || index >= sorted.length) throw new SampleSetError(...);
    // ```
    if index < 0 || (index as usize) >= sorted.len() {
        // What: `Err(...)` builds the failure variant of `Result`.
        // Why:  the caller must see the unanswerable set rather than a made-up sample.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new SampleSetError(...);
        // ```
        return Err(SampleSetError::IndexOutsideSet {
            index,
            sample_count: sorted.len(),
        });
    }
    // What: Dereference the slice at the checked position; `f64` is copied out.
    // Why:  the value has no ownership to transfer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return sorted[index];
    // ```
    let value: f64 = sorted[index as usize];
    return Ok(value);
}

/// What:
///  Copy a sample set into ascending order without changing the caller's samples.
///       `Vec<f64>` is an owned growable list of floating-point values (siblings `&[f64]`,
///  `[f64; N]`).
/// Why:
///  The median and p95 read fixed middle and rank positions,
///  and raw samples must keep the order they were measured in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return samples.toSorted((left, right) => left - right);
/// ```
fn ascending(samples: &[f64]) -> Vec<f64> {
    // What: `.to_vec()` allocates an owned copy of the borrowed slice.
    // Why:  sorting the copy leaves the caller's order untouched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sorted = [...samples];
    // ```
    let mut sorted: Vec<f64> = samples.to_vec();
    // What: `sort_by(f64::total_cmp)` sorts ascending with a total order over all bit patterns.
    // Why:  finite latency samples sort numerically, matching JavaScript's ascending comparator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // sorted.sort((left, right) => left - right);
    // ```
    sorted.sort_by(f64::total_cmp);
    return sorted;
}

/// What:
///  Middle sample of a set,
///  or the mean of the two middle samples of an even-sized set.
/// Why:
///  The benchmark reports the median of each side and uses it in the added-median figure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function median(samples: readonly number[]): number
/// ```
pub fn median(samples: &[f64]) -> Result<f64, SampleSetError> {
    // What: Sort a copy so positions can be read without reordering the input.
    // Why:  the caller's raw sample array stays in measurement order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sorted = ascending(samples);
    // ```
    let sorted: Vec<f64> = ascending(samples);
    // What: `length` is the count of samples and `middle` its floor-halved position.
    // Why:  both the odd and even branches read from these positions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const middle = Math.floor(sorted.length / 2);
    // ```
    let length: usize = sorted.len();
    let middle: usize = length / 2;
    // What: An even length averages the two middle samples; an empty set lands here too.
    // Why:  zero samples asks for index `-1` and must fail with the recorded message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (sorted.length % 2 === 0) return (sorted[middle - 1] + sorted[middle]) / 2;
    // ```
    if length % 2 == 0 {
        // What: The first `?` propagates a `SampleSetError` from the lower sample lookup.
        // Why:  an empty set has no lower sample, so the error leaves this function before arithmetic.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lower = sampleAt({ sorted, index: middle - 1 });
        // ```
        let lower: f64 = sample_at(sorted.as_slice(), middle as i64 - 1)?;
        let upper: f64 = sample_at(sorted.as_slice(), middle as i64)?;
        return Ok((lower + upper) / 2.0);
    }
    return sample_at(sorted.as_slice(), middle as i64);
}

/// What:
///  Nearest-rank 95th percentile of a sample set.
/// Why:
///  A forwarded command is judged by the added p95,
///  and the rank includes the maximum at ten samples while skipping it at twenty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function percentile95(samples: readonly number[]): number
/// ```
pub fn percentile95(samples: &[f64]) -> Result<f64, SampleSetError> {
    // What: Sort a copy so the rank lookup reads ascending values.
    // Why:  the caller keeps measurement order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sorted = ascending(samples);
    // ```
    let sorted: Vec<f64> = ascending(samples);
    // What: `length` is the sample count.
    // Why:  an empty set requests `-1` through the same out-of-set error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return sampleAt({ sorted, index: ... });
    // ```
    let length: usize = sorted.len();
    if length == 0 {
        return sample_at(sorted.as_slice(), -1);
    }
    // What: `rank` is `ceil(0.95 * length) - 1`, capped at the last sample's index.
    // Why:  nearest-rank semantics keep the last sample for a rank at or past the end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const index = Math.min(sorted.length - 1, Math.ceil(0.95 * sorted.length) - 1);
    // ```
    let length_as_number: f64 = length as f64;
    let rank: i64 = (HIGH_PERCENTILE * length_as_number).ceil() as i64 - 1;
    let last_index: i64 = length as i64 - 1;
    let selected_index: i64 = rank.min(last_index);
    return sample_at(sorted.as_slice(), selected_index);
}

/// What:
///  Median of each sample's distance from the median.
/// Why:
///  One slow outlier should not inflate the reported spread,
///  so the benchmark reports median absolute deviation beside the median and p95.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function medianAbsoluteDeviation(samples: readonly number[]): number
/// ```
pub fn median_absolute_deviation(samples: &[f64]) -> Result<f64, SampleSetError> {
    // What: `centre` is the median every sample's distance is measured from.
    // Why:  distances are taken from the set's own middle value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const centre = median(samples);
    // ```
    let centre: f64 = median(samples)?;
    // What: An owned list holds one absolute distance for each original sample.
    // Why:  the distances are themselves sorted by a second median call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const distances = samples.map((value) => Math.abs(value - centre));
    // ```
    let mut distances: Vec<f64> = Vec::<f64>::with_capacity(samples.len());
    // `for sample in samples` borrows each value as `&f64`; `*sample` reads the number.
    for sample in samples {
        distances.push((*sample - centre).abs());
    }
    return median(distances.as_slice());
}

/// What:
///  `SampleSummary` is the report shape for one sample set:
///  its median,
///  nearest-rank p95 and median absolute deviation.
/// Why:
///  Both sides of a scenario store the same three figures in the report and the fixture corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Summary = { readonly median: number; readonly p95: number; readonly medianAbsoluteDeviation: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SampleSummary {
    /// What:
    ///  Middle value of the sample set in milliseconds.
    /// Why:
    ///  The report prints it as the direct or wrapped median.
    pub median: f64,
    /// What:
    ///  Nearest-rank 95th percentile in milliseconds.
    /// Why:
    ///  The forwarded requirement compares the two sides' p95 values.
    pub p95: f64,
    /// What:
    ///  Median of the samples' absolute distances from their median.
    /// Why:
    ///  It tells a reader how spread the measurements were.
    pub median_absolute_deviation: f64,
}

/// What:
///  Build the three reported statistics of one non-empty sample set.
/// Why:
///  The scenario report stores one summary for each side and callers should not repeat the formulas.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function summary(samples: readonly number[]): Summary
/// ```
pub fn summary(samples: &[f64]) -> Result<SampleSummary, SampleSetError> {
    // What: Compute the figures in the recorded order: median, p95, then deviation.
    // Why:  an empty set fails at the median with the recorded index and message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { median: median(samples), p95: percentile95(samples), medianAbsoluteDeviation: medianAbsoluteDeviation(samples) };
    // ```
    let middle: f64 = median(samples)?;
    let high: f64 = percentile95(samples)?;
    let spread: f64 = median_absolute_deviation(samples)?;
    return Ok(SampleSummary {
        median: middle,
        p95: high,
        median_absolute_deviation: spread,
    });
}

/// What:
///  `RoundSample` is one successful sample:
///  the round it was taken in and its elapsed milliseconds.
///       `sample` is a signed integer (siblings `u32`,
///  `usize`) because a round number comes from a counter,
///  and `elapsed` is an `f64` so fractional millisecond timings survive.
/// Why:
///  Pairing direct and wrapped samples needs the round beside the measurement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RoundSample = { readonly sample: number; readonly elapsed: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RoundSample {
    /// Round number in which this side succeeded.
    pub sample: i64,
    /// Measured elapsed milliseconds for this sample.
    pub elapsed: f64,
}

/// What:
///  `PairedRound` is one round whose direct and wrapped sides both succeeded.
/// Why:
///  A commit's allowed added time depends on that round's own direct time,
///  so the two numbers travel together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PairedRound = { readonly round: number; readonly direct: number; readonly wrapped: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PairedRound {
    /// Round number shared by both successful samples.
    pub round: i64,
    /// Direct Git's elapsed milliseconds in this round.
    pub direct: f64,
    /// Wrapper's elapsed milliseconds in this round.
    pub wrapped: f64,
}

/// What:
///  Match successful direct and wrapped samples by round,
///  keeping the wrapped samples' order.
/// Why:
///  A failed round on either side contributes nothing and must not shift the later pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function pairedRounds({ direct, wrapped }): readonly PairedRound[]
/// ```
pub fn paired_rounds(
    direct: &[RoundSample],
    wrapped: &[RoundSample],
) -> Vec<PairedRound> {
    // What: Map each direct round number to its elapsed time.
    // Why:  the wrapped loop then looks up its twin by round instead of by position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directByRound = new Map(direct.map((entry) => [entry.sample, entry.elapsed] as const));
    // ```
    let mut direct_by_round: HashMap<i64, f64> = HashMap::<i64, f64>::new();
    for entry in direct {
        // `entry` borrows one `RoundSample`; its fields are copied.
        direct_by_round.insert(entry.sample, entry.elapsed);
    }
    // What: Build one paired round for each wrapped sample that has a direct twin.
    // Why:  wrapped order decides the output order and unmatched samples are skipped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return wrapped.flatMap((entry) => { const partner = directByRound.get(entry.sample); return partner === undefined ? [] : [{ round: entry.sample, direct: partner, wrapped: entry.elapsed }]; });
    // ```
    let mut rounds: Vec<PairedRound> = Vec::<PairedRound>::new();
    for entry in wrapped {
        // What: `if let Some(...)` runs only when the round exists on the direct side.
        // Why:  a failed direct sample leaves no partner and contributes no pair.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (partner !== undefined) rounds.push({ round: entry.sample, direct: partner, wrapped: entry.elapsed });
        // ```
        if let Some(partner) = direct_by_round.get(&entry.sample) {
            // What: `*partner` reads the borrowed direct elapsed value out of the map.
            // Why:  `PairedRound` owns both numbers as plain `f64` fields.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // direct: partner
            // ```
            rounds.push(PairedRound {
                round: entry.sample,
                direct: *partner,
                wrapped: entry.elapsed,
            });
        }
    }
    return rounds;
}

/// What:
///  Wrapped minus direct milliseconds for each paired round.
/// Why:
///  The report stores the paired deltas' spread and the judge compares each round's delta with its bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function pairedDeltas({ direct, wrapped }): readonly number[]
/// ```
pub fn paired_deltas(
    direct: &[RoundSample],
    wrapped: &[RoundSample],
) -> Vec<f64> {
    // What: Pair the rounds first, using the same rule the report's round list uses.
    // Why:  every delta corresponds to one entry in `pairedRounds`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rounds = pairedRounds({ direct, wrapped });
    // ```
    let rounds: Vec<PairedRound> = paired_rounds(direct, wrapped);
    // What: Push one wrapped-minus-direct number per paired round.
    // Why:  raw paired deltas keep the same order as the paired rounds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rounds.map((round) => round.wrapped - round.direct);
    // ```
    let mut deltas: Vec<f64> = Vec::<f64>::with_capacity(rounds.len());
    for round in rounds {
        deltas.push(round.wrapped - round.direct);
    }
    return deltas;
}

/// What:
///  `PairedDeltaSummary` is the median,
///  p95 and maximum of a scenario's paired deltas.
/// Why:
///  The report shows how the commit deltas are spread while the requirement is judged on each round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PairedDeltaSummary = { readonly median: number; readonly p95: number; readonly maximum: number };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PairedDeltaSummary {
    /// Median paired delta in milliseconds.
    pub median: f64,
    /// Nearest-rank p95 of the paired deltas in milliseconds.
    pub p95: f64,
    /// Largest paired delta in milliseconds.
    pub maximum: f64,
}

/// What:
///  Summarize the paired deltas of a scenario,
///  failing when there is no paired round to summarize.
/// Why:
///  The report's commit figures have to show the spread and the worst round,
///  and an empty list must reject with `SampleSetError` rather than a made-up maximum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function pairedDeltaSummary(deltas: readonly number[]): PairedDeltaSummary
/// ```
pub fn paired_delta_summary(deltas: &[f64]) -> Result<PairedDeltaSummary, SampleSetError> {
    // What: Compute the median and p95 first, in the recorded order.
    // Why:  an empty list fails at the median before the maximum reduction runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // median: median(deltas), p95: percentile95(deltas)
    // ```
    let middle: f64 = median(deltas)?;
    let high: f64 = percentile95(deltas)?;
    // What: Start the maximum from the first delta, which exists because the median succeeded.
    // Why:  JavaScript's `reduce` with no initial value uses the first element the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const maximum = deltas.reduce((most, delta) => Math.max(most, delta));
    // ```
    let mut maximum: f64 = deltas[0];
    // What: `&deltas[1..]` borrows every later delta.
    // Why:  each later value may be the largest one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const delta of deltas.slice(1)) maximum = Math.max(maximum, delta);
    // ```
    for delta in &deltas[1..] {
        maximum = maximum.max(*delta);
    }
    return Ok(PairedDeltaSummary {
        median: middle,
        p95: high,
        maximum,
    });
}

/// Controls for the pure sample statistics stay out of release builds.
#[cfg(test)]
#[path = "latency_statistics_tests.rs"]
mod tests;
