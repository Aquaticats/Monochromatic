//! Parallel background queue true-peak measurement,
//! with progress and per-track reports.
//!
//! On every queue load the controller starts a background sweep over the queue.
//!  The sweep runs in two phases.
//!  First,
//! a peek reads each track's cached decision and header length and reports them at once,
//! so rows show their length before any decode.
//!  Then the measure phase fans out one worker per logical core over the non-current tracks:
//!  each worker claims tracks from a shared atomic cursor,
//!  skips the ones already cached,
//!  and decodes the rest to measure their true peak,
//!  storing each result through the `CacheHandle` and reporting it to the window.
//!  Workers run at idle OS scheduling priority,
//!  so they saturate every core when the machine is otherwise free yet yield to the realtime audio thread
//! and the UI.
//!  Every reply goes through a `SweepSink` tagged with the sweep's generation,
//! so the controller drops reports from a sweep that a newer queue load has replaced.
//!  Sweeps are never cancelled.
//!  The current track is handled by `peak_swap`,
//!  because the track change must not wait for
//! that one visible result.

/// What:
///      `use std::collections::HashSet;`.
///  The set of exact fingerprints the sweep skips.
/// Why:
///       The skip-check is one lookup against a snapshot taken when the sweep starts.
use std::collections::HashSet;

/// What:
///      `use std::path::{Path, PathBuf};`.
///  Track paths,
/// borrowed and owned.
/// Why:
///       The sweep hands owned paths to its reports and borrows them while it decodes.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///      `use std::sync::Arc;`.
///  Shared ownership for the sweep's inputs.
/// Why:
///       Every worker reads the same track list,
/// cursor and snapshot.
use std::sync::{
    Arc,
    Mutex,
    atomic::AtomicBool,
};

/// What:
///      `use std::sync::atomic::{AtomicUsize, Ordering};`.
///  The shared cursor and visit counter.
/// Why:
///       Workers claim tracks and count visits without a lock.
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};

/// What:
///      `use std::thread;` and `use std::time::{Duration, Instant};`.
///  Spawning workers and throttling progress reports.
/// Why:
///       Progress is reported at most every quarter second so the window is not flooded.
use std::thread;
/// Imports the duration and instant types that time the sweep's progress reports.
use std::time::{
    Duration,
    Instant,
};

/// Imports the peak cache module and its handle that the sweep reads and writes.
use crate::peakcache::{
    self,
    CacheHandle,
};

/// What:
///      `use crate::sweep_gate::{Admission, SweepGate};`.
///  The pause gate and its answer.
/// Why:
///       Each worker passes the gate before it claims a track (D107).
use crate::sweep_gate::{
    Admission,
    SweepGate,
};

/// Import the queue's names,
/// whose page index a sweep reads.
use crate::queue_names::QueueNames;

/// What:
///      `use crate::sweep_report::{SweepJob, SweepReport, SweepSink};`.
///  The job the controller starts and the reports the sweep sends back.
/// Why:
///       One job description keeps the spawn signature small.
use crate::sweep_report::{
    SweepJob,
    SweepReport,
    SweepSink,
};

/// What:
/// `mod thread_idle_priority;` the per-platform request that a sweep thread run at the
/// machine's idle tier (`src/measure/thread_idle_priority.rs`).
/// Why:
/// the sweep is CPU-bound and must yield to the audio thread and the window,
/// and each platform answers that request in its own vocabulary,
/// so the four answers sit together apart from the sweep itself.
mod thread_idle_priority;
/// Which files the sweeps have taken (`src/measure/tracks_taken_by_sweeps.rs`).
pub(crate) mod tracks_taken_by_sweeps;
/// How many files are read at once (`src/measure/how_many_readers.rs`).
pub(crate) mod how_many_readers;
/// Whose turn it is to read (`src/measure/reading_turns.rs`).
mod reading_turns;
/// How long a silent question still counts,
/// shared with the walk's questions.
pub(crate) use reading_turns::STALLED_AFTER;
/// Reads that wait their turn (`src/measure/paced_reads.rs`).
pub(crate) mod paced_reads;
/// What the sweeps of one controller share (`src/measure/shared_by_sweeps.rs`).
pub(crate) mod shared_by_sweeps;
/// Page-first peek reporting helpers (`src/measure/page_peek.rs`).
mod page_peek;

