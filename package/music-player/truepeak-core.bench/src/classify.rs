//! A small,
//!  auditable probe-only classifier that routes risky long tracks to a full scan.
//!
//! The prior search treated violators as an opaque exception list.
//!  This is the better model the plan asks for:
//!  a one-feature decision rule over a probe-only feature.
//!  Violators are hot masters whose probe already sees a loud peak,
//!  so the rule routes a long track to a full scan when the loudest sampled window is at or above a cutoff.
//!  The fit sets the cutoff to the quietest violator's loudest window,
//!  which catches every actual violator (full recall);
//!  the report then shows how far its over-routing pushes the decoded budget past the target.
//!  The labels use the full true peak,
//!  which is legal in the harness;
//!  the fitted rule reads only the probe's loudest sampled window.

/// Imports the corpus track record.
use crate::corpus::Track;
/// Imports the candidate policy and the shared per-window sampling.
use crate::evaluate::{
    Candidate,
    sampled_windows,
};
/// Imports the bench's one dBTP conversion and its finite feature floor.
use crate::levels::{
    finite_peak_dbtp,
    peak_dbtp_or_silence,
};
/// Imports `anyhow`'s error context and result alias,
///  so a dump that cannot be written names its file.
use anyhow::{
    Context,
    Result,
};
/// Imports serde's derive so the dump row serializes with correct escaping.
use serde::Serialize;
/// Imports formatting for the rule's report line.
use std::fmt;
/// Imports file creation for the feature dump.
use std::fs::File;
/// Imports buffered writing for the feature dump.
use std::io::{
    BufWriter,
    Write,
};
/// Imports the borrowed path type for the dump location.
use std::path::Path;
/// Imports the shared gain and policy math.
use truepeak_core::{
    Policy,
    default_policy,
    probe_estimated_peak,
};

/// One long track's probe features and its harness-only violator label.
struct LongFeatures {
    /// Track path,
    ///  carried only so the feature dump can be joined with metadata offline.
    path: String,
    /// Per-window sampled peaks (linear),
    ///  so offline analysis can compute any statistic
    /// (variance,
    ///  robust spread) over the probe windows.
    windows: Vec<f64>,
    /// Loudest sampled window in dBTP (a legal classifier feature).
    sampled_max_db: f64,
    /// How far the true peak sits above the loudest sampled window in dB (harness label;
    /// this is the hidden quantity the classifier must predict,
    ///  not a runtime feature).
    under_read_db: f64,
    /// Track duration in seconds.
    duration_secs: f64,
    /// Probe gain error in dB (harness label;
    ///  positive is too loud).
    error_db: f64,
    /// Whether the probe gain would leave the bounds (harness label).
    is_violator: bool,
}

/// The fitted classifier and the real routed budget it produces.
pub struct FullScanRule {
    /// Loudest-window cutoff:
    ///  route to a full scan when `sampled_max_db >= cutoff_db`.
    /// Violators are hot masters (the probe already sees a loud peak),
    ///  so the safe direction routes the LOUD tracks,
    ///  not the quiet ones.
    cutoff_db: f64,
    /// Long tracks the rule routes to a full scan.
    routed: usize,
    /// Long tracks the corpus contains.
    long_tracks: usize,
    /// Actual violators in the corpus,
    ///  all of which the rule must catch.
    violators: usize,
    /// Real decoded seconds with this routing under the amended accounting.
    decoded_secs: f64,
    /// The corrected target,
    ///  so the gap is explicit.
    target_secs: f64,
    /// Worst too-quiet error among probe-trusted long tracks.
    worst_quiet_db: f64,
}

/// Render the rule,
///  its full-recall guarantee,
///  and its gap to the target.
impl fmt::Display for FullScanRule {
    /// Write the cutoff,
    ///  the routed/violator counts,
    ///  and the decoded gap on one line.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return write!(
            formatter,
            "full-scan if sampled_max_db >= {:.3}dB | routes {}/{} long tracks, catches all {} violators | real_decoded={:.1}s (target {:.1}s, delta {:+.1}s) worst_quiet={:+.3}dB",
            self.cutoff_db,
            self.routed,
            self.long_tracks,
            self.violators,
            self.decoded_secs,
            self.target_secs,
            self.decoded_secs - self.target_secs,
            self.worst_quiet_db,
        );
    }
}

