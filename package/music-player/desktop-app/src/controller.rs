//! Controller:
//!  all mutable playback state,
//!  owned by the engine worker thread.
//! It holds the queue,
//!  the active decoder,
//!  the audio output,
//!  the shared true-peak cache,
//!  and the current-track peak swap state.
//!  This file has the state struct,
//! construction,
//!  the playing flag,
//!  and the background-measurement kickoff;
//!  the loading and audio-pumping methods live in `controller_audio.rs` (a second `impl Controller` block,
//!  kept separate so each file stays within the line budget),
//!  and the command dispatch lives in `controller/command_dispatch.rs` for the same reason.
//!  The type stays crate-private because it holds the `!Send` `Output` and never leaves its thread.

/// What:
/// `mod command_dispatch;` the `impl Controller` block that answers every UI command
/// (`src/controller/command_dispatch.rs`).
/// Why:
/// the dispatch is one long decision table,
/// so it sits beside the state it mutates
/// while `controller.rs` keeps the state and the small state changes.
mod command_dispatch;

/// Declares the session-restore module in the sibling file `controller_restore.rs`.
#[path = "controller_restore.rs"]
pub(crate) mod controller_restore;

/// Imports the path types that the controller's opened folder and tracks use.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///      `use std::thread;`.
///  Rust's standard OS-thread API.
/// Why:
///       `prepare_peak_for_path` passes the current engine thread handle to the
///           measurement worker so completion can wake the engine immediately.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const currentWorker = Worker.current;
/// ```
use std::thread;

/// What:
///      `use ringbuf::HeapProd;`.
///  The WRITE half of a heap ring buffer.
/// Why:
///       The `producer` field type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HeapProd = RingProducer;
/// ```
use ringbuf::HeapProd;

/// What:
///      `use crate::command::Update;`.
///  The engine->UI message enum.
/// Why:
///       We emit `Update`s and no longer match `Command`s here:
///  the dispatch moved to `controller/command_dispatch.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Update } from "./command";
/// ```
use crate::command::Update;
/// What:
///     `use crate::controller_measures::{PendingVisibleLookup, VisibleTrackLookupRequest}` imports the state of a
///     visible-row lookup waiting for its answer.
/// Why:
///     The controller holds one visible lookup in flight and one newer request waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PendingVisibleLookup, VisibleTrackLookupRequest } from "./controllerMeasures";
/// ```
use crate::controller_measures::{
    PendingStartDecision,
    PendingVisibleLookup,
    VisibleTrackLookupRequest,
};

/// What:
///      `use monochromatic_debounced_folder_watch::FolderWatcher;`.
///  The watcher of the Source Root,
/// from `package/debounced-folder-watch/core-rust`:
///  a crate of this repository that watches one folder and reports a burst of changes as one.
/// Why:
///       The controller owns one and re-points it whenever the Source Root changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderWatcher } from "monochromatic-debounced-folder-watch";
/// ```
use monochromatic_debounced_folder_watch::FolderWatcher;

/// What:
///      `use crate::decode::{AudioSpec, Source};`.
///  `AudioSpec` describes a decoded stream;
///  `Source` is the decoder trait (a `Box<dyn Source>` field).
/// Why:
///       Struct fields name both types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AudioSpec, Source } from "./decode";
/// ```
use crate::decode::{
    AudioSpec,
    Source,
};

/// What:
///      `use crate::measure::spawn_queue_measurement;`.
///  Starts the background sweep
///           that pre-measures a queue's tracks.
/// Why:
///       Called on every queue load.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnQueueMeasurement } from "./measure";
/// ```
/// Imports the report sink and the sink that drops reports.
use crate::sweep_report::{
    SweepSink,
    noop_sink,
};
/// Imports the shared ownership and lock types that share the cache and the gate with the sweep threads.
use std::sync::Arc;

/// What:
///      `use crate::sound_output::SoundOutput;`.
///  What the controller asks of an output.
/// Why:
///       The `output` field and `new`'s parameter name it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SoundOutput } from "./sound_output";
/// ```
use crate::sound_output::SoundOutput;

/// What:
///      `use crate::peakcache::CacheHandle;`.
///  The synchronous handle to the persistent true-peak cache actor.
/// Why:
///       The `peaks` field's type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CacheHandle } from "./peakcache";
/// ```
use crate::peakcache::CacheHandle;

/// What:
///      `use crate::peak_swap::{...};`.
///  Import the current-track peak swap helper functions and state/result enums.
/// Why:
///       The controller owns pending current-track measurements and applies measured gains when they arrive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fallbackTrackGain, prepareTrackGain } from "./peak_swap";
/// ```
use crate::peak_swap::{
    PeakGainResult,
    PendingPeakMeasurement,
    PendingPeakStatus,
    fallback_track_gain,
    prepare_track_gain,
};
/// Import the shared late-gain movement that applies a late measured gain by at most 1 dB per second.
use truepeak_core::LateGainChange;

/// What:
///      `use crate::playback_clock::PlaybackClock;`.
///  The audible-position counters.
/// Why:
///       The `clock` field and `Controller::new` name it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlaybackClock } from "./playbackClock";
/// ```
use crate::playback_clock::PlaybackClock;