/// Imports the idle-tier request that the coordinator and every worker make before decoding.
use self::thread_idle_priority::lower_current_thread_to_idle;
/// Import the table of taken files and its answer.
/// What:
///     `Claim` is declared in the child file `measure/tracks_taken_by_sweeps.rs`.
/// Why:
///     Each worker asks the table before it reads a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Claim } from './measure/tracks_taken_by_sweeps';
/// ```
/// Waiting for one sweep's workers to end (`src/measure/waiting_for_the_workers_to_end.rs`).
mod waiting_for_the_workers_to_end;
/// Import the event that counts one ended worker and the wait for them.
/// What:
///     `Finished` sends once when dropped;
///     `wait_for_workers` watches those events and the stalled readers.
/// Why:
///     the coordinator keeps them out of its own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Finished, waitForWorkers } from "./measure/waiting_for_the_workers_to_end";
/// ```
use self::waiting_for_the_workers_to_end::{
    Finished,
    wait_for_workers,
};
/// Measuring one taken track (`src/measure/one_track.rs`).
mod one_track;
/// Import the step a worker does for one track.
use self::one_track::measure_one;
/// Import the answers of the table of taken files,
/// which the tests use.
#[cfg(test)]
use self::tracks_taken_by_sweeps::Claim;
/// Import what the sweeps share.
use self::shared_by_sweeps::SharedBySweeps;


/// What:
///      `const PROGRESS_INTERVAL: Duration = Duration::from_millis(250);`.
///  The minimum time between two progress reports from one worker.
/// Why:
///       A quarter second keeps the count moving without a report per skipped track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROGRESS_INTERVAL_MS = 250;
/// ```
const PROGRESS_INTERVAL: Duration = Duration::from_millis(250);

/// Starting a sweep on its thread.
mod spawn_sweep;
/// Import the two ways a sweep is started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnQueueMeasurement, spawnQueueMeasurementOf } from './measure/spawn_sweep';
/// ```
pub(crate) use spawn_sweep::{spawn_queue_measurement, spawn_queue_measurement_of};

/// What:
///      `struct SweepShared { tracks, cursor, visited, cache, known, sink, generation }`.
///  The state every worker of one sweep reads and updates.
/// Why:
///       One shared value keeps the worker signature to one argument and makes the sweep's inputs explicit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SweepShared = { tracks: readonly string[]; cursor: AtomicInt; visited: AtomicInt; cache: CacheHandle; known: Set<bigint>; sink: SweepSink; generation: number };
/// ```
struct SweepShared {
    /// Non-current tracks in queue order,
    /// shared read-only.
    tracks: Arc<[PathBuf]>,
    /// Next index a worker will claim.
    cursor: AtomicUsize,
    /// Tracks visited so far,
    /// whether skipped,
    /// measured,
    /// or failed.
    visited: AtomicUsize,
    /// Handle the decisions are stored through.
    cache: CacheHandle,
    /// Paths the sweep's page lookups found to carry an exact decision.
    known: HashSet<PathBuf>,
    /// Where reports go,
    /// tagged with the generation.
    sink: SweepSink,
    /// Generation of the queue load that started this sweep.
    generation: u64,
    /// Pause gate every worker passes before it claims a track (D107).
    gate: Arc<SweepGate>,
    /// What every sweep of this controller shares.
    sweeps: Arc<SharedBySweeps>,
    /// This sweep's number among the turns.
    number: u64,
    /// Set once the coordinator has reported the end,
    /// so a late file reports for itself.
    ended: AtomicBool,
    /// Files that could not be decoded,
    /// reported together when the sweep ends.
    failed: Mutex<Vec<PathBuf>>,
    /// True for a refresh sweep,
    /// which reports no progress.
    quiet: bool,
    /// Called with each newly measured track and its decision.
    on_measured: Option<crate::sweep_report::MeasureNotify>,
    /// Whether levels belong in the private cache because the music folder cannot be written.
    private_levels: Arc<AtomicBool>,
    /// Whether the page peek found the cache not open,
    /// so a worker asks the cache again before measuring.
    cache_unavailable: bool,
}

