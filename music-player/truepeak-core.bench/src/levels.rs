//! The bench's dBTP conversion:
//!  one owner for the silence guard every scoring module needs.
//!
//! What:
//!  `truepeak_core::peak_dbtp` converts a linear peak to decibels,
//!  and a non-positive peak makes its logarithm NaN or negative infinity,
//! so the guard belongs beside the call.
//! Why:
//!  every report compares levels,
//!  and the modules used to carry five hand-copied guards;
//!  a change to the silence convention now lands in one place.

/// Imports the shared dB conversion the guard wraps.
use truepeak_core::peak_dbtp;

/// Convert a linear peak to dBTP,
///  treating silence as a very negative level.
///
/// What:
///  `peak_dbtp(peak)` for a positive peak,
/// `f64::NEG_INFINITY` otherwise.
/// Why:
///  `log10` of a non-positive peak is NaN or negative infinity,
///  and a NaN compared against any bound is false,
///  which would silently drop a silent track from every count the reports make.
pub(crate) fn peak_dbtp_or_silence(peak: f64) -> f64 {
    if peak <= 0.0 {
        return f64::NEG_INFINITY;
    } else {
        return peak_dbtp(peak);
    }
}

/// The finite dBTP floor a feature row writes for silence or a non-finite peak.
///
/// Far below full scale,
///  low enough that no real track corner reaches it,
///  and finite so JSON keeps a number instead of null.
pub(crate) const SILENCE_FLOOR_DB: f64 = -120.0;

/// Convert a linear peak to dBTP with a finite floor for silence and non-finite input.
///
/// What:
///  `peak_dbtp(peak)` for a finite positive peak,
///  clamped up to `SILENCE_FLOOR_DB`;
///  the floor otherwise.
///  Why:
///  the offline feature dump must carry numbers,
///  never JSON null from negative or positive infinity or NaN.
pub(crate) fn finite_peak_dbtp(peak: f64) -> f64 {
    if !peak.is_finite() || peak <= 0.0 {
        return SILENCE_FLOOR_DB;
    } else {
        return peak_dbtp(peak).max(SILENCE_FLOOR_DB);
    }
}

/// What:
///  `#[cfg(test)] #[path = "levels_tests.rs"] mod tests;`.
///  Test-only submodule in the sibling file,
///  gated to test builds.
/// Why:
///  keep this file to production code;
///  sibling `*_tests.rs` is max-lines exempt.
#[cfg(test)]
#[path = "levels_tests.rs"]
mod tests;