/// What:
///      `use crate::controller_audio::StagedTrack;`.
///  The next track,
/// opened early so it can follow the current one without a gap.
/// Why:
///       The `staged` field and `Controller::new` name it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StagedTrack } from "./controllerAudio";
/// ```
use crate::controller_audio::StagedTrack;

/// What:
///      `use crate::queue::Queue;`.
///  The pure play-queue model.
/// Why:
///       The `queue` field and `Queue::new()` name it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Queue } from "./queue";
/// ```
use crate::queue::Queue;

/// What:
///      `pub(crate) struct Controller { ... }`.
///  All mutable playback state,
///  owned by the worker thread.
///  Not `Send` (holds the `!Send` `Output`),
///  which is fine
///           because it never leaves this thread.
///  `pub(crate)` so `engine::run` can drive it.
///  Fields are `pub(crate)` too so the second `impl` block in `controller_audio.rs` can reach them.
/// Why:
///       Bundle the state so methods can mutate it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Controller { onUpdate; output; queue; source; producer; spec; playing; trackGain; peakGeneration; pendingPeak; peaks; clock; staged; pending; pendingPos; }
/// ```
pub(crate) struct Controller {
    /// What:
    ///      `on_update: Box<dyn Fn(Update) + Send>`.
    ///  The UI callback (a heap-boxed trait object).
    /// Why:
    ///       Push state changes back to the UI.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// onUpdate: (u: Update) => void;
    /// ```
    pub(crate) on_update: Box<dyn Fn(Update) + Send>,
    /// What:
    ///      `output: Option<Output>`.
    ///  The PipeWire output,
    ///  or `None` in silent mode.
    /// Why:
    ///       Reconfigured per track;
    ///  absent if audio init failed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// output: Output | null;
    /// ```
    pub(crate) output: Option<Box<dyn SoundOutput>>,