/// Print,
///  for a candidate,
///  how violators and non-violators distribute across the probe features,
///  so the classifier can be designed from evidence rather than guessed.
///
/// What:
///  separates long tracks by the harness violator label and prints min/median/max of the loudest-window level,
///  the under-read against the true peak,
///  and duration.
///  Why:
///  a feature only helps if the two groups separate on it.
/// What:
///     `fn percentile(values: &mut Vec<f64>, fraction: f64) -> f64` sorts the
///     values ascending and returns the element at the fractional position.
/// Why:
///     The feature report prints min,
///  median and max from one shared sort
///     instead of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function percentile(values: number[], fraction: number): number {
///   values.sort((a, b) => a - b);
///   return values[Math.trunc((values.length - 1) * fraction)];
/// }
/// ```
fn percentile(
    values: &mut Vec<f64>,
    fraction: f64,
) -> f64 {
    // What:     `.sort_by(f64::total_cmp)` orders the floats with the named total
    //           comparator; no closure captures a variable here.
    // Why:      Percentile indexes need ascending order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // values.sort((a, b) => a - b);
    // ```
    values.sort_by(f64::total_cmp);
    // What:     `as usize` truncates the fractional index down to a slice index.
    // Why:      The report asks for a position in the sorted list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const index = Math.trunc((values.length - 1) * fraction);
    // ```
    let index = ((values.len() as f64 - 1.0) * fraction) as usize;
    // What:     `values[index]` reads the selected element; `return` hands it back.
    // Why:      The caller formats the percentile.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return values[index];
    // ```
    return values[index];
}

/// What:
///     `fn report_group(label: &str, group: &[&LongFeatures])` prints one
///     feature-distribution line for a group of long tracks.
/// Why:
///     `diagnose` calls this named function for violators and non-violators
///     instead of a capturing closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportGroup(label: string, group: LongFeatures[]): void {
///   if (group.length === 0) { console.log(`${label}: none`); return; }
///   const maxes = group.map((f) => f.sampledMaxDb);
///   const reads = group.map((f) => f.underReadDb);
///   const durs = group.map((f) => f.durationSecs);
///   console.log(...);
/// }
/// ```
fn report_group(
    label: &str,
    group: &[&LongFeatures],
) {
    if group.is_empty() {
        println!("  {label}: none");
        return;
    }
    // What:     `Vec::with_capacity(group.len())` reserves one float per feature;
    //           its siblings are `&[f64]` (borrowed) and `[f64; N]` (fixed length).
    // Why:      Each list is sorted by `percentile` to print min, median and max.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const maxes: number[] = [];
    // const reads: number[] = [];
    // const durs: number[] = [];
    // ```
    let mut maxes: Vec<f64> = Vec::with_capacity(group.len());
    let mut reads: Vec<f64> = Vec::with_capacity(group.len());
    let mut durs: Vec<f64> = Vec::with_capacity(group.len());
    // What:     `for feature in group` borrows each feature reference in the group.
    // Why:      Collect the three feature columns without mapping closures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const feature of group) {
    //   maxes.push(feature.sampledMaxDb);
    //   reads.push(feature.underReadDb);
    //   durs.push(feature.durationSecs);
    // }
    // ```
    for feature in group {
        maxes.push(feature.sampled_max_db);
        reads.push(feature.under_read_db);
        durs.push(feature.duration_secs);
    }
    println!(
        "  {label}: n={} | sampled_max_db [{:.2} {:.2} {:.2}] under_read_db [{:.2} {:.2} {:.2}] dur [{:.0} {:.0} {:.0}]",
        group.len(),
        percentile(&mut maxes, 0.0),
        percentile(&mut maxes, 0.5),
        percentile(&mut maxes, 1.0),
        percentile(&mut reads, 0.0),
        percentile(&mut reads, 0.5),
        percentile(&mut reads, 1.0),
        percentile(&mut durs, 0.0),
        percentile(&mut durs, 0.5),
        percentile(&mut durs, 1.0),
    );
}

