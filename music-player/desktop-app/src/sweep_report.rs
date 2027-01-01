//! The messages a background measurement sends back to the engine,
//! and the job that starts one.
//!
//! What:
//! `SweepReport` carries measures,
//! progress,
//! unreadable files and refresh completion tagged with the generation of the queue load that started them,
//! and `SweepJob` describes one sweep over a queue.
//! Why:
//! sweeps are never cancelled,
//! so the controller needs the generation to drop reports from a queue that a newer load has replaced.

/// Import the map type that carries known facts into the sweep.
/// Imports the path types that name a track.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the shared ownership and lock types that share the sink and the claims.
use std::sync::{
    Arc,
    Mutex,
    atomic::AtomicBool,
};

/// Imports the cache handle that a sweep job carries.
use crate::peakcache::CacheHandle;
/// Imports the pause gate that a sweep job waits on.
use crate::sweep_gate::SweepGate;
/// Imports the measure that a report carries.
use crate::track_measure::TrackMeasure;
/// Imports the map of one value for each track and its helpers.
use crate::values_of_tracks::{
    KeptInLittle,
    ValuesOfTracks,
    halves_of,
    number_of,
};
/// Import the decision type the measured callback carries.
use truepeak_core::Decision;
/// Imports the kind of a level,
/// which the smaller form keeps.
use truepeak_core::DecisionKind;
/// Import the level type a known fact carries.
use truepeak_core::facts_of_a_library::Level;

/// One track's length and level as the library's own file holds them.
/// Why:
/// the sweep and visible lookup show them without asking the private cache or opening the file.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct KnownFact {
    /// Decoded length in seconds when the file holds one.
    pub(crate) duration_secs: Option<f64>,
    /// Saved level when the file holds one.
    pub(crate) level: Option<Level>,
}

/// The facts of every track the controller knows,
/// by path.
pub(crate) type KnownFacts = ValuesOfTracks<KnownFact>;

/// A `KnownFact` as the map keeps it.
/// What:
///     `duration_secs: [u32; 2]` holds the halves of an `f64`,
///     whose bits mean nothing when `has_duration` is false.
///     `kind` is nothing when there is no level.
/// Why:
///     The fact takes 32 bytes and this takes 20,
///     for every track of the library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PackedKnownFact = { durationSecs: number; gain: number; measuredPeak: number; kind?: DecisionKind; hasDuration: boolean };
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PackedKnownFact {
    /// Halves of the length in seconds.
    duration_secs: [u32; 2],
    /// Gain of the level.
    gain: f32,
    /// Measured peak of the level.
    measured_peak: f32,
    /// How the level was reached,
    /// or nothing without a level.
    kind: Option<DecisionKind>,
    /// Whether the length is known.
    has_duration: bool,
}

/// The smaller form of a fact.
impl KeptInLittle for KnownFact {
    /// The form the map holds.
    type Packed = PackedKnownFact;

    /// Puts the fact in the smaller form.
    fn packed(self) -> PackedKnownFact {
        // What:     `let (a, b, c) = match ...` takes the level's parts, or zeros and nothing without a level.
        // Why:      The smaller form keeps the parts side by side.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [gain, measuredPeak, kind] = level ? [level.gain, level.measuredPeak, level.kind] : [0, 0, undefined];
        // ```
        let (gain, measured_peak, kind) = match self.level {
            Some(level) => (level.gain, level.measured_peak, Some(level.kind)),
            None => (0.0, 0.0, None),
        };
        // `unwrap_or(0.0)` stores zero for an unknown length.
        return PackedKnownFact {
            duration_secs: halves_of(self.duration_secs.unwrap_or(0.0)),
            gain,
            measured_peak,
            kind,
            has_duration: self.duration_secs.is_some(),
        };
    }

    /// The fact again.
    fn unpacked(packed: PackedKnownFact) -> KnownFact {
        let mut duration_secs: Option<f64> = None;
        if packed.has_duration {
            duration_secs = Some(number_of(packed.duration_secs));
        }
        // `if let` runs only when there is a level.
        let mut level: Option<Level> = None;
        if let Some(kind) = packed.kind {
            level = Some(Level {
                gain: packed.gain,
                measured_peak: packed.measured_peak,
                kind,
            });
        }
        return KnownFact {
            duration_secs,
            level,
        };
    }
}