/// What:
///      `fn run_sweep(job: SweepJob)`.
///  The detached coordinator:
/// peek every track,
/// then measure the non-current ones with a fan-out.
/// Why:
///       The peek makes lengths and cached peaks visible at once;
/// the fan-out measures the rest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runSweep(job: SweepJob): void { peekAll(job); measureAll(job); }
/// ```
fn run_sweep(job: SweepJob) {
    // What:     `lower_current_thread_to_idle();`. Put the sweep coordinator in the idle class.
    // Why:      It probes every track at normal priority before any worker starts. Idle keeps
    //           that probe pass and the workers it starts behind playback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lowerCurrentThreadToIdle();
    // ```
    lower_current_thread_to_idle();
    // What:     from here on this thread's reads wait while something is to be heard.
    // Why:      Looking up lengths reads file headers from the same drive.
    paced_reads::step_aside(Arc::clone(&job.sweeps.turns));
    // What:     Holds every path found to carry a final non-estimate decision during this sweep's page lookups.
    // Why:      The workers skip these rows without a second whole-cache snapshot or per-file lookup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const known = new Set<string>();
    // ```
    let use_private: bool = job.private_levels.load(Ordering::Acquire);
    let mut known: HashSet<PathBuf> = HashSet::new();
    let mut cache_unavailable: bool = false;
    page_peek::note_known_levels(&job, &mut known);
    // A refresh sweep (D113) leaves the rows as they are; only what it newly measures or fails is reported.
    if !job.quiet {
        // What:     Peek every page in display order and collect the exact rows from the same decisions.
        // Why:      The peek is page-first and the sweep's exactness check comes from that one lookup per page.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // reportPeekedPages(job, known);
        // ```
        if use_private {
            cache_unavailable = !page_peek::report_peeked_pages(&job, &mut known);
        } else {
            page_peek::report_known_facts(&job, &job.tracks, &mut known);
        }
    } else if !job.announce.is_empty() {
        if use_private {
            // A refresh announces the files that are new to the list by peek, so their rows have a length at once (D113).
            page_peek::report_peeked_measures(&job.announce, &job);
        } else {
            page_peek::report_known_facts(&job, &job.announce, &mut known);
        }
    }
    // What:     `let measure_tracks = job.tracks minus the current track`. The tracks the fan-out visits.
    // Why:      The current track is measured by `peak_swap`, so the sweep leaves it alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const measureTracks = job.tracks.filter((p) => p !== job.current);
    // ```
    let mut measure_tracks: Vec<PathBuf> = Vec::new();
    for path in &job.tracks {
        if job.current.as_ref() != Some(path) {
            measure_tracks.push(path.clone());
        }
    }
    // What:     Count the tracks the workers will visit.
    // Why:      The count sizes the worker fan-out and the progress reports.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const total = measureTracks.length;
    // ```
    let total: usize = measure_tracks.len();
    // What:     For a quiet refresh, ask the cache once per page for the exact rows of the changed files.
    // Why:      The loading sweep already filled `known` from its page-first peek; a quiet sweep skipped that peek.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (job.quiet && total > 0) known = job.cache.knownPaths(measureTracks);
    // ```
    if job.quiet && total > 0 && use_private {
        let lookup = job.cache.lookup_page_with_fit(&measure_tracks);
        cache_unavailable = !lookup.available;
        for (index, path) in measure_tracks.iter().enumerate() {
            if let Some(Some(decision)) = lookup.decisions.get(index)
                && decision.kind != truepeak_core::DecisionKind::ProbeEstimate
            {
                known.insert(path.clone());
            }
        }
    }
    // What:     `let shared = Arc::new(SweepShared { ... })`. Build the shared state around the known set.
    // Why:      One set serves every worker; the cursor and visit counter start at zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shared = { tracks, cursor: 0, visited: 0, cache, known, sink, generation };
    // ```
    let shared = Arc::new(SweepShared {
        tracks: measure_tracks.into(),
        cursor: AtomicUsize::new(0),
        visited: AtomicUsize::new(0),
        cache: job.cache.clone(),
        known,
        sink: Arc::clone(&job.sink),
        generation: job.generation,
        gate: Arc::clone(&job.gate),
        number: job.sweeps.turns.number_a_sweep(),
        sweeps: Arc::clone(&job.sweeps),
        ended: AtomicBool::new(false),
        failed: Mutex::new(Vec::new()),
        quiet: job.quiet,
        on_measured: job.on_measured,
        private_levels: Arc::clone(&job.private_levels),
        cache_unavailable,
    });
    // What:     `report_progress(&shared, 0)` when there is work. Show the bar as the analysis starts.
    // Why:      D26: the scan bar appears when analysis starts and leaves when it finishes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (total > 0) sink({ kind: "progress", done: 0, total });
    // ```
    if total > 0 && !job.quiet {
        report_progress(&shared, 0);
    }
    // What:     `let workers = worker_count(total);`. The fan-out width.
    // Why:      One per core, never more than there are tracks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workers = workerCount(total);
    // ```
    let workers = worker_count(total);
    tracing::info!(
        tracks = total,
        workers,
        generation = job.generation,
        listed = job.listed,
        "warming sweep started"
    );
    // What:     `mpsc::channel` is a queue from many senders to one receiver. Each worker gets a
    //           `Finished` that sends on it when dropped, also when the worker panics.
    // Why:      The coordinator must not join: a file that does not answer would hold up the end of the sweep.
    //           Twice as many threads as readers, so that others can take the place of stalled ones.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workers = range(count).map(() => runWorker(shared));
    // ```
    let (sender, finished) = std::sync::mpsc::channel::<()>();
    let threads: usize = workers.saturating_mul(2).min(total);
    for _worker in 0..threads {
        let worker_shared = Arc::clone(&shared);
        let at_the_end = Finished(sender.clone());
        thread::spawn(move || {
            let _at_the_end = at_the_end;
            run_worker(worker_shared);
        });
    }
    wait_for_workers(&shared, &finished, threads);
    shared.ended.store(true, Ordering::Release);
    // What:     `report_progress(&shared, total)` after the joins when there was work.
    // Why:      The final report always reaches the total, so the bar leaves even when a worker panicked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (total > 0) sink({ kind: "progress", done: total, total });
    // ```
    if total > 0 && !job.quiet {
        report_progress(&shared, total);
    }
    report_unreadable(&shared);
    if !shared.tracks.is_empty() {
        job.cache.relock_unit(&shared.tracks);
    }
    tracing::info!(generation = job.generation, "warming sweep finished");
}

