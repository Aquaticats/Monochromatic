//! Stored-value rules shared by the desktop file and Android preferences.
//!
//! What:
//! `stored_or_full` and `stored_or_automatic` read one raw JSON field;
//! `resolve_app_volume`,
//! `resolve_memory_limit` and `resolve_position` read
//! the primitive values Android preferences hold.
//! Why:
//! one unreadable setting must fall back alone and never cost the rest of the session.

/// Key of the desktop app-volume field.
pub const APP_VOLUME_KEY: &str = crate::keys::desktop::APP_VOLUME_PERCENT;

/// Full app volume in whole percent,
/// the right end of the slider.
pub const FULL_APP_VOLUME: u8 = 100;

/// Default whole-MB memory limit;
/// `None` is Automatic.
pub const AUTOMATIC_MEMORY_LIMIT: Option<usize> = None;

/// Default playback position in seconds.
pub const DEFAULT_POSITION_SECS: f64 = 0.0;

/// Key of the desktop memory-limit field.
pub const MEMORY_LIMIT_KEY: &str = crate::keys::desktop::MEMORY_LIMIT_MB;

/// Default Auto-play on select,
/// on since D133.
pub const DEFAULT_AUTO_PLAY_ON_SELECT: bool = true;

/// Default Invert theme,
/// following the system.
pub const DEFAULT_INVERT_THEME: bool = false;

/// Smallest allowed whole-MB memory limit.
pub const MEMORY_LIMIT_MIN_MB: usize = 1;

/// Reads the desktop app-volume field:
/// a whole number from zero to full is that percentage,
/// a whole number above full counts as full,
/// and a missing or null field is full quietly;
/// anything else is logged and becomes full.
#[must_use]
pub fn stored_or_full(stored: Option<&serde_json::Value>) -> u8 {
    let Some(value) = stored else {
        return FULL_APP_VOLUME;
    };
    if value.is_null() {
        return FULL_APP_VOLUME;
    }
    if let Some(number) = value.as_u64() {
        let held: u64 = number.min(u64::from(FULL_APP_VOLUME));
        return u8::try_from(held).unwrap_or(FULL_APP_VOLUME);
    }
    tracing::warn!(
        key = APP_VOLUME_KEY,
        %value,
        "the saved app volume is not a whole percentage; using full volume",
    );
    return FULL_APP_VOLUME;
}

/// Reads one primitive stored volume:
/// a missing value is full,
/// a negative value is unreadable and falls back to full,
/// and a value above full counts as full.
#[must_use]
pub fn resolve_app_volume(stored: Option<i64>) -> u8 {
    let Some(value) = stored else {
        return FULL_APP_VOLUME;
    };
    if value < 0 {
        tracing::warn!(value, "stored app volume is below zero; using full volume",);
        return FULL_APP_VOLUME;
    }
    let held: i64 = value.min(i64::from(FULL_APP_VOLUME));
    return u8::try_from(held).unwrap_or(FULL_APP_VOLUME);
}

/// Reads the desktop memory-limit field:
/// a whole number from one MB to the device's memory is chosen;
/// a missing or null field is Automatic quietly;
/// anything else is logged and becomes Automatic.
#[must_use]
pub fn stored_or_automatic(
    stored: Option<&serde_json::Value>,
    largest: usize,
) -> Option<usize> {
    let Some(value) = stored else {
        return AUTOMATIC_MEMORY_LIMIT;
    };
    if value.is_null() {
        return AUTOMATIC_MEMORY_LIMIT;
    }
    let largest_number: u64 = u64::try_from(largest).unwrap_or(u64::MAX);
    let held: Option<usize> = match value.as_u64() {
        Some(number) if (MEMORY_LIMIT_MIN_MB as u64..=largest_number).contains(&number) => {
            usize::try_from(number).ok()
        }
        Some(_) | None => None,
    };
    if let Some(megabytes) = held {
        return Some(megabytes);
    }
    tracing::warn!(
        key = MEMORY_LIMIT_KEY,
        %value,
        largest,
        "the saved memory limit is not a whole number of MB on this device; using Automatic",
    );
    return AUTOMATIC_MEMORY_LIMIT;
}

/// Reads one primitive stored memory limit:
/// a missing,
/// unreadable or non-positive value is Automatic;
/// a value above the device memory is clamped to the device memory.
#[must_use]
pub fn resolve_memory_limit(
    stored: Option<i64>,
    largest_mb: i64,
) -> Option<usize> {
    let Some(value) = stored else {
        return AUTOMATIC_MEMORY_LIMIT;
    };
    let minimum: i64 = i64::try_from(MEMORY_LIMIT_MIN_MB).unwrap_or(1);
    if value < minimum || largest_mb < minimum {
        tracing::warn!(value, "stored memory limit is unreadable; using Automatic",);
        return AUTOMATIC_MEMORY_LIMIT;
    }
    let held: i64 = value.min(largest_mb);
    return usize::try_from(held).ok();
}

/// Keeps a saved position only when it is a real positive time inside the track.
///
/// What:
/// a missing duration or one no greater than zero does not check an end;
/// a position at or past a known duration starts the track from its beginning.
/// Why:
/// a damaged file can hold a negative or not-a-number value that no track has.
#[must_use]
pub fn resolve_position(
    position_secs: f64,
    duration_secs: Option<f64>,
) -> f64 {
    if !position_secs.is_finite() || position_secs <= 0.0 {
        return DEFAULT_POSITION_SECS;
    }
    if let Some(duration) = duration_secs
        && duration > 0.0
        && position_secs >= duration
    {
        return DEFAULT_POSITION_SECS;
    }
    return position_secs;
}
