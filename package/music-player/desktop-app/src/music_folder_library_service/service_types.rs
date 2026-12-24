//! Public request,
//! answer and failure shapes plus test hooks of the desktop worker.

/// Import the fact kept for one track.
/// What:
///     `KnownFact` holds a track's length and level.
/// Why:
///     Answers carry rows of it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KnownFact } from '../sweep_report';
/// ```
use crate::sweep_report::KnownFact;
/// Import the facts of every track.
/// What:
///     `KnownFacts` holds each track's fact by its path.
/// Why:
///     The prepared library carries them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KnownFacts } from '../sweep_report';
/// ```
use crate::sweep_report::KnownFacts;
/// What:
/// imports `truepeak_core::CacheIdentity` so service types can reach the shared types and helpers it names.
use truepeak_core::CacheIdentity;
/// Import how a level was measured.
/// What:
///     `DecisionKind` says whether a gain came from a whole scan or an estimate.
/// Why:
///     The peak cache's table ranks gains by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DecisionKind } from 'truepeak-core';
/// ```
use truepeak_core::DecisionKind;
/// What:
/// imports `` so service types can reach the shared types and helpers it names.
use truepeak_core::appended_records::{
    ListeningState,
    TrackFact,
};
/// What:
/// imports `` so service types can reach the shared types and helpers it names.
use truepeak_core::facts_of_a_library::{
    LaunchEntry,
    Level,
    LookReport,
    TakeOverReport,
};
/// What:
/// imports `crate::folder_write_failure::FolderWriteFailureNotice` so service types can reach the shared types and helpers it names.
use crate::folder_write_failure::FolderWriteFailureNotice;
/// What:
/// imports `std::io` so service types can reach the shared types and helpers it names.
use std::io;
/// What:
/// `#[cfg(test)]` holds state for service types.
#[cfg(test)]
use std::path::Path;
/// What:
/// imports `std::path::PathBuf` so service types can reach the shared types and helpers it names.
use std::path::PathBuf;

/// Test-only callbacks the real folder runs on the worker thread.
#[cfg(test)]
pub(crate) struct DesktopTestHooks {
    /// Called with each cache file path opened for reading.
    pub(crate) on_open_read: Option<Box<dyn Fn(&Path) + Send + Sync>>,
    /// Called before opening an existing file for appending;
    /// an error stops that write.
    pub(crate) before_append: Option<Box<dyn Fn(&Path) -> io::Result<()> + Send + Sync>>,
    /// Called before creating a new numbered file;
    /// an error stops that write.
    pub(crate) before_new_file: Option<Box<dyn Fn(&Path) -> io::Result<()> + Send + Sync>>,
    /// Called before every cache folder operation with its name.
    /// Why:
    ///     a test blocks any folder operation to prove the controller never waits for the worker.
    pub(crate) on_cache_operation: Option<Box<dyn Fn(&str) + Send + Sync>>,
}

/// What a caller gives `open` to open one desktop library cache.
/// Why:
/// tests and the app give every path in,
/// so no test reads the real home folder or a real library.
#[derive(Clone, Debug)]
pub struct OpenRequest {
    /// The music folder the user opened.
    pub opened_folder: PathBuf,
    /// The desktop app's own config folder for notes and the number lock.
    pub app_folder: PathBuf,
    /// The home folder that stops the upward cache search.
    pub home_folder: PathBuf,
    /// The identity every level stored in facts must carry.
    pub identity: CacheIdentity,
    /// The folder the session file was written for,
    /// compared with the opened one by the worker:
    /// resolving a path asks the drive.
    pub saved_folder: Option<PathBuf>,
}

/// What opening a desktop library answers.
/// Why:
/// a launch gets its saved list,
/// levels,
/// own place,
/// cache folder and writer number in one value.
#[derive(Clone, Debug)]
pub struct OpenAnswer {
    /// The cache folder found or named inside the opened folder.
    pub cache_folder: PathBuf,
    /// The whole library as the worker prepared it.
    pub(crate) library: PreparedLibrary,
    /// This device's own last track and position.
    pub last_listening_state: Option<ListeningState>,
    /// The writer number this running copy holds.
    pub writer_number: u64,
    /// Whether the own facts file had a damaged start.
    pub damaged_start: bool,
    /// Whether the own facts file had a newer format version.
    pub newer_format: bool,
    /// Whether the session's saved folder is the opened one.
    pub saved_folder_is_opened: bool,
}

/// The whole library,
/// made once on the worker's thread and taken over by the controller.
#[derive(Clone, Debug, Default)]
pub struct PreparedLibrary {
    /// Whole paths of the tracks,
    /// in the order a walk of the folder meets them,
    /// with their pages.
    pub(crate) list: crate::prepared_track_list::PreparedList,
    /// Each track's length and level.
    pub(crate) facts: KnownFacts,
    /// The level of each measured track,
    /// for the peak cache's table.
    pub(crate) gains: Vec<(PathBuf, f32, DecisionKind)>,
}

