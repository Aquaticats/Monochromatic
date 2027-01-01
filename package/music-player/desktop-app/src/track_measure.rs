//! Per-track measures for the library rows and the deck subtitle:
//! the duration and the true peak.
//!
//! What:
//! `TrackMeasure` holds one track's length and peak,
//! and the functions here turn a cached decision or a file header into that record,
//! format the peak,
//! and fill the template fields.
//! Why:
//! the template engine reads `len` and `peak` from `TrackFields`,
//! and the rows show only exact peaks,
//! so the rule lives in one pure module that the window glue calls.

/// Imports the map type that looks measures up by path.
use std::collections::HashMap;
/// Imports the path type that keys the measures.
use std::path::PathBuf;

/// Imports the map of one value for each track and its helpers.
use crate::values_of_tracks::{
    KeptInLittle,
    ValuesOfTracks,
    halves_of,
    number_of,
};
/// Imports the cached decision,
/// the peak kind and the peak conversion that a measure is read from.
use truepeak_core::{
    Decision,
    PeakKind,
    peak_dbtp,
};

/// What:
/// imports the template fields only for the measure fill tests.
/// Why:
/// the fill itself moved to the shared crate,
/// and the unchanged tests build an empty field record.
#[cfg(test)]
use row_templates::template_model::TrackFields;

/// The in-place writer and the page lookup,
/// kept in a sibling file to keep this one short.
pub use crate::track_measure_page::{
    apply_measures,
    lookup_for_positions,
};

/// What:
///      `pub use row_templates::track_measure::{
/// PEAK_UNIT, MINUS_SIGN, PLUS_SIGN, INFINITY_MARK, TrackMeasure, format_peak_dbtp, exact_peak_text, fields_with_measure
/// }` re-exports the shared measure type, peak text and field fill from the row-templates crate.
/// Why:
///       Both desktop and Android format peaks and fill template fields from the same header rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { PEAK_UNIT, TrackMeasure, formatPeakDbtp, exactPeakText, fieldsWithMeasure } from "row-templates";
/// ```
pub use row_templates::track_measure::{
    INFINITY_MARK,
    MINUS_SIGN,
    PEAK_UNIT,
    PLUS_SIGN,
    TrackMeasure,
    exact_peak_text,
    fields_with_measure,
    format_peak_dbtp,
};

/// The measures of every track the window was told of,
/// by path.
pub type Measures = ValuesOfTracks<TrackMeasure>;

/// Bit of `PackedMeasure::known` set when the length is known.
const DURATION: u8 = 1;
/// Bit set when the peak is known.
const PEAK: u8 = 2;
/// Bit set when the peak is exact.
const EXACT: u8 = 4;

/// A `TrackMeasure` as the map keeps it.
/// What:
///     `[u32; 2]` holds the halves of an `f64`,
///     whose bits mean nothing when the number's bit in `known` is clear.
/// Why:
///     The measure takes 40 bytes and this takes 20,
///     for every track of the library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PackedMeasure = { durationSecs: number; peakDbtp: number; known: number /* bits */ };
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PackedMeasure {
    /// Halves of the length in seconds.
    duration_secs: [u32; 2],
    /// Halves of the peak in dBTP.
    peak_dbtp: [u32; 2],
    /// Which values are present,
    /// and whether the peak is exact.
    known: u8,
}

/// The smaller form of a measure.
impl KeptInLittle for TrackMeasure {
    /// The form the map holds.
    type Packed = PackedMeasure;

    /// Puts the measure in the smaller form.
    fn packed(self) -> PackedMeasure {
        // One bit for each thing that is so, joined with `|`.
        let known: u8 = (if self.duration_secs.is_some() {
            DURATION
        } else {
            0
        }) | (if self.peak_dbtp.is_some() { PEAK } else { 0 })
            | (if self.peak_exact { EXACT } else { 0 });
        return PackedMeasure {
            duration_secs: halves_of(self.duration_secs.unwrap_or(0.0)),
            peak_dbtp: halves_of(self.peak_dbtp.unwrap_or(0.0)),
            known,
        };
    }