/// What:
///      `fn report_progress(shared: &SweepShared, done: usize)`.
///  Sends one progress report for the sweep's generation.
/// Why:
///       The window shows `done` of `total` while the sweep runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reportProgress = (shared: SweepShared, done: number) => shared.sink({ kind: "progress", done, total: shared.tracks.length });
/// ```
fn report_progress(
    shared: &SweepShared,
    done: usize,
) {
    (shared.sink)(SweepReport::Progress {
        generation: shared.generation,
        done,
        total: shared.tracks.len(),
    });
}

/// Cores the operating system reports,
/// or one when it cannot say.
fn cores() -> usize {
    return match thread::available_parallelism() {
        Ok(count) => count.get(),
        Err(_error) => 1,
    };
}

/// What:
///      `fn worker_count(track_count: usize) -> usize`.
///  The number of decode workers to spawn:
///  one per logical core,
///  clamped to the track count,
///  `0` for none.
/// Why:
///       Saturate the CPU without spawning idle threads for a short queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function workerCount(trackCount: number): number {
///   if (trackCount === 0) return 0;
///   return Math.min(navigator.hardwareConcurrency ?? 1, trackCount);
/// }
/// ```
fn worker_count(track_count: usize) -> usize {
    // What:     `if track_count == 0 { return 0; }`. Nothing to sweep.
    // Why:      Spawn no threads for an empty queue.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (trackCount === 0) return 0;
    // ```
    if track_count == 0 {
        return 0;
    }
    let cores: usize = cores();
    // What:     `cores.min(track_count)`. Never more workers than tracks. Tail -> return.
    // Why:      Extra threads beyond the work would just exit immediately.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.min(cores, trackCount);
    // ```
    return cores.min(track_count);
}

