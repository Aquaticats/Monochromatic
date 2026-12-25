//! The record a session file is read and written as.
//!
//! What:
//!  The shapes a session file is read and written as:
//!  the current `Session` record,
//!  the permissive `StoredSession` read shape that also recognizes the former `shuffle` and `repeat_track` fields,
//!  and the first-run values each starts from.
//! Why:
//!  The reading,
//!  migrating and saving code lives in the sibling file `session.rs`,
//!  so the record shapes and their defaults get a file of their own.
//!  `Session` is re-exported as `session::Session`,
//!  so every caller keeps the path it already names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Session = {
//!   sourceRoot: string | null;
//!   selected: string | null;
//!   positionSecs: number;
//!   volume: number;
//!   playbackMode: PlaybackMode;
//!   trackRowsTemplate: string | null;
//!   playingTemplate: string | null;
//!   autoPlayOnSelect: boolean;
//!   textSizes: TextSizes;
//! };
//! // The permissive read shape holds every field of Session as optional, plus the former
//! // `shuffle` and `repeat_track` keys the migration still reads.
//! type StoredSession = { playbackMode?: string; shuffle?: string; repeatTrack?: boolean };
//! const firstRunSession = (): Session => ({ positionSecs: 0, volume: 1, /* ... */ });
//! ```

/// Owned filesystem path used for the source root and selected track.
use std::path::PathBuf;

/// Serde derives used by current output and the private migration input.
use serde::{
    Deserialize,
    Serialize,
};

/// Current four-state playback model.
use crate::command::PlaybackMode;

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
    /// Selected track path,
    ///  or no selection (legacy plaintext reads only;
    ///  new saves seal into `selected_sealed`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selected: Option<PathBuf>,
    /// Hex-encoded AES-256-GCM sealed relative path of the selected track.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_sealed: Option<String>,
    /// What:
    ///     `bool` is true or false.
    /// Why:
    ///     A visit (D171) to a folder inside the chosen one,
    ///     or holding it,
    ///     may write a newer place into the
    ///     music folder's record that the chosen folder reads too.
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
    /// Output gain from zero to one.
    pub volume: f32,
    /// Single selected completion and transport behavior.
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
}

/// Private permissive input shape that recognizes current and former fields.
#[derive(Debug, Deserialize)]
#[serde(default)]
pub(super) struct StoredSession {
    /// As in `Session`.
    pub(super) last_place: Option<PlaceByHash>,
    /// Current source root.
    pub(super) source_root: Option<PathBuf>,
    /// Current selected track (legacy plaintext).
    pub(super) selected: Option<PathBuf>,
    /// Hex-encoded sealed selected track relative path.
    pub(super) selected_sealed: Option<String>,
    /// Whether a visit may have written a newer place than this one into a shared record.
    pub(super) visited_since_the_place: bool,
    /// Current resume position.
    pub(super) position_secs: f64,
    /// Time the position was written,
    /// when the record carries one.
    pub(super) position_written_at_nanos: Option<u64>,
    /// Current output gain.
    pub(super) volume: f32,
    /// Current wire text when it is a string.
    pub(super) playback_mode: Option<String>,
    /// Former shuffle enum text,
    ///  used only when `playback_mode` is absent.
    pub(super) shuffle: Option<String>,
    /// Former independent repeat flag,
    ///  including whether the key was present.
    pub(super) repeat_track: Option<bool>,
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
}

/// Supplies defaults for missing fields in the permissive input shape.
impl Default for StoredSession {
    /// Returns missing-field defaults for current and former JSON shapes.
    fn default() -> StoredSession {
        return StoredSession {
            last_place: None,
            source_root: None,
            selected: None,
            selected_sealed: None,
            visited_since_the_place: false,
            position_secs: 0.0,
            position_written_at_nanos: None,
            volume: 1.0,
            playback_mode: None,
            shuffle: None,
            repeat_track: None,
            track_rows_template: None,
            playing_template: None,
            auto_play_on_select: true,
            invert_theme: false,
            text_sizes: [None, None, None, None],
            memory_limit: None,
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
            selected: None,
            selected_sealed: None,
            visited_since_the_place: false,
            position_secs: 0.0,
            position_written_at_nanos: None,
            volume: 1.0,
            playback_mode: PlaybackMode::InOrder,
            track_rows_template: None,
            playing_template: None,
            auto_play_on_select: true,
            invert_theme: false,
            text_sizes: TextSizes::default(),
            memory_limit_mb: None,
        };
    }
}