    /// The measure again.
    fn unpacked(packed: PackedMeasure) -> TrackMeasure {
        let mut measure: TrackMeasure = TrackMeasure::default();
        // `&` tests a bit; a number is there only when its bit is set.
        if packed.known & DURATION != 0 {
            measure.duration_secs = Some(number_of(packed.duration_secs));
        }
        if packed.known & PEAK != 0 {
            measure.peak_dbtp = Some(number_of(packed.peak_dbtp));
        }
        measure.peak_exact = packed.known & EXACT != 0;
        return measure;
    }
}

/// What:
///      `fn valid_duration(secs: f64) -> Option<f64>`.
///  Keeps a finite,
/// positive duration and drops anything else.
/// Why:
///       A zero or non-finite length is a missing value,
/// not a length to show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const validDuration = (secs: number) => (Number.isFinite(secs) && secs > 0 ? secs : null);
/// ```
fn valid_duration(secs: f64) -> Option<f64> {
    if secs.is_finite() && secs > 0.0 {
        return Some(secs);
    }
    return None;
}

/// What:
///      `pub fn measure_from_decision(decision: &Decision) -> TrackMeasure`.
///  Builds the measure of a track from its cached decision.
/// Why:
///       The decision holds the decoded length and the linear peak,
/// and the exact flag tells a full scan from a sampled estimate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const measureFromDecision = (d: Decision): TrackMeasure => ({ durationSecs: validDuration(d.durationSecs), peakDbtp: dbtp(d.measuredPeak), peakExact: d.kind !== "probeEstimate" });
/// ```
pub fn measure_from_decision(decision: &Decision) -> TrackMeasure {
    let peak = peak_dbtp(f64::from(decision.measured_peak));
    let peak_dbtp: Option<f64> = if peak.is_nan() { None } else { Some(peak) };
    return TrackMeasure {
        duration_secs: valid_duration(decision.duration_secs),
        peak_dbtp,
        peak_exact: decision.peak_kind() == PeakKind::Exact,
    };
}

/// What:
///      `pub fn measure_from_duration(duration_secs: Option<f64>) -> TrackMeasure`.
///  Builds a measure that carries only a length,
/// with no peak.
/// Why:
///       A file header gives the length before any peak is measured,
/// so rows can show it at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const measureFromDuration = (secs: number | null): TrackMeasure => ({ durationSecs: secs === null ? null : validDuration(secs), peakDbtp: null, peakExact: false });
/// ```
pub fn measure_from_duration(duration_secs: Option<f64>) -> TrackMeasure {
    return TrackMeasure {
        duration_secs: duration_secs.and_then(valid_duration),
        ..TrackMeasure::default()
    };
}

/// What:
///      `pub fn merge_measures(current, updates) -> HashMap<PathBuf, TrackMeasure>`.
///  Returns a new map where each updated path holds its newest measure.
/// Why:
///       Updates arrive in batches and replace the earlier value of the same path,
/// and the caller keeps the previous map unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const mergeMeasures = (current: Map<string, M>, updates: [string, M][]) => new Map([...current, ...updates]);
/// ```
pub fn merge_measures(
    current: &HashMap<PathBuf, TrackMeasure>,
    updates: &[(PathBuf, TrackMeasure)],
) -> HashMap<PathBuf, TrackMeasure> {
    let mut merged: HashMap<PathBuf, TrackMeasure> =
        HashMap::with_capacity(current.len() + updates.len());
    for (path, measure) in current {
        merged.insert(path.clone(), *measure);
    }
    for (path, measure) in updates {
        merged.insert(path.clone(), *measure);
    }
    return merged;
}

/// Unit tests of `track_measure`,
/// in the sidecar file `track_measure_tests.rs`.
/// Role of the module:
/// per-track measures for the library rows and the deck subtitle:
/// the duration and the true peak.
#[cfg(test)]
#[path = "track_measure_tests.rs"]
mod tests;