/// What:
///      `fn run_worker(shared: Arc<SweepShared>)`.
///  One worker:
/// drop to idle priority,
/// then claim tracks until the cursor runs out.
/// Why:
///       Each claimed track is visited once,
/// and progress is throttled per worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runWorker(shared: SweepShared): void { lowerToIdle(); while (...) { measureOne(next()); } }
/// ```
fn run_worker(shared: Arc<SweepShared>) {
    // What:     `lower_current_thread_to_idle();`. Give the decode the idle scheduling class.
    // Why:      The sweep yields to the realtime audio thread and the UI.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lowerCurrentThreadToIdle();
    // ```
    lower_current_thread_to_idle();
    // What:     `let mut last_report = Instant::now();`. The time of this worker's last progress report.
    // Why:      Each worker throttles its own reports, so no lock is needed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let lastReport = performance.now();
    // ```
    let mut last_report = Instant::now();
    loop {
        // What:     ask the pause gate for admission before claiming; leave when it is closed.
        // Why:      D107: a pause stops new claims, a track already claimed finishes, and a resume wakes parked
        //           workers. Closing the gate at shutdown releases them so the sweep's joins cannot hang.
        // What:     a newer sweep ends this one before it takes another track.
        // Why:      The newer sweep covers the whole list; two sweeps side by side read every file twice.
        if shared.sweeps.taken.taken_over(shared.generation) {
            tracing::debug!(generation = shared.generation, "a newer sweep took over");
            break;
        }
        // What: leave before claiming another track once a quit was asked for.
        // Why: the next song's fingerprint and first read must not start after the quit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (shared.gate.isQuitting() || SweepGate.shared().isQuitting()) break;
        // ```
        if shared.gate.is_quitting() || crate::sweep_gate::SweepGate::shared().is_quitting() {
            tracing::info!(
                generation = shared.generation,
                "warming worker stops: the player is quitting"
            );
            break;
        }
        if shared.gate.admit() == Admission::Stop {
            tracing::info!(
                generation = shared.generation,
                "warming worker stops: the sweep gate is closed"
            );
            break;
        }
        // Nothing left: leave without waiting for a turn.
        if shared.cursor.load(Ordering::Acquire) >= shared.tracks.len() {
            break;
        }
        // What:     wait for a turn before claiming an index.
        // Why:      Claiming first would hand tracks out to waiting threads, which get their turns in no
        //           order, and the queue order would be lost.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const turn = await turns.take();
        // ```
        let mut turn = paced_reads::read_in_turn(shared.sweeps.turns.take(shared.number));
        // Waiting can take long enough for a newer sweep to start.
        if shared.sweeps.taken.taken_over(shared.generation) {
            paced_reads::leave();
            break;
        }
        // What: check the quit again after taking the turn, before claiming an index.
        // Why: the wait for a turn can pass while the quit is asked for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (shared.gate.isQuitting() || SweepGate.shared().isQuitting()) { leave(); break; }
        // ```
        if shared.gate.is_quitting() || crate::sweep_gate::SweepGate::shared().is_quitting() {
            paced_reads::leave();
            break;
        }
        // What:     claim the next index; stop when the cursor is past the end.
        // Why:      `fetch_add` hands each track to exactly one worker.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = shared.tracks[shared.cursor++];
        // if (path === undefined) break;
        // ```
        let index = shared.cursor.fetch_add(1, Ordering::AcqRel);
        let Some(path) = shared.tracks.get(index) else {
            paced_reads::leave();
            break;
        };
        // A file known already asks nothing of the drive.
        if already_exact(&shared, path) {
            tracing::debug!(path = %path.display(), "skip: already exact");
        } else if let Some(decision) = cached_after_opening(&shared, path) {
            (shared.sink)(SweepReport::Measures {
                generation: shared.generation,
                measures: vec![(
                    path.to_path_buf(),
                    crate::track_measure::measure_from_decision(&decision),
                )],
            });
        } else {
            // A track dropped for an eject is measured again once the gate lets the worker go on.
            while !measure_one(path, &shared, &turn) {
                paced_reads::leave();
                drop(turn);
                if shared.gate.admit() == Admission::Stop
                    || shared.gate.is_quitting()
                    || crate::sweep_gate::SweepGate::shared().is_quitting()
                    || shared.sweeps.taken.taken_over(shared.generation)
                {
                    return;
                }
                turn = paced_reads::read_in_turn(shared.sweeps.turns.take(shared.number));
            }
        }
        drop(turn);
        paced_reads::leave();
        // What:     count this visit, whatever its outcome, and report when the interval has passed.
        // Why:      Skipped, failed, and measured tracks all move the bar; the throttle keeps reports sparse.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const done = ++shared.visited;
        // ```
        let done = shared.visited.fetch_add(1, Ordering::Relaxed) + 1;
        // A worker let go by a silent drive after the sweep ended goes on through the list without the bar:
        // the end was said, and a lower count would bring the bar back.
        if !shared.quiet && !shared.ended.load(Ordering::Acquire) && last_report.elapsed() >= PROGRESS_INTERVAL {
            report_progress(&shared, done);
            last_report = Instant::now();
        }
    }
}

