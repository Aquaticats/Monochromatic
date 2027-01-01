//! The Android session record and its first-run values.
//!
//! What:
//! `Session` is the plain value Android restores before its library is scanned;
//! its fields and defaults are the same ones the Kotlin value used.
//! Why:
//! the record crosses UniFFI to Kotlin,
//! and its defaults sit in one place beside the desktop defaults.

/// Import the playback mode enum whose In order value is the first-run mode
/// and whose stored name the desktop record shares.
use play_queue::PlaybackMode;

/// Import the shared stored-value fallbacks,
/// whose default position this module's record starts from.
use crate::stored;

/// The Android playback state that survives process restarts.
#[derive(Clone, Debug, PartialEq)]
#[cfg_attr(feature = "uniffi", derive(uniffi::Record))]
pub struct Session {
    /// Stable content URI text for the selected track,
    /// or null.
    pub selected: Option<String>,
    /// Display path of the selected track as the library showed it,
    /// or null.
    pub selected_display: Option<String>,
    /// Resume position in seconds.
    pub position_secs: f64,
    /// Selected behavior for completion and transport.
    pub playback_mode: PlaybackMode,
    /// Gain the saved track is known to have,
    /// or null when none is known.
    pub selected_gain: Option<f32>,
    /// Mark of the library the selected track and position belong to,
    /// or null.
    pub place_library: Option<String>,
    /// Time the place was written in nanoseconds since 1970,
    /// or null.
    pub place_written_at_nanos: Option<i64>,
}

/// The first-run Android session:
/// no track,
/// start of a track,
/// In order.
#[must_use]
pub fn default_session() -> Session {
    return Session {
        selected: None,
        selected_display: None,
        position_secs: stored::DEFAULT_POSITION_SECS,
        playback_mode: PlaybackMode::InOrder,
        selected_gain: None,
        place_library: None,
        place_written_at_nanos: None,
    };
}
