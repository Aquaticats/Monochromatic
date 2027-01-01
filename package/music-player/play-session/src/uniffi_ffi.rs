//! UniFFI surface of the shared playback session behind the `uniffi` feature.
//!
//! What:
//! exports the Android session record and the stored-value and start-place rules
//! to Kotlin through the generated `dev.monochromatic.musicplayer.session` package.
//! Why:
//! Android reaches one shared crate through UniFFI as it does `play-queue`,
//! while its preference files and key store stay in the app.

/// Import the playback mode enum returned by the default-mode export.
use play_queue::PlaybackMode;

/// Import Android's session record and its first-run constructor,
/// which the exported `default_session` wraps so the generated bindings see one name.
use crate::android::{
    Session,
    default_session as default_session_value,
};
/// Import the start-place and Play-request answer types the exported functions return.
use crate::restore::{
    FolderPlace,
    PlaceSource,
    Resumption,
};
/// Import the shared stored-value defaults and readers the exported functions wrap.
use crate::stored;

/// The first-run Android session record.
#[uniffi::export]
pub fn default_session() -> Session {
    return default_session_value();
}

/// The default playback mode,
/// In order.
#[uniffi::export]
pub fn default_playback_mode() -> PlaybackMode {
    return PlaybackMode::InOrder;
}

/// The default Auto-play on select switch,
/// on.
#[uniffi::export]
pub fn default_auto_play_on_select() -> bool {
    return stored::DEFAULT_AUTO_PLAY_ON_SELECT;
}

/// The default Invert theme switch,
/// off.
#[uniffi::export]
pub fn default_invert_theme() -> bool {
    return stored::DEFAULT_INVERT_THEME;
}

/// The default app volume in whole percent.
#[uniffi::export]
pub fn default_app_volume_percent() -> i32 {
    return i32::from(stored::FULL_APP_VOLUME);
}

/// The default memory limit,
/// Automatic.
#[uniffi::export]
pub fn default_memory_limit_mb() -> Option<i32> {
    return None;
}

/// Reads a stored app volume:
/// missing,
/// negative or unreadable values count as full,
/// and a value above full counts as full.
#[uniffi::export]
pub fn resolve_app_volume(stored_percent: Option<i32>) -> i32 {
    return i32::from(stored::resolve_app_volume(stored_percent.map(i64::from)));
}

/// Reads a stored memory limit:
/// missing or non-positive values mean Automatic,
/// and a value above the device memory is clamped to it.
#[uniffi::export]
pub fn resolve_memory_limit(
    stored_megabytes: Option<i32>,
    largest_megabytes: i32,
) -> Option<i32> {
    return stored::resolve_memory_limit(
        stored_megabytes.map(i64::from),
        i64::from(largest_megabytes),
    )
    .and_then(|value| return i32::try_from(value).ok());
}

/// Keeps a saved position only when it is a real positive time inside an optional duration.
#[uniffi::export]
pub fn resolve_position(
    position_secs: f64,
    duration_secs: Option<f64>,
) -> f64 {
    return stored::resolve_position(position_secs, duration_secs);
}

/// A position cut to whole seconds,
/// never negative or not-a-number.
#[uniffi::export]
pub fn whole_seconds(position_secs: f64) -> i64 {
    return crate::restore::whole_seconds(position_secs);
}

/// Decodes a stored raw-bit double position;
/// a missing value is the track's start.
#[uniffi::export]
pub fn stored_position_secs(position_bits: Option<i64>) -> f64 {
    let Some(bits) = position_bits else {
        return stored::DEFAULT_POSITION_SECS;
    };
    return f64::from_bits(bits as u64);
}

/// Encodes a position as the raw bits Android preference files keep.
#[uniffi::export]
pub fn position_bits(position_secs: f64) -> i64 {
    return position_secs.to_bits() as i64;
}

/// Picks the place written last between the folder's place and the app's own.
#[uniffi::export]
pub fn choose_place(
    folder: Option<FolderPlace>,
    app_counts: bool,
    app_written_at_nanos: Option<i64>,
) -> PlaceSource {
    return crate::restore::choose_place(folder, app_counts, app_written_at_nanos);
}

/// Decides what a Play request resumes from a saved track and the library's addresses.
#[uniffi::export]
pub fn resumption_for(
    saved_uri: Option<String>,
    library_uris: Option<Vec<String>>,
    position_secs: f64,
) -> Resumption {
    return crate::restore::resumption_for(saved_uri, library_uris, position_secs);
}
