//! The desktop session record and its tolerant JSON reader.
//!
//! What:
//! `Session` is the record the desktop `session.json` holds,
//! `PlaceByHash` is its saved track and place,
//! and `parse_json` reads every field on its own.
//! Why:
//! the desktop file keeps the names and defaults of version 0.2.1-alpha.6,
//! and one broken field must fall back alone instead of losing the rest of the file.

/// Import the owned filesystem path that holds the opened folder in the record;
/// the borrowed `&Path` sibling cannot be stored because the record outlives one call.
use std::path::PathBuf;

/// Import the playback mode enum the record stores by its wire name.
use play_queue::PlaybackMode;
/// Import serde's traits so the record derives its writing and reading.
use serde::{
    Deserialize,
    Serialize,
};

/// Import the desktop field-name constants under the short name `key` the field readers pass to `get`.
use crate::keys::desktop as key;
/// Import the shared stored-value defaults,
/// so first-run values come from the one session crate.
use crate::stored;
/// Import the four text-size types and the fallback reader the record stores through.
use crate::text_size::{
    TextElement,
    TextSizes,
    size_or_default,
};

/// Serializes `PlaybackMode` as its stored name.
mod playback_mode_wire {
    /// Import the playback mode enum whose stored name this module serializes.
    use play_queue::PlaybackMode;
    /// Import the serializer trait the wire function is generic over.
    use serde::Serializer;

    /// Write a mode as its stored name.
    pub(super) fn serialize<S>(
        mode: &PlaybackMode,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        return serializer.serialize_str(mode.stored_name());
    }
}

/// A track known by a hash of its path,
/// and a place in it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlaceByHash {
    /// The hash of the track's path below the opened folder,
    /// as hexadecimal digits.
    pub track: String,
    /// Where playback stood.
    pub position_secs: f64,
    /// When that was,
    /// in nanoseconds since 1970.
    pub written_at_nanos: u64,
}

/// Current session shape written to disk.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Session {
    /// The last track and place the player knows,
    /// by a hash of its path below the folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_place: Option<PlaceByHash>,
    /// Opened directory whose scan produces the queue.
    pub source_root: Option<PathBuf>,
    /// Hex-encoded AES-256-GCM sealed relative path of the selected track.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_sealed: Option<String>,
    /// Whether a visit may have written a newer place into a shared record (D171).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub visited_since_the_place: bool,
    /// Resume position in seconds.
    pub position_secs: f64,
    /// Time the saved position and track were written,
    /// when this record came from a new save.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position_written_at_nanos: Option<u64>,
    /// Single selected completion and transport behavior.
    #[serde(with = "playback_mode_wire")]
    pub playback_mode: PlaybackMode,
    /// Track rows template text the user edited,
    /// or None to use the default.
    pub track_rows_template: Option<String>,
    /// Playing track template text the user edited,
    /// or None to use the default.
    pub playing_template: Option<String>,
    /// Auto-play on select (D129,
    /// on since D133).
    pub auto_play_on_select: bool,
    /// Use the light or dark scheme opposite the system setting.
    pub invert_theme: bool,
    /// The four text sizes,
    /// written as four flat keys beginning `text_size_`.
    #[serde(flatten)]
    pub text_sizes: TextSizes,
    /// The whole-MB limit for saved track levels,
    /// or `None` for Automatic.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_limit_mb: Option<usize>,
    /// The app's own volume in whole percent (D194).
    pub app_volume_percent: u8,
}

/// What:
/// Supplies the first-run desktop session values this record starts from.
/// Why:
/// `Session::default()` builds the shared record's defaults through the conversion below,
/// so both apps start with one set of values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultSession(): Session { return fromShared(sharedDefaultSession()); }
/// ```
impl Default for Session {
    /// Returns first-run desktop session values.
    fn default() -> Session {
        return Session {
            last_place: None,
            source_root: None,
            selected_sealed: None,
            visited_since_the_place: false,
            position_secs: stored::DEFAULT_POSITION_SECS,
            position_written_at_nanos: None,
            playback_mode: PlaybackMode::InOrder,
            track_rows_template: None,
            playing_template: None,
            auto_play_on_select: stored::DEFAULT_AUTO_PLAY_ON_SELECT,
            invert_theme: stored::DEFAULT_INVERT_THEME,
            text_sizes: TextSizes::default(),
            memory_limit_mb: stored::AUTOMATIC_MEMORY_LIMIT,
            app_volume_percent: stored::FULL_APP_VOLUME,
        };
    }
}

/// Reads an optional string field,
/// logging a wrong type.
fn optional_string(
    object: &serde_json::Map<String, serde_json::Value>,
    name: &str,
) -> Option<String> {
    match object.get(name) {
        None | Some(serde_json::Value::Null) => return None,
        Some(serde_json::Value::String(text)) => return Some(text.clone()),
        Some(other) => {
            tracing::warn!(
                key = name,
                %other,
                default = "",
                "the saved session field is not text; using the default",
            );
            return None;
        }
    }
}

/// Reads a boolean field,
/// logging a wrong type.
fn boolean_field(
    object: &serde_json::Map<String, serde_json::Value>,
    name: &str,
    default: bool,
) -> bool {
    match object.get(name) {
        None | Some(serde_json::Value::Null) => return default,
        Some(serde_json::Value::Bool(value)) => return *value,
        Some(other) => {
            tracing::warn!(
                key = name,
                %other,
                default,
                "the saved session switch is not true or false; using the default",
            );
            return default;
        }
    }
}