/// Print,
///  for a candidate,
///  how violators and non-violators distribute across the probe features,
///  so the classifier can be designed from evidence rather than guessed.
///
/// What:
///  separates long tracks by the harness violator label and prints min/median/max of the loudest-window level,
///  the under-read against the true peak,
///  and duration.
///  Why:
///  a feature only helps if the two groups separate on it.
pub fn diagnose(
    tracks: &[Track],
    candidate: Candidate,
) {
    let policy: Policy = default_policy();
    let features = long_features(tracks, candidate, &policy);
    println!(
        "feature distributions [min median max] at margin {:.3}dB:",
        candidate.probe_margin_db
    );
    // What:     `Vec::new()` creates empty owned lists of borrowed `LongFeatures`;
    //           the lists keep corpus order.
    // Why:      Split the features into the two label groups without filtering
    //           closures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const violators: LongFeatures[] = [];
    // const nonViolators: LongFeatures[] = [];
    // ```
    let mut violators: Vec<&LongFeatures> = Vec::new();
    let mut non_violators: Vec<&LongFeatures> = Vec::new();
    // What:     `for feature in &features` borrows each feature in order.
    // Why:      Route each feature into its violator or non-violator group.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const feature of features) {
    //   (feature.isViolator ? violators : nonViolators).push(feature);
    // }
    // ```
    for feature in &features {
        if feature.is_violator {
            violators.push(feature);
        } else {
            non_violators.push(feature);
        }
    }
    report_group("violators    ", &violators);
    report_group("non-violators", &non_violators);
}

/// Extract probe features and the violator label for every long track.
fn long_features(
    tracks: &[Track],
    candidate: Candidate,
    policy: &Policy,
) -> Vec<LongFeatures> {
    let threshold = candidate.window_count as f64 * candidate.window_seconds;
    // What:     `Vec::new()` creates an empty owned list of `LongFeatures` rows
    //           (TS `LongFeatures[]`).
    // Why:      The loop below fills one row per long track in corpus order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const features: LongFeatures[] = [];
    // ```
    let mut features: Vec<LongFeatures> = Vec::new();
    // What:     `for track in tracks` borrows each corpus track.
    // Why:      Short tracks skip; long tracks get features and labels.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const track of tracks) {
    // ```
    for track in tracks {
        if track.duration_secs <= threshold {
            continue;
        }
        let windows = sampled_windows(track, candidate);
        // What:     `let mut sampled_max = 0.0_f64` starts the loudest-window scan;
        //           `f64` matches the window peaks' type.
        // Why:      Take the maximum window peak without a fold closure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let sampledMax = 0;
        // ```
        let mut sampled_max = 0.0_f64;
        // What:     `for &window in &windows` copies each window peak out of the list.
        // Why:      The loudest window drives the probe estimate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const window of windows) sampledMax = Math.max(sampledMax, window);
        // ```
        for &window in &windows {
            sampled_max = sampled_max.max(window);
        }
        let estimated = probe_estimated_peak(sampled_max, candidate.probe_margin_db);
        let probe = (policy.ceiling_dbtp - peak_dbtp_or_silence(estimated)).min(0.0);
        let exact =
            (policy.ceiling_dbtp - peak_dbtp_or_silence(f64::from(track.full_peak))).min(0.0);
        let error = probe - exact;
        let full_db = finite_peak_dbtp(f64::from(track.full_peak));
        let sampled_db = finite_peak_dbtp(sampled_max);
        features.push(LongFeatures {
            path: track.path.clone(),
            windows,
            sampled_max_db: sampled_db,
            under_read_db: full_db - sampled_db,
            duration_secs: track.duration_secs,
            error_db: error,
            is_violator: error > policy.max_too_loud_db || error < policy.max_too_quiet_db,
        });
    }
    // What:     `return features` hands the caller the collected feature rows.
    // Why:      The diagnostic, rule fit and dump all read them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return features;
    // ```
    return features;
}

/// One row of the per-track feature dump,
///  joined offline with provenance metadata.
#[derive(Serialize)]
struct LongFeatureRow<'a> {
    /// Track path,
    ///  the join key against the metadata pass.
    path: &'a str,
    /// Per-window sampled peaks (linear),
    ///  for offline variance and spread statistics.
    windows: &'a [f64],
    /// Loudest sampled window in dBTP.
    sampled_max_db: f64,
    /// True peak above the loudest sampled window in dB.
    under_read_db: f64,
    /// Track duration in seconds.
    duration_secs: f64,
    /// Whether the probe gain would leave the bounds.
    is_violator: bool,
}