/// The file's size and modification time as the measuring thread read it.
/// Why:
/// the facts record the file as it was when measured,
/// without the controller touching the disk.
pub(crate) struct FileStamp {
    /// File length in bytes at read time.
    pub(crate) size: u64,
    /// Modification time in nanoseconds since the Unix epoch at read time.
    pub(crate) time_nanos: i128,
}

/// Callback telling the controller that one track got a decision.
/// What:
///     `MeasureNotify` is a shared callable taking the path and its decision.
/// Why:
///     the sweep reports each measured track so the library facts can record it without one message per track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MeasureNotify = (path: string, decision: Decision) => void;
/// ```
pub(crate) type MeasureNotify = Arc<dyn Fn(&Path, FileStamp, &Decision) + Send + Sync>;

/// What:
///      `pub enum SweepReport { Measures { .. }, Progress { .. }, Unreadable { .. }, RefreshDone { .. } }`.
///  One report from a sweep or a re-analysis to the engine.
/// Why:
///       Measures update the rows,
/// progress updates the scan bar,
/// unreadable lists the files a sweep could not decode,
/// and refresh done ends a refresh sweep;
/// all carry the generation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SweepReport = { kind: "measures"; generation: number; measures: [string, TrackMeasure][] } | { kind: "progress"; generation: number; done: number; total: number } | { kind: "unreadable"; generation: number; files: string[] } | { kind: "refreshDone"; generation: number; id: number };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub enum SweepReport {
    /// Cached metadata helps render rows but says nothing about the decoder available at this moment.
    Peeked {
        /// Generation of the queue load that produced the cached measures.
        generation: u64,
        /// Each library path with its cached measure.
        measures: Vec<(PathBuf, TrackMeasure)>,
    },
    /// Measures for some library paths,
    /// in the order they were learned.
    Measures {
        /// Generation of the queue load that produced the measures.
        generation: u64,
        /// Each library path with its newest measure.
        measures: Vec<(PathBuf, TrackMeasure)>,
    },
    /// How many of the sweep's tracks have been visited out of its total.
    Progress {
        /// Generation of the queue load that started the sweep.
        generation: u64,
        /// Tracks visited so far,
        /// whether measured,
        /// skipped,
        /// or failed.
        done: usize,
        /// Tracks the sweep will visit.
        total: usize,
    },
    /// Files the sweep could not decode.
    Unreadable {
        /// Generation of the queue load that started the sweep.
        generation: u64,
        /// The version of each failed file,
        /// in the order of `files`,
        /// read by the sweep so that the controller's thread does not ask the drive.
        versions: Vec<Option<u64>>,
        /// Each failed file.
        files: Vec<PathBuf>,
    },
    /// Of a report of many unreadable files,
    /// the ones the person was not told about before,
    /// sorted out on a thread of their own.
    Unplayable {
        /// The folder that was open when the files were reported.
        root: Option<PathBuf>,
        /// Each file to tell about.
        files: Vec<PathBuf>,
    },
    /// A refresh sweep has visited all its tracks and ended.
    RefreshDone {
        /// Generation of the queue load the sweep belongs to.
        generation: u64,
        /// The number the coalescer gave the sweep when it started it.
        id: u64,
    },
}

/// What:
///      `pub type SweepSink = Arc<dyn Fn(SweepReport) + Send + Sync>;`.
///  A cloneable function that delivers a report to the engine from any thread.
/// Why:
///       Sweep threads cannot call the engine's update callback directly,
/// so they call this instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SweepSink = (report: SweepReport) => void;
/// ```
pub type SweepSink = Arc<dyn Fn(SweepReport) + Send + Sync>;

/// What:
/// `drop_report` is the callback of the sink that ignores every report.
/// Why:
/// a controller without an engine has nobody to report to,
/// and a function that does nothing says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const dropReport = (_report: SweepReport): void => {};
/// ```
fn drop_report(_report: SweepReport) {}

