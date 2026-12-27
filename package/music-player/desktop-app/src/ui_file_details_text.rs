//! The pure text of the File details dialog:
//! dates,
//! playback level,
//! true peak,
//! and the app-known values.

/// Imports the facts package's app-knowledge type.
use monochromatic_audio_file_facts::KnownByTheApp;
/// Imports the peak formatting the app already uses.
use music_player::track_measure::{
    MINUS_SIGN,
    TrackMeasure,
    format_peak_dbtp,
};

/// Imports the screen state that holds measures and the watched path.
use crate::ui_screen_view::ScreenState;

/// The month words the date form uses.
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// Formats one timestamp in the person's own time zone as "17 Mar 2024,
/// 14:05".
pub(super) fn format_local_time(time: std::time::SystemTime) -> Option<String> {
    let timestamp = jiff::Timestamp::try_from(time).ok()?;
    return Some(format_in_zone(timestamp, jiff::tz::TimeZone::system()));
}

/// Formats a timestamp in `zone` with an English month word and a fixed field order.
pub(super) fn format_in_zone(
    timestamp: jiff::Timestamp,
    zone: jiff::tz::TimeZone,
) -> String {
    let zoned = timestamp.to_zoned_datetime(zone);
    let month = MONTHS[usize::try_from(zoned.month() - 1).unwrap_or(0)];
    return format!(
        "{:02} {} {:04}, {:02}:{:02}",
        zoned.day(),
        month,
        zoned.year(),
        zoned.hour(),
        zoned.minute()
    );
}

/// Formats how much the player turns a song down from its linear decision gain.
pub(super) fn format_playback_level(gain: Option<f32>) -> String {
    let Some(level) = gain else {
        return "Not measured yet".to_owned();
    };
    // The player never turns up and silence leaves unity gain.
    if level <= 0.0 || !level.is_finite() {
        return "Not measured yet".to_owned();
    }
    let db = truepeak_core::peak_dbtp(f64::from(level));
    let tenths = (db * 10.0 + 0.5).floor() as i64;
    if tenths >= 0 {
        return "0 dB".to_owned();
    }
    let magnitude = tenths.unsigned_abs();
    return format!("{MINUS_SIGN}{}.{} dB", magnitude / 10, magnitude % 10);
}

/// Formats the true peak row from the app's measure.
pub(super) fn true_peak_text(measure: Option<&TrackMeasure>) -> String {
    let Some(found) = measure else {
        return "Not measured yet".to_owned();
    };
    let Some(peak) = found.peak_dbtp else {
        return "Not measured yet".to_owned();
    };
    let value = format_peak_dbtp(peak);
    if found.peak_exact {
        return value;
    }
    return format!("{value} (sampled)");
}

/// Builds what the app knows beyond the file facts.
pub(super) fn known_for(
    screen: &ScreenState,
    size_bytes: Option<u64>,
    modified: &Option<String>,
    created: &Option<String>,
) -> KnownByTheApp {
    let measure = match screen.details_target.as_deref() {
        Some(path) => screen.measures.get(path),
        None => None,
    };
    let duration_secs = match measure {
        Some(found) => found.duration_secs,
        None => None,
    };
    return KnownByTheApp {
        size_bytes,
        modified: modified.clone(),
        created: created.clone(),
        duration_secs,
        true_peak: true_peak_text(measure.as_ref()),
        playback_level: format_playback_level(screen.details_playback_level),
    };
}
