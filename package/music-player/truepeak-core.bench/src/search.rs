//! The corrected-target parameter search over candidate window policies.
//!
//! This is deliberately more than the prior margin-sweep.
//!  The objective is the decided one:
//!  among policies that keep every track inside the bounds and stay under the decoded-seconds budget,
//!  minimize the worst-case too-quiet error first,
//!  then prefer the simplest classifier.
//!  Because a probe never over-reads the true peak,
//!  with a margin at or below the too-quiet bound the only failures are too-loud under-reads,
//! so the worst too-quiet error equals the margin and the search drives the margin down
//! until the violators it must full-scan would exceed the budget.

/// Imports the corpus track record.
use crate::corpus::Track;
/// Imports the per-candidate evaluation and its report.
use crate::evaluate::{
    Candidate,
    Report,
    evaluate,
};

/// One scored point in the search,
///  kept for ranking and reporting.
#[derive(Clone, Debug)]
pub struct Scored {
    /// The full evaluation of this candidate.
    pub report: Report,
    /// Whether the candidate's decoded cost is within the corrected target.
    pub within_budget: bool,
}

/// Sweep window seconds and probe margin for a fixed window count,
///  scoring each point.
///
/// What:
///  evaluates a grid of `(window_seconds, probe_margin_db)` for one count.
///  Why:
///  the count comes from the caller's sweep;
///  the seconds set the threshold and the margin sets the safety,
///  and together they trade worst-too-quiet against violator budget.
pub fn sweep(
    tracks: &[Track],
    window_count: usize,
    seconds_grid: &[f64],
    margin_grid: &[f64],
    target_secs: f64,
) -> Vec<Scored> {
    // Evaluate every grid point; the grids are small, so a full product is fine.
    let mut scored = Vec::new();
    for &window_seconds in seconds_grid {
        for &probe_margin_db in margin_grid {
            let candidate = Candidate {
                window_count,
                window_seconds,
                probe_margin_db,
            };
            let report = evaluate(tracks, candidate);
            let within_budget = report.decoded_secs <= target_secs;
            scored.push(Scored {
                report,
                within_budget,
            });
        }
    }
    return scored;
}

/// One scored candidate beside the sort keys `rank` orders it by.
///
/// What:
///  stores the point plus its worst too-quiet level,
///  violator count and budget gap.
/// Why:
///  the keys let `rank` sort with a named comparator that needs no captured
///  `target_secs` value and no closure.
struct Ranked {
    /// The scored candidate this row carries.
    point: Scored,
    /// Worst too-quiet error in dB of the candidate.
    quiet: f64,
    /// Number of violators the candidate leaves.
    violators: usize,
    /// Absolute decoded-seconds gap from the target.
    budget: f64,
}

/// What:
///     `fn ranked_better_first(left: &Ranked, right: &Ranked) -> Ordering`
///     orders ranked candidates loudest-safe first,
///     then by fewest violators
///     and closest budget gap.
/// Why:
///     `rank` sorts with this named comparator instead of a closure capturing
///     `target_secs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rankedBetterFirst(a: Ranked, b: Ranked): number {
///   return compare(b.quiet, a.quiet) || a.violators - b.violators || a.budget - b.budget;
/// }
/// ```
fn ranked_better_first(
    left: &Ranked,
    right: &Ranked,
) -> std::cmp::Ordering {
    // What:     `right.quiet.total_cmp(&left.quiet)` orders quietest first with
    //           total float comparison; `.then` chains the tie-breakers.
    // Why:      Encode the decided objective without a closure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quiet = compareTotal(right.quiet, left.quiet);
    // const violators = left.violators - right.violators;
    // const budget = compareTotal(left.budget, right.budget);
    // return quiet || violators || budget;
    // ```
    let quiet = right.quiet.total_cmp(&left.quiet);
    let violators = left.violators.cmp(&right.violators);
    let budget = left.budget.total_cmp(&right.budget);
    return quiet.then(violators).then(budget);
}

/// Rank scored candidates by the decided objective,
///  best first.
///
/// What:
///  keep only in-budget points,
///  then order by least-bad worst-too-quiet,
///  then fewest violators (a proxy for classifier simplicity),
///  then decoded seconds closest to the target (spend the budget pulling tracks toward the ceiling).
///  Why:
///  this encodes "loudest-safe,
///  then simplest" directly.
pub fn rank(
    scored: Vec<Scored>,
    target_secs: f64,
) -> Vec<Scored> {
    // Drop over-budget points: they cannot ship.
    // What:     `Vec::with_capacity(scored.len())` reserves room for the kept points.
    // Why:      A loop replaces `retain` with its closure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept: Scored[] = [];
    // ```
    let mut kept: Vec<Scored> = Vec::with_capacity(scored.len());
    // What:     `for point in scored` moves each scored point out of the input list.
    // Why:      Keep only points whose cost is within the target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const point of scored) if (point.withinBudget) kept.push(point);
    // ```
    for point in scored {
        if point.within_budget {
            kept.push(point);
        }
    }
    // Order by the objective; floats are compared through total_cmp to stay total.
    // What:     `Vec::with_capacity(kept.len())` reserves one rank row per kept point.
    // Why:      Precomputing the sort keys lets the comparator be a named function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ranked: Ranked[] = [];
    // ```
    let mut ranked: Vec<Ranked> = Vec::with_capacity(kept.len());
    // What:     `for point in kept` moves each kept point into one rank row.
    // Why:      Compute its budget gap now that `target_secs` is in scope.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const point of kept) ranked.push({ point, quiet: point.report.worstTooQuietDb, violators: point.report.violators.length, budget: Math.abs(targetSecs - point.report.decodedSecs) });
    // ```
    for point in kept {
        let quiet = point.report.worst_too_quiet_db;
        let violators = point.report.violators.len();
        let budget = (target_secs - point.report.decoded_secs).abs();
        ranked.push(Ranked {
            point,
            quiet,
            violators,
            budget,
        });
    }
    // What:     `.sort_by(ranked_better_first)` orders rows with the named comparator.
    // Why:      No closure stands at the sort call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ranked.sort(rankedBetterFirst);
    // ```
    ranked.sort_by(ranked_better_first);
    // What:     `Vec::with_capacity(ranked.len())` reserves the output list.
    // Why:      Strip the sort keys back off for the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result: Scored[] = [];
    // ```
    let mut result: Vec<Scored> = Vec::with_capacity(ranked.len());
    // What:     `for entry in ranked` moves each row back to its scored point.
    // Why:      The caller only needs the ordered candidates.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const entry of ranked) result.push(entry.point);
    // ```
    for entry in ranked {
        result.push(entry.point);
    }
    // What:     `return result` hands back the ranked candidates.
    // Why:      The entry point prints and diagnoses the best one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return result;
    // ```
    return result;
}

/// What:
///  `#[cfg(test)] #[path = "search_tests.rs"] mod tests;`.
///  Test-only submodule in the sibling file,
///  gated to test builds.
/// Why:
///  keep this file to production code;
///  sibling `*_tests.rs` is max-lines exempt.
#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;
