//! The record a session file is read and written as.
//!
//! What:
//!  The shapes a session file is read and written as:
//!  the current `Session` record,
//!  the permissive `StoredSession` read shape,
//!  and the first-run values each starts from.
//! Why:
//!  The reading and saving code lives in the sibling file `session.rs`,
//!  so the record shapes and their defaults get a file of their own.
//!  `Session` is re-exported as `session::Session`,
//!  so every caller keeps the path it already names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Session = {
//!   sourceRoot: string | null;
//!   selectedSealed: string | null;
//!   positionSecs: number;
//!   playbackMode: PlaybackMode;
//!   trackRowsTemplate: string | null;
//!   playingTemplate: string | null;
//!   autoPlayOnSelect: boolean;
//!   textSizes: TextSizes;
//! };
//! // The permissive read shape holds every field of Session as optional.
//! type StoredSession = { playbackMode?: string };
//! const firstRunSession = (): Session => ({ positionSecs: 0, /* ... */ });
//! ```

/// Owned filesystem path used for the source root.
use std::path::PathBuf;

/// Serde derives used by current output and the private read input.
use serde::{
    Deserialize,
    Serialize,
};

/// Current four-state playback model.
use crate::command::PlaybackMode;
/// Import the full percentage the app-volume setting starts at.
/// What:
///     `FULL_APP_VOLUME` is the percentage at the right end of the slider.
/// Why:
///     A first-run session and a file without the field both mean full volume.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FULL_APP_VOLUME } from "truepeak-core";
/// ```
use truepeak_core::app_volume::FULL_APP_VOLUME;

/// The four text sizes the Settings page changes.
use crate::text_size::TextSizes;

/// A track known by a hash of its path,
/// and a place in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlaceByHash = { track: string; positionSecs: number; writtenAtNanos: number };
/// ```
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

/// Written text for the shared playback mode.
/// What:
/// `playback_mode_wire` serializes `PlaybackMode` as its stored name.
/// Why:
/// the stored strings live in the shared crate,
/// so the desktop session writes them without deriving serde on the shared enum;
/// reading goes through `PlaybackMode::from_stored_name` in `session.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const playbackModeWire = { serialize: (m) => m.storedName };
/// ```
mod playback_mode_wire {
    /// Import the writing side of serde.
    /// What:
    ///     `serde` turns Rust values into text or bytes and back,
    ///     and leaves the format to another library,
    ///     here the one for JSON.
    ///     `Serializer` is the interface such a format fills in:
    ///     it has one method for each kind of value,
    ///     such as `serialize_str`.
    /// Why:
    ///     The function of this module receives the format as a parameter
    ///     and hands it the stored name of the mode,
    ///     so it has to name the interface.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in, so there is nothing to import: JSON.stringify calls a value's own toJSON().
    /// const session = { toJSON: () => ({ playbackMode: mode.storedName }) };
    /// ```
    use serde::Serializer;

    /// Import the shared playback mode.
    use crate::command::PlaybackMode;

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

/// Current session shape written to disk.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Session {
    /// The last track and place the player knows,
    /// with the track by a hash of its path below the folder and no readable name.
    /// It is what brings the track back when the folder's own record of it never arrived,
    /// as on a slow stick the player was closed on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_place: Option<PlaceByHash>,
    /// Opened directory whose scan produces the queue.
    pub source_root: Option<PathBuf>,
    /// Hex-encoded AES-256-GCM sealed relative path of the selected track.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_sealed: Option<String>,
    /// What:
    ///     `bool` is true or false.
    /// Why:
    ///     A visit (D171) to a folder inside the chosen one,
    ///     or holding it,
    ///     may write a newer place into the music folder's record that the chosen folder reads too.
    ///     While this is set,
    ///     the next opening of the chosen folder takes the place saved here over that record.
    ///     The next place saved here clears it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// visitedSinceThePlace?: boolean;
    /// ```
    // `std::ops::Not::not` is `!value` as a function: the key is left out of the file while it is false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub visited_since_the_place: bool,
    /// Resume position in seconds.
    pub position_secs: f64,
    /// Time the saved position and track were written in nanoseconds since the Unix epoch,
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
    /// Auto-play on select (D129):
    /// whether selecting a track also starts it.
    /// On when the file has no such field.
    pub auto_play_on_select: bool,
    /// Use the light or dark scheme opposite the system setting.
    pub invert_theme: bool,
    /// Text size setting:
    /// one pixel size for each of four texts,
    /// written as four flat keys beginning `text_size_`.
    /// The defaults are the sizes the app drew before the setting existed.
    #[serde(flatten)]
    pub text_sizes: TextSizes,
    /// What:
    /// `memory_limit_mb` is the whole-MB limit for saved track levels,
    /// or `None` for Automatic.
    /// Why:
    /// D144 stores a chosen size in the session file beside the other settings;
    /// Automatic writes no field so an old file loads unchanged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// memoryLimitMb?: number;
    /// ```
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory_limit_mb: Option<usize>,
    /// What:
    /// `app_volume_percent: u8` is the app's own volume in whole percent (D194).
    /// Why:
    /// the desktop keeps it on this device beside the memory limit,
    /// so the first sound after a start already has the kept volume.
    /// `u8` (siblings `u16` and `u32`) holds every percentage from 0 to 100.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// appVolumePercent: number;
    /// ```
    pub app_volume_percent: u8,
}