/// Write per-long-track probe features and violator labels as JSONL for offline joins.
///
/// What:
///  creates the dump's directory,
///  then serializes one row per long track keyed by path.
///  Why:
///  the bench owns the labels and the metadata pass owns provenance;
///  joining them tests whether metadata
/// (codec,
///  bitrate,
///  yt-dlp origin) separates the violators that amplitude alone cannot.
///  The directory is ignored by Git,
///  so a first run on a fresh checkout has none,
///  and a dump that cannot be written names its own path.
pub fn write_long_features(
    tracks: &[Track],
    candidate: Candidate,
    out_path: &Path,
) -> Result<()> {
    let policy: Policy = default_policy();
    let features = long_features(tracks, candidate, &policy);
    // The parent of a bare file name is empty, and means the working directory itself.
    // What:     `out_path.parent()` borrows the parent directory as an Option of
    //           `&Path`; `Some` means the path has a parent component.
    // Why:      A dump path with no parent needs no directory creation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parent = path.dirname(outPath);
    // ```
    let parent_option = out_path.parent();
    // What:     `if let Some(parent) = parent_option` binds the present parent; the nested
    //           check skips the empty string of a bare file name.
    // Why:      Create only a real parent directory, with the same error wording
    //           as the removed closure form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (parent !== undefined && parent !== '') createDir(parent, `create the feature dump directory ${parent} for ${outPath}`);
    // ```
    if let Some(parent) = parent_option {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent).context(format!(
                "create the feature dump directory {} for {}",
                parent.display(),
                out_path.display(),
            ))?;
        }
    }
    let mut writer = BufWriter::new(
        // What:     `.context(format!(...))?` attaches the open-error message without a
        //           closure and propagates failure.
        // Why:      A failed dump open must name its path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // File.create(outPath, `open the feature dump ${outPath}`)
        // ```
        File::create(out_path)
            .context(format!("open the feature dump {}", out_path.display()))?,
    );
    for feature in &features {
        assert!(
            feature.sampled_max_db.is_finite() && feature.under_read_db.is_finite(),
            "feature dump for {} has a non-finite dB value: sampled={} under_read={}",
            feature.path,
            feature.sampled_max_db,
            feature.under_read_db,
        );
        let row = LongFeatureRow {
            path: &feature.path,
            windows: &feature.windows,
            sampled_max_db: feature.sampled_max_db,
            under_read_db: feature.under_read_db,
            duration_secs: feature.duration_secs,
            is_violator: feature.is_violator,
        };
        let line = serde_json::to_string(&row).map_err(std::io::Error::other)?;
        writer.write_all(line.as_bytes())?;
        writer.write_all(b"\n")?;
    }
    // An unflushed buffer would drop rows at exit without an error.
    // What:     `.context(format!(...))?` attaches the flush-error message without a
    //           closure and propagates failure.
    // Why:      A failed flush must name its path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writer.flush(`flush the feature dump ${outPath}`);
    // ```
    writer
        .flush()
        .context(format!("flush the feature dump {}", out_path.display()))?;
    return Ok(());
}