/// What:
///      `pub fn sink_from(report: impl Fn(SweepReport) + Send + Sync + 'static) -> SweepSink`.
///  Wraps a callable that delivers a report into the shared sink type.
/// Why:
///       The engine's sink owns the engine's command sender,
/// so it is a callable that the sink type keeps for as long as sweeps run;
/// taking it as a `'static` parameter says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sinkFrom = (report: (r: SweepReport) => void): SweepSink => report;
/// ```
pub fn sink_from(report: impl Fn(SweepReport) + Send + Sync + 'static) -> SweepSink {
    return Arc::new(report);
}

/// What:
///      `pub fn noop_sink() -> SweepSink`.
///  A sink that drops every report.
/// Why:
///       A controller built without an engine,
/// such as in tests,
/// has nobody to report to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noopSink: SweepSink = () => {};
/// ```
pub fn noop_sink() -> SweepSink {
    return Arc::new(drop_report);
}

/// What:
///      `pub(crate) struct SweepJob { tracks, current, cache, sink, generation, gate, sweeps, quiet, listed, announce, pages, refresh_id }`.
///  Everything one sweep needs to start.
/// Why:
///       One value keeps the spawn call small,
/// and the generation travels with the job.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SweepJob = { tracks: string[]; current: string | null; cache: CacheHandle; sink: SweepSink; generation: number; gate: SweepGate; sweeps: SharedBySweeps; quiet: boolean; listed: boolean; announce: string[]; pages: number[][]; refreshId: number | null };
/// ```
pub(crate) struct SweepJob {
    /// Every track of the queue in queue order,
    /// the current one included.
    pub(crate) tracks: Vec<PathBuf>,
    /// The track playback is on,
    /// which the fan-out leaves to the current-track worker.
    pub(crate) current: Option<PathBuf>,
    /// Handle the decisions are read from and stored through.
    pub(crate) cache: CacheHandle,
    /// Where the reports go.
    pub(crate) sink: SweepSink,
    /// Generation of the queue load that started the job.
    pub(crate) generation: u64,
    /// Pause gate the sweep's workers pass before each claim.
    pub(crate) gate: Arc<SweepGate>,
    /// The files every sweep of this controller has taken and which sweep is the newest.
    /// A worker reads a file only when it is the first to take its fingerprint,
    /// and takes no further track once a newer sweep has started.
    pub(crate) sweeps: Arc<crate::measure::shared_by_sweeps::SharedBySweeps>,
    /// True for a refresh sweep (D113):
    /// it sends no peeked measures and no progress,
    /// only what it newly measures or fails.
    pub(crate) quiet: bool,
    /// True when `tracks` holds only the files that changed in a refresh;
    /// the sweep still asks the cache per page for exact rows and logs this flag for diagnostics.
    pub(crate) listed: bool,
    /// The tracks a quiet sweep announces by peek:
    /// new rows get their length and any cached peak at once.
    /// A loading sweep announces all of `tracks` instead.
    pub(crate) announce: Vec<PathBuf>,
    /// Queue indices of every page in display order for a loading sweep.
    /// An empty list means the job's `tracks` are one page.
    pub(crate) pages: Vec<Vec<usize>>,
    /// The number the coalescer gave a refresh sweep,
    /// sent back when it ends so the follow-up can start.
    pub(crate) refresh_id: Option<u64>,
    /// Called with each track the sweep newly measured,
    /// so its level goes into the library facts.
    pub(crate) on_measured: Option<MeasureNotify>,
    /// Whether the private cache holds levels for this folder because the music folder cannot be written.
    pub(crate) private_levels: Arc<AtomicBool>,
    /// Known tracks from the library file,
    /// by absolute path.
    /// A track with a level here is not measured again.
    /// The controller changes this map while the sweep runs,
    /// so the sweep holds its lock only for a chunk of rows at a time.
    pub(crate) known_facts: Arc<Mutex<KnownFacts>>,
}
