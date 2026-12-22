//! What:
//!  The two latency requirements of the Git wrapper benchmark and the pure judge over a finished report.
//! Why:
//!  A forwarded command's added p95 stays strictly under two seconds,
//!  and each commit round may add at most the larger of five seconds and twice its direct time.
//!  Keeping the judge pure lets tests feed recorded or edited reports without slowing the wrapper.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { judge, commitDeltaBound, FORWARDED_BOUND_MILLISECONDS, ... } from './native-perf-judge.ts';
//! ```

/// What:
///  The report records the judge reads.
/// Why:
///  The judge branches on the scenario kind and reads each commit round's paired times.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioKind, ScenarioReport } from './native-perf-measure.ts';
/// ```
use crate::latency_scenario_report::{
    ScenarioKind,
    ScenarioReport,
};
/// What:
///  `serde` derives the JSON reader and writer for a bound violation.
///  Its sibling `std::fmt::Display` would print a different shape.
/// Why:
///  The verdict fixtures and the report JSON name optional round fields as absent keys.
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
///  `FORWARDED_BOUND_MILLISECONDS` is the strict upper bound for wrapper-added latency of a forwarded command.
///       `f64` is a 64-bit floating-point number (siblings `f32`,
///  `u32`) so fractional measurements compare without a cast.
/// Why:
///  The owner's measure requires added p95 strictly below 2000 ms,
///  and a value at or above this limit is a violation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const FORWARDED_BOUND_MILLISECONDS = 2_000;
/// ```
pub const FORWARDED_BOUND_MILLISECONDS: f64 = 2_000.0;

/// What:
///  `COMMIT_DELTA_BOUND_MILLISECONDS` is the floor of a commit's allowed added latency.
///       `f64` (siblings `f32`,
///  `u32`) shares the report's number type.
/// Why:
///  A commit that real Git finishes quickly may still gain up to five seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const COMMIT_DELTA_BOUND_MILLISECONDS = 5_000;
/// ```
pub const COMMIT_DELTA_BOUND_MILLISECONDS: f64 = 5_000.0;

/// What:
///  `COMMIT_DELTA_NATIVE_FACTOR` is how many times a commit's direct time may be added to it.
///       `f64` (siblings `f32`,
///  `u32`) is multiplied by fractional direct times.
/// Why:
///  The second arm of the commit measure allows twice real Git's own time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const COMMIT_DELTA_NATIVE_FACTOR = 2;
/// ```
pub const COMMIT_DELTA_NATIVE_FACTOR: f64 = 2.0;

/// What:
///  `FORWARDED_STATISTIC` is the statistic name a forwarded violation prints.
/// Why:
///  The fixture corpus and the human violation line use the exact label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FORWARDED_STATISTIC = 'added p95';
/// ```
const FORWARDED_STATISTIC: &str = "added p95";

/// What:
///  `COMMIT_STATISTIC` is the statistic name a commit violation prints.
/// Why:
///  It tells a reader the violation is one paired round rather than a percentile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMIT_STATISTIC = 'paired commit delta';
/// ```
const COMMIT_STATISTIC: &str = "paired commit delta";

/// What:
///  `BoundViolation` names one scenario requirement that reached its bound,
///  with the statistic,
///  the measured value and the limit.
///       `scenario` and `statistic` are owned `String` values (siblings `&str`),
///  `value` and `limit` are `f64`,
///  and the optional `round` and `native_milliseconds` belong only to commit rounds.
/// Why:
///  A verdict prints every broken requirement and a commit line names the round and direct time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BoundViolation = { readonly scenario: string; readonly statistic: string; readonly value: number; readonly limit: number; readonly round?: number; readonly nativeMilliseconds?: number };
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoundViolation {
    /// Scenario whose judged requirement was broken.
    pub scenario: String,
    /// Statistic that reached the bound.
    pub statistic: String,
    /// Measured statistic or paired delta in milliseconds.
    pub value: f64,
    /// Bound the measured value reached.
    pub limit: f64,
    /// Round of a paired commit sample;
    /// absent for a forwarded command.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub round: Option<i64>,
    /// Direct Git time of that commit round;
    /// absent for a forwarded command.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub native_milliseconds: Option<f64>,
}

