//! Corpus evaluation and corrected-target search for the shared true-peak policy.
//!
//! Reads a per-track measurement corpus (full true peak plus per-second bin peaks),
//! computes the corrected decoded-seconds target (`total decodable seconds / 4`),
//!  and ranks window policies by the decided objective using the shared truepeak-core math.
//! Usage:
//!  `truepeak-core-bench <tracks.jsonl>`,
//!  optionally followed by side files and one of `--bones <out.jsonl>`,
//!  `--proportional`,
//! `--zoom` or `--buckets`.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// The FLAC byte-profile extractor the bucket report joins.
mod bones_profiles;
/// The bucket-first composite with the FLAC bones-guided probe.
mod buckets;
/// The bucket composite's printed report.
mod buckets_report;
/// The classifier that routes risky long tracks to a full scan from probe features.
mod classify;
/// The per-track corpus record and loader.
mod corpus;
/// The per-candidate evaluation against the corpus.
mod evaluate;
/// The feasible no-classifier model:
///  minimize the fixed margin by probe density.
mod feasible;
/// The bench's one dBTP conversion and its silence floor.
mod levels;
/// The bench's one bridge to the production probe selection.
mod probe_bins;
/// The superseded stage-two proportional-coverage policy and the margin/clamp tradeoff.
mod proportional;
/// The corrected-target parameter search and ranking.
mod search;
/// The quarter-measure answer's probe:
///  even pass one plus frontier zoom.
mod zoom;

/// The superseded stage-two proportional policy replayed on the corpus.
mod report_proportional;

/// The quarter-measure answer's frontier-zoom report.
mod report_zoom;

/// Fixtures shared by the unit tests,
///  placed in the build directory rather than a system temporary one.
#[cfg(test)]
mod test_fixtures;

/// Imports `anyhow` helpers for application-level error returns.
use anyhow::{
    Context,
    Result,
};
/// Imports the process argument reader.
use std::env;
/// Imports the borrowed path type for the corpus location.
use std::path::Path;

/// Imports the one writer of the FLAC byte profiles and the flag that selects it.
use crate::bones_profiles::{
    BONES_FLAG,
    report_bones,
};
/// Imports the bucket-composite report.
use crate::buckets_report::report_buckets;
/// Imports the classifier search,
///  the feature diagnostic,
///  and the per-track dump.
use crate::classify::{
    diagnose,
    fit_full_scan_rule,
    write_long_features,
};
/// Imports the corpus loader,
///  the track record,
///  and the safe-provenance loader.
use crate::corpus::{
    load_safe_paths,
    load_tracks,
};
/// Imports the candidate policy type for the provenance report.
use crate::evaluate::Candidate;
/// Imports the feasible no-classifier density search and the provenance margin.
use crate::feasible::{
    best_feasible,
    provenance_margin,
};
/// Imports the superseded stage-two proportional report.
use crate::report_proportional::report_proportional;
/// Imports the frontier-zoom report.
use crate::report_zoom::report_zoom;
/// Imports the sweep and the objective ranking.
use crate::search::{
    rank,
    sweep,
};
/// The plan's quarter-library divisor for the benchmark target.
const TARGET_DIVISOR: f64 = 4.0;
/// Window counts to sweep:
///  at a fixed threshold (decode budget) more,
///  shorter windows cover more distinct regions,
///  shrinking the gaps that cause under-read violators.
const WINDOW_COUNTS: &[usize] = &[14, 20, 28, 40];

/// Build an inclusive-ish float grid from `start` to `end` stepping by `step`.
///
/// What:
///  a small helper so the sweep grids read declaratively.
///  Why:
///  avoids hand-listing dozens of thresholds and margins.
fn frange(
    start: f64,
    end: f64,
    step: f64,
) -> Vec<f64> {
    // Count the steps, then fill one value per index by hand (no closure).
    let steps = ((end - start) / step).round() as i64;
    // What:     `Vec::new()` creates an empty owned growable float list
    //           (TS `number[]`); `&[f64]` and `[f64; N]` are borrowed or fixed.
    // Why:      The grid is filled by the loop below and returned as a list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const values: number[] = [];
    // ```
    let mut values: Vec<f64> = Vec::new();
    // What:     `for index in 0..=steps` walks every inclusive float-grid index.
    // Why:      Compute each grid value directly instead of mapping a closure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index <= steps; index++) values.push(start + index * step);
    // ```
    for index in 0..=steps {
        // What:     `index as f64` widens the signed count to a 64-bit float;
        //           `start + ... * step` multiplies before adding.
        // Why:      Float grid arithmetic needs float operands.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // values.push(start + index * step);
        // ```
        values.push(start + index as f64 * step);
    }
    // What:     `return values` hands the grid to the caller.
    // Why:      The sweep loops read every threshold and margin from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return values;
    // ```
    return values;
}

