//! Public request,
//! answer and failure shapes plus test hooks of the desktop worker.

/// What:
/// imports `truepeak_core::CacheIdentity` so service types can reach the shared types and helpers it names.
use truepeak_core::CacheIdentity;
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
#[derive(Clone, Debug, PartialEq)]
pub struct OpenAnswer {
    /// The cache folder found or named inside the opened folder.
    pub cache_folder: PathBuf,
    /// The sorted list a launch shows.
    pub launch_list: Vec<LaunchEntry>,
    /// Each live path with a usable level.
    pub levels: Vec<(Vec<u8>, Level)>,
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
    /// The list after the look and takeover.
    pub launch_list: Vec<LaunchEntry>,
    /// Each live path with a usable level after the look and takeover.
    pub levels: Vec<(Vec<u8>, Level)>,
}

/// One message the worker sends to the handle for the controller to handle.
/// Why:
/// every request is answered by message so no call waits for a slow folder.
#[derive(Debug)]
pub enum MusicFolderEvent {
    /// The opening answer or the error that stopped opening.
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
        /// The levels after the look.
        Vec<(Vec<u8>, Level)>,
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
        /// The levels after the takeover.
        levels: Vec<(Vec<u8>, Level)>,
    },
    /// One facts flush finished.
    Flushed {
        /// The desktop flush result.
        result: FlushResult,
        /// The levels after the flush.
        levels: Vec<(Vec<u8>, Level)>,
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
