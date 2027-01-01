//! The superseded stage-two proportional policy replayed on a corpus.
//!
//! The engine ships the bucket-zoom policy now,
//! so this report keeps its own copy of the stage-two constants:
//! the letter's ledger has to stay reproducible against them.

/// Imports application-level error returns.
use anyhow::Result;
/// Imports the safe-provenance path set default.
use std::collections::HashSet;
/// Imports the borrowed path type for the corpus location.
use std::path::Path;

/// Imports the corpus record and the safe-provenance loader.
use crate::corpus::{
    Track,
    load_safe_paths,
};
/// Imports the superseded proportional-coverage policy evaluation.
use crate::proportional::{
    evaluate_proportional,
    margin_clamp_table,
    under_read_quantile,
};

/// The stage-two shipped policy's coverage,
///  kept locally so the ledger stays reproducible now that the engine ships the bucket-zoom policy instead.
const LEGACY_COVERAGE_FRACTION: f64 = 0.2;
/// The stage-two shipped policy's probe window length in seconds.
const LEGACY_PROBE_WINDOW_SECS: f64 = 0.3;
/// The stage-two shipped policy's fixed margin in dB.
const LEGACY_PROBE_MARGIN_DB: f64 = 0.8;

/// Evaluate the superseded stage-two proportional policy on the corpus and print its budget,
///  the under-read distribution,
///  and the margin/clamp tradeoff.
///
/// What:
///  replays the stage-two even probe from local legacy constants (the engine now ships the bucket-zoom policy),
///  optionally loading provenance from a metadata argument.
///  Why:
///  the letter's ledger must stay reproducible for comparison.
pub fn report_proportional(
    tracks: &[Track],
    full_secs: f64,
    target_secs: f64,
    args: &[String],
) -> Result<()> {
    let policy = truepeak_core::default_policy();
    // The optional metadata argument (a non-flag after the corpus path) enables the safe split.
    // What:     `let mut meta_path: Option<&String> = None` holds the first non-flag
    //           argument after the corpus path; `Option` is Rust's may-be-missing value.
    // Why:      A loop replaces the `.find(...)` closure the closure rule reports.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let metaPath: string | undefined = undefined;
    // ```
    let mut meta_path: Option<&String> = None;
    // What:     `for arg in args.iter().skip(2)` walks the arguments after program
    //           name and corpus path.
    // Why:      The first non-flag one is the optional metadata file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const arg of args.slice(2)) {
    // ```
    for arg in args.iter().skip(2) {
        if !arg.starts_with("--") {
            // What:     `Some(arg)` wraps the borrowed argument as present.
            // Why:      Remember the metadata path for the match below.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // metaPath = arg;
            // ```
            meta_path = Some(arg);
            break;
        }
    }
    // What:     `match meta_path` loads the safe paths when metadata is present and
    //           otherwise uses an empty set; `HashSet::new()` creates an empty set.
    // Why:      Without a metadata pass no track is marked safe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const safe = metaPath ? loadSafePaths(metaPath) : new Set();
    // ```
    let safe: HashSet<String> = match meta_path {
        Some(meta) => load_safe_paths(Path::new(meta))?,
        None => HashSet::new(),
    };
    let (decoded, under_reads) = evaluate_proportional(
        tracks,
        policy.short_scan_max_secs,
        LEGACY_COVERAGE_FRACTION,
        LEGACY_PROBE_WINDOW_SECS,
        policy.ceiling_dbtp,
        &safe,
    );
    println!(
        "\nlegacy stage-two proportional policy: short_scan<={}s coverage={} window={}s margin={}dB",
        policy.short_scan_max_secs,
        LEGACY_COVERAGE_FRACTION,
        LEGACY_PROBE_WINDOW_SECS,
        LEGACY_PROBE_MARGIN_DB
    );
    println!(
        "decoded={:.0}s ({:.1}% of corpus) target={:.0}s {}",
        decoded,
        100.0 * decoded / full_secs,
        target_secs,
        if decoded <= target_secs {
            "IN BUDGET"
        } else {
            "OVER"
        }
    );
    print!(
        "loud long tracks={} safe-provenance={} | under-read percentiles dB:",
        under_reads.len(),
        safe.len()
    );
    for fraction in [0.5, 0.9, 0.95, 0.99, 0.995, 1.0] {
        print!(
            " p{:.1}={:.2}",
            fraction * 100.0,
            under_read_quantile(&under_reads, fraction)
        );
    }
    println!();
    println!(
        "margin/clamp tradeoff (clamped = cold-start tracks the realtime clamp catches, warming later corrects):"
    );
    for row in margin_clamp_table(
        &under_reads,
        &[0.5, 0.8, 1.0, 1.2, 1.5],
        policy.max_too_loud_db,
    ) {
        let percent = 100.0 * row.clamped as f64 / row.total.max(1) as f64;
        println!(
            "  margin={:.1}dB worst_quiet={:+.1}dB -> {} clamped ({percent:.2}%, {} safe) of {}",
            row.margin_db, row.worst_quiet_db, row.clamped, row.clamped_safe, row.total
        );
    }
    return Ok(());
}
