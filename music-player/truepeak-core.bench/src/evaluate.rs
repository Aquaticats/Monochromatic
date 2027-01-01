//! Scoring a window policy against the corpus with the shared truepeak-core math.
//!
//! For one candidate `(window_count, window_seconds, probe_margin_db)` this simulates the short/long split,
//!  the probe windows (placed by `truepeak_core::WindowPlacement`
//! and read from the per-second bins),
//!  the probe and exact gains (`truepeak_core` gain math),
//!  the gain error against the bounds,
//!  and the decoded-seconds cost under the
//! plan's amended accounting (a probe-then-full track pays both the probe and the full scan).
//!  A long track whose probe gain leaves the `+0.5 / -2.0 dB` bounds is a
//! violator the classifier must route to a full scan.

/// Imports the corpus track record.
use crate::corpus::Track;

/// Imports the shared gain,
///  dB,
///  window,
///  and policy math the score is built from.
use truepeak_core::{
    Policy,
    WindowPlacement,
    default_policy,
    peak_dbtp,
    probe_estimated_peak,
};

/// One policy under test:
///  the window count,
///  the seconds per window,
///  and the probe margin.
#[derive(Clone, Copy, Debug)]
pub struct Candidate {
    /// Number of probe windows on a long track.
    pub window_count: usize,
    /// Seconds of audio per probe window.
    pub window_seconds: f64,
    /// Safety margin in dB added to the sampled peak before deciding the probe gain.
    pub probe_margin_db: f64,
}

/// The aggregate score of one candidate over the whole corpus.
#[derive(Clone, Debug)]
pub struct Report {
    /// The candidate that produced this score.
    pub candidate: Candidate,
    /// Short/long threshold in seconds (`window_count * window_seconds`).
    pub threshold_secs: f64,
    /// Tracks short enough for an exact full scan.
    pub short_count: usize,
    /// Long tracks whose probe gain stayed within bounds.
    pub accepted_count: usize,
    /// Long tracks whose probe gain left the bounds (the classifier must catch these).
    pub violators: Vec<Violator>,
    /// Total decoded seconds under the amended accounting.
    pub decoded_secs: f64,
    /// Worst too-loud error in dB among accepted long tracks (at most `+0.5`).
    pub worst_too_loud_db: f64,
    /// Worst too-quiet error in dB among accepted long tracks (at least `-2.0`).
    pub worst_too_quiet_db: f64,
}

/// A long track whose probe gain would leave the bounds,
///  plus its probe features.
#[derive(Clone, Debug)]
pub struct Violator {
    /// Track path,
    ///  for the reviewable exception list (never a classifier input).
    pub path: String,
    /// Gain error in dB the probe would have shipped (signed:
    ///  positive is too loud).
    pub error_db: f64,
    /// Sampled maximum peak the probe saw (linear),
    ///  a legal classifier feature.
    pub sampled_max: f64,
    /// Track duration in seconds,
    ///  a legal classifier feature.
    pub duration_secs: f64,
}

/// Compute the exact gain in dB for a full-track peak,
///  clamped to never amplify.
///
/// What:
///  `min(0, -1 - 20*log10(peak))`.
///  Why:
///  this is the truth the probe gain is scored against;
///  using `truepeak_core::peak_dbtp` keeps it identical to production.
fn exact_gain_db(
    full_peak: f64,
    ceiling_dbtp: f64,
) -> f64 {
    return (ceiling_dbtp - peak_dbtp(full_peak)).min(0.0);
}

/// Compute the probe gain in dB from a sampled peak and the margin,
///  clamped to unity.
///
/// What:
///  inflate the sampled peak by the margin,
///  then `min(0, -1 - dBTP)`.
///  Why:
///  the shared `probe_estimated_peak` is the production inflation step.
fn probe_gain_db(
    sampled_max: f64,
    margin_db: f64,
    ceiling_dbtp: f64,
) -> f64 {
    let estimated = probe_estimated_peak(sampled_max, margin_db);
    return (ceiling_dbtp - peak_dbtp(estimated)).min(0.0);
}