/// Fit the simplest full-recall full-scan rule from the loudest-window feature.
///
/// What:
///  the violators are hot masters whose probe already shows a loud peak,
///  so the rule routes every long track at or above a loudness cutoff;
///  the cutoff is the quietest violator's loudest window,
///  which guarantees full recall.
///  Why:
///  this is the simplest auditable rule that ships zero violations;
///  the report then shows honestly how far its over-routing pushes the decoded budget past the target,
///  which is the evidence
/// that probe-only features do not separate violators cleanly.
pub fn fit_full_scan_rule(
    tracks: &[Track],
    candidate: Candidate,
    target_secs: f64,
) -> FullScanRule {
    let policy: Policy = default_policy();
    let features = long_features(tracks, candidate, &policy);
    // What:     `Vec::new()` creates an empty owned list of borrowed `LongFeatures`
    //           rows flagged as violators.
    // Why:      The rule fits its cutoff from the violator set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const violators: LongFeatures[] = [];
    // ```
    let mut violators: Vec<&LongFeatures> = Vec::new();
    // What:     `for feature in &features` borrows each feature row.
    // Why:      Collect the violator references in corpus order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const feature of features) if (feature.isViolator) violators.push(feature);
    // ```
    for feature in &features {
        if feature.is_violator {
            violators.push(feature);
        }
    }

    // Cutoff = the quietest violator's loudest window; routing at or above it catches all.
    // What:     `let mut cutoff_db = f64::INFINITY` starts the running minimum at
    //           positive infinity; `f64` matches the dB feature fields.
    // Why:      A plain loop takes the quietest violator's window level.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let cutoffDb = Infinity;
    // ```
    let mut cutoff_db = f64::INFINITY;
    // What:     `for violator in &violators` borrows each violator reference.
    // Why:      Track the smallest loudest-window level across violators.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const violator of violators) cutoffDb = Math.min(cutoffDb, violator.sampledMaxDb);
    // ```
    for violator in &violators {
        cutoff_db = cutoff_db.min(violator.sampled_max_db);
    }

    // What:     `let mut routed = 0usize` counts the long tracks the rule sends to
    //           a full scan.
    // Why:      The report names how many long tracks are over the cutoff.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let routed = 0;
    // ```
    let mut routed = 0usize;
    // What:     `for feature in &features` walks every long track.
    // Why:      Count those at or above the cutoff without a filter closure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const feature of features) if (feature.sampledMaxDb >= cutoffDb) routed++;
    // ```
    for feature in &features {
        if feature.sampled_max_db >= cutoff_db {
            routed += 1;
        }
    }

    let threshold = candidate.window_count as f64 * candidate.window_seconds;
    // What:     `let mut short_secs = 0.0` accumulates short-track durations.
    // Why:      A loop replaces the filter-map-sum chain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let shortSecs = 0;
    // ```
    let mut short_secs: f64 = 0.0;
    // What:     `for track in tracks` borrows each corpus track in order.
    // Why:      Short tracks pay their exact length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const track of tracks) if (track.durationSecs <= threshold) shortSecs += track.durationSecs;
    // ```
    for track in tracks {
        if track.duration_secs <= threshold {
            short_secs += track.duration_secs;
        }
    }
    // Long tracks pay the probe, plus a full scan when the rule routes them.
    // What:     `let mut long_secs = 0.0` accumulates long-track decoded seconds.
    // Why:      Each long track pays the probe and, if routed, its full length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let longSecs = 0;
    // ```
    let mut long_secs: f64 = 0.0;
    // What:     `for feature in &features` walks every long-track feature.
    // Why:      Sum the amended long-track cost without a mapping closure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const feature of features) {
    //   longSecs += feature.sampledMaxDb >= cutoffDb ? threshold + feature.durationSecs : threshold;
    // }
    // ```
    for feature in &features {
        if feature.sampled_max_db >= cutoff_db {
            long_secs += threshold + feature.duration_secs;
        } else {
            long_secs += threshold;
        }
    }
    // What:     `let mut worst_quiet_db = 0.0` starts the minimum error among
    //           probe-trusted long tracks.
    // Why:      A loop replaces the filter-map-min chain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let worstQuietDb = 0;
    // ```
    let mut worst_quiet_db = 0.0_f64;
    // What:     `for feature in &features` walks every long-track feature.
    // Why:      Keep the smallest error below the routing cutoff.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const feature of features) if (feature.sampledMaxDb < cutoffDb) worstQuietDb = Math.min(worstQuietDb, feature.errorDb);
    // ```
    for feature in &features {
        if feature.sampled_max_db < cutoff_db {
            worst_quiet_db = worst_quiet_db.min(feature.error_db);
        }
    }

    return FullScanRule {
        cutoff_db,
        routed,
        long_tracks: features.len(),
        violators: violators.len(),
        decoded_secs: short_secs + long_secs,
        target_secs,
        worst_quiet_db,
    };
}

/// What:
///  `#[cfg(test)] #[path = "classify_tests.rs"] mod tests;`.
///  Test-only submodule in the sibling file,
///  gated to test builds.
/// Why:
///  keep this file to production code;
///  sibling `*_tests.rs` is max-lines exempt.
#[cfg(test)]
#[path = "classify_tests.rs"]
mod tests;
