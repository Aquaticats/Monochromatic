//! Messages that cross the boundary between the UI thread and the engine thread.
//!  `Command` flows UI -> engine;
//!  `Update` flows engine -> UI.

/// What:
///      `use std::path::PathBuf;` pulls the `PathBuf` type into scope.
///  `PathBuf` is an OWNED,
///  growable filesystem path (heap-allocated).
///  Sibling the reader might expect:
///  `&Path`,
///  a BORROWED path slice that does not own its bytes (like `&str` is to `String`).
/// Why:
///       Commands carry file paths the user opened;
///  the engine keeps them after the UI call returns,
///  so they must be owned,
///  not borrowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PathBuf = string; // a filesystem path
/// ```
use std::path::PathBuf;

/// Imports the report that a background sweep sends to the engine.
use crate::sweep_report::SweepReport;
/// Imports the measure that an update carries for one track.
use crate::track_measure::TrackMeasure;
/// Imports the shared keystore notice event type the peak-cache actor reports to the window.
/// What:
///     `KeystoreNoticeEvent` is `truepeak_core`'s description of one keystore or folder fact.
/// Why:
///     one update variant carries every such event to the UI thread unmodified.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KeystoreNoticeEvent } from "truepeak-core";
/// ```
use truepeak_core::KeystoreNoticeEvent;

/// What:
///      `use serde::{Deserialize, Serialize};` imports two DERIVE MACROS.
///  A derive macro auto-generates code for a type when you write `#[derive(...)]` above it.
///  `Serialize` generates "turn this into JSON",
///           `Deserialize` generates "build this from JSON".
/// Why:
///       `PlaybackMode` is saved to the session file on disk,
///  so it needs both directions of conversion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Serializable } from "some-json-lib";
/// ```
use serde::{
    Deserialize,
    Serialize,
};

// What:     `#[derive(...)]` is an ATTRIBUTE that runs the listed macros to
//           auto-implement behaviour for the enum below:
//           - `Clone` / `Copy`: makes the value duplicable. `Copy` means it is cheap
//             enough to duplicate implicitly on assignment (like a number), not
//             moved. Sibling: a type WITHOUT `Copy` is "moved" (the old binding
//             becomes unusable).
//           - `Debug`: enables `{:?}` formatting for logging.
//           - `PartialEq` / `Eq`: enables `==` comparison.
//           - `Serialize` / `Deserialize`: JSON conversion (see import above).
//           - `Default`: a zero-arg constructor reading the `#[default]` marker below.
// Why:      We compare playback modes with `==`, copy them around freely, log them,
//           and persist them; each derive unlocks one of those. `Default` is added
//           here (instead of a hand-written `impl Default`) and reads the `#[default]`
//           marker on the `Off` variant; clippy flags a manual `impl` that just
//           returns one variant.
//
// In TS you'd write (pseudocode):
// ```ts
// // nothing — the union below just works with ===, JSON, console.log
// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
/// What:
///      `pub enum PlaybackMode` declares four fieldless variants and derives stable snake-case JSON conversion.
/// Why:
///       One value controls completion,
///  ordering,
///  scope,
///  UI selection,
///  and saved state,
///  replacing independent shuffle and repeat fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlaybackMode = "repeat" | "in_order" | "shuffle_page" | "shuffle_all";
/// ```
pub enum PlaybackMode {
    /// Replays the current track after natural completion.
    Repeat,
    /// Plays the displayed page in order and wraps within it.
    #[default]
    InOrder,
    /// Shuffles the displayed page without replacement in repeated cycles.
    ShufflePage,
    /// Shuffles the complete library without replacement in repeated cycles.
    ShuffleAll,
}

