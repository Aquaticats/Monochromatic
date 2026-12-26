//! The quarter-measure answer's probe:
//!  an even pass plus frontier zoom.
//!
//! The under-read of an evenly-placed probe is governed by how many bins sit near the track's crest;
//!  the clamp tail is tracks where that count is one or two (needles).
//! Zooming cannot find a needle,
//!  but it climbs every heard hill:
//!  after a sparse even pass,
//!  repeatedly decode the undecoded neighbors of the loudest decoded bin until the track's bin budget is spent.
//!  That collapses the mid-tail (p90 under-read 0.63 -> 0.36 at the full quarter budget),
//!  so a much smaller margin buys the same clamp count and every track keeps more loudness.
//!  Byte-rate profiles from container framing were also
//! measured as a needle locator and refuted (crest slots rank at the 60th byte-rank percentile,
//!  worse than chance),
//!  so the probe stays purely decode-driven.

/// Imports the corpus track record.
use crate::corpus::Track;
/// Imports the bench's one dBTP conversion.
use crate::levels::peak_dbtp_or_silence;
/// Imports the bridge to the production probe selection.
use crate::probe_bins::select_over_bin_peaks;
/// Imports the safe-provenance path set for split-margin reporting.
use std::collections::HashSet;
/// Imports the production selection's grid,
///  so this probe spends the shipped one.
use truepeak_core::ProbeGrid;

/// One probed long track:
///  its true level,
///  its probe's level,
///  and its provenance.
#[derive(Clone, Copy, Debug)]
pub struct ZoomRow {
    /// Full-track true peak in dBTP.
    pub full_db: f64,
    /// Loudest decoded bin in dBTP under the zoom probe.
    pub probe_db: f64,
    /// Whether provenance is reliably not hot (lossless or yt-dlp).
    pub safe: bool,
}

/// The zoom probe over one track:
///  the production selection,
///  measured by a lookup into the precomputed bins.
///
/// What:
///  scores the track's bins with `total_coverage` as the budget share and `pass1_coverage` as the even pass share;
///  returns the loudest measured bin (linear) and the decoded seconds.
/// Why:
///  local hills lead to crests;
///  spending the budget climbing them shrinks the under-read far more than spreading it evenly,
///  and the climb is the shipped one,
///  so these rows describe what playback runs.
fn zoom_probe(
    track: &Track,
    pass1_coverage: f64,
    total_coverage: f64,
) -> (f64, f64) {
    let bins = &track.bin_peaks;
    let selection = select_over_bin_peaks(
        ProbeGrid {
            bin_count: bins.len(),
            coverage_fraction: total_coverage,
            even_coverage_fraction: pass1_coverage,
            bones_hot_bins: None,
        },
        bins,
    );
    return (
        f64::from(selection.peak),
        selection.used_bins as f64 * track.bin_seconds,
    );
}

/// Evaluate the zoom policy over the corpus at the full decoded-seconds budget.
///
/// What:
///  full-scans short tracks,
///  spreads the remaining budget as one proportional coverage over long tracks,
///  probes each with the zoom,
///  and returns the decoded total
/// plus one row per long track.
///  Why:
///  rows carry everything the margin decision needs.
pub fn evaluate_zoom(
    tracks: &[Track],
    short_scan_max_secs: f64,
    pass1_coverage: f64,
    budget_secs: f64,
    safe_paths: &HashSet<String>,
) -> (f64, Vec<ZoomRow>) {
    // Split the corpus; shorts are exact and free of error, longs share the budget.
    // What:     `let mut short_secs = 0.0f64` accumulates short-track durations;
    //           `f64` matches the track record's `duration_secs`.
    // Why:      A loop replaces the filter-map-sum chain for shorts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let shortSecs = 0;
    // let longSecs = 0;
    // ```
    let mut short_secs: f64 = 0.0;
    // What:     `let mut long_secs = 0.0f64` accumulates long-track durations.
    // Why:      Long tracks share the remaining decoded budget.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let longSecs = 0;
    // ```
    let mut long_secs: f64 = 0.0;
    // What:     `for track in tracks` borrows each corpus track in order.
    // Why:      Add each track's length to its short or long side.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const track of tracks) {
    //   if (track.durationSecs <= shortScanMaxSecs) shortSecs += track.durationSecs;
    //   else longSecs += track.durationSecs;
    // }
    // ```
    for track in tracks {
        if track.duration_secs <= short_scan_max_secs {
            short_secs += track.duration_secs;
        } else {
            long_secs += track.duration_secs;
        }
    }
    // A hair under the exact fraction so per-track floor rounding stays inside budget.
    let coverage_epsilon = 0.0001;
    let total_coverage = (budget_secs - short_secs) / long_secs - coverage_epsilon;
    let mut decoded = short_secs;
    let mut rows = Vec::new();
    for track in tracks {
        if track.duration_secs <= short_scan_max_secs {
            continue;
        }
        let (peak, used_secs) = zoom_probe(track, pass1_coverage, total_coverage);
        decoded += used_secs;
        rows.push(ZoomRow {
            full_db: peak_dbtp_or_silence(f64::from(track.full_peak)),
            probe_db: peak_dbtp_or_silence(peak),
            safe: safe_paths.contains(&track.path),
        });
    }
    return (decoded, rows);
}