/// Private permissive input shape.
#[derive(Debug, Deserialize)]
#[serde(default)]
pub(super) struct StoredSession {
    /// As in `Session`.
    pub(super) last_place: Option<PlaceByHash>,
    /// Current source root.
    pub(super) source_root: Option<PathBuf>,
    /// Hex-encoded sealed selected track relative path.
    pub(super) selected_sealed: Option<String>,
    /// Whether a visit may have written a newer place than this one into a shared record.
    pub(super) visited_since_the_place: bool,
    /// Current resume position.
    pub(super) position_secs: f64,
    /// Time the position was written,
    /// when the record carries one.
    pub(super) position_written_at_nanos: Option<u64>,
    /// Current wire text when it is a string.
    pub(super) playback_mode: Option<String>,
    /// Track rows template text,
    /// when the user edited it.
    pub(super) track_rows_template: Option<String>,
    /// Playing track template text,
    /// when the user edited it.
    pub(super) playing_template: Option<String>,
    /// Auto-play on select,
    /// when a newer build saved it.
    pub(super) auto_play_on_select: bool,
    /// Use of the scheme opposite the system setting,
    /// when a newer build saved it.
    pub(super) invert_theme: bool,
    /// Stored text size of each element in the order of `TextElement::ALL`,
    /// `None` where the key is absent.
    /// Kept as raw JSON and filled by `parse_stored`,
    /// not by serde,
    /// so one corrupt value falls back to its own default and never fails the whole file,
    /// and an explicit null is told apart from a missing key.
    #[serde(skip)]
    pub(super) text_sizes: [Option<serde_json::Value>; 4],
    /// Stored memory limit in whole MB as raw JSON,
    /// `None` where the key is absent.
    /// Kept out of serde so one corrupt value becomes Automatic without failing the whole file.
    #[serde(skip)]
    pub(super) memory_limit: Option<serde_json::Value>,
    /// Stored app volume percentage as raw JSON,
    /// `None` where the key is absent.
    /// Kept out of serde so one corrupt value becomes full volume without failing the whole file.
    #[serde(skip)]
    pub(super) app_volume: Option<serde_json::Value>,
}

/// Supplies defaults for missing fields in the permissive input shape.
impl Default for StoredSession {
    /// Returns missing-field defaults.
    fn default() -> StoredSession {
        return StoredSession {
            last_place: None,
            source_root: None,
            selected_sealed: None,
            visited_since_the_place: false,
            position_secs: 0.0,
            position_written_at_nanos: None,
            playback_mode: None,
            track_rows_template: None,
            playing_template: None,
            auto_play_on_select: true,
            invert_theme: false,
            text_sizes: [None, None, None, None],
            memory_limit: None,
            app_volume: None,
        };
    }
}

/// Supplies first-run values for the current session shape.
impl Default for Session {
    /// Returns first-run desktop session values.
    fn default() -> Session {
        return Session {
            last_place: None,
            source_root: None,
            selected_sealed: None,
            visited_since_the_place: false,
            position_secs: 0.0,
            position_written_at_nanos: None,
            playback_mode: PlaybackMode::InOrder,
            track_rows_template: None,
            playing_template: None,
            auto_play_on_select: true,
            invert_theme: false,
            text_sizes: TextSizes::default(),
            memory_limit_mb: None,
            app_volume_percent: FULL_APP_VOLUME,
        };
    }
}
