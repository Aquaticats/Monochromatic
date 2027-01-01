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

/// Serde writing trait,
/// used to write this value through the shared wire record.
use serde::Serialize;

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
#[derive(Clone, Debug, PartialEq)]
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
#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    /// The last track and place the player knows,
    /// with the track by a hash of its path below the folder and no readable name.
    /// It is what brings the track back when the folder's own record of it never arrived,
    /// as on a slow stick the player was closed on.
    pub last_place: Option<PlaceByHash>,
    /// Opened directory whose scan produces the queue.
    pub source_root: Option<PathBuf>,
    /// Hex-encoded AES-256-GCM sealed relative path of the selected track.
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
    pub visited_since_the_place: bool,
    /// Resume position in seconds.
    pub position_secs: f64,
    /// Time the saved position and track were written in nanoseconds since the Unix epoch,
    /// when this record came from a new save.
    pub position_written_at_nanos: Option<u64>,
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

/// What:
/// Converts one shared desktop saved place into this crate's place record.
/// Why:
/// the shared reader parses the saved place,
/// and the desktop app keeps its own record type beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placeFromShared(place: SharedPlace): PlaceByHash {
///   return { track: place.track, positionSecs: place.positionSecs, writtenAtNanos: place.writtenAtNanos };
/// }
/// ```
fn place_from_shared(place: play_session::desktop::PlaceByHash) -> PlaceByHash {
    return PlaceByHash {
        track: place.track,
        position_secs: place.position_secs,
        written_at_nanos: place.written_at_nanos,
    };
}

/// What:
/// Converts one of this crate's place records into the shared desktop place for saving.
/// Why:
/// `Serialize` writes through the shared record,
/// so the saved field names stay in the shared session crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function placeAsShared(place: PlaceByHash): SharedPlace {
///   return { track: place.track, positionSecs: place.positionSecs, writtenAtNanos: place.writtenAtNanos };
/// }
/// ```
fn place_as_shared(place: &PlaceByHash) -> play_session::desktop::PlaceByHash {
    return play_session::desktop::PlaceByHash {
        track: place.track.clone(),
        position_secs: place.position_secs,
        written_at_nanos: place.written_at_nanos,
    };
}

/// Supplies first-run values for the current session shape.
impl Default for Session {
    /// Returns first-run desktop session values from the shared session crate.
    fn default() -> Session {
        return Session::from(play_session::desktop::Session::default());
    }
}

/// Converts the shared desktop record into this crate's session value.
impl From<play_session::desktop::Session> for Session {
    /// What:
    /// Builds this crate's session value from the shared desktop record.
    /// Why:
    /// the shared reader parses `session.json`,
    /// and the window and engine work with this crate's type.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function from(shared: SharedSession): Session {
    ///   return { ...shared, lastPlace: shared.lastPlace ? placeFromShared(shared.lastPlace) : null };
    /// }
    /// ```
    fn from(shared: play_session::desktop::Session) -> Session {
        return Session {
            last_place: shared.last_place.map(place_from_shared),
            source_root: shared.source_root,
            selected_sealed: shared.selected_sealed,
            visited_since_the_place: shared.visited_since_the_place,
            position_secs: shared.position_secs,
            position_written_at_nanos: shared.position_written_at_nanos,
            playback_mode: shared.playback_mode,
            track_rows_template: shared.track_rows_template,
            playing_template: shared.playing_template,
            auto_play_on_select: shared.auto_play_on_select,
            invert_theme: shared.invert_theme,
            text_sizes: shared.text_sizes,
            memory_limit_mb: shared.memory_limit_mb,
            app_volume_percent: shared.app_volume_percent,
        };
    }
}

/// Converts this crate's session value into the shared desktop record for writing and reading.
impl From<&Session> for play_session::desktop::Session {
    /// What:
    /// Builds the shared desktop record from this crate's session value for saving.
    /// Why:
    /// the shared record owns the saved field names,
    /// so `Serialize` and the desktop reader cannot drift apart.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function from(session: Session): SharedSession {
    ///   return { ...session, lastPlace: session.lastPlace ? placeAsShared(session.lastPlace) : null };
    /// }
    /// ```
    fn from(session: &Session) -> play_session::desktop::Session {
        return play_session::desktop::Session {
            last_place: session.last_place.as_ref().map(place_as_shared),
            source_root: session.source_root.clone(),
            selected_sealed: session.selected_sealed.clone(),
            visited_since_the_place: session.visited_since_the_place,
            position_secs: session.position_secs,
            position_written_at_nanos: session.position_written_at_nanos,
            playback_mode: session.playback_mode,
            track_rows_template: session.track_rows_template.clone(),
            playing_template: session.playing_template.clone(),
            auto_play_on_select: session.auto_play_on_select,
            invert_theme: session.invert_theme,
            text_sizes: session.text_sizes,
            memory_limit_mb: session.memory_limit_mb,
            app_volume_percent: session.app_volume_percent,
        };
    }
}

/// Writes this app's value through the shared wire record so field names live in one crate.
impl Serialize for Session {
    /// What:
    /// Writes this session through the shared wire record's serializer.
    /// Why:
    /// the field names and their omission rules stay in the shared session crate,
    /// so the file reads back under the same names.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// serialize<S>(serializer: S): Result<S.Ok, S.Error> {
    ///   return toSharedSession(this).serialize(serializer);
    /// }
    /// ```
    fn serialize<S>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let shared: play_session::desktop::Session = self.into();
        return shared.serialize(serializer);
    }
}
