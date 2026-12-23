//! Public data shapes of the music-folder library.

/// Import the decision type stored in a measurement.
use crate::decision::Decision;
/// Import the observed-file type measurements are keyed by.
use crate::facts_of_a_library::ObservedFile;
/// Import the launch-entry,
/// level,
/// and listening-state types the answer carries.
use crate::appended_records::ListeningState;
/// What:
/// imports `` so types can reach the shared types and helpers it names.
use crate::facts_of_a_library::{
    LaunchEntry,
    Level,
};
/// Import the fact record type returned by flushes.
use crate::appended_records::TrackFact;

/// What:
/// `CacheFileEntry` is one name in the cache folder with its size and modification time.
/// Why:
/// taking over another device's file decides by name,
/// size and time before opening it,
/// as the folder trait on Android can list without paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CacheFileEntry = { name: string; size: bigint; modifiedNanos: bigint };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CacheFileEntry {
    /// The file's exact name;
    /// only names of the app's form are read.
    pub name: std::ffi::OsString,
    /// File length in bytes.
    pub size: u64,
    /// Modification time in nanoseconds since the Unix epoch.
    pub modified_nanos: i128,
}

/// What:
/// `Measurement` is one measured track level ready to be recorded in the facts.
/// Why:
/// the app's own sweep and the private cache carry-over both supply a file,
/// its decision and its content ID in this one shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Measurement = { file: ObservedFile; decision: Decision; contentId?: bigint };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct Measurement {
    /// The file this measurement describes.
    pub file: ObservedFile,
    /// The gain decision and kind that were measured.
    pub decision: Decision,
    /// The file's content ID when reading it revealed one.
    pub content_id: Option<u128>,
}

/// What:
/// `WriteFailure` says why the cache folder or the app folder could not be written.
/// Why:
/// the shared logic knows whether an earlier write worked;
/// each app turns the error and that flag into its own notice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WriteFailure = { error: Error; earlierWriteWorked: boolean };
/// ```
#[derive(Debug)]
pub struct WriteFailure {
    /// The operating-system error the failed operation returned.
    pub error: std::io::Error,
    /// Whether this installation had already written to the folder before.
    pub earlier_write_worked: bool,
    /// How many bytes the failed write had to add to the drive:
    /// the appended records,
    /// or the whole new file when it was to be written anew.
    /// An app compares it with the room left to say that a drive is full.
    pub bytes_needed: u64,
}

/// What:
/// `OpenAnswer` is what opening one library tells the app.
/// Why:
/// a launch shows the list and levels at once,
/// restores the device's own listening state,
/// and learns whether its own facts file was damaged or newer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpenAnswer = {
///   launchList: LaunchEntry[];
///   levels: [Uint8Array, Level][];
///   lastListeningState?: ListeningState;
///   writerNumber: bigint;
///   damagedStart: boolean;
///   newerFormat: boolean;
/// };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct OpenAnswer {
    /// The sorted list a launch shows from the device's own facts file.
    pub launch_list: Vec<LaunchEntry>,
    /// Each live path that carries a usable level.
    pub levels: Vec<(Vec<u8>, Level)>,
    /// The last track and position this device wrote,
    /// when it has one.
    pub last_listening_state: Option<ListeningState>,
    /// The writer number this running copy holds.
    pub writer_number: u64,
    /// Whether this device's own facts file had a damaged twelve-byte start.
    pub damaged_start: bool,
    /// Whether this device's own facts file carried a newer format version.
    pub newer_format: bool,
}

/// What:
/// `FlushResult` reports one facts write attempt.
/// Why:
/// on failure the caller keeps the returned records in the private cache;
/// only records in `written` were actually forced to disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FlushResult = { written: TrackFact[]; failure?: WriteFailure; kept: TrackFact[] };
/// ```
#[derive(Debug)]
pub struct FlushResult {
    /// Records this call wrote to the cache folder.
    pub written: Vec<TrackFact>,
    /// Why the write failed,
    /// when it did.
    pub failure: Option<WriteFailure>,
    /// Records still waiting to be written.
    pub kept: Vec<TrackFact>,
}

/// What:
/// `ListeningFlushResult` reports one listening-state write attempt.
/// Why:
/// the app learns whether its place reached the folder and what was kept on failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListeningFlushResult = { written: ListeningState[]; failure?: WriteFailure; kept: ListeningState[] };
/// ```
#[derive(Debug)]
pub struct ListeningFlushResult {
    /// Listening states this call wrote to the cache folder.
    pub written: Vec<ListeningState>,
    /// Why the write failed,
    /// when it did.
    pub failure: Option<WriteFailure>,
    /// Listening states still waiting to be written.
    pub kept: Vec<ListeningState>,
}