/// One margin's outcome over the zoom rows:
///  the three measures of the letter.
#[derive(Clone, Copy, Debug)]
pub struct ZoomMeasures {
    /// Loud long tracks whose under-read exceeds `margin + too_loud` (cold-start clamps).
    pub clamped: usize,
    /// Of the clamped tracks,
    ///  how many are safe-provenance.
    pub clamped_safe: usize,
    /// Mean needless attenuation across `all_tracks` tracks in dB.
    pub avg_quiet_db: f64,
    /// Worst needless attenuation in dB.
    pub worst_quiet_db: f64,
    /// Worst true overshoot above the ceiling after gain,
    ///  in dB (the clamp catches it).
    pub worst_over_db: f64,
}

/// How a margin is chosen for each zoom row.
///
/// What:
///  either one fixed margin in dB for every row,
///  or a split margin:
///  one for safe provenance and one for the rest.
/// Why:
///  the report picks a rule per table row or a provenance split without
///  passing a closure,
///  which the closure rule reports.
#[derive(Clone, Copy, Debug)]
pub enum MarginRule {
    /// One margin for every row,
    /// in dB.
    Fixed(
        /// The margin that every row gets,
        /// in dB.
        f64,
    ),
    /// A split margin:
    /// `safe_db` for safe provenance and `hot_db` for the rest.
    Provenance {
        /// Margin for safe-provenance tracks,
        /// in dB.
        safe_db: f64,
        /// Margin for the remaining tracks,
        /// in dB.
        hot_db: f64,
    },
}

/// What:
///     `impl MarginRule` holds the functions that belong to the rule,
///     like the methods of a TS class.
/// Why:
///     Asking the rule itself for a row's margin keeps the two cases in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class MarginRule { marginFor(row: ZoomRow): number {} }
/// ```
impl MarginRule {
    /// Pick the margin for one row by matching the rule variant.
    fn margin_for(
        &self,
        row: &ZoomRow,
    ) -> f64 {
        // What:     `match self` picks the rule variant; `Fixed(margin)` binds the
        //           copied margin, `Provenance { safe_db, hot_db }` binds both.
        // Why:      A match replaces the closure the report used to pass.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (rule.kind === 'fixed') return rule.margin;
        // return row.safe ? rule.safeDb : rule.hotDb;
        // ```
        return match self {
            MarginRule::Fixed(margin) => *margin,
            MarginRule::Provenance {
                safe_db,
                hot_db,
            } => {
                if row.safe {
                    *safe_db
                } else {
                    *hot_db
                }
            }
        };
    }
}

/// Measure one margin assignment over the rows (margin may depend on provenance).
///
/// What:
///  applies attenuate-only gain from `probe + margin` toward the ceiling and accumulates the letter's three measures;
///  `all_tracks` divides the quiet average so exact short tracks count as zero error.
///  Why:
///  this is the decision surface the answer reports.
pub fn measure_zoom(
    rows: &[ZoomRow],
    margin_rule: &MarginRule,
    too_loud_db: f64,
    ceiling_dbtp: f64,
    all_tracks: usize,
) -> ZoomMeasures {
    // Fold every row into the three running measures.
    let mut clamped = 0usize;
    let mut clamped_safe = 0usize;
    let mut quiet_sum = 0.0f64;
    let mut worst_quiet = 0.0f64;
    let mut worst_over = 0.0f64;
    for row in rows {
        let margin = margin_rule.margin_for(row);
        if row.full_db > ceiling_dbtp && row.full_db - row.probe_db - margin > too_loud_db {
            clamped += 1;
            if row.safe {
                clamped_safe += 1;
            }
        }
        let necessary = (row.full_db - ceiling_dbtp).max(0.0);
        let applied = (row.probe_db + margin - ceiling_dbtp).max(0.0);
        quiet_sum += (applied - necessary).max(0.0);
        worst_quiet = worst_quiet.max((applied - necessary).max(0.0));
        worst_over = worst_over.max((necessary - applied).max(0.0));
    }
    return ZoomMeasures {
        clamped,
        clamped_safe,
        avg_quiet_db: quiet_sum / all_tracks.max(1) as f64,
        worst_quiet_db: worst_quiet,
        worst_over_db: worst_over,
    };
}

/// The under-read quantile over the loud long rows,
///  sorted ascending.
pub fn zoom_under_read_quantile(
    rows: &[ZoomRow],
    ceiling_dbtp: f64,
    fraction: f64,
) -> f64 {
    // What:     `Vec::new()` creates an empty owned float list for under-reads;
    //           the sibling `&[f64]` is a borrowed slice and `[f64; N]` is fixed.
    // Why:      Only loud long rows contribute one under-read each.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const values: number[] = [];
    // ```
    let mut values: Vec<f64> = Vec::new();
    // What:     `for row in rows` borrows each zoom row in order.
    // Why:      Collect the under-read of loud long rows without filter-map closures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const row of rows) if (row.fullDb > ceilingDbtp) values.push(row.fullDb - row.probeDb);
    // ```
    for row in rows {
        if row.full_db > ceiling_dbtp {
            values.push(row.full_db - row.probe_db);
        }
    }
    values.sort_by(f64::total_cmp);
    let index = ((values.len() as f64 - 1.0) * fraction).round() as usize;
    // What:     `.get(index).copied().unwrap_or(0.0)` reads the optional percentile
    //           and defaults to zero when the list is empty.
    // Why:      The report prints a number even for an empty corpus.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return values[index] ?? 0;
    // ```
    return values.get(index).copied().unwrap_or(0.0);
}

/// What:
///  `#[cfg(test)] #[path = "zoom_tests.rs"] mod tests;`.
///  Test-only submodule in the sibling file,
///  gated to test builds.
/// Why:
///  keep this file to production code;
///  sibling `*_tests.rs` is max-lines exempt.
#[cfg(test)]
#[path = "zoom_tests.rs"]
mod tests;