/// What:
///      `pub enum Command { ... }` declares the public set of actions the UI can ask the engine to perform.
///  Several variants carry data in parentheses (a tuple variant),
///  e.g. `Seek(f64)`.
/// Why:
///       A single message type lets the UI talk to the engine over one channel;
///           the engine matches on the variant to decide what to do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Command =
///   | { kind: "openRoot"; root: string; select: string | null; play: boolean }
///   | { kind: "togglePlay" } | { kind: "play" } | { kind: "pause" }
///   | { kind: "next" } | { kind: "prev" }
///   | { kind: "selectIndex"; index: number }
///   | { kind: "seek"; secs: number }
///   | { kind: "setPlaybackMode"; mode: PlaybackMode }
///   | { kind: "setPageScope"; indices: number[] }
///   | { kind: "setVisibleTracks"; indices: number[] }
///   | { kind: "quit" };
/// ```
pub enum Command {
    /// What:
    ///      `OpenRoot { root: PathBuf, select: Option<PathBuf>, play: bool }` is a STRUCT variant:
    ///  set the Source Root to `root`,
    ///  scan it recursively to build the queue,
    ///  optionally preselect `select` (the file a single-file launch named),
    ///  then either start playing (`play: true`) or load PAUSED
    ///           (`play: false`).
    /// Why:
    ///       Exactly one directory Source Root identifies what is loaded.
    ///  Only a command-line launch with `--start-playing` sets `play: true`;
    ///  the folder picker and the music-directory auto-load pass `false` (load paused) so
    ///           the app never blasts audio just from being opened.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "openRoot"; root: string; select: string | null; play: boolean }
    /// ```
    OpenRoot {
        /// What:
        ///      `root: PathBuf` the directory to scan into the queue (owned path).
        /// Why:
        ///       The Source Root whose scan IS the queue.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// root: string;
        /// ```
        root: PathBuf,
        /// What:
        ///      `select: Option<PathBuf>` a track to preselect (`Some`),
        ///  or `None` to open with nothing selected.
        /// Why:
        ///       A single-file launch names its parent as the root and preselects the file;
        ///  a folder open selects nothing.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// select: string | null;
        /// ```
        select: Option<PathBuf>,
        /// What:
        ///      `play: bool` whether to start playing once loaded.
        /// Why:
        ///       Set only by a `--start-playing` command-line launch;
        ///  the folder picker and auto-load pass `false` (load paused).
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// play: boolean;
        /// ```
        play: bool,
    },
    /// What:
    ///      `TogglePlay` a fieldless variant.
    /// Why:
    ///       Flip between playing and paused.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "togglePlay" }
    /// ```
    TogglePlay,
    /// What:
    ///      `Play` a fieldless variant.
    /// Why:
    ///       Resume playback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "play" }
    /// ```
    Play,
    /// What:
    ///      `Pause` a fieldless variant.
    /// Why:
    ///       Pause playback (keep position).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "pause" }
    /// ```
    Pause,
    /// What:
    ///      `Next` a fieldless variant.
    /// Why:
    ///       Skip to the next track.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "next" }
    /// ```
    Next,
    /// What:
    ///      `Prev` a fieldless variant.
    /// Why:
    ///       Skip to the previous track.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "prev" }
    /// ```
    Prev,
    /// What:
    ///      `SelectIndex(usize)` a tuple variant carrying a queue position.
    ///  It makes the track at this position current and loads it PAUSED (it does not start playback).
    ///  A single click on an unselected row sends this;
    ///  a second click on the now-current row sends `TogglePlay` to start it,
    ///  so "select then play" needs no double-click detection.
    ///  `usize` is the pointer-sized unsigned index (siblings:
    ///  `u32`,
    ///  `u64`).
    /// Why:
    ///       Selecting and playing are distinct user intents:
    ///  a click highlights and loads a track (pausing whatever was playing),
    ///  and only a click on the already-selected row begins playback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "selectIndex"; index: number }
    /// ```
    SelectIndex(
        // The number counts in the engine's own list; the window sends `PressRow`, which names the song.
        /// What:
        ///      Unnamed field `.0` of the `SelectIndex` variant:
        ///  a queue position as `usize`,
        ///  the pointer-sized unsigned integer Rust uses for indices (siblings the reader might expect:
        ///  `u32`,
        ///           `u64`,
        ///  `i32`,
        ///  `i64`).
        /// Why:
        ///       `usize` (not `u32`/`u64`/`i64`) because the engine uses this to index into the queue `Vec`,
        ///  and every std indexing API wants `usize`;
        ///  another width would force a cast at the use site.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // the `index: number` payload of { kind: "selectIndex" }
        /// ```
        usize,
    ),
    /// What:
    ///      `Seek(f64)` carries a target time in SECONDS as an `f64`.
    ///  Siblings:
    ///           `f32`,
    ///  `u64` frames,
    ///  `Duration`.
    /// Why:
    ///       Same seconds-as-f64 unit as `Position`/`duration`;
    ///  the engine converts these seconds back into an exact frame offset for the decoder.
    ///  Not `f32` (too coarse for long tracks),
    ///  not `u64` frames (UI does not know the per-track rate),
    ///  not `Duration` (awkward fractional value from a slider drag).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "seek"; secs: number }
    /// ```
    Seek(
        /// What:
        ///      Unnamed field `.0` of the `Seek` variant:
        ///  a target time in SECONDS as an `f64` (64-bit IEEE double).
        ///  Siblings the reader might expect:
        ///  `f32` (32-bit float),
        ///  `u64` (a frame/sample count),
        ///  or `std::time::Duration`.
        /// Why:
        ///       `f64` (not `f32`/`u64`/`Duration`) keeps the same
        ///           seconds-as-f64 unit as `Position`/`duration` so the engine can
        ///           convert it back to an exact frame offset;
        ///  `f32` is too coarse
        ///           for long tracks,
        ///  `u64` frames need a rate the UI does not know,
        ///           and `Duration` is awkward for a fractional slider drag.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // the `secs: number` payload of { kind: "seek" }
        /// ```
        f64,
    ),
    /// What:
    ///      `SetPlaybackMode(PlaybackMode)` a tuple variant carrying the chosen mode.
    /// Why:
    ///       Set the playback mode:
    /// `Repeat`,
    /// `InOrder`,
    /// `ShufflePage` or `ShuffleAll`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "setPlaybackMode"; mode: PlaybackMode }
    /// ```
    SetPlaybackMode(
        /// Selected completion and transport behavior.
        PlaybackMode,
    ),
    /// What:
    /// `PressRow` is a press on a shown track row:
    /// the song the row showed,
    /// where it showed it,
    /// and what the press asks of it.
    /// Why:
    /// the window shows the engine's list only once it has applied it,
    /// so a row number alone can name another song by the time the engine reads it.
    /// The path says which song was aimed at;
    /// a song that is gone is answered with nothing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "pressRow"; row: number; path: string; activation: RowActivation }
    /// ```
    PressRow {
        /// Row the song was shown at,
        /// tried first so an unchanged list is not searched.
        row: usize,
        /// The song the row showed.
        path: PathBuf,
        /// Whether the press selects it,
        /// starts it or toggles it.
        activation: crate::row_activation::RowActivation,
    },
    /// Shows the folder page of this identity to the transport without moving audio.
    /// An identity means the same page in every list,
    /// which a row number does not.
    SelectPage(
        /// Page identity as `page_index` formats it.
        String,
    ),
    /// Updates the displayed page's load-order indices without moving audio.
    /// The indices count in the engine's own list;
    /// the window sends `SelectPage`.
    SetPageScope(
        /// Owned page indices computed by the UI from its displayed pagination.
        Vec<usize>,
    ),
    /// What:
    ///     `SetVisibleTracks(Vec<usize>)` carries the queue indices of the track rows currently built on screen.
    /// Why:
    ///     A page wider than one cache read looks up only its on-screen rows and stops there;
    ///     the UI reports the built visible row window as the pane scrolls or the page changes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "setVisibleTracks"; indices: number[] }
    /// ```
    SetVisibleTracks(
        /// Queue indices of the visible track rows,
        /// in screen order.
        Vec<usize>,
    ),
    /// What:
    ///      `Restore { ... }` is a STRUCT variant carrying a saved session to reinstate at launch:
    ///  the Source Root to scan,
    ///  the optional Selected Track to re-select,
    ///  the position,
    ///  and the playback mode setting.
    ///  The engine scans the root,
    ///  re-selects the track if the scan still contains it,
    ///           and loads it PAUSED at the saved position.
    /// Why:
    ///       Sent once on startup to resume where the user left off,
    ///  without coupling this enum to the persistence `Session` type.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "restore"; root: string; selected: string | null; position: number;
    ///   playbackMode: PlaybackMode }
    /// ```
    Restore {
        /// What:
        ///      `root: PathBuf` the saved Source Root to re-scan into the queue.
        /// Why:
        ///       The queue is re-derived from disk,
        ///  not from a saved track list.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// root: string;
        /// ```
        root: PathBuf,
        /// What:
        ///      `selected: Option<PathBuf>` an optional track path to restore,
        ///  or `None`.
        ///           `Option<T>` is `Some(value)` or `None` (Rust's no-`null` "maybe").
        /// Why:
        ///       Re-select this track if the fresh scan still contains it;
        ///  otherwise the selection is cleared.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// selected: string | null;
        /// ```
        selected: Option<PathBuf>,
        /// What:
        ///      `position: f64` saved playback position in seconds (same seconds-as-f64 unit as `Seek`/`Position`).
        /// Why:
        ///       Resume mid-track.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// position: number;
        /// ```
        position: f64,
        /// Single saved completion and transport behavior.
        playback_mode: PlaybackMode,
    },
    /// What:
    ///      `RestoredFromTrash { trashed, restored }` says Undo put a file back,
    ///      naming the path it had in the trash and the path the file now has.
    /// Why:
    ///      The controller remembers where a chosen song stopped when it left,
    ///      and chooses the restored song again at that second,
    ///      paused (D209);
    ///      the restored path lets a platform that puts the file back under another name choose the new row.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "restoredFromTrash"; trashed: string; restored: string }
    /// ```
    RestoredFromTrash {
        /// The path the file had before it was moved to the trash.
        trashed: PathBuf,
        /// The path where Undo put the file back.
        restored: PathBuf,
    },
    /// What:
    ///      `Rescan` a fieldless variant.
    /// Why:
    ///       Re-scan the current Source Root and reconcile the queue with disk:
    ///  added files appear,
    ///  removed files drop,
    ///  and the Selected Track is preserved by path (or,
    ///  if its file left the root while playing,
    ///  playback stops and the selection clears).
    ///  Sent by the file watcher when it lost events (an overflow of the kernel queue,
    /// an error) and once after each registration of the watch;
    ///  a change that names its paths arrives as `SourceChanged` instead (D113).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "rescan" }
    /// ```
    Rescan,
    /// What:
    ///      `SourceChanged(Change)` the file watcher names what changed under the Source Root.
    /// Why:
    ///       D113:
    /// a refresh looks only at the named paths (and the folders among them),
    /// so one replaced file costs a few lookups at a million tracks.
    /// `Rescan` is the case where the watcher lost events.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "sourceChanged"; change: Change }
    /// ```
    SourceChanged(
        /// The paths the debounced events named.
        monochromatic_debounced_folder_watch::Change,
    ),
    /// What:
    ///      `RestoreWhenThere { ... }` the saved folder and place of a normal start.
    /// Why:
    ///       The engine looks for the folder on a thread of its own,
    ///  says so while it is not there,
    ///  and restores it when it is,
    ///  so neither the window nor a command waits for the drive.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "restoreWhenThere"; root: string; position: number; playbackMode: PlaybackMode }
    /// ```
    RestoreWhenThere {
        /// The saved folder.
        root: std::path::PathBuf,
        /// Saved position in seconds.
        position: f64,
        /// Saved playback mode.
        playback_mode: PlaybackMode,
    },
    /// What:
    ///      `RestoreDefault { ... }` the start of a player that never had a folder.
    ///  `find` is a function that gives the system's music folder.
    /// Why:
    ///       Finding it asks the drive,
    ///  so the engine calls it on the looking thread.
    ///  When it finds none the window offers to open one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "restoreDefault"; find: () => string | undefined; playbackMode: PlaybackMode }
    /// ```
    RestoreDefault {
        /// Gives the system's music folder.
        find: fn() -> Option<std::path::PathBuf>,
        /// Saved playback mode.
        playback_mode: PlaybackMode,
    },
    /// What:
    ///      `OpenNamed { ... }` the folders and songs named from outside,
    ///      on the command line.
    /// Why:
    ///       Telling a folder from a file asks the drive.
    ///  The saved settings come with it,
    ///  as with a restore:
    ///  without them a quit would save the player's defaults over them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "openNamed"; paths: string[]; startPlaying: boolean; autoPlay: boolean; playbackMode: PlaybackMode }
    /// ```
    OpenNamed {
        /// What was named,
        /// in the order it was named.
        paths: Vec<std::path::PathBuf>,
        /// Whether `--start-playing` was given,
        /// which plays in any case.
        start_playing: bool,
        /// The `Auto-play on select` setting,
        /// which decides whether the selected song plays.
        auto_play: bool,
        /// Saved playback mode.
        playback_mode: PlaybackMode,
    },
    /// What:
    ///      `OpenNamedWithSavedSettings { ... }` the songs a later start handed to the running player.
    /// Why:
    ///       On macOS the open arrives on the window's thread,
    ///  so the engine reads the running player's saved settings itself instead of the callback reading the session file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "openNamedWithSavedSettings"; paths: string[]; startPlaying: boolean }
    /// ```
    OpenNamedWithSavedSettings {
        /// What was named,
        /// in the order it was named.
        paths: Vec<std::path::PathBuf>,
        /// Whether the later start asked to play the opened folder at once.
        start_playing: bool,
    },
    /// What:
    ///      `Quit` a fieldless variant.
    /// Why:
    ///       Shut the engine thread down.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "quit" }
    /// ```
    Quit,
    /// What:
    /// `WindowLostFront` says the window stopped being the front window.
    /// Why:
    /// the last track and position are written when the app loses the front.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "windowLostFront" }
    /// ```
    WindowLostFront,
    /// What:
    /// `WindowCameFront` says the window took the front again.
    /// Why:
    /// when the system refused the folder's watch,
    /// the player can notice changes made meanwhile
    /// only by looking at the folder again,
    /// at most once per floor.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "windowCameFront" }
    /// ```
    WindowCameFront,
    /// What:
    ///      `SweepReport(SweepReport)` carries one report from a background sweep or re-analysis.
    /// Why:
    ///       Sweep threads cannot reach the update callback,
    /// so they send their reports through the command channel.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "sweepReport"; report: SweepReport }
    /// ```
    SweepReport(
        /// The report from the sweep thread.
        SweepReport,
    ),
    /// What:
    ///      `RetryKeystoreUnlock` asks the peak-cache actor to try the keystore again after a prompt.
    /// Why:
    ///       the system prompt runs off both the window and the engine threads,
    /// and the actor owns the unlocked library,
    /// so the window asks the engine to pass the retry to the actor.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "retryKeystoreUnlock" }
    /// ```
    RetryKeystoreUnlock,
    /// What:
    ///      `WatchFileDetails(Option<PathBuf>)` names the file whose playback level File details shows,
    /// or clears it when the dialog closes.
    /// Why:
    ///       the level comes from the same true-peak decision playback uses,
    /// and the controller owns that decision.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "watchFileDetails"; path: string | null }
    /// ```
    WatchFileDetails(
        /// The inspected path,
        /// or `None` when no dialog watches one.
        Option<PathBuf>,
    ),
}