/// The per-window sampled peaks (linear) of one long track's placed probe windows.
///
/// What:
///  place `window_count` windows by frame with `truepeak_core::WindowPlacement`,
/// map each to the seconds it covers,
///  and take the max of the bins it spans,
///  converting seconds to bin indices through the track's `bin_seconds`.
/// Why:
///  the bins are the exact meter peaks the collector measured over `bin_seconds`,
///  so this reproduces the window probe without decoding,
///  using the shared window placement;
///  the feature dump stores the per-window peaks for offline spread statistics,
///  so the whole vector is returned,
///  not just its max.
pub fn sampled_windows(
    track: &Track,
    candidate: Candidate,
) -> Vec<f64> {
    let placement = WindowPlacement::plan(
        track.decoded_frames,
        candidate.window_count,
        candidate.window_seconds,
        track.rate,
    );
    let bins = &track.bin_peaks;
    let rate = f64::from(track.rate);
    // Each window covers the bins overlapping its frame span; take the loudest bin.
    // What:     `Vec::with_capacity(placement.starts.len())` reserves one float per
    //           placed window; `f64` matches the returned peak vector.
    // Why:      The loop below fills one sampled peak per window start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const peaks: number[] = [];
    // ```
    let mut peaks: Vec<f64> = Vec::with_capacity(placement.starts.len());
    // What:     `for &start in &placement.starts` copies each window start frame.
    // Why:      Convert each frame start to its bin slice and loudest bin.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const start of placement.starts) {
    // ```
    for &start in &placement.starts {
        let begin_secs = start as f64 / rate;
        let end_secs = (start + placement.window_frames) as f64 / rate;
        let lo = (begin_secs / track.bin_seconds).floor() as usize;
        let hi = ((end_secs / track.bin_seconds).ceil() as usize).min(bins.len());
        // What:     `let mut window_peak = 0.0_f32` starts the loudest-bin scan;
        //           `f32` matches the stored bin peaks.
        // Why:      Take the max over the window's bin slice without a fold closure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let windowPeak = 0;
        // ```
        let mut window_peak = 0.0_f32;
        // What:     `if let Some(slice) = bins.get(lo..hi)` borrows the optional slice
        //           for bins `lo..hi`; an out-of-range range yields `None`.
        // Why:      Bin slicing can miss the array near the track end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const slice = bins.slice(lo, hi);
        // ```
        if let Some(slice) = bins.get(lo..hi) {
            // What:     `for &bin in slice` copies each stored bin peak.
            // Why:      Find the loudest bin inside the window.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const bin of slice) windowPeak = Math.max(windowPeak, bin);
            // ```
            for &bin in slice {
                window_peak = window_peak.max(bin);
            }
        }
        peaks.push(f64::from(window_peak));
    }
    // What:     `return peaks` hands the per-window peaks to the caller.
    // Why:      Scoring and the feature dump both read this vector.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return peaks;
    // ```
    return peaks;
}

/// The largest sampled window peak (linear) of one long track.
///
/// What:
///  the max over `sampled_windows`.
///  Why:
///  the probe gain is decided from the loudest window the probe saw.
fn sampled_max_peak(
    track: &Track,
    candidate: &Candidate,
) -> f64 {
    let windows = sampled_windows(track, *candidate);
    // What:     `let mut peak = 0.0_f64` starts the running maximum of window peaks.
    // Why:      A loop replaces the fold closure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let peak = 0;
    // ```
    let mut peak = 0.0_f64;
    // What:     `for &window in &windows` copies each sampled window peak.
    // Why:      The loudest window drives the probe gain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const window of windows) peak = Math.max(peak, window);
    // ```
    for &window in &windows {
        peak = peak.max(window);
    }
    // What:     `return peak` hands the loudest window back.
    // Why:      The caller computes the probe gain from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return peak;
    // ```
    return peak;
}

/// Score one candidate over every track in the corpus.
///
/// What:
///  classifies each track short/accepted/violator,
///  sums the amended decoded cost,
/// and tracks the worst accepted errors.
///  Why:
///  this is the single evaluation the search
/// and the final report both call.
pub fn evaluate(
    tracks: &[Track],
    candidate: Candidate,
) -> Report {
    let policy: Policy = default_policy();
    let threshold = candidate.window_count as f64 * candidate.window_seconds;

    // Per-track classification and cost folded into the running report state.
    let mut short_count = 0usize;
    let mut accepted_count = 0usize;
    let mut violators = Vec::new();
    let mut decoded_secs = 0.0f64;
    let mut worst_too_loud = 0.0f64;
    let mut worst_too_quiet = 0.0f64;

    for track in tracks {
        let duration = track.duration_secs;
        if duration <= threshold {
            // Short: exact full scan, no error, pays its own length.
            short_count += 1;
            decoded_secs += duration;
            continue;
        }

        let sampled = sampled_max_peak(track, &candidate);
        let probe = probe_gain_db(sampled, candidate.probe_margin_db, policy.ceiling_dbtp);
        let exact = exact_gain_db(f64::from(track.full_peak), policy.ceiling_dbtp);
        let error = probe - exact;

        let too_loud = error > policy.max_too_loud_db;
        let too_quiet = error < policy.max_too_quiet_db;
        if too_loud || too_quiet {
            // Violator: classifier routes it to a full scan, so it pays probe plus full.
            decoded_secs += threshold + duration;
            violators.push(Violator {
                path: track.path.clone(),
                error_db: error,
                sampled_max: sampled,
                duration_secs: duration,
            });
        } else {
            // Accepted probe: pays only the probe windows.
            accepted_count += 1;
            decoded_secs += threshold;
            worst_too_loud = worst_too_loud.max(error);
            worst_too_quiet = worst_too_quiet.min(error);
        }
    }

    return Report {
        candidate,
        threshold_secs: threshold,
        short_count,
        accepted_count,
        violators,
        decoded_secs,
        worst_too_loud_db: worst_too_loud,
        worst_too_quiet_db: worst_too_quiet,
    };
}

/// What:
///  `#[cfg(test)] #[path = "evaluate_tests.rs"] mod tests;`.
///  Test-only submodule in the sibling file,
///  gated to test builds.
/// Why:
///  keep this file to production code;
///  sibling `*_tests.rs` is max-lines exempt.
#[cfg(test)]
#[path = "evaluate_tests.rs"]
mod tests;