/// The tracks an answer changes,
/// so that its size follows the changes and not the library.
#[derive(Debug, Default)]
pub struct FactChanges {
    /// Tracks whose row is new or may have changed,
    /// with the row.
    pub(crate) facts: Vec<(PathBuf, KnownFact)>,
    /// Tracks that have no row any more.
    pub(crate) ended: Vec<PathBuf>,
    /// The levels among the changed rows.
    pub(crate) gains: Vec<(PathBuf, f32, DecisionKind)>,
}

/// The result of one desktop facts write attempt.
#[derive(Debug)]
pub struct FlushResult {
    /// Records this call wrote.
    pub written: Vec<TrackFact>,
    /// The design's notice when the write failed.
    pub failure: Option<FolderWriteFailureNotice>,
    /// Records still waiting to be written.
    pub kept: Vec<TrackFact>,
}

/// The result of one desktop listening-state write attempt.
#[derive(Debug)]
pub struct ListeningFlushResult {
    /// Listening states this call wrote.
    pub written: Vec<ListeningState>,
    /// The design's notice when the write failed.
    pub failure: Option<FolderWriteFailureNotice>,
    /// Listening states still waiting to be written.
    pub kept: Vec<ListeningState>,
}

/// What one look,
/// the takeover after it and the single flush changed.
/// Why:
/// the controller learns the diff in the same message and updates the list and gain table once.
#[derive(Debug)]
pub struct LookIntegration {
    /// The folder look's report.
    pub look: LookReport,
    /// The takeover report when another device's file changed.
    pub takeover: Option<TakeOverReport>,
    /// The single flush after the look and takeover,
    /// absent when nothing was held for a write.
    pub flush: Option<FlushResult>,
    /// The tracks the look and takeover changed.
    pub(crate) changes: FactChanges,
}

/// One message the worker sends to the handle for the controller to handle.
/// Why:
/// every request is answered by message so no call waits for a slow folder.
#[derive(Debug)]
pub enum MusicFolderEvent {
    /// What:
    ///     `NoCacheFolder(OpenAnswer)` is an opening answer with an empty list,
    ///     sent once it is known
    ///     that the folder has no cache folder.
    /// Why:
    ///     The walk of the folder begins on it,
    ///     and the mark and the cache are made while it runs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type NoCacheFolder = { kind: "noCacheFolder"; answer: OpenAnswer };
    /// ```
    NoCacheFolder(
        /// An answer with an empty list,
        /// sent before the mark is made and the cache looked through.
        OpenAnswer,
    ),
    /// What:
    ///     `Opened(io::Result<OpenAnswer>)` carries the opening's answer,
    ///     or the error that ended it.
    /// Why:
    ///     The controller installs the kept list,
    ///     or goes on without a cache.
    ///     After `NoCacheFolder` it still comes and says the cache is ready.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type Opened = { kind: "opened"; answer: OpenAnswer | Error };
    /// ```
    Opened(
        /// The opening answer or the error that stopped opening.
        io::Result<OpenAnswer>,
    ),
    /// The look,
    /// takeover and flush finished.
    Looked(
        /// The look,
        /// takeover and flush result.
        io::Result<LookIntegration>,
    ),
    /// One folder look was applied without the takeover and flush.
    LookApplied(
        /// The look report or the error that stopped it.
        io::Result<LookReport>,
        /// The tracks the look changed.
        FactChanges,
    ),
    /// One measurement was recorded.
    Measured(
        /// The recorded track fact or the error that stopped measuring.
        io::Result<Option<TrackFact>>,
    ),
    /// A takeover was applied without a look.
    TookOver {
        /// The shared error when listing another device's file failed.
        error: Option<io::Error>,
        /// The takeover report when it ran.
        report: Option<TakeOverReport>,
        /// The tracks the takeover changed.
        changes: FactChanges,
    },
    /// One facts flush finished.
    Flushed {
        /// The desktop flush result.
        result: FlushResult,
        /// The tracks changed since the last answer.
        changes: FactChanges,
    },
    /// One listening-state write finished.
    ListeningWritten(
        /// The listening-state flush result.
        ListeningFlushResult,
    ),
    /// The launch list read from memory.
    LaunchList(
        /// The saved launch entries read from memory.
        Vec<LaunchEntry>,
    ),
    /// The levels read from memory.
    Levels(
        /// The levels read from memory.
        Vec<(Vec<u8>, Level)>,
    ),
    /// The last listening state read from memory.
    LastListening(
        /// The last listening state when one exists.
        Option<ListeningState>,
    ),
    /// The writer number this copy holds.
    WriterNumber(
        /// The writer number this copy holds.
        u64,
    ),
}