/// What:
///      `pub enum Update { ... }` declares the messages the engine pushes back to
///           the UI so the on-screen state stays in sync.
///  `NowPlaying { ... }` is a STRUCT variant:
///  it names its fields instead of using positional tuple slots.
/// Why:
///       The engine owns the real playback state;
///  the UI only mirrors it,
///  and these updates are how the mirror is refreshed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Update =
///   | { kind: "queue"; names: string[] }
///   | { kind: "nowPlaying"; index: number | null; name: string; duration: number }
///   | { kind: "position"; secs: number }
///   | { kind: "playing"; on: boolean }
///   | { kind: "playbackMode"; mode: PlaybackMode };
/// ```
pub enum Update {
    /// What:
    ///      `Queue(Vec<String>)` a tuple variant carrying the full queue as display paths,
    ///  each relative to the queue's common root (e.g.
    ///           `Artist/Album/01.flac`,
    ///  or a bare filename for a single-folder queue).
    /// Why:
    ///       The UI rebuilds its list from this whenever the queue changes.
    ///       The names and the pages of them arrive made (`src/queue_names.rs`),
    ///  so the window goes through none of the list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "queue"; names: string[] }
    /// ```
    Queue(
        /// What:
        ///      Unnamed field `.0` of the `Queue` variant:
        ///  the full queue as a `Vec<String>`,
        ///  an OWNED,
        ///  growable array of OWNED strings.
        ///  Each entry is a display path relative to the queue's common root
        ///           (e.g. `Artist/Album/01.flac`,
        ///  or a bare filename for a single-folder queue).
        ///  Siblings the reader might expect:
        ///           `&[String]` (a borrowed slice) or `[String; N]` (a fixed-size array);
        ///  for the elements,
        ///  `&str` (a borrowed view).
        /// Why:
        ///       `Vec<String>` (not `&[String]`/`[String; N]`,
        ///  elements not `&str`) because the queue length is unknown at compile time and
        ///           this message is sent across the thread boundary,
        ///  so the UI keeps the strings past the call;
        ///  borrowed views would dangle.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // the `names: string[]` payload of { kind: "queue" }
        /// ```
        crate::queue_names::QueueNames,
    ),
    /// What:
    ///      `Library(Arc<Vec<PathBuf>>)` carries the queue's absolute file paths in queue order,
    ///  one per `Queue` name at the same position.
    /// Why:
    ///       Display names are relative to the queue's common root and cannot be joined back into file paths,
    ///  so the UI needs the real paths for the track menu actions.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "library"; paths: string[] }
    /// ```
    Library(
        /// What:
        ///      Unnamed field `.0` of the `Library` variant:
        /// the absolute paths in queue order.
        std::sync::Arc<Vec<PathBuf>>,
    ),
    /// What:
    ///      `NowPlaying { index, name, duration }` a STRUCT variant:
    ///  the current track changed.
    ///  `index` is its position in the queue,
    ///  or `None` when nothing is loaded.
    /// Why:
    ///       Refresh the now-playing label,
    ///  row highlight,
    ///  and seek-bar maximum.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "nowPlaying"; index: number | null; name: string; duration: number }
    /// ```
    NowPlaying {
        /// What:
        ///      `index: Option<usize>` the "maybe a number" type.
        ///  `Option<T>` has two variants:
        ///  `Some(value)` or `None`.
        ///  `usize` is the pointer-sized unsigned integer used for indices (siblings:
        ///  `u32`,
        ///           `u64`).
        /// Why:
        ///       There may be no current track (empty queue),
        ///  so the index is optional.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// index: number | null;
        /// ```
        index: Option<usize>,
        /// What:
        ///      `name: String` the display path of the current track,
        ///  relative to the queue root (the same string the list row shows,
        ///  e.g.
        ///           `r-906/diaLOG/06 V.flac`),
        ///  used for the window title;
        ///  falls back to the bare filename if the index is absent.
        ///  `String` is owned (sibling `&str`).
        /// Why:
        ///       The UI keeps this string past the call,
        ///  so it must be owned.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// name: string;
        /// ```
        name: String,
        /// What:
        ///      `duration: f64` the track length in SECONDS as an `f64` (64-bit IEEE double).
        ///  Siblings the reader might expect:
        ///  `f32` (32-bit float),
        ///  `u64` (a frame/sample count),
        ///  or `std::time::Duration`.
        /// Why:
        ///       Seconds-as-f64 is our cross-thread time unit.
        ///  Not `f32`:
        ///  its ~7-significant-digit precision cannot resolve sub-second detail
        ///           once a track passes a few minutes (near 3600 s an f32's step is ~0.25 s).
        ///  Not `u64` frames:
        ///  the UI thinks in seconds and does not know each track's sample rate (it varies per file).
        ///  Not `Duration`:
        ///           clumsy for a fractional seek-bar value.
        ///  The value is narrowed to Slint's `float` (f32) only at the property edge,
        ///  where display coarseness is harmless.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// duration: number;
        /// ```
        duration: f64,
    },
    /// What:
    ///      `WalkedList { paths, names, current, walking }` a STRUCT variant:
    ///  the window's list is the rows a walk has found so far.
    /// Why:
    ///       The window shows a folder's first songs while the rest is still being read,
    ///  keeps the folder on screen as more arrive,
    ///  and leaves the reading of names for Search to `ScanBatch`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "walkedList"; paths: string[]; names: string[]; current: number | null; walking: boolean }
    /// ```
    WalkedList {
        /// The files of the rows,
        /// one for each name.
        paths: std::sync::Arc<Vec<PathBuf>>,
        /// Their names and pages.
        names: crate::queue_names::QueueNames,
        /// Where the current song stands in them,
        /// or `None` (Rust's `undefined`) when it is not among them.
        current: Option<usize>,
        /// Whether these are rows of a walk that still runs;
        /// `false` puts the queue's own list back.
        walking: bool,
    },
    /// What:
    ///      `Reconciled { names, index, name, duration }` a STRUCT variant:
    ///  a live rescan reconciled the queue with disk IN PLACE (files added/removed/renamed),
    ///  keeping the Selected Track by path.
    ///  Carries the new list plus the re-anchored current track (its possibly-shifted index,
    ///  display name,
    ///  and duration).
    /// Why:
    ///       Distinct from `Queue` (a fresh open/restore,
    ///  which resets the view to the first page) and `NowPlaying` (a transport/selection change,
    ///  which follows the track to its page):
    ///  a reconcile must refresh the list and highlight WITHOUT moving the user's selected tab or track.
    ///  The UI keeps the current page.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "reconciled"; names: string[]; index: number | null; name: string; duration: number }
    /// ```
    Reconciled {
        /// What:
        ///      `names: Vec<String>` the reconciled queue as display paths (same shape as `Queue`'s payload).
        /// Why:
        ///       The list may have gained or lost rows;
        ///  the UI rebuilds from this.
        names: crate::queue_names::QueueNames,
        /// What:
        ///      `index: Option<usize>` the current track's possibly-shifted load-order index,
        ///           or `None` when nothing is selected (or the selected file left the root).
        /// Why:
        ///       Drives the row highlight after a reorder without restarting playback.
        index: Option<usize>,
        /// What:
        ///      `name: String` the current track's display path (empty when `index` is `None`),
        ///  used for the window title.
        /// Why:
        ///       The common-root prefix can shift when files are added or removed.
        name: String,
        /// What:
        ///      `duration: f64` the current track's length in SECONDS (0.0 when `index` is `None`);
        ///  see `NowPlaying.duration` for why f64.
        /// Why:
        ///       Keeps the seek-bar maximum correct without recomputing it.
        duration: f64,
    },
    /// What:
    ///      `Position(f64)` carries the live playback position in SECONDS as an `f64`.
    ///  Siblings:
    ///  `f32`,
    ///  `u64` frames,
    ///  `Duration` (see the `duration` field above for why f64 wins).
    /// Why:
    ///       Same time unit as `duration` so the seek bar can compare them directly;
    ///           the engine derives it from an exact frame count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "position"; secs: number }
    /// ```
    Position(
        /// What:
        ///      Unnamed field `.0` of the `Position` variant:
        ///  the live playback position in SECONDS as an `f64` (64-bit IEEE double).
        ///  Siblings the reader might expect:
        ///  `f32` (32-bit float),
        ///  `u64` frames,
        ///  or `std::time::Duration`.
        /// Why:
        ///       `f64` (not `f32`/`u64`/`Duration`) keeps the same time unit as
        ///           `duration` so the seek bar can compare them directly;
        ///  the engine derives this value from an exact frame count (see the
        ///           `NowPlaying.duration` field above for the full f64 rationale).
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // the `secs: number` payload of { kind: "position" }
        /// ```
        f64,
    ),
    /// What:
    ///      `Playing(bool)` a tuple variant carrying the play/pause state.
    /// Why:
    ///       Whether audio is currently playing (true) or paused (false).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "playing"; on: boolean }
    /// ```
    Playing(
        /// What:
        ///      Unnamed field `.0` of the `Playing` variant:
        ///  the play/pause state as a `bool`.
        ///  Not an enum:
        ///  playback is a single two-state flag.
        /// Why:
        ///       `true` means audio is currently playing,
        ///  `false` means paused;
        ///           the UI flips its play/pause button to match.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // the `on: boolean` payload of { kind: "playing" }
        /// ```
        bool,
    ),
    /// Mirrors the single selected completion and transport behavior to the UI.
    PlaybackMode(
        /// Current four-state mode.
        PlaybackMode,
    ),
    /// Duration and peak hints from the cache.
    /// These never establish that a decoder is available now.
    CachedMeasures(
        /// Each library path with its cached measure.
        Vec<(PathBuf, TrackMeasure)>,
    ),
    /// What:
    ///      `Measures(Vec<(PathBuf, TrackMeasure)>)` carries the length and peak of some library paths.
    /// Why:
    ///       Rows and the deck subtitle show these values,
    /// and they arrive as the sweep learns them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "measures"; measures: [string, TrackMeasure][] }
    /// ```
    Measures(
        /// Each library path with its newest measure.
        Vec<(PathBuf, TrackMeasure)>,
    ),
    /// What:
    ///      `PlaybackLevel { path, gain }` carries the attenuation gain a file's decision chose,
    /// or `None` before a decision exists.
    /// Why:
    ///       File details shows how much the player turns the song down from the same decision playback uses.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "playbackLevel"; path: string; gain: number | null }
    /// ```
    PlaybackLevel {
        /// The file whose level this is.
        path: PathBuf,
        /// Linear gain at or below one,
        /// or `None` before measurement.
        gain: Option<f32>,
    },
    /// What:
    ///      `Analysis { done, total }` is the true-peak sweep's progress;
    /// `done >= total` means it has finished.
    /// Why:
    ///       The scan bar shows the count while the sweep runs and leaves once it finishes (D26).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "analysis"; done: number; total: number }
    /// ```
    Analysis {
        /// Tracks the sweep has visited so far.
        done: usize,
        /// Tracks the sweep will visit.
        total: usize,
    },
    /// What:
    ///      `FolderAway { name, answering }` the folder to open is not there,
    /// or its drive has not answered for a moment.
    /// Why:
    ///       The window says which folder it waits for.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "folderAway"; name: string; answering: boolean }
    /// ```
    FolderAway {
        /// Name of the folder.
        name: String,
        /// Whether the drive answered that the folder is not there.
        /// `false` while it has not answered at all.
        answering: bool,
    },
    /// What:
    ///      `FolderGone { name }` the open folder or its drive went away while the player ran.
    /// Why:
    ///       The line under the title says so.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "folderGone"; name: string }
    /// ```
    FolderGone {
        /// Name of the folder.
        name: String,
        /// Whether the person ejected its drive,
        /// who then needs no message about it.
        ejected: bool,
    },
    /// The folder that went away is back,
    /// or another one is being opened.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "folderBack" }
    /// ```
    FolderBack,
    /// What:
    /// `FolderWatchRefused { name, refused }` says whether the last walk that ended found its watch refused.
    /// Why:
    /// the window words one lasting notification (D148) when it was refused,
    /// and takes it back
    /// when a later walk finds the watch standing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "folderWatchRefused"; name: string; refused: boolean }
    /// ```
    FolderWatchRefused {
        /// Display name of the open folder.
        name: String,
        /// Whether the watcher of the open folder was refused.
        refused: bool,
    },
    /// The person asked for a track that is in the folder that is away.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "tapFolderGone"; name: string }
    /// ```
    TapFolderGone {
        /// Name of the folder.
        name: String,
    },
    /// The drive of the song being opened or staged has not answered for a moment.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "driveNotAnswering"; name: string }
    /// ```
    DriveNotAnswering {
        /// Name of the song's folder.
        name: String,
    },
    /// What:
    ///      `FolderDenied { name }` the folder to open is there and the system does not let the player read it.
    /// Why:
    ///       The window says so in its own words,
    ///      apart from a folder that is away.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "folderDenied"; name: string }
    /// ```
    FolderDenied {
        /// Name of the folder.
        name: String,
    },
    /// What:
    ///      `FolderTwoFit { name }` two mounted folders fit the saved one equally.
    /// Why:
    ///       The player guesses neither,
    ///      and the person has to take one away.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "folderTwoFit"; name: string }
    /// ```
    FolderTwoFit {
        /// Name of the folder.
        name: String,
    },
    /// What:
    ///      `SourceRoot(Option<String>)` names the opened folder,
    /// or `None` when no folder is open.
    /// Why:
    ///       The first-run copy names the folder that has no audio,
    /// and says so when no folder is open.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "sourceRoot"; name: string | null }
    /// ```
    SourceRoot(
        /// The folder's display name,
        /// or `None`.
        Option<String>,
    ),
    /// What:
    ///      `Reading { name }` says the engine has started reading the folder called `name` and has not finished.
    /// Why:
    ///       The walk of a big library or a slow disk takes seconds,
    /// and the window used to say "No folder is open" until it ended (the polish review finding EM1).
    /// The window shows a "reading your library" state from this update until the `Queue` update that ends the walk.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "reading"; name: string }
    /// ```
    Reading {
        /// The folder's display name.
        name: String,
    },
    /// What:
    ///      `Unplayable(Arc<Vec<PathBuf>>)` lists files that were skipped because they could not be opened for playback.
    /// Why:
    ///       A track that cannot be decoded used to be skipped silently (the polish review finding PB1,
    /// D83).
    /// The window marks its row,
    /// and on Linux the desktop gets a notification that names the file (D122).
    /// The list is shared,
    ///      so the notification thread copies no path on the engine's thread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "unplayable"; paths: string[] }
    /// ```
    Unplayable(
        /// The files that failed to open,
        /// in the order they were tried,
        /// shared by the window and the desktop notification.
        std::sync::Arc<Vec<PathBuf>>,
    ),
    /// What:
    ///      `AudioUnavailable { reason }` says the engine could not open any audio output,
    /// so no audio is decoded and the transport does not advance.
    /// Why:
    ///       Without it a person on a machine with no sound server and no usable sound card sees tracks "play" with
    ///  no explanation;
    /// the window words the cause and the way forward in a message (Alpine and other minimal Linux
    ///  installs have no sound server by default).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "audioUnavailable"; reason: string }
    /// ```
    AudioUnavailable {
        /// The output backend's own description of the failure,
        /// kept for the log;
        /// the window words its own message.
        reason: String,
    },
    /// What:
    ///      `PlayUnheard` says the person just asked for playback and there is no sound output.
    /// Why:
    ///       What a person just did is answered in the app (D148),
    ///  apart from the system notification that tells the lasting state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "playUnheard" }
    /// ```
    PlayUnheard,
    /// What:
    ///      `AudioOutputLost` says the system took the output away.
    /// Why:
    ///       The line under the track title says so at once (D150);
    ///      a person is told only if it stays away.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "audioOutputLost" }
    /// ```
    AudioOutputLost,
    /// What:
    ///      `AudioOutputBack` says an output is open.
    /// Why:
    ///       The line and the notification are withdrawn.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "audioOutputBack" }
    /// ```
    AudioOutputBack,
    /// What:
    ///      `TapUnplayable(path)` says the file the person just chose could not be opened.
    ///  `PathBuf` is an owned path,
    ///      not the borrowed `&Path`,
    ///      which could not travel to the window.
    /// Why:
    ///       The person waits for an answer,
    ///      so the window says it (D148) and no notification is posted;
    ///  files the player walks past by itself still go through `Unplayable`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "tapUnplayable"; path: string }
    /// ```
    TapUnplayable(
        /// The file that failed to open.
        PathBuf,
    ),
    /// What:
    ///      `TapDenied(path)` says the system does not let the player read the file the person just chose.
    /// Why:
    ///       The person waits for an answer,
    ///      so the window says it (D148);
    ///      the row is not marked,
    ///      since the person can take the denial back.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "tapDenied"; path: string }
    /// ```
    TapDenied(
        /// The file that may not be read.
        PathBuf,
    ),
    /// What:
    ///      `FileGone { path, was_playing }` says the rescan found the selected track's file missing from the folder.
    /// Why:
    ///       The row vanishes and playback stops;
    /// without a message the user cannot tell why (the polish review finding PB2,
    /// D9 and D83).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "fileGone"; path: string; wasPlaying: boolean }
    /// ```
    FileGone {
        /// The path of the missing file.
        path: PathBuf,
        /// Whether audio was playing when the file left,
        /// so playback stopped.
        was_playing: bool,
    },
    /// What:
    ///      `ScanBatch { first_index, names }` reports tracks the folder walk has found while it is still walking.
    /// Why:
    ///       D111:
    /// Search must work while the library is still being scanned.
    /// A track's position in the walk is its position in the queue,
    /// so `first_index` places the batch;
    /// `first_index == 0` starts a new library.
    /// The final `Queue` update follows when the walk ends.
    /// The window does nothing with this update;
    /// the Search index takes it on the engine thread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "scanBatch"; firstIndex: number; names: string[] }
    /// ```
    ScanBatch {
        /// Queue position of the first name in `names`.
        first_index: usize,
        /// Names of the new tracks,
        /// relative to the opened folder.
        names: Vec<String>,
    },
    /// What:
    ///      `Duration(f64)` says the playing track's file was replaced by one of another length.
    /// Why:
    ///       D113:
    /// a replaced file that plays is loaded again where it was,
    /// without announcing the track again (which would move the page and reset the seek bar),
    /// so only the seek bar's length changes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "duration"; secs: number }
    /// ```
    Duration(
        /// The new file's length in seconds.
        f64,
    ),
    /// What:
    ///      `KeystoreEvent(KeystoreNoticeEvent)` carries one keystore or folder fact to the notice decider.
    /// Why:
    ///       the shared decider runs on the window thread,
    /// and the cache actor and the folder walk report facts from other threads as these values.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "keystoreEvent"; event: KeystoreNoticeEvent }
    /// ```
    KeystoreEvent(
        /// The fact the notice decider observes.
        KeystoreNoticeEvent,
    ),
    /// Whether the open folder's levels go through the private cache,
    /// which a keyring protects.
    /// Why:
    /// the keyring notices are true only for such a folder,
    /// and only the controller knows where the levels go.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "levelsNeedKeyring"; needed: boolean }
    /// ```
    LevelsNeedKeyring(
        /// `false` while the folder holds its levels itself.
        bool,
    ),
    /// A folder other than the one that was open is opening.
    /// Why:
    /// what a keyring notice timed for the folder before must not show for this one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "anotherFolderOpened" }
    /// ```
    AnotherFolderOpened,
    /// Whether the source is now a list of opened songs in place of a folder (D171).
    /// Why:
    /// the window names the folder in the header and in the media controls,
    /// and tells apart two songs of one name by their folders only in such a list;
    /// a move to the trash there asks the engine to refresh the list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "openedSongs"; opened: boolean }
    /// ```
    OpenedSongs(
        /// `true` while the source is a list of opened songs.
        bool,
    ),
    /// Whether one folder holding an opened song may be written,
    /// as the drive's own thread answered.
    /// Why:
    /// the track menu offers the trash entry from this answer without asking the drive on the window thread.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "openedFolderWritable"; folder: string; writable: boolean }
    /// ```
    OpenedFolderWritable {
        /// The folder whose songs the answer names.
        folder: PathBuf,
        /// Whether the system lets the player write into that folder.
        writable: bool,
    },
    /// The Settings line for a folder that cannot be written,
    /// or absent when it can.
    /// Why:
    /// D147 keeps one line in Settings for as long as the folder cannot be written,
    /// and the controller tells the window about each change.
    FolderWriteNotice(
        /// The noticed view,
        /// or `None` when a write worked again.
        Option<crate::folder_write_notice::FolderWriteNoticeView>,
    ),
}
