//! Public request,
//! answer and failure shapes plus test hooks of the desktop worker.

use truepeak_core::CacheIdentity;
use truepeak_core::appended_records::{
    ListeningState,
    TrackFact,
};
use truepeak_core::facts_of_a_library::{
    LaunchEntry,
    Level,
};
use crate::folder_write_failure::FolderWriteFailureNotice;
#[cfg(test)]
use std::io;
#[cfg(test)]
use std::path::Path;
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