    /// What it takes to open an output again (`controller_lost_output.rs`).
    pub(crate) keeper: crate::controller_lost_output::OutputKeeper,
    /// What:
    ///      `queue: Queue`.
    ///  The play-queue model.
    /// Why:
    ///       Decides track order and current track.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// queue: Queue;
    /// ```
    pub(crate) queue: Queue,
    /// What:
    ///      `source_root: Option<PathBuf>`.
    ///  The directory the current queue was scanned from (`Some`),
    ///  or `None` before anything is loaded.
    /// Why:
    ///       The session persists this,
    ///  the watcher watches it,
    ///  and a rescan re-derives the queue from it.
    ///  The queue holds files;
    ///  this holds the one directory they came from,
    ///  which `expand_paths` otherwise discards.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sourceRoot: string | null;
    /// ```
    pub(crate) source_root: Option<PathBuf>,
    /// Whether the source is a list of opened songs in place of a folder (D171).
    /// True only while `source_root` is `None`;
    /// opening any folder clears it.
    pub(crate) source_is_opened_songs: bool,
    /// The songs a list of opened songs was made from,
    /// in the order named,
    /// including songs that later vanished so Undo can bring them back in place.
    /// It is empty in a folder.
    /// Why:
    /// a refresh asks each of them whether it is there,
    /// and a song that comes back returns at its old index.
    pub(crate) opened_songs: Vec<PathBuf>,
    /// The paths of `opened_songs` that the last refresh found definitively gone.
    /// Why:
    /// the visible list leaves them out while the remembered list keeps their place.
    pub(crate) opened_songs_removed: std::collections::HashSet<PathBuf>,
    /// The one refresh of opened songs in flight,
    /// if any.
    /// Why:
    /// its answers arrive from asking threads one by one and are applied on the controller thread.
    pub(crate) opened_songs_refresh: Option<crate::controller_opened_songs_asking::OpenedSongsRefresh>,
    /// Whether each folder holding an opened song may be written,
    /// as the drive's own thread answered;
    /// absent until it has.
    /// Why:
    /// the menu reads these answers on the window thread,
    /// never the disk.
    pub(crate) opened_folder_writable: std::collections::HashMap<PathBuf, bool>,
    /// Drives whose opened-song ask thread has not finished yet.
    /// Why:
    /// a silent drive is not asked again on every rescan,
    /// piling up threads in it.
    pub(crate) opened_songs_pending_drives: std::collections::HashSet<Option<PathBuf>>,
    /// Drives asked again as soon as their pending ask thread ends.
    /// Why:
    /// a refresh asked for while a drive still answers must not be lost.
    pub(crate) opened_songs_refresh_wanted: std::collections::HashSet<Option<PathBuf>>,
    /// What:
    ///      `watcher: Option<FolderWatcher>`.
    ///  The Source Root file watcher (`Some` in the running app,
    ///  `None` in unit tests and if the OS watcher failed to start).
    /// Why:
    ///       Re-pointed at the current root on open/restore so on-disk changes drive a `Rescan`;
    ///  `None` simply means no live updates.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// watcher: FolderWatcher | null;
    /// ```
    pub(crate) watcher: Option<FolderWatcher>,
    /// What the walks of the open folder tell the watcher;
    /// none without a watcher or an open folder.
    pub(crate) known_folders: Option<monochromatic_debounced_folder_watch::KnownFolders>,
    /// What:
    ///      `source: Option<Box<dyn Source>>`.
    ///  The active decoder,
    ///  or `None`.
    /// Why:
    ///       Produces the PCM we push.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// source: Source | null;
    /// ```
    pub(crate) source: Option<Box<dyn Source>>,
    /// What:
    ///      `producer: Option<HeapProd<f32>>`.
    ///  The ring-buffer write end,
    ///  or `None`.
    /// Why:
    ///       Where decoded samples go.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// producer: RingProducer | null;
    /// ```
    pub(crate) producer: Option<HeapProd<f32>>,
    /// What:
    ///      `spec: Option<AudioSpec>`.
    ///  The current track's rate/channels/duration.
    /// Why:
    ///       Drives position math and reconfigure calls.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spec: AudioSpec | null;
    /// ```
    pub(crate) spec: Option<AudioSpec>,
    /// What:
    ///      `playing: bool`.
    ///  Whether we are actively feeding audio.
    /// Why:
    ///       Pause/play gate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// playing: boolean;
    /// ```
    pub(crate) playing: bool,
    /// Whether no sound output could be opened,
    /// so that Play is answered with the reason.
    pub(crate) no_sound_output: bool,
    /// What:
    ///      `gain_change: LateGainChange`.
    ///  The playing track's current and target gain with the one-dB-per-second movement between them.
    /// Why:
    ///       A new track begins at its own gain at once while a gain that arrives during a track moves
    ///  by at most 1 dB per second.
    pub(crate) gain_change: LateGainChange,
    /// The track paths the last visible-row lookup asked for,
    /// sent to the actor as the visible search results that can start next.
    pub(crate) visible_paths: Vec<PathBuf>,
    /// What:
    ///      `peak_generation: u64`.
    ///  Monotonic identifier for each loaded current track.
    ///  `u64` is used instead of `usize` so the value is independent of platform pointer width.
    /// Why:
    ///       Stale async peak results from older tracks must not change the current track's gain.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// peakGeneration: number;
    /// ```
    pub(crate) peak_generation: u64,
    /// What:
    ///      `pending_peak: Option<PendingPeakMeasurement>`.
    ///  Optional handle to the in-flight current-track measurement.
    /// Why:
    ///       Cache misses need to be polled later,
    ///  while cache hits have no pending work.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pendingPeak: PendingPeakMeasurement | null;
    /// ```
    pub(crate) pending_peak: Option<PendingPeakMeasurement>,
    /// Receivers for running scans of tracks we have left.
    /// Their gain never applies to the new track.
    pub(crate) previous_peaks: Vec<PendingPeakMeasurement>,
    /// What:
    ///      `pending_visible_lookup: Option<PendingVisibleLookup>`.
    ///  The one visible-row lookup already sent to the cache actor,
    ///      if any.
    /// Why:
    ///       The controller polls its answer in its loop instead of waiting,
    ///  and keeps at most one request in flight so scrolling cannot pile requests up.
    pub(crate) pending_visible_lookup: Option<PendingVisibleLookup>,
    /// What:
    ///      `pending_start_decision: Option<PendingStartDecision>`.
    ///  The cached decision request sent by a table-hit start,
    ///      if any.
    /// Why:
    ///       The deck line needs the cached peak by message without delaying the start.
    pub(crate) pending_start_decision: Option<PendingStartDecision>,
    /// What:
    ///      `queued_visible_lookup: Option<VisibleTrackLookupRequest>`.
    ///  The newest visible-row lookup held until the in-flight one answers.
    /// Why:
    ///       A newer scroll replaces an older unanswered request instead of queueing another actor request.
    pub(crate) queued_visible_lookup: Option<VisibleTrackLookupRequest>,
    /// What:
    ///      `visible_lookup_generation: u64`.
    ///  Monotonic identifier of the newest visible-row lookup request.
    /// Why:
    ///       An answer whose identifier is older than the newest request is dropped.
    pub(crate) visible_lookup_generation: u64,
    /// What:
    ///      `peaks: CacheHandle`.
    ///  The synchronous handle to the persistent true-peak cache actor.
    /// Why:
    ///       Read on track load;
    ///  written by the current-track worker + background sweeps.
    ///           No `Mutex`:
    ///  the actor owns the only mutable cache state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// peaks: CacheHandle;
    /// ```
    pub(crate) peaks: CacheHandle,
    /// What:
    ///      `clock: PlaybackClock`.
    ///  The audible position of the current ring buffer:
    ///  frames pushed minus frames the output has not consumed yet,
    ///  plus the track frame the ring started at,
    ///  and the end-of-track drain flag.
    /// Why:
    ///       The decoder runs up to one ring ahead of the speakers,
    ///  so position and the track-end decision must follow what the output consumed,
    ///  not what was pushed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// clock: PlaybackClock;
    /// ```
    pub(crate) clock: PlaybackClock,
    /// What:
    ///      `staged: Option<StagedTrack>`.
    ///  The next track when it was opened while the current one is still audible
    ///  (same sample rate and channels,
    /// so it plays on in the same ring buffer),
    /// else `None`.
    /// Why:
    ///       The queue keeps pointing at the audible track until the output consumes its last frame;
    ///  this field is what tells the controller a join is waiting to be announced.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// staged: StagedTrack | null;
    /// ```
    pub(crate) staged: Option<StagedTrack>,
    /// Where background sweeps and re-analyses send their reports.
    pub(crate) sweep_sink: SweepSink,
    /// Generation of the newest queue load;
    /// reports from older generations are dropped.
    pub(crate) analysis_generation: u64,
    /// Files taken by every sweep of this controller,
    /// kept across queue loads so that a newer sweep reads nothing an earlier one read.
    pub(crate) shared_by_sweeps: Arc<crate::measure::shared_by_sweeps::SharedBySweeps>,
    /// Holds the sign up from an opening or a seek until the sound ring is full,
    /// so that no
    /// background reader asks the drive for more until then.
    pub(crate) heard_until_sound: Option<crate::what_is_heard_goes_first::Heard>,
    /// The last failed version of each file.
    /// A replacement or a successful decode allows a new report.
    pub(crate) reported_unplayable: crate::folder_question::ReportedFailures,
    /// The file the decoder was opened on and the fingerprint it had then,
    /// so a change of that file is noticed (D113).
    pub(crate) loaded_file: Option<(PathBuf, u64)>,
    /// The files held in memory:
    /// the one that is heard and the one that can come next.
    pub(crate) read_ahead: crate::read_ahead::ReadAhead,
    /// At most one refresh sweep runs;
    /// requests that arrive meanwhile become one follow-up (D113).
    pub(crate) refresh: crate::refresh_coalescer::RefreshCoalescer,
    /// What:
    ///      `pending: Vec<f32>`.
    ///  Gained samples decoded but not yet fully pushed.
    /// Why:
    ///       Resume pushing them next cycle instead of dropping audio.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pending: number[];
    /// ```
    pub(crate) pending: Vec<f32>,
    /// What:
    ///      `pending_pos: usize`.
    ///  How many of `pending` are already pushed.
    /// Why:
    ///       Push the remainder `pending[pending_pos..]` next time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pendingPos: number;
    /// ```
    pub(crate) pending_pos: usize,
    /// What:
    ///      `pub(crate) restore_run: Option<crate::controller::controller_restore::RestoreRun>`.
    ///  The restore attempt still waiting for its walk or keystore answer.
    ///  This is `None` when no restore is running.
    /// Why:
    ///       The engine thread owns the restore state and polls the worker events here.
    pub(crate) restore_run: Option<controller_restore::RestoreRun>,
    /// What:
    ///      `pub(crate) restore_notice_wait: Option<controller_restore::RestoreNoticeWait>`.
    ///  The finished restore's worker-event receiver kept until its pending first-album notice follows the late keystore answer.
    ///  This is `None` when no notice waits for a late keystore answer.
    /// Why:
    ///       the walk can finish before the keystore answer event reaches the controller,
    ///  and keeping the receiver lets the notice still follow the answer without delaying restore completion.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// restoreNoticeWait: RestoreNoticeWait | null;
    /// ```
    pub(crate) restore_notice_wait: Option<controller_restore::RestoreNoticeWait>,
    /// What:
    ///      `pub(crate) restore_generation: u64`.
    ///  Monotonic identifier for each restore attempt.
    /// Why:
    ///       Events from an older restore whose receivers were dropped can be ignored.
    pub(crate) restore_generation: u64,
    /// What:
    /// `pub(crate) music_folder_start: MusicFolderStart` keeps the async cache worker,
    /// the running look and the pending open.
    /// Why:
    /// the controller sends requests and handles answers without waiting for a slow folder.
    pub(crate) music_folder_start: crate::controller_music_folder::MusicFolderStart,
    /// What:
    /// `pub(crate) folder_questions: FolderQuestions` records the question asked of the drive on a thread of its
    /// own,
    /// and what changed since.
    /// Why:
    /// a rescan,
    /// a refresh and a plain open must not hold up this thread,
    /// which fills the audio ring.
    pub(crate) folder_questions: crate::controller_folder_questions::FolderQuestions,
    /// The wait for a folder that has not answered or is not there.
    pub(crate) folder_wait: Option<crate::controller_waiting_for_the_folder::FolderWait>,
    /// The watch that tells when the open folder goes away.
    pub(crate) folder_presence: Option<crate::folder_presence::FolderPresence>,
    /// The watch on the drive of the opened folder and what was let go for an eject.
    pub(crate) drive: crate::controller_drive_leaving::DriveState,
    /// Failures to open files that wait for a look at the folder before anything is said.
    pub(crate) waiting_failures: crate::controller_folder_gone::WaitingFailures,
    /// The last listening state the music folder did not take,
    /// written when a folder that was away is back.
    pub(crate) listening_owed: Option<truepeak_core::appended_records::ListeningState>,
    /// Listening state waiting for the debounce to end.
    pub(crate) listening_pending: Option<truepeak_core::appended_records::ListeningState>,
    /// Nanosecond time when the waiting listening state is due.
    pub(crate) listening_due_nanos: Option<u64>,
    /// Last listening state sent,
    /// as its relative path bytes and position bits.
    pub(crate) listening_last_sent: Option<(Vec<u8>, u64)>,
    /// When that state was written,
    /// so that the session file saved after it carries the same time.
    pub(crate) listening_last_sent_at_nanos: Option<u64>,
    /// Path of the track last loaded,
    /// so a different one counts as a track change.
    pub(crate) listening_loaded_path: Option<PathBuf>,
    /// The sealed name of the selected track,
    /// as far as the peak cache has answered.
    pub(crate) sealed_selection: crate::controller_sealed_selection::SealedSelection,
    /// A restored session's sealed track that is still being opened.
    pub(crate) selection_open: Option<crate::controller_sealed_selection::PendingSelection>,
    /// A listening state that waits for its track's sealed name before it is stored.
    pub(crate) listening_unsealed: Option<truepeak_core::appended_records::ListeningState>,
    /// Test-only clock the tests move instead of waiting.
    #[cfg(test)]
    pub(crate) listening_test_now_ns: Option<u64>,
    /// Test-only app and home folders for the music-folder cache.
    #[cfg(test)]
    pub(crate) music_folder_test_paths: Option<(PathBuf, PathBuf)>,
    /// Test-only hooks for the cache folder operations.
    #[cfg(test)]
    pub(crate) music_folder_test_hooks: Option<Arc<crate::music_folder_library_service::DesktopTestHooks>>,
    /// Test-only stand-in for the mount points,
    /// asking and wait of named paths.
    #[cfg(test)]
    pub(crate) named_paths_how: Option<crate::named_paths::HowToLook>,
}