/// What:
///      `fn already_exact(shared: &SweepShared, path: &Path) -> bool`.
///  True when the sweep's page lookups already found an exact decision for the path.
/// Why:
///       The sweep asks the cache per page once before its workers start,
/// so every skip check is a local set membership instead of a whole-cache snapshot or per-file lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function alreadyExact(shared: SweepShared, path: string): boolean { return shared.known.has(path); }
/// ```
fn already_exact(
    shared: &SweepShared,
    path: &Path,
) -> bool {
    return shared.known.contains(path);
}

/// What:
///      `fn cached_after_opening(shared, path) -> Option<Decision>` asks the cache again for one track
///      whose page lookup found the cache not open yet.
/// Why:
///       a lookup while the keystore answer is on its way answers without measures,
///      and measuring may go on;
///       a worker asks once more before it measures,
///      so a store that opened promptly is asked first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cachedAfterOpening(shared: SweepShared, path: string): Decision | null {
///   if (!shared.cacheUnavailable) return null;
///   const decision = shared.cache.getPath(path);
///   return decision && decision.kind !== "probeEstimate" ? decision : null;
/// }
/// ```
fn cached_after_opening(
    shared: &SweepShared,
    path: &Path,
) -> Option<truepeak_core::Decision> {
    if !shared.cache_unavailable {
        return None;
    }
    let decision = shared.cache.get_path(path)?;
    if decision.kind == truepeak_core::DecisionKind::ProbeEstimate {
        return None;
    }
    return Some(decision);
}

/// What:
///      `fn report_unreadable(shared: &SweepShared)`.
///  Sends the files this sweep could not decode,
/// in one report,
/// when there are any.
/// Why:
///       One report per sweep lets the controller tell the person once,
/// in one message with a count (D83,
/// D9).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportUnreadable(shared: SweepShared): void { if (shared.failed.length) shared.sink({ kind: "unreadable", files: shared.failed }); }
/// ```
fn report_unreadable(shared: &SweepShared) {
    let mut failed =
        crate::mutex_poison_recovery::lock_recovering_from_poison(&shared.failed);
    if failed.is_empty() {
        return;
    }
    let files: Vec<PathBuf> = std::mem::take(&mut *failed);
    tracing::info!(
        files = files.len(),
        generation = shared.generation,
        "the sweep could not decode some files"
    );
    // What: stop before fingerprinting the files once a quit was asked for.
    // Why: each fingerprint is a metadata read of the drive, which must not start after the quit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (SweepGate.shared().isQuitting()) return;
    // ```
    if crate::sweep_gate::SweepGate::shared().is_quitting() {
        return;
    }
    // Read here, on the sweep's thread: the controller's thread must not wait for the drive.
    let mut versions: Vec<Option<u64>> = Vec::with_capacity(files.len());
    for file in &files {
        versions.push(peakcache::fingerprint(file));
    }
    (shared.sink)(SweepReport::Unreadable {
        generation: shared.sweeps.taken.newest(),
        versions,
        files,
    });
}

/// What:
///      `#[cfg(test)] #[path = "measure_tests.rs"] mod tests;`.
///  Declares the sibling test file.
/// Why:
///       Keep the sweep tests beside the module without inflating its code.
/// Sweeps over a drive in memory (`src/measure/drive_in_memory_tests.rs`).
#[cfg(test)]
#[path = "measure/drive_in_memory_tests.rs"]
mod drive_in_memory_tests;

/// The sweep tests that use real files (`src/measure_tests.rs`).
#[cfg(test)]
#[path = "measure_tests.rs"]
mod tests;
