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
///      `use crate::track_measure::{TrackMeasure, measure_from_decision};`.
///  The measure a finished decode reports.
/// Why:
///       A decode yields a decision,
/// and the window needs its length and peak.
/// Imports the conversions from a decision or a duration to a track measure.
use crate::track_measure::{
    measure_from_decision,
    measure_from_duration,
};

/// What:
///      `use crate::truepeak::resolve_full;`.
///  The full-file decode that produces a decision.
/// Why:
///       The measure phase and the re-analysis both decode through this one entry point.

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
mod how_many_readers;
/// Whose turn it is to read (`src/measure/reading_turns.rs`).
mod reading_turns;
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
use self::tracks_taken_by_sweeps::Claim;
/// Import what the sweeps share.
use self::shared_by_sweeps::SharedBySweeps;
/// Import a worker's turn to read.
use self::reading_turns::Turn;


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

/// What:
///      `pub(crate) fn spawn_queue_measurement(job: SweepJob)`.
///  Starts one detached sweep for a queue load.
/// Why:
///       The engine never waits on a sweep,
/// and each report carries the job's generation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawnQueueMeasurement(job: SweepJob): void { startWorker(() => runSweep(job)); }
/// ```
pub(crate) fn spawn_queue_measurement(job: SweepJob) {
    // What:     record the new sweep here, on the caller's thread.
    // Why:      From this moment an earlier sweep takes no further track.
    job.sweeps.taken.sweep_starts(job.generation);
    // What:     `thread::spawn(move || run_sweep(job));`. Spawn the detached coordinator; the
    //           closure takes the whole job. The handle is dropped: the sweep runs to completion.
    // Why:      Background work that does not block the engine and needs no join or cancel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // startWorker(() => runSweep(job));
    // ```
    thread::spawn(move || {
        let sink: SweepSink = Arc::clone(&job.sink);
        let (generation, refresh_id): (u64, Option<u64>) = (job.generation, job.refresh_id);
        // A refresh sweep tells the coalescer it ended even when the coordinator panicked, or the follow-up would never start.
        #[cfg_attr(
            dylint_lib = "monochromatic_lint_closure",
            expect(
                avoidable_closure,
                reason = "std::panic::catch_unwind takes only a callable that passes no argument to its body, so the job the sweep runs must be captured; catch_unwind is the only way to turn a panic of the sweep into a value"
            )
        )]
        let outcome =
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| return run_sweep(job)));
        if outcome.is_err() {
            tracing::error!(generation, "the sweep coordinator panicked");
        }
        if let Some(id) = refresh_id {
            sink(SweepReport::RefreshDone {
                generation,
                id,
            });
        }
    });
}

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
    let mut known: HashSet<PathBuf> = job.known_level_paths.clone();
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
            page_peek::report_peeked_pages(&job, &mut known);
        } else {
            let facts = job.known_facts.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
            page_peek::report_known_facts(&job, &job.tracks, &facts, &mut known);
        }
    } else if !job.announce.is_empty() {
        if use_private {
            // A refresh announces the files that are new to the list by peek, so their rows have a length at once (D113).
            page_peek::report_peeked_measures(&job.announce, &job);
        } else {
            let facts = job.known_facts.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone();
            page_peek::report_known_facts(&job, &job.announce, &facts, &mut known);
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
        known.extend(job.cache.known_paths(&measure_tracks));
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
        let turn = paced_reads::read_in_turn(shared.sweeps.turns.take(shared.number));
        // Waiting can take long enough for a newer sweep to start.
        if shared.sweeps.taken.taken_over(shared.generation) {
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
        } else {
            measure_one(path, &shared, &turn);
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
        if !shared.quiet && last_report.elapsed() >= PROGRESS_INTERVAL {
            report_progress(&shared, done);
            last_report = Instant::now();
        }
    }
}

/// What:
///      `struct Finished(Sender<()>)` is a record with one unnamed field that sends one message when dropped.
/// Why:
///      A worker that ends by panic is counted like any other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { runWorker(); } finally { finished.send(); }
/// ```
struct Finished(std::sync::mpsc::Sender<()>);

/// Sends the message.
impl Drop for Finished {
    fn drop(&mut self) {
        // What:     `.ok()` turns a failed send into nothing.
        // Why:      The coordinator stops listening once only stalled workers are left.
        self.0.send(()).ok();
    }
}

/// Waits until every worker ended,
/// or all that have not are stuck on a file that does not answer
/// and there is no track left that they should have taken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForWorkers(shared: SweepShared, finished: Channel, threads: number): void
/// ```
fn wait_for_workers(
    shared: &SweepShared,
    finished: &std::sync::mpsc::Receiver<()>,
    threads: usize,
) {
    let mut ended: usize = 0;
    while ended < threads {
        // What:     `recv_timeout` waits for one message, at most this long; `is_ok` says one came.
        // Why:      A stall sends nothing, so the coordinator also looks by itself.
        if finished.recv_timeout(Duration::from_millis(20)).is_ok() {
            ended += 1;
            continue;
        }
        let nothing_left: bool = shared.cursor.load(Ordering::Acquire) >= shared.tracks.len()
            || shared.sweeps.taken.taken_over(shared.generation);
        if nothing_left && shared.sweeps.turns.stalled(shared.number) >= threads - ended {
            tracing::warn!(
                generation = shared.generation,
                files = threads - ended,
                "some files do not answer; the sweep ends without them"
            );
            return;
        }
    }
}

/// Measures one track unless it is known or taken,
/// then stores and reports the result.
/// Why:
///      A track that cannot be looked at or decoded is logged and left out,
/// and the sweep moves on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function measureOne(path: string, shared: SweepShared, turn: Turn): void
/// ```
fn measure_one(
    path: &Path,
    shared: &SweepShared,
    turn: &Turn,
) {
    // Looking at the file is a request to the drive too.
    turn.wait_to_read();
    // What:     `let Some(..) = .. else` takes the value out or leaves early.
    // Why:      A file without a fingerprint cannot be cached, so there is nothing to store.
    let Some((key, stamp)) = shared.sweeps.drive.stamp(path) else {
        tracing::debug!(path = %path.display(), "skip: no fingerprint");
        return;
    };
    // What:     `match` on the table's answer: read the file, leave it, or report what is already known.
    // Why:      No file is read twice for the same size and modified time, however often a sweep starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (claim.kind) { case 'leave': return; case 'report': report(claim.decision); return; }
    // ```
    match shared.sweeps.taken.claim(key, shared.generation) {
        Claim::Read => {}
        Claim::Leave => {
            tracing::debug!(key, "skip: another sweep took it");
            return;
        }
        Claim::Report(decision) => {
            hand_over(path, stamp, decision, shared.generation, shared);
            return;
        }
    }
    let decision = match shared.sweeps.drive.measure(path) {
        Ok(decision) => decision,
        Err(cause) => {
            tracing::debug!(path = %path.display(), %cause, "skip: decode failed");
            // What:     release the claim, remember the failure, and report the row's length without a peak.
            // Why:      A failure is retried by the next sweep (D113); the row must not keep the peak of the
            //           file that was there before; the failures of one sweep are reported together.
            shared.sweeps.taken.release(key);
            let mut failed =
                crate::mutex_poison_recovery::lock_recovering_from_poison(&shared.failed);
            failed.push(path.to_path_buf());
            drop(failed);
            (shared.sink)(SweepReport::Measures {
                generation: shared.sweeps.taken.newest(),
                measures: vec![(
                    path.to_path_buf(),
                    measure_from_duration(shared.sweeps.drive.duration_secs(path)),
                )],
            });
            // A file that answered after its sweep ended reports for itself.
            if shared.ended.load(Ordering::Acquire) {
                report_unreadable(shared);
            }
            return;
        }
    };
    let generation: u64 = shared.sweeps.taken.measured(key, decision);
    tracing::debug!(key, "measured; upsert queued");
    hand_over(path, stamp, decision, generation, shared);
}

/// Stores one level and tells the controller and the window about it.
/// What:
///     `stamp` is the size and time the file had when it was taken;
///     `generation` is the sweep the report is tagged with.
/// Why:
///     A level just measured and one an earlier sweep measured are handed over the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handOver(path: string, stamp: FileStamp, decision: Decision, generation: number, shared: SweepShared): void
/// ```
fn hand_over(
    path: &Path,
    stamp: crate::sweep_report::FileStamp,
    decision: truepeak_core::Decision,
    generation: u64,
    shared: &SweepShared,
) {
    if shared.private_levels.load(Ordering::Acquire) {
        shared.cache.upsert_path(path, decision);
    }
    // What:     Tell the controller about this measurement.
    // Why:      the level also goes into the music-folder facts in one batch later.
    if let Some(on_measured) = shared.on_measured.as_ref() {
        on_measured(path, stamp, &decision);
    }
    (shared.sink)(SweepReport::Measures {
        generation,
        measures: vec![(path.to_path_buf(), measure_from_decision(&decision))],
    });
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

#[cfg(test)]
#[path = "measure_tests.rs"]
mod tests;