/// What:
///      `impl Controller { ... }`.
///  The command/state half of the behaviour.
/// Why:
///       Construction,
///  the playing flag and the measurement kickoff.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Controller { /* new, emit, set_playing, start_queue_measurement, after_move */ }
/// ```
impl Controller {
    /// What:
    ///      `pub(crate) fn new(on_update: Box<dyn Fn(Update) + Send>, output: Option<Output>, peaks: CacheHandle) -> Controller`.
    ///           Build initial state (empty queue,
    ///  nothing playing,
    ///  full track gain) around an INJECTED cache handle.
    ///  `pub(crate)` so `engine::run` can construct it.
    /// Why:
    ///       Starting point for the worker.
    ///  The cache is injected (not opened here) so
    ///           production passes `CacheHandle::open()` while tests pass a throwaway or
    ///           degraded handle and never touch the real config dir.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(onUpdate, output, peaks) { ... }
    /// ```
    pub(crate) fn new(
        on_update: Box<dyn Fn(Update) + Send>,
        output: Option<Box<dyn SoundOutput>>,
        peaks: CacheHandle,
    ) -> Controller {
        // What:     `Controller { ... }`. Struct literal. `Queue::new()` empty queue;
        //           gain starts at 1.0; `peaks` is the injected cache handle (field
        //           shorthand). Tail -> return.
        // Why:      A clean idle state with the cache ready.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { onUpdate, output, queue: new Queue(), source: null, producer: null,
        //          spec: null, playing: false, trackGain: 1, peaks,
        //          clock: new PlaybackClock(), staged: null, pending: [], pendingPos: 0 };
        // ```
        return Controller {
            on_update,
            output,
            keeper: Default::default(),
            queue: Queue::new(),
            source_root: None,
            source_is_opened_songs: false,
            opened_songs: Vec::new(),
            opened_songs_removed: std::collections::HashSet::new(),
            opened_songs_refresh: None,
            opened_folder_writable: std::collections::HashMap::new(),
            opened_songs_pending_drives: std::collections::HashSet::new(),
            opened_songs_refresh_wanted: std::collections::HashSet::new(),
            watcher: None,
            known_folders: None,
            source: None,
            producer: None,
            spec: None,
            playing: false,
            no_sound_output: false,
            gain_change: LateGainChange::new(0, 0, fallback_track_gain()),
            visible_paths: Vec::new(),
            peak_generation: 0,
            pending_peak: None,
            previous_peaks: Vec::new(),
            pending_start_decision: None,
            pending_visible_lookup: None,
            queued_visible_lookup: None,
            visible_lookup_generation: 0,
            peaks,
            clock: PlaybackClock::new(),
            staged: None,
            sweep_sink: noop_sink(),
            analysis_generation: 0,
            shared_by_sweeps: Arc::default(),
            heard_until_sound: None,
            reported_unplayable: Default::default(),
            loaded_file: None,
            // `default()` is the empty value: nothing held.
            read_ahead: crate::read_ahead::ReadAhead::default(),
            refresh: crate::refresh_coalescer::RefreshCoalescer::default(),
            pending: Vec::new(),
            pending_pos: 0,
            restore_run: None,
            restore_notice_wait: None,
            restore_generation: 0,
            sealed_selection: Default::default(),
            selection_open: None,
            listening_unsealed: None,
            music_folder_start: crate::controller_music_folder::MusicFolderStart::new(),
            folder_questions: crate::controller_folder_questions::FolderQuestions::default(),
            folder_wait: None,
            folder_presence: None,
            drive: Default::default(),
            waiting_failures: Default::default(),
            listening_owed: None,
            listening_pending: None,
            listening_due_nanos: None,
            listening_last_sent: None,
            listening_last_sent_at_nanos: None,
            listening_loaded_path: None,
            #[cfg(test)]
            listening_test_now_ns: None,
            #[cfg(test)]
            music_folder_test_paths: None,
            #[cfg(test)]
            music_folder_test_hooks: None,
            #[cfg(test)]
            named_paths_how: None,
        };
    }

