//! The words an app and this crate exchange.

/// Imports the type of a length of time.
/// What:
///     `Duration` is the standard library's length of time,
/// never negative,
/// counted in seconds and nanoseconds.
/// Why:
///     A position and a track's length are such spans;
/// a bare number would leave the unit to guesswork.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a `number` of milliseconds.
/// ```
use std::time::Duration;

/// What:
///     `struct` is a record type.
///     `#[derive(Clone, Debug)]` writes two abilities for it:
///     `Clone` makes a second copy on request and `Debug` prints it in logs.
///     `String` is owned text (its sibling `&str` only borrows someone else's).
///     `Option<u64>` is "a 64 bit whole number that is never negative,
///     or nothing".
/// Why:
///     The app says once who it is,
///     in the words each system asks for.
///     `String`,
///     because the thread keeps the record after the caller has gone on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Identity = { appName: string; appId: string; desktopEntry: string; windowsAppUserModelId: string; windowsWindowHandle?: number };
/// ```
#[derive(Clone, Debug)]
pub struct Identity {
    /// The name a person reads in the controls.
    pub app_name: String,
    /// The app's id,
    /// part of its name on the Linux session bus:
    /// letters,
    /// digits,
    /// `_`,
    /// `-`,
    /// parts joined by dots,
    /// no part starting with a digit.
    pub app_id: String,
    /// Linux:
    /// the desktop file's name without `.desktop`,
    /// by which a panel finds the icon.
    pub desktop_entry: String,
    /// Windows:
    /// the AppUserModelID.
    pub windows_app_user_model_id: String,
    /// Windows:
    /// the handle of the app's window,
    /// without which Windows has no controls to give.
    /// Ignored elsewhere.
    pub windows_window_handle: Option<u64>,
}

/// What:
///     `PartialEq, Eq` adds `==`,
///     comparing field by field.
/// Why:
///     What the app plays at this moment.
///     Tests and the publication rules compare it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NowPlaying = { trackNumber: number; title: string; artistLine: string; duration?: number; position: number; playing: boolean };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NowPlaying {
    /// A number the app raises each time another track is on,
    /// also one with the same title.
    pub track_number: u64,
    /// The track's title.
    pub title: String,
    /// The line under the title;
    /// empty for none.
    pub artist_line: String,
    /// The track's length,
    /// when known.
    /// Without it nothing can be sought.
    pub duration: Option<Duration>,
    /// How far into the track playback is.
    pub position: Duration,
    /// Whether the position is moving.
    pub playing: bool,
}

/// What:
///     `enum` is a type that is exactly one of the listed cases;
///     `SeekTo(Duration)` carries a value with its case.
///     `Copy` lets a value be duplicated by plain assignment,
///     as a `number` is.
/// Why:
///     What the person asked for at a media key or in the system's controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Request = 'play' | 'pause' | 'playPause' | 'stop' | 'next' | 'previous' | { seekTo: number } | 'raise' | 'quit';
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    /// Start or go on.
    Play,
    /// Pause.
    Pause,
    /// Play when paused,
    /// pause when playing.
    PlayPause,
    /// Stop.
    Stop,
    /// The next track.
    Next,
    /// The previous track.
    Previous,
    /// Move to this position in the track.
    SeekTo(
        /// The position,
        /// from the start of the track.
        Duration,
    ),
    /// Bring the app's window to the front.
    Raise,
    /// End the app.
    Quit,
}