/// Reads a finite number field,
/// logging a wrong type.
fn number_field(
    object: &serde_json::Map<String, serde_json::Value>,
    name: &str,
    default: f64,
) -> f64 {
    match object.get(name) {
        None | Some(serde_json::Value::Null) => return default,
        Some(serde_json::Value::Number(number)) => {
            if let Some(value) = number.as_f64()
                && value.is_finite()
            {
                return value;
            }
            tracing::warn!(
                key = name,
                %number,
                default,
                "the saved session number is not finite; using the default",
            );
            return default;
        }
        Some(other) => {
            tracing::warn!(
                key = name,
                %other,
                default,
                "the saved session field is not a number; using the default",
            );
            return default;
        }
    }
}

/// Reads an optional non-negative whole number field,
/// logging a wrong type.
fn optional_nanos(
    object: &serde_json::Map<String, serde_json::Value>,
    name: &str,
) -> Option<u64> {
    match object.get(name) {
        None | Some(serde_json::Value::Null) => return None,
        Some(serde_json::Value::Number(number)) => {
            if let Some(value) = number.as_u64() {
                return Some(value);
            }
            tracing::warn!(
                key = name,
                %number,
                "the saved session time is not a whole number of nanoseconds; ignoring it",
            );
            return None;
        }
        Some(other) => {
            tracing::warn!(
                key = name,
                %other,
                "the saved session time is not a whole number of nanoseconds; ignoring it",
            );
            return None;
        }
    }
}

/// Reads the last place object,
/// logging a wrong shape.
fn last_place_field(object: &serde_json::Map<String, serde_json::Value>) -> Option<PlaceByHash> {
    let raw = object.get(key::LAST_PLACE)?;
    if raw.is_null() {
        return None;
    }
    let Some(place) = raw.as_object() else {
        tracing::warn!(
            key = key::LAST_PLACE,
            %raw,
            "the saved last place is not an object; ignoring it",
        );
        return None;
    };
    let track: Option<String> = place
        .get("track")
        .and_then(serde_json::Value::as_str)
        .map(str::to_owned);
    let position: Option<f64> = place
        .get("position_secs")
        .and_then(serde_json::Value::as_f64)
        .filter(|stored_value| return stored_value.is_finite());
    let written: Option<u64> = place
        .get("written_at_nanos")
        .and_then(serde_json::Value::as_u64);
    let (Some(track_text), Some(position_secs), Some(written_at_nanos)) =
        (track, position, written)
    else {
        tracing::warn!(
            key = key::LAST_PLACE,
            %raw,
            "the saved last place is incomplete; ignoring it",
        );
        return None;
    };
    return Some(PlaceByHash {
        track: track_text,
        position_secs,
        written_at_nanos,
    });
}

/// Reads a stored playback mode name;
/// an unknown or empty name gives In order.
fn playback_mode_field(object: &serde_json::Map<String, serde_json::Value>) -> PlaybackMode {
    match object.get(key::PLAYBACK_MODE) {
        None | Some(serde_json::Value::Null) => return PlaybackMode::InOrder,
        Some(serde_json::Value::String(name)) => return PlaybackMode::from_stored_name(name),
        Some(other) => {
            tracing::warn!(
                key = key::PLAYBACK_MODE,
                %other,
                "the saved playback mode is not text; using In order",
            );
            return PlaybackMode::InOrder;
        }
    }
}

/// Reads the opened folder path,
/// logging a wrong type.
fn source_root_field(object: &serde_json::Map<String, serde_json::Value>) -> Option<PathBuf> {
    return optional_string(object, key::SOURCE_ROOT).map(PathBuf::from);
}

/// Reads the four text sizes,
/// each falling back to its own default.
fn text_sizes_field(object: &serde_json::Map<String, serde_json::Value>) -> TextSizes {
    let mut sizes: TextSizes = TextSizes::default();
    for element in TextElement::ALL {
        let stored_size: Option<&serde_json::Value> = object.get(element.session_key());
        sizes = sizes.with(element, size_or_default(element, stored_size));
    }
    return sizes;
}

/// Parses a desktop session file,
/// reading each field separately.
///
/// What:
/// a file that is not a JSON object returns the JSON parse error;
/// a present field of the wrong type falls back to its own default and is logged,
/// leaving every other field as the file wrote it.
pub fn parse_json(
    text: &str,
    largest_megabytes: usize,
) -> Result<Session, serde_json::Error> {
    let object: serde_json::Map<String, serde_json::Value> = serde_json::from_str(text)?;
    return Ok(Session {
        last_place: last_place_field(&object),
        source_root: source_root_field(&object),
        selected_sealed: optional_string(&object, key::SELECTED_SEALED),
        visited_since_the_place: boolean_field(&object, key::VISITED_SINCE_THE_PLACE, false),
        position_secs: number_field(&object, key::POSITION_SECS, stored::DEFAULT_POSITION_SECS),
        position_written_at_nanos: optional_nanos(&object, key::POSITION_WRITTEN_AT_NANOS),
        playback_mode: playback_mode_field(&object),
        track_rows_template: optional_string(&object, key::TRACK_ROWS_TEMPLATE),
        playing_template: optional_string(&object, key::PLAYING_TEMPLATE),
        auto_play_on_select: boolean_field(
            &object,
            key::AUTO_PLAY_ON_SELECT,
            stored::DEFAULT_AUTO_PLAY_ON_SELECT,
        ),
        invert_theme: boolean_field(&object, key::INVERT_THEME, stored::DEFAULT_INVERT_THEME),
        text_sizes: text_sizes_field(&object),
        memory_limit_mb: stored::stored_or_automatic(
            object.get(key::MEMORY_LIMIT_MB),
            largest_megabytes,
        ),
        app_volume_percent: stored::stored_or_full(object.get(key::APP_VOLUME_PERCENT)),
    });
}