    /// What:
    ///      `pub(crate) fn emit(&self, update: Update)`.
    ///  Call the UI callback.
    ///           `pub(crate)` because `controller_audio.rs` also emits.
    /// Why:
    ///       One place to push updates out.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emit(update) { this.onUpdate(update); }
    /// ```
    pub(crate) fn emit(
        &self,
        update: Update,
    ) {
        // What:     `(self.on_update)(update);`. Call the boxed closure. The parens make it
        //           call the field, not a method.
        // Why:      Deliver the update to the UI.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.onUpdate(update);
        // ```
        //
        // What:     `match &update { ... }`. Log the two updates that tell the listener where playback is.
        // Why:      Comparing these lines with the recorded audio is how the audible position was measured;
        //           `debug` keeps the default `info` log quiet.
        match &update {
            Update::Position(secs) => tracing::debug!(secs = *secs, "position update emitted"),
            Update::NowPlaying {
                name,
                ..
            } => tracing::debug!(name = %name, "now playing emitted"),
            _ => {}
        }
        (self.on_update)(update);
    }

    /// What:
    ///      `pub(crate) fn prepare_peak_for_path(&mut self, path: &Path, spec: AudioSpec)`.
    ///  Start the loaded track's gain from the cache's in-memory table on this thread.
    /// Why:
    ///       A start must never wait for the cache actor;
    ///  a table hit starts at its saved gain and asks nothing more,
    ///  while a miss starts at the ceiling gain and starts the measuring worker.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// preparePeakForPath(path: string, spec: AudioSpec): void { ... }
    /// ```
    pub(crate) fn prepare_peak_for_path(
        &mut self,
        path: &Path,
        spec: AudioSpec,
    ) {
        self.peak_generation = self.peak_generation.wrapping_add(1);
        let generation = self.peak_generation;
        self.retire_pending_peak();
        self.pending_start_decision = None;
        // What:     Read the saved gain from the lock-free table on the controller's own thread.
        // Why:      A start reads memory instead of sending a cache request that could wait behind a busy actor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const savedGain = this.peaks.gainOfPath(path);
        // ```
        let saved_gain: Option<f32> = self.known_gain(path);
        match saved_gain {
            Some(gain) => {
                // What:     Start the track at the saved gain with no later change.
                // Why:      A start that found its gain asks nothing more, so its level stays where it is.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.gainChange.startTrack(spec.rate, spec.channels, gain); this.pendingPeak = null;
                // ```
                self.gain_change.start_track(spec.rate, spec.channels, gain);
                self.pending_peak = None;
                // What:     Ask the actor for the cached decision by message without waiting.
                // Why:      The table holds only the gain, so the deck line still needs the cached peak.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.requestStartDecision(path, generation);
                // ```
                self.request_start_decision(path, generation);
            }
            None => {
                // What:     Start at the ceiling gain and spawn the measuring worker for the miss.
                // Why:      The track plays at once at -1 dBTP, and the worker asks the cache before measuring.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.gainChange.startTrack(spec.rate, spec.channels, fallbackTrackGain());
                // this.pendingPeak = prepareTrackGain(path, this.peaks, generation, Worker.current);
                // ```
                self.gain_change
                    .start_track(spec.rate, spec.channels, fallback_track_gain());
                if self.music_folder_start.library.is_some()
                    && self.music_folder_start.folder_writable.is_none()
                {
                    self.music_folder_start.deferred_peak_path = Some(path.to_path_buf());
                    self.tell_startable_tracks();
                    return;
                }
                let pending = prepare_track_gain(
                    path,
                    &self.peaks,
                    generation,
                    thread::current(),
                    Arc::clone(&self.music_folder_start.private_levels),
                    self.music_folder_start.measure_notify.clone(),
                );
                self.pending_peak = Some(pending);
            }
        }
        // What:     Tell the actor which tracks can start next after this start changed the current track.
        // Why:      The table keeps and fills those tracks before the rest of the library.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.tellStartableTracks();
        // ```
        self.tell_startable_tracks();
    }