/// What:
///  Compute one commit round's allowed added milliseconds.
/// Why:
///  The larger of the five-second floor and twice the direct time is the round's own bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function commitDeltaBound(nativeMilliseconds: number): number {
///   return Math.max(COMMIT_DELTA_BOUND_MILLISECONDS, COMMIT_DELTA_NATIVE_FACTOR * nativeMilliseconds);
/// }
/// ```
pub fn commit_delta_bound(native_milliseconds: f64) -> f64 {
    // What: Scale the direct time by the native factor before comparing with the floor.
    // Why:  the owner's measure is `max(5s, 2 * native)` per commit round.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scaled = COMMIT_DELTA_NATIVE_FACTOR * nativeMilliseconds;
    // ```
    let scaled: f64 = COMMIT_DELTA_NATIVE_FACTOR * native_milliseconds;
    // What: Return the larger of the scaled direct time and the fixed floor.
    // Why:  a fast direct commit still gets the five-second floor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.max(COMMIT_DELTA_BOUND_MILLISECONDS, scaled);
    // ```
    if scaled > COMMIT_DELTA_BOUND_MILLISECONDS {
        return scaled;
    }
    return COMMIT_DELTA_BOUND_MILLISECONDS;
}

/// What:
///  Judge every scenario report and return the broken requirements in report order.
/// Why:
///  Forwarded commands are judged on added p95 and commits round by round,
///  including a round whose direct time is 50 ms or 3000 ms.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function judge(report: readonly ScenarioReport[]): readonly BoundViolation[]
/// ```
pub fn judge(report: &[ScenarioReport]) -> Vec<BoundViolation> {
    // What: `violations` collects each broken requirement in the order it is found.
    // Why:  the verdict prints report order and, within a commit, round order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const violations: BoundViolation[] = [];
    // ```
    let mut violations: Vec<BoundViolation> = Vec::<BoundViolation>::new();
    for entry in report {
        // What: Match the scenario kind to choose the forwarded p95 rule or the commit round rule.
        // Why:  a commit slower than the forwarded bound still passes when each round is under its own bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (entry.kind !== 'commit') { ... } else { ... }
        // ```
        match entry.kind {
            ScenarioKind::Forwarded => {
                // What: A forwarded value at or above 2000 ms is a violation.
                // Why:  the requirement is strict, so equality reaches the bound.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (entry.addedP95Milliseconds >= FORWARDED_BOUND_MILLISECONDS) violations.push(...);
                // ```
                if entry.added_p95_milliseconds >= FORWARDED_BOUND_MILLISECONDS {
                    // What: `String::from` copies the statistic label into the owned violation.
                    // Why:  the violation outlives this loop iteration's borrowed report.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // violations.push({ scenario: entry.scenario, statistic: FORWARDED_STATISTIC, value: entry.addedP95Milliseconds, limit: FORWARDED_BOUND_MILLISECONDS });
                    // ```
                    violations.push(BoundViolation {
                        scenario: String::from(entry.scenario.as_str()),
                        statistic: String::from(FORWARDED_STATISTIC),
                        value: entry.added_p95_milliseconds,
                        limit: FORWARDED_BOUND_MILLISECONDS,
                        round: None,
                        native_milliseconds: None,
                    });
                }
            }
            ScenarioKind::Commit => {
                // What: Every paired round is checked against its own bound.
                // Why:  the slowest round decides, not the p95 or median of the arm.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (const round of entry.pairedRounds) { ... }
                // ```
                for round in &entry.paired_rounds {
                    // What: Added time is wrapped minus direct for this round.
                    // Why:  the commit requirement bounds this delta against the round's direct time.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const added = round.wrapped - round.direct;
                    // const limit = commitDeltaBound(round.direct);
                    // ```
                    let added: f64 = round.wrapped - round.direct;
                    let limit: f64 = commit_delta_bound(round.direct);
                    if added >= limit {
                        // What: `Some(...)` wraps the round's values for the optional commit fields.
                        // Why:  a forwarded violation omits these keys while a commit violation keeps them.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // violations.push({ scenario: entry.scenario, statistic: COMMIT_STATISTIC, value: added, limit, round: round.round, nativeMilliseconds: round.direct });
                        // ```
                        violations.push(BoundViolation {
                            scenario: String::from(entry.scenario.as_str()),
                            statistic: String::from(COMMIT_STATISTIC),
                            value: added,
                            limit,
                            round: Some(round.round),
                            native_milliseconds: Some(round.direct),
                        });
                    }
                }
            }
        }
    }
    return violations;
}

/// Controls for the latency requirements stay out of release builds.
#[cfg(test)]
#[path = "latency_judging_tests.rs"]
mod tests;
