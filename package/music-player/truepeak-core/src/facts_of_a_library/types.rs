//! Public data shapes for the in-memory facts of one library.

/// Import the decision kind that tells a whole measurement from an estimate.
/// What:
///     `DecisionKind` is the shared three-way tag for `ShortFullScan`,
///     `ProbeEstimate`,
///     and `FullScanExact`.
/// Why:
///     A launch entry and a level comparison must tell a whole measurement from an estimate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DecisionKind } from "../decision";
/// ```
use crate::decision::DecisionKind;
/// Import the record content type the module stores and returns.
/// What:
///     `TrackFact` is the plain fact about one track file that the appended-record file stores.
/// Why:
///     The facts of a library are a map of these values and the records to write are these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TrackFact } from "../appended_records/types";
/// ```
use crate::appended_records::TrackFact;

/// One measured level of a track.
/// What:
///     `Level` holds the normalization gain,
///     the measured peak,
///     and how the measurement was reached.
/// Why:
///     Launch playback cares about the gain,
///     while comparing two measurements must see the peak and kind too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Level = { gain: number; measuredPeak: number; kind: DecisionKind };
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Level {
    /// Normalization gain to multiply samples by.
    pub gain: f32,
    /// Peak the gain came from.
    pub measured_peak: f32,
    /// Whether the measurement was a whole scan or an estimate.
    pub kind: DecisionKind,
}

/// One row of the list a launch shows.
/// What:
///     `LaunchEntry` holds a track's path below the library root,
///     its length when known,
///     and its level when known.
/// Why:
///     A launch can show the tracks and use their saved levels before looking at the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LaunchEntry = { path: Uint8Array; size: bigint; timeNanos: bigint; durationSecs?: number; level?: Level };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct LaunchEntry {
    /// Path below the library root as the file system gave its bytes.
    pub path: Vec<u8>,
    /// Size in bytes as the last look found it,
    /// so a launch list needs no look to say which file a row stands for.
    pub size: u64,
    /// Modification time in nanoseconds since the Unix epoch,
    /// as the last look found it.
    pub time_nanos: i128,
    /// Decoded length in seconds once known.
    pub duration_secs: Option<f64>,
    /// Saved level once known.
    pub level: Option<Level>,
}

/// One file a look at a folder found.
/// What:
///     `ObservedFile` carries a path below the library root,
///     its size in bytes,
///     and its modification time in nanoseconds.
/// Why:
///     A look reports only these three facts so the module needs no file system access.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ObservedFile = { path: Uint8Array; size: bigint; timeNanos: bigint };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObservedFile {
    /// Path below the library root as the file system gave its bytes.
    pub path: Vec<u8>,
    /// File length in bytes.
    pub size: u64,
    /// Modification time in nanoseconds since the Unix epoch.
    pub time_nanos: i128,
}

/// What one look at a folder covered and found.
/// What:
///     `FolderLook` names the opened folder below the library root,
///     lists the files found there,
///     and says whether the look ended without an error.
/// Why:
///     The module must touch only records inside the opened folder,
///     and an errored look must mark nothing as gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FolderLook = {
///   openedFolder: Uint8Array;
///   files: ObservedFile[];
///   endedWithoutError: boolean;
/// };
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderLook {
    /// Path of the opened folder below the library root;
    /// empty bytes mean the library root.
    pub opened_folder: Vec<u8>,
    /// Files the look found inside that folder.
    pub files: Vec<ObservedFile>,
    /// Whether the folder walk ended without an error.
    pub ended_without_error: bool,
}

/// What a look changed and what records to append for it.
/// What:
///     `LookReport` lists observed paths as known,
///     new,
///     or changed,
///     lists missing paths as gone and dropped,
///     and carries the records to add.
/// Why:
///     The app writes exactly the returned records after the in-memory facts already moved on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LookReport = {
///   known: Uint8Array[];
///   newFiles: Uint8Array[];
///   changed: Uint8Array[];
///   gone: Uint8Array[];
///   dropped: Uint8Array[];
///   recordsToAdd: TrackFact[];
/// };
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LookReport {
    /// Observed paths recognized as files already in the facts.
    pub known: Vec<Vec<u8>>,
    /// Observed paths with no fitting record.
    pub new_files: Vec<Vec<u8>>,
    /// Observed paths whose known record had another size or time.
    pub changed: Vec<Vec<u8>>,
    /// Missing paths newly marked gone or dropped on this look.
    pub gone: Vec<Vec<u8>>,
    /// Missing paths removed from the facts on this look.
    pub dropped: Vec<Vec<u8>>,
    /// Records to append to the device's own facts file.
    pub records_to_add: Vec<TrackFact>,
}

/// What a take-over changed and what records to append for it.
/// What:
///     `TakeOverReport` carries the records to add after taking from another device's facts.
/// Why:
///     The app writes exactly these records into its own facts file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeOverReport = { recordsToAdd: TrackFact[] };
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TakeOverReport {
    /// Records to append to the device's own facts file.
    pub records_to_add: Vec<TrackFact>,
}