    /// What:
    ///      `fn apply_peak_result(&mut self, result: PeakGainResult) -> bool`.
    ///           Apply a measured gain only when its generation matches the current track.
    /// Why:
    ///       Old measurement workers may finish after the user changes tracks;
    ///  their cache writes are useful,
    ///  but their playback result is stale.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// applyPeakResult(result: PeakGainResult): boolean { ... }
    /// ```
    fn apply_peak_result(
        &mut self,
        result: PeakGainResult,
    ) -> bool {
        // What:     `if result.generation != self.peak_generation { return false; }`.
        //           Compare worker generation to the current track generation.
        // Why:      Ignore stale results without disturbing the current fallback or gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (result.generation !== this.peakGeneration) return false;
        // ```
        if result.generation != self.peak_generation {
            return false;
        }
        // What:     `self.gain_change.set_measured_gain(result.gain);`. Hand over the late measured gain.
        // Why:      The level moves to it by at most 1 dB per second, or takes it at once while no sound of the
        //           track has been made, as with a restored track that waits paused.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gainChange.setMeasuredGain(result.gain);
        // ```
        self.gain_change.set_measured_gain(result.gain);
        // What:     `true`. Tail expression returns success.
        // Why:      Let callers know a live current-track result was applied.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
        return true;
    }

