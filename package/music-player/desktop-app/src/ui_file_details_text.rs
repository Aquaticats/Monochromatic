//! The pure text of the File details dialog:
//! dates,
//! playback level,
//! true peak,
//! and the flattening of the shared package's groups into one row model.

/// Imports the facts package's group and app-knowledge types.
use monochromatic_audio_file_facts::{
    FactGroup,
    KnownByTheApp,
    ordered_groups,
};
/// Imports the peak formatting the app already uses.
use music_player::track_measure::{
    MINUS_SIGN,
    TrackMeasure,
    format_peak_dbtp,
};

/// Imports the generated flat row type.
use crate::FileFact;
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
    let Some(gain) = gain else {
        return "Not measured yet".to_owned();
    };
    // The player never turns up and silence leaves unity gain.
    if gain <= 0.0 || !gain.is_finite() {
        return "Not measured yet".to_owned();
    }
    let db = truepeak_core::peak_dbtp(f64::from(gain));
    let tenths = (db * 10.0 + 0.5).floor() as i64;
    if tenths >= 0 {
        return "0 dB".to_owned();
    }
    let magnitude = tenths.unsigned_abs();
    return format!("{MINUS_SIGN}{}.{} dB", magnitude / 10, magnitude % 10);
}

/// Formats the true peak row from the app's measure.
pub(super) fn true_peak_text(measure: Option<&TrackMeasure>) -> String {
    let Some(measure) = measure else {
        return "Not measured yet".to_owned();
    };
    let Some(peak) = measure.peak_dbtp else {
        return "Not measured yet".to_owned();
    };
    let value = format_peak_dbtp(peak);
    if measure.peak_exact {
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
    let measure = screen
        .details_target
        .as_deref()
        .and_then(|path| screen.measures.get(path));
    return KnownByTheApp {
        size_bytes,
        modified: modified.clone(),
        created: created.clone(),
        duration_secs: measure.and_then(|found| found.duration_secs),
        true_peak: true_peak_text(measure.as_ref()),
        playback_level: format_playback_level(screen.details_playback_level),
    };
}

/// Turns the package's groups into one flat model of heading,
/// row and below-label lines.
pub(super) fn lines(groups: Vec<FactGroup>) -> Vec<FileFact> {
    let mut lines: Vec<FileFact> = Vec::new();
    for group in groups {
        if !group.heading.is_empty() {
            lines.push(FileFact {
                heading: group.heading.as_str().into(),
                label: "".into(),
                value: "".into(),
                stands_below_its_label: false,
            });
        }
        for row in group.rows {
            lines.push(FileFact {
                heading: "".into(),
                label: row.label.as_str().into(),
                value: row.value.as_str().into(),
                stands_below_its_label: row.stands_below_its_label,
            });
        }
    }
    return lines;
}

/// The lines of the current opening with the app's latest measures.
pub(super) fn current_lines(
    screen: &ScreenState,
    facts: Option<&monochromatic_audio_file_facts::AudioFileFacts>,
    size_bytes: Option<u64>,
    modified: &Option<String>,
    created: &Option<String>,
) -> Vec<FileFact> {
    let known = known_for(screen, size_bytes, modified, created);
    return lines(ordered_groups(facts, &known));
}