/// What:
///     `fn has_flag(args: &[String], flag: &str) -> bool` checks whether any argument equals `flag`;
///     `&[String]` borrows a slice and `&str` borrows the flag text.
/// Why:
///     The entry point tests several mode flags without the closures the closure rule reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasFlag(args: string[], flag: string): boolean {
///   for (const arg of args) if (arg === flag) return true;
///   return false;
/// }
/// ```
fn has_flag(
    args: &[String],
    flag: &str,
) -> bool {
    // What:     `for arg in args` borrows each argument string in order.
    // Why:      Compare every argument against the wanted flag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const arg of args) {
    // ```
    for arg in args {
        if arg == flag {
            // What:     `true` is the boolean success answer returned early.
            // Why:      One matching argument is enough.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return true;
            // ```
            return true;
        }
    }
    // What:     `false` is the boolean answer when the loop ended without a match.
    // Why:      No argument selected this mode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return false;
    // ```
    return false;
}

/// Entry point:
///  load the corpus,
///  compute the target,
///  search,
///  and print the report.
fn main() -> Result<()> {
    // Send tracing events (including truepeak-core's) to stderr; the report is stdout.
    // What:     `match ... { Ok(filter) => ..., Err(_) => ... }` chooses the
    //           default info filter when the environment variable is absent or
    //           invalid; `_ ` discards the error value.
    // Why:      A `match` replaces the `unwrap_or_else` closure the closure rule reports.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const filter = EnvFilter.tryFromDefaultEnv() ?? EnvFilter.new("info");
    // ```
    let env_filter = match tracing_subscriber::EnvFilter::try_from_default_env() {
        Ok(filter) => filter,
        Err(_) => tracing_subscriber::EnvFilter::new("info"),
    };
    tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .with_writer(std::io::stderr)
        .init();
    let args: Vec<String> = env::args().collect();
    let corpus_path = args
        .get(1)
        .context("usage: truepeak-core-bench <tracks.jsonl>")?;

    let tracks = load_tracks(Path::new(corpus_path))?;
    // What:     `let mut full_secs = 0.0f64` starts the running total of track
    //           durations; `f64` matches the record's `duration_secs` field.
    // Why:      A loop replaces the `.map(...).sum()` closure chain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let fullSecs = 0;
    // ```
    let mut full_secs = 0.0f64;
    // What:     `for track in &tracks` borrows each loaded track in corpus order.
    // Why:      Add every track's decoded duration.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const track of tracks) fullSecs += track.durationSecs;
    // ```
    for track in &tracks {
        full_secs += track.duration_secs;
    }
    let target_secs = full_secs / TARGET_DIVISOR;

    println!("corpus: {} tracks", tracks.len());
    println!("full decodable seconds: {full_secs}");
    println!("corrected target (/{TARGET_DIVISOR}): {target_secs}");

    // The bones side file: `--bones <out.jsonl>` walks the corpus's loud long FLACs
    // through the shared frame walk and writes the profile rows `--buckets` joins.
    if has_flag(&args, BONES_FLAG) {
        return report_bones(&tracks, &args);
    }

    // The superseded stage-two policy: `--proportional [metadata.jsonl]` evaluates it on the corpus and
    // prints the under-read distribution and the margin/clamp tradeoff, then returns.
    if has_flag(&args, "--proportional") {
        return report_proportional(&tracks, full_secs, target_secs, &args);
    }

    // The quarter-measure answer: `--zoom [metadata.jsonl]` evaluates the frontier-zoom
    // probe at the full budget and prints the letter's three measures per margin.
    if has_flag(&args, "--zoom") {
        return report_zoom(&tracks, full_secs, target_secs, &args);
    }

    // The bucket-first composite: `--buckets <tags-full.jsonl> [flac-profiles.jsonl]`
    // evaluates the decided per-provenance coverage/margin table with FLAC bones.
    if has_flag(&args, "--buckets") {
        return report_buckets(&tracks, full_secs, target_secs, &args);
    }

    println!("window counts swept: {WINDOW_COUNTS:?}");

    // Sweep thresholds (converted to window seconds) and probe margins, per window count.
    let thresholds = frange(44.0, 60.0, 0.25);
    let margin_grid = frange(0.30, 2.00, 0.02);
    let mut scored = Vec::new();
    for &window_count in WINDOW_COUNTS {
        // What:     `Vec::with_capacity(thresholds.len())` reserves one second-grid
        //           value per threshold.
        // Why:      The loop below converts each threshold to window seconds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const secondsGrid: number[] = [];
        // ```
        let mut seconds_grid: Vec<f64> = Vec::with_capacity(thresholds.len());
        // What:     `for &threshold in &thresholds` copies each threshold out of the
        //           borrowed grid.
        // Why:      Convert each threshold to window seconds without a closure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const threshold of thresholds) secondsGrid.push(threshold / windowCount);
        // ```
        for &threshold in &thresholds {
            seconds_grid.push(threshold / window_count as f64);
        }
        let mut points = sweep(
            &tracks,
            window_count,
            &seconds_grid,
            &margin_grid,
            target_secs,
        );
        scored.append(&mut points);
    }
    let ranked = rank(scored, target_secs);

    println!("\nin-budget candidates ranked by objective (loudest-safe, then simplest):");
    for point in ranked.iter().take(8) {
        let report = &point.report;
        println!(
            "  count={} thr={:.2}s ws={:.4}s margin={:.3}dB | decoded={:.1}s delta={:+.1}s | violators={} accepted={} short={} | worst_loud={:+.3}dB worst_quiet={:+.3}dB",
            report.candidate.window_count,
            report.threshold_secs,
            report.candidate.window_seconds,
            report.candidate.probe_margin_db,
            report.decoded_secs,
            report.decoded_secs - target_secs,
            report.violators.len(),
            report.accepted_count,
            report.short_count,
            report.worst_too_loud_db,
            report.worst_too_quiet_db,
        );
    }

    // For the best in-budget point, fit the probe-only full-scan classifier and report
    // the real routed budget (the oracle above assumes a perfect classifier).
    if let Some(best) = ranked.first() {
        println!();
        diagnose(&tracks, best.report.candidate);
        // Dump per-track features so a metadata-aware classifier can be evaluated offline.
        write_long_features(
            &tracks,
            best.report.candidate,
            Path::new("out/long_features.jsonl"),
        )?;
        println!("wrote per-track features to out/long_features.jsonl");
        let rule = fit_full_scan_rule(&tracks, best.report.candidate, target_secs);
        println!(
            "\nbest candidate (count={}) + fitted classifier:",
            best.report.candidate.window_count
        );
        println!("  {rule}");
        // Exception list the classifier must catch (full paths, per the plan).
        println!("\nviolators to catch ({}):", best.report.violators.len());
        for violator in &best.report.violators {
            println!(
                "  err={:+.3}dB sampled_max={:.4} dur={:.0}s {}",
                violator.error_db, violator.sampled_max, violator.duration_secs, violator.path
            );
        }
    } else {
        println!("\nno candidate fits the corrected target for any swept window count");
    }

    // The feasible no-classifier model: the budget cannot afford a full-scan router, so
    // ship a single fixed margin and spend the budget on probe density to shrink it.
    let quiet_bound_db = truepeak_core::default_policy().max_too_quiet_db;
    let dense_counts = [20usize, 28, 40, 56, 80];
    let dense_thresholds = frange(40.0, 56.0, 1.0);
    let feasibles = best_feasible(
        &tracks,
        &dense_counts,
        &dense_thresholds,
        target_secs,
        quiet_bound_db,
    );
    println!(
        "\nfeasible no-classifier model (no full scans; single fixed margin), best densities:"
    );
    // What:     `let mut printed = 0usize` counts how many feasible points were
    //           printed so the loop stops after thirty.
    // Why:      A plain loop replaces the `.filter(...).take(30)` closure chain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let printed = 0;
    // ```
    let mut printed = 0usize;
    // What:     `for point in &feasibles` borrows each density result.
    // Why:      Only feasible points are printed, at most thirty of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const point of feasibles) {
    // ```
    for point in &feasibles {
        if !point.feasible {
            continue;
        }
        if printed >= 30 {
            break;
        }
        let threshold = point.candidate.window_count as f64 * point.candidate.window_seconds;
        println!(
            "  count={} thr={:.1}s ws={:.4}s | margin={:.3}dB worst_quiet={:+.3}dB | probe_decoded={:.0}s delta={:+.0}s",
            point.candidate.window_count,
            threshold,
            point.candidate.window_seconds,
            point.margin_db,
            point.worst_quiet_db,
            point.probe_decoded_secs,
            point.probe_decoded_secs - target_secs,
        );
        printed += 1;
    }

    // Provenance-dependent margin: a smaller margin for reliably-not-hot sources. Pass the
    // metadata pass (path, lossless, ytdlp JSONL) as the second argument to enable it.
    if let Some(meta_path) = args.get(2) {
        let safe = load_safe_paths(Path::new(meta_path))?;
        let candidate = Candidate {
            window_count: 28,
            window_seconds: 56.0 / 28.0,
            probe_margin_db: 0.0,
        };
        let split = provenance_margin(&truepeak_core::default_policy(), &tracks, candidate, &safe);
        println!(
            "\nprovenance-dependent margin at count=28 thr=56s ({} safe-provenance tracks):",
            safe.len()
        );
        println!(
            "  margin_safe={:.3}dB margin_unsafe={:.3}dB worst_quiet={:+.3}dB",
            split.margin_safe_db, split.margin_unsafe_db, split.worst_quiet_db
        );
    }

    return Ok(());
}
