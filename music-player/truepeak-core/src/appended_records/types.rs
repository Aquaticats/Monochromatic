//! Plain record content types,
//! file kinds,
//! and read statistics for the appended-record file.

/// Import the gain decision kind stored in a measured fact.
/// What:
///     `DecisionKind` is the shared three-way tag for a full short scan,
///     a probe estimate,
///     or a full exact scan.
/// Why:
///     Reusing the decision type keeps the record's encoding tied to the crate's one decision vocabulary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DecisionKind } from "./decision";
/// ```
use crate::decision::DecisionKind;

/// Import the four-part cache identity stored beside a measurement.
/// What:
///     `CacheIdentity` carries the policy,
///     meter,
///     decoder stack,
///     and schema version values that tell which measurement produced a level.
/// Why:
///     A fact records what measured its level so a reader can ignore another identity's level.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { CacheIdentity } from "./policy";
/// ```
use crate::policy::CacheIdentity;

/// The two kinds of file the module names.
/// What:
///     `FileKind` names the facts file and the listening-state file.
/// Why:
///     Both use one format,
///     and the file name must say which kind it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FileKind = "facts" | "listeningState";
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    /// The file holding one fact for each audio file.
    Facts,
    /// The file holding the last track,
    /// its position,
    /// and the time of writing.
    ListeningState,
}

/// The three fields a valid cache file name carries.
/// What:
///     `ParsedFileName` holds the kind,
///     the installation's random number,
///     and the file's number read from an exact name.
/// Why:
///     The caller receives every value in one result after the exact-form check passes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ParsedFileName = { kind: FileKind; installationNumber: bigint; fileNumber: bigint };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParsedFileName {
    /// The kind named by the leading token.
    pub kind: FileKind,
    /// The installation's random number.
    pub installation_number: u64,
    /// The file's own number.
    pub file_number: u64,
}

/// One fact about a track file in the library.
/// What:
///     `TrackFact` carries the path below the library root,
///     the file size,
///     the modification time in nanoseconds,
///     the optional measurement fields,
///     and the day the file was first missed when it is gone.
/// Why:
///     This is the plain content type the facts file stores and the apps read and write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TrackFact = {
///   path: Uint8Array; size: bigint; timeNanos: bigint;
///   durationSecs?: number; gain?: number; measuredPeak?: number;
///   decisionKind?: DecisionKind; measuredBy?: CacheIdentity;
///   contentId?: bigint; goneSinceDay?: number;
/// };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct TrackFact {
    /// Path below the library root as the file system gave its bytes;
    /// on Unix these need not be valid UTF-8.
    pub path: Vec<u8>,
    /// File size in bytes.
    pub size: u64,
    /// Modification time in nanoseconds since the Unix epoch.
    pub time_nanos: i128,
    /// Decoded track length in seconds once known.
    pub duration_secs: Option<f64>,
    /// Normalization gain once measured.
    pub gain: Option<f32>,
    /// Measured peak once measured.
    pub measured_peak: Option<f32>,
    /// How the decision was reached once measured.
    pub decision_kind: Option<DecisionKind>,
    /// Which identity measured the level once measured,
    /// with the decoder stack named without its platform word.
    pub measured_by: Option<CacheIdentity>,
    /// Content ID once read from the file.
    pub content_id: Option<u128>,
    /// Days since 1970-01-01 when the file was first missed,
    /// or `None` when the file was not marked gone.
    pub gone_since_day: Option<u32>,
}

/// One listening-state record.
/// What:
///     `ListeningState` holds the last track's path below the root,
///     its playback position in seconds,
///     and the time the record was written.
/// Why:
///     The listening-state file stores the last track and place so a later launch resumes there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ListeningState = { path: Uint8Array; positionSecs: number; writtenAtNanos: bigint };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct ListeningState {
    /// Path below the library root as the file system gave its bytes.
    pub path: Vec<u8>,
    /// Playback position in seconds.
    pub position_secs: f64,
    /// Time of writing in nanoseconds since the Unix epoch.
    pub written_at_nanos: i128,
}

/// One record stored in the appended-record file.
/// What:
///     `Record` is either a track fact or one listening-state record.
/// Why:
///     Both file kinds share one framing and one reader while keeping their content plain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Record = { kind: "fact"; fact: TrackFact } | { kind: "listeningState"; state: ListeningState };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub enum Record {
    /// One fact about a track file.
    Fact(
        /// The fact content.
        TrackFact,
    ),
    /// One listening-state writing.
    ListeningState(
        /// The listening-state content.
        ListeningState,
    ),
}

/// Counters a read reports beside its outcome.
/// What:
///     `ReadStats` counts valid records delivered,
///     raw bytes read from the file,
///     and bytes fed to the checksum hash.
/// Why:
///     Tests use the byte counters to prove linear work on hostile files,
///     and callers can see how many records a file held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadStats = { records: bigint; bytesRead: bigint; bytesHashed: bigint };
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReadStats {
    /// Number of valid records delivered to the callback.
    pub records: u64,
    /// Bytes read from the file,
    /// counting a byte again only when a failed record makes the scanner step back.
    pub bytes_read: u64,
    /// Bytes fed to the XXH3-64 checksum.
    pub bytes_hashed: u64,
}

/// What one read found at the start of the file.
/// What:
///     `ReadOutcome` reports the records found,
///     a newer format version that the caller must leave alone,
///     or a start that is not this format.
/// Why:
///     A newer version is a normal answer rather than an error of the file,
///     so the caller can skip the file without treating it as damaged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReadOutcome =
///   | { kind: "records"; stats: ReadStats }
///   | { kind: "newerVersion"; found: number }
///   | { kind: "unrecognized" };
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadOutcome {
    /// The start had the current version and the reader delivered records.
    Records(
        /// Counters from the scan.
        ReadStats,
    ),
    /// The file starts with a newer format version and was not read further.
    NewerVersion {
        /// The version found at the start.
        found: u32,
    },
    /// The file is shorter than the header,
    /// has another magic,
    /// or has an older or unknown version.
    Unrecognized,
}
