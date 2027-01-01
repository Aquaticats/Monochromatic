//! The quarter-measure answer's frontier-zoom probe evaluated on a corpus.
//!
//! Prints the under-read distribution and,
//!  per candidate margin,
//!  the letter's three measures.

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
/// Imports the frontier-zoom evaluation and its measures.
use crate::zoom::{
    MarginRule,
    evaluate_zoom,
    measure_zoom,
    zoom_under_read_quantile,
};

/// The zoom pass-one coverage fraction the answer fixes (a tenth of each long track).
const ZOOM_PASS1_COVERAGE: f64 = 0.1;

/// The margins the zoom report tables:
///  the dial between loud-kept and cold-start clamps.
const ZOOM_MARGINS: &[f64] = &[0.3, 0.4, 0.5, 0.8];

/// The provenance-split margins the zoom report shows when metadata is present.
const ZOOM_SPLIT_SAFE_DB: f64 = 0.3;
/// The hot-side margin of the provenance split.
const ZOOM_SPLIT_HOT_DB: f64 = 0.5;

/// Evaluate the frontier-zoom answer on the corpus and print the three measures.
///
/// What:
///  runs the zoom probe at the full quarter budget and prints the under-read distribution plus,
///  per candidate margin (and a provenance split when metadata is given),
///  the letter's three measures.
///  Why:
///  the committed,
///  reproducible evaluation of the quarter-measure answer.
pub fn report_zoom(
    tracks: &[Track],
    full_secs: f64,
    target_secs: f64,
    args: &[String],
) -> Result<()> {
    let policy = truepeak_core::default_policy();
    // The optional metadata argument (a non-flag after the corpus path) enables the split.
    // What:     `let mut meta_path: Option<&String> = None` holds the first non-flag
    //           argument after the corpus path; `Option` is the may-be-missing value.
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
    let (decoded, rows) = evaluate_zoom(
        tracks,
        policy.short_scan_max_secs,
        ZOOM_PASS1_COVERAGE,
        target_secs,
        &safe,
    );
    println!(
        "\nfrontier zoom: pass1={} short_scan<={}s budget={:.0}s",
        ZOOM_PASS1_COVERAGE, policy.short_scan_max_secs, target_secs
    );
    println!(
        "decoded={:.0}s ({:.2}% of corpus) {}",
        decoded,
        100.0 * decoded / full_secs,
        if decoded <= target_secs {
            "IN BUDGET"
        } else {
            "OVER"
        }
    );
    print!("under-read percentiles dB:");
    for fraction in [0.5, 0.9, 0.95, 0.99, 0.995, 1.0] {
        print!(
            " p{:.1}={:.2}",
            fraction * 100.0,
            zoom_under_read_quantile(&rows, policy.ceiling_dbtp, fraction)
        );
    }
    println!();
    for &margin in ZOOM_MARGINS {
        // What:     `MarginRule::Fixed(margin)` wraps one margin in the rule enum.
        // Why:      `measure_zoom` takes a rule value instead of a closure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rule = { kind: 'fixed', margin };
        // ```
        let rule = MarginRule::Fixed(margin);
        let m = measure_zoom(
            &rows,
            &rule,
            policy.max_too_loud_db,
            policy.ceiling_dbtp,
            tracks.len(),
        );
        println!(
            "  margin={margin:.1}: clamped={} ({} safe) avg_quiet={:.3}dB worst_quiet={:.2}dB worst_over={:.2}dB",
            m.clamped, m.clamped_safe, m.avg_quiet_db, m.worst_quiet_db, m.worst_over_db
        );
    }
    if !safe.is_empty() {
        // What:     `MarginRule::Provenance { safe_db, hot_db }` selects the split
        //           margin by each row's provenance flag.
        // Why:      `measure_zoom` takes a rule value instead of a closure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rule = { kind: 'provenance', safeDb: ZOOM_SPLIT_SAFE_DB, hotDb: ZOOM_SPLIT_HOT_DB };
        // ```
        let rule = MarginRule::Provenance {
            safe_db: ZOOM_SPLIT_SAFE_DB,
            hot_db: ZOOM_SPLIT_HOT_DB,
        };
        let split = measure_zoom(
            &rows,
            &rule,
            policy.max_too_loud_db,
            policy.ceiling_dbtp,
            tracks.len(),
        );
        println!(
            "  split safe={ZOOM_SPLIT_SAFE_DB:.1}/hot={ZOOM_SPLIT_HOT_DB:.1}: clamped={} ({} safe) avg_quiet={:.3}dB worst_quiet={:.2}dB worst_over={:.2}dB",
            split.clamped,
            split.clamped_safe,
            split.avg_quiet_db,
            split.worst_quiet_db,
            split.worst_over_db
        );
    }
    return Ok(());
}