    /// What:
    ///      `fn handle_peak_status(&mut self, status: PendingPeakStatus) -> bool`.
    ///           Convert a pending measurement status into controller state updates.
    /// Why:
    ///       Polling applies one ready/pending/closed handling for every status.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// handlePeakStatus(status: PendingPeakStatus): boolean { ... }
    /// ```
    fn handle_peak_status(
        &mut self,
        status: PendingPeakStatus,
    ) -> bool {
        // What:     `match status { ... }`. Branch on ready, still pending, or closed.
        // Why:      Each state affects `pending_peak` differently.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (status.kind) { /* ready, pending, closed */ }
        // ```
        match status {
            // What:     `PendingPeakStatus::Ready(result) => { ... }`. A worker result
            //           is available.
            // Why:      Consume the pending handle and maybe apply the gain.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.pendingPeak = null;
            // return this.applyPeakResult(result);
            // ```
            PendingPeakStatus::Ready(result) => {
                self.pending_peak = None;
                self.publish_decision_measure(&result.path, &result.decision);
                return self.apply_peak_result(result);
            }
            // What:     `PendingPeakStatus::Pending => false`. No result yet.
            // Why:      Keep the pending handle and fallback gain unchanged.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return false;
            // ```
            PendingPeakStatus::Pending => return false,
            // What:     `PendingPeakStatus::Closed => { ... }`. Worker ended without
            //           a result.
            // Why:      Stop polling, and retain the fallback gain already in place.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.pendingPeak = null;
            // return false;
            // ```
            PendingPeakStatus::Closed => {
                self.pending_peak = None;
                return false;
            }
        }
    }

    /// What:
    ///      `pub(crate) fn poll_pending_peak(&mut self) -> bool`.
    ///  Poll the current-track measurement once without blocking.
    /// Why:
    ///       The engine loop calls this before pumping audio so a newly landed
    ///           measurement affects the next decoded chunk.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pollPendingPeak(): boolean { ... }
    /// ```
    pub(crate) fn poll_pending_peak(&mut self) -> bool {
        self.collect_previous_peaks();
        let published_start_decision = self.poll_start_decision();
        // What:     `let status = match self.pending_peak.as_ref() { ... }`. Borrow the
        //           optional pending handle and poll it, or return if none exists.
        // Why:      Avoid moving the receiver unless a ready or closed status tells us to
        //           clear it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const status = this.pendingPeak?.tryResult(); if (!status) return false;
        // ```
        let status = match self.pending_peak.as_ref() {
            // What:     `Some(pending) => pending.try_result()`. Poll the receiver.
            // Why:      Check whether the worker has sent a gain.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // status = pending.tryResult();
            // ```
            Some(pending) => pending.try_result(),
            // What:     `None => return false`. No in-flight current-track measurement.
            // Why:      Nothing to apply.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return false;
            // ```
            None => return published_start_decision,
        };
        // What:     `self.handle_peak_status(status)`. Apply common status handling.
        //           Tail expression returns whether a current gain was applied.
        // Why:      Keeps the status handling in one place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.handlePeakStatus(status);
        // ```
        return self.handle_peak_status(status) || published_start_decision;
    }

    /// What:
    ///      `fn set_playing(&mut self, on: bool)`.
    ///  Set the flag and tell the UI.
    /// Why:
    ///       Keep the play/pause button in sync.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setPlaying(on: boolean): void { ... }
    /// ```
    pub(crate) fn set_playing(
        &mut self,
        on: bool,
    ) {
        // What:     No wait before marking playback on. A pending true-peak measurement
        //           keeps the fallback gain, and the engine loop swaps the exact gain in later.
        // Why:      Play from pause must not add up to a second of silence while the
        //           measurement runs, since the ring buffer is empty at that point.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // no wait: the fallback gain is already in place
        // ```
        // What:     `self.playing = on;`. Update the gate.
        // Why:      Pump respects it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.playing = on;
        // ```
        let was_playing: bool = self.playing;
        self.playing = on;
        // Nothing is waited for when playback stops.
        if !on {
            self.heard_until_sound = None;
        }
        if was_playing && !on {
            self.flush_listening_state_now();
        }
        // What:     `if let Some(output) = self.output.as_ref() { output.set_playing(on); }`.
        //           Tell the audio output (no-op in silent mode). `.as_ref()` borrows the
        //           `Option<Output>` as `Option<&Output>`.
        // Why:      The realtime callback reacts instantly: on pause it stops draining the
        //           ring buffer and emits silence, so buffered audio does not keep playing
        //           (the pause-delay bug).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.output?.setPlaying(on);
        // ```
        if let Some(output) = self.output.as_ref() {
            output.set_playing(on);
        }
        // What:     `self.emit(Update::Playing(on));`. Mirror to the UI.
        // Why:      Visual state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.emit({ kind: "playing", on });
        // ```
        self.emit(Update::Playing(on));
    }

    /// What:
    ///      `fn emit_no_track(&self)`.
    ///  Tell the UI that NOTHING is current:
    ///  a cleared now-playing label and a reset seek bar.
    ///  `&self` is a SHARED (read-only) borrow
    ///           (we only send messages,
    ///  never mutate state here).
    /// Why:
    ///       The desktop's `current-index` and `track-name` UI properties change ONLY via a `NowPlaying` emit,
    ///  so clearing the queue cursor is not enough;
    ///  we must also push the "nothing playing" view on a normal open or a no-selection restore.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emitNoTrack(): void {
    ///   this.emit({ kind: "nowPlaying", index: null, name: "", duration: 0 });
    ///   this.emit({ kind: "position", secs: 0 });
    /// }
    /// ```
    pub(crate) fn emit_no_track(&self) {
        // What:     `self.emit(Update::NowPlaying { index: None, name: String::new(), duration: 0.0 });`.
        //           Struct-variant literal: `index: None` is the absent `Option<usize>` (the UI
        //           maps it to its -1 "no highlight" sentinel); `String::new()` builds a fresh
        //           empty OWNED `String` (sibling: a borrowed `&str`; the field is owned); and
        //           `0.0` is an `f64` zero duration.
        // Why:      Blank the now-playing label (the window title then falls back to "Music
        //           Player") and drop any row highlight.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.emit({ kind: "nowPlaying", index: null, name: "", duration: 0 });
        // ```
        self.emit(Update::NowPlaying {
            index: None,
            name: String::new(),
            duration: 0.0,
        });
        // What:     `self.emit(Update::Position(0.0));`. Tuple-variant carrying an `f64` `0.0`.
        // Why:      Snap the seek bar to the start so no stale position lingers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.emit({ kind: "position", secs: 0 });
        // ```
        self.emit(Update::Position(0.0));
    }


    /// What:
    ///      `pub(crate) fn after_move(&mut self, moved: Option<usize>)`.
    ///  Shared follow-up for Next/Prev/natural-end:
    ///  load the new current track,
    ///  or stop at the end.
    ///  `pub(crate)` so `on_track_end` (in `controller_audio.rs`) can call it.
    /// Why:
    ///       Avoid duplicating the load-or-stop logic.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// afterMove(moved: number | null): void { ... }
    /// ```
    pub(crate) fn after_move(
        &mut self,
        moved: Option<usize>,
    ) {
        // What:     `match moved { ... }`. `Some` = a track to load; `None` = end.
        // Why:      Two outcomes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (moved != null) { ... } else { ... }
        // ```
        match moved {
            // What:     `Some(_) => { if !self.load_current() { self.set_playing(false); } }`.
            //           Load it; stop if loading failed. `_` ignores the index.
            // Why:      Keep the current playing state when a track loads.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!this.loadCurrent()) this.setPlaying(false);
            // ```
            Some(_) => self.load_after_a_move(),
            // What:     `None => self.stop_at_scope_end()`. Nothing follows: stop, and put the cursor back on the first
            //           track of the scope, loaded and paused.
            // Why:      D2: In order stops at the end of the folder. Play then starts the folder again from the top.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // else this.stopAtScopeEnd();
            // ```
            None => self.stop_at_scope_end(),
        }
    }
}

/// What:
///      `#[cfg(test)] #[path = "controller_tests.rs"] mod tests;` declares a
///           test-only child module loaded from the sibling file.
/// Why:
///       Keep controller peak-swap tests beside the controller without adding production code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test runner imports controller.unit.test.ts only for tests
/// ```
#[cfg(test)]
#[path = "controller_tests.rs"]
mod tests;

/// What:
///      `#[cfg(test)] #[path = "controller_restore_tests.rs"] mod restore_tests;`
///  pulls in the restore timing tests from the sibling file.
/// Why:
///       Keep the restore tests beside the controller without adding production code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test runner imports controllerRestore.test.ts only for tests
/// ```
#[cfg(test)]
#[path = "controller_restore_tests.rs"]
mod restore_tests;

/// Unit tests of the gain table start path and late-gain movement.
#[cfg(test)]
#[path = "controller_gain_tests.rs"]
mod gain_tests;
