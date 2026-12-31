//! Current-track true-peak swap strategy.
//!
//! A track start reads its saved gain from the cache's in-memory table on the controller's thread and never
//! waits for the cache actor.
//! A table hit starts at that gain and asks for nothing more.
//! A table miss starts at once at the -3 dB unknown-level start gain and starts a dedicated measurement thread for
//! the current track.
//! That thread asks the cache first and measures only when the cache has nothing;
//! a gain that arrives later moves the playing level through `LateGainChange` by at most 1 dB per second,
//! while already-buffered samples drain unchanged.

/// What:
///      `use std::path::{Path, PathBuf};`.
///  `Path` is a borrowed filesystem path view;
///  `PathBuf` is the owned,
///  growable path buffer sibling.
/// Why:
///       Public helpers borrow the loaded track path,
///  while the worker thread must own its path after the caller returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///      `use std::sync::mpsc::{self, Receiver, TryRecvError};`.
///           Rust's multi-producer/single-consumer channel module plus the receive half and an error enum.
///  `Receiver<T>` is the owned read end;
///           `TryRecvError` reports non-blocking empty/disconnected states.
/// Why:
///       The measurement worker sends exactly one result back to the controller without blocking the audio thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const channel = makeOneShotChannel<PeakGainResult>();
/// ```
use std::sync::mpsc::{
    self,
    Receiver,
    TryRecvError,
};

/// What:
///      `use std::thread;`.
///  Rust's standard OS-thread API.
/// Why:
///       Current-track measurement decodes the whole file away from the controller thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const worker = new Worker("measure-current-track.js");
/// ```
use std::thread;

/// What:
///      `use crate::peakcache::{self, CacheHandle};`.
///  Import the peak-cache module itself for `peakcache::fingerprint`,
///  plus the `CacheHandle` type.
/// Why:
///       The strategy checks cached peaks before spawning and stores fresh measurements after decoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as peakcache from "./peakcache";
/// import { CacheHandle } from "./peakcache";
/// ```
use crate::peakcache::{
    self,
    CacheHandle,
};

/// Import the callback and stamp that carry a measured level into the library facts.
use crate::sweep_report::{
    FileStamp,
    MeasureNotify,
};
/// What:
///      `use crate::truepeak::resolve_current;`.
///  The shared foreground resolver (probe-or-full) used when the cache holds no decision and a measurement must run.
/// Why:
///       Cache misses resolve the current track's decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveCurrent } from "./truepeak";
/// ```
use crate::truepeak::resolve_current;
/// Import the shared flag that says whether the private cache holds levels for this folder.
use std::sync::{
    Arc,
    atomic::{
        AtomicBool,
        Ordering,
    },
};
/// Import the cached decision that selects the swap strategy and the unknown-level start gain.
/// What:
///     `Decision` is the cached measurement choosing between a saved gain and a fresh lookup;
///     `UNMEASURED_START_GAIN` is the -3 dB linear gain a track whose level is not known starts at.
/// Why:
///     A table miss needs one safe starting level while the worker measures the track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Decision, UNMEASURED_START_GAIN } from "truepeak-core";
/// ```
use truepeak_core::{
    Decision,
    UNMEASURED_START_GAIN,
};

/// Declares the shared count that limits how many current-track measurements decode at once.
mod current_track_measurements;
/// Re-exports the shared count and the place a measurement holds while it decodes.
pub(crate) use self::current_track_measurements::CurrentTrackMeasurements;

// What:     `#[derive(Clone, Debug)]` auto-generates cloning and debug
//           formatting for `PeakGainResult`. `Clone` duplicates the owned path,
//           decision, generation and gain; the type is not `Copy`.
// Why:      Tests can print the result, and the controller can clone or pass it
//           around without ownership ceremony.
//
// In TS you'd write (pseudocode):
// ```ts
// type PeakGainResult = { generation: number; path: string; decision: Decision; gain: number };
// ```
#[derive(Clone, Debug)]
/// What:
///      `pub(crate) struct PeakGainResult { ... }`.
///  A crate-visible result from one current-track measurement.
///  It carries the generation that was current when the worker spawned,
///  the track path,
///  and the measured decision and gain.
/// Why:
///       Generation lets the controller ignore stale results from tracks that
///           are no longer current while still allowing those workers to warm the cache.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PeakGainResult = { generation: number; path: string; decision: Decision; gain: number };
/// ```
pub(crate) struct PeakGainResult {
    /// What:
    ///      `pub(crate) generation: u64`.
    ///  Monotonic track-load generation,
    ///           visible inside the crate.
    ///  `u64` is used instead of `usize` so the value is platform-independent and effectively never wraps.
    /// Why:
    ///       Identify which loaded track this result belongs to.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// generation: number;
    /// ```
    pub(crate) generation: u64,
    /// What:
    ///      `pub(crate) path: PathBuf`.
    /// The track this measurement belongs to.
    /// Why:
    ///       The window's row for this track takes the measure from the decision,
    /// keyed by path.
    pub(crate) path: PathBuf,
    /// Identify the exact version read by a worker even after the listener changes tracks.
    pub(crate) fingerprint: Option<u64>,
    /// What:
    ///      `pub(crate) decision: Decision`.
    /// The full decision the measurement stored in the cache.
    /// Why:
    ///       The result carries the decision itself,
    /// so the row can show it without a racing cache read.
    pub(crate) decision: Decision,
    /// What:
    ///      `pub(crate) gain: f32`.
    ///  Linear playback gain from true-peak normalization.
    ///  Sibling `f64` would add precision the PCM path does not use.
    /// Why:
    ///       The controller multiplies future decoded samples by this value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// gain: number;
    /// ```
    pub(crate) gain: f32,
}

/// What:
///      `pub(crate) enum PendingPeakStatus { ... }`.
///  The three states a non-blocking or timed receive can report:
///  result ready,
///  still pending,
///           or the worker ended without sending.
/// Why:
///       The controller needs one state machine for polling the measurement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PendingPeakStatus =
///   | { kind: "ready"; result: PeakGainResult }
///   | { kind: "pending" }
///   | { kind: "closed" };
/// ```
pub(crate) enum PendingPeakStatus {
    /// What:
    ///      `Ready(PeakGainResult)` wraps the measured result.
    /// Why:
    ///       Hand the generation,
    ///  path,
    ///  decision and gain to the controller.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "ready", result }
    /// ```
    Ready(
        /// What:
        ///      Unnamed field `.0` of the `Ready` variant:
        ///  the measured `PeakGainResult` (the sibling struct declared above,
        ///  carrying a `generation`,
        ///  a `path`,
        ///  a `decision` and a `gain`).
        ///  Not an `f32` alone:
        ///  the controller needs the generation too,
        ///  to reject stale results.
        /// Why:
        ///       Hands the generation,
        ///  path,
        ///  decision and gain to the controller when a result lands.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // the `result: PeakGainResult` payload of { kind: "ready" }
        /// ```
        PeakGainResult,
    ),
    /// What:
    ///      `Pending` has no payload.
    /// Why:
    ///       The worker is still running,
    ///  so fallback gain remains active.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "pending" }
    /// ```
    Pending,
    /// What:
    ///      `Closed` has no payload.
    /// Why:
    ///       Measurement failed or the worker exited without a result,
    ///  so the controller can stop polling and keep the fallback gain.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "closed" }
    /// ```
    Closed,
}

/// What:
///      `pub(crate) struct PendingPeakMeasurement { ... }`.
///  The controller's handle to one in-flight current-track measurement.
/// Why:
///       Encapsulates the channel receiver so command handling can poll without knowing mpsc error details.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PendingPeakMeasurement { constructor(private receiver: Receiver<PeakGainResult>) {} }
/// ```
pub(crate) struct PendingPeakMeasurement {
    /// What:
    ///      `receiver: Receiver<PeakGainResult>`.
    ///  The owned read end of the one-shot channel.
    ///  The sibling write end lives in the measurement thread.
    /// Why:
    ///       Poll for the measured gain.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// receiver: Receiver<PeakGainResult>;
    /// ```
    receiver: Receiver<PeakGainResult>,
}

/// What:
///      `impl PendingPeakMeasurement { ... }`.
///  Methods for the pending measurement wrapper.
/// Why:
///       Keep raw channel details local to this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PendingPeakMeasurement { /* fromReceiver, tryResult */ }
/// ```
impl PendingPeakMeasurement {
    /// What:
    ///      `pub(crate) fn from_receiver(receiver: Receiver<PeakGainResult>) -> PendingPeakMeasurement`.
    ///           Build a wrapper from an owned channel receiver.
    /// Why:
    ///       Production spawn and unit tests both need to construct pending handles.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static fromReceiver(receiver: Receiver<PeakGainResult>): PendingPeakMeasurement {
    ///   return new PendingPeakMeasurement(receiver);
    /// }
    /// ```
    pub(crate) fn from_receiver(receiver: Receiver<PeakGainResult>) -> PendingPeakMeasurement {
        // What:     `PendingPeakMeasurement { receiver }`. Struct literal using field
        //           shorthand. Tail expression returns the wrapper.
        // Why:      Store the receiver.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { receiver };
        // ```
        return PendingPeakMeasurement {
            receiver,
        };
    }

    /// What:
    ///      `pub(crate) fn try_result(&self) -> PendingPeakStatus`.
    ///  Poll once without blocking.
    /// Why:
    ///       The engine loop checks whether a measured gain landed before decoding another chunk.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tryResult(): PendingPeakStatus { return this.receiver.tryRead(); }
    /// ```
    pub(crate) fn try_result(&self) -> PendingPeakStatus {
        // What:     `match self.receiver.try_recv() { ... }`. Non-blocking channel
        //           receive, mapped into the simpler status enum.
        // Why:      Avoid parking the engine while audio should keep flowing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (this.receiver.tryRead()) { /* value, empty, closed */ }
        // ```
        match self.receiver.try_recv() {
            // What:     `Ok(result) => PendingPeakStatus::Ready(result)`. Channel had
            //           a result, so wrap it in the ready status.
            // Why:      Hand the measured gain upward.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: "ready", result };
            // ```
            Ok(result) => return PendingPeakStatus::Ready(result),
            // What:     `Err(TryRecvError::Empty) => PendingPeakStatus::Pending`.
            //           The worker has not sent yet.
            // Why:      Keep the fallback active and poll later.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: "pending" };
            // ```
            Err(TryRecvError::Empty) => return PendingPeakStatus::Pending,
            // What:     `Err(TryRecvError::Disconnected) => PendingPeakStatus::Closed`.
            //           The sender disappeared without a value.
            // Why:      Measurement failed, so there is nothing left to wait for.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: "closed" };
            // ```
            Err(TryRecvError::Disconnected) => return PendingPeakStatus::Closed,
        }
    }
}

/// What:
///      `pub(crate) fn fallback_track_gain() -> f32`.
///  Return the gain a track whose level is not known plays at while its measurement runs.
/// Why:
///      `UNMEASURED_START_GAIN` is the shared -3 dB start level,
///      below the -1 dBTP ceiling the measured gain still targets,
///      so fallback keeps a clipping-safety bias without waiting forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fallbackTrackGain(): number { return UNMEASURED_START_GAIN; }
/// ```
pub(crate) fn fallback_track_gain() -> f32 {
    // What:     `UNMEASURED_START_GAIN`. Read the shared linear gain of -3 dB.
    // Why:      Reuse the true-peak crate's canonical unknown-level constant without duplicating it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return UNMEASURED_START_GAIN;
    // ```
    return UNMEASURED_START_GAIN;
}

/// What:
///      `pub(crate) fn prepare_track_gain(...) -> PendingPeakMeasurement`.
///  Start the current track's measurement worker and hand back its pending handle.
/// Why:
///       The controller already read the in-memory table on its own thread;
///  this spawns the worker for a miss,
///  and the worker asks the cache before it measures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prepareTrackGain(path: string, cache: CacheHandle, generation: number, worker: WorkerRef): PendingPeakMeasurement { ... }
/// ```
#[cfg(test)]
pub(crate) fn prepare_track_gain(
    path: &Path,
    cache: &CacheHandle,
    generation: u64,
    worker: thread::Thread,
    private_levels: Arc<AtomicBool>,
    on_measured: Option<MeasureNotify>,
) -> PendingPeakMeasurement {
    let fingerprint = peakcache::fingerprint(path);
    // What:     `let measurements: Arc<CurrentTrackMeasurements> = Arc::default();`. Make one shared
    //           count for this lone measurement.
    // Why:      This test helper starts one worker, so nothing else shares its limit.
    let measurements: Arc<CurrentTrackMeasurements> = Arc::default();
    return prepare_track_gain_from(
        path,
        cache,
        generation,
        worker,
        private_levels,
        on_measured,
        fingerprint,
        &measurements,
    );
}

/// Start the current-track measurement with a fingerprint already taken from a held file.
pub(crate) fn prepare_track_gain_from(
    path: &Path,
    cache: &CacheHandle,
    generation: u64,
    worker: thread::Thread,
    private_levels: Arc<AtomicBool>,
    on_measured: Option<MeasureNotify>,
    fingerprint: Option<u64>,
    measurements: &Arc<CurrentTrackMeasurements>,
) -> PendingPeakMeasurement {
    // What:     `measurements.begin(generation)`. Record this start as the newest one and wake any
    //           older measurement waiting for a place.
    // Why:      One at most may wait, and it is the previous track's measurement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // measurements.begin(generation);
    // ```
    measurements.begin(generation);
    // What:     `let pending = spawn_current_track_measurement(...)`. Start the
    //           dedicated worker. `path.to_path_buf()` clones the borrowed path into
    //           owned storage; `cache.clone()` shares the same cache.
    // Why:      The thread outlives this function, so it needs owned inputs, and the
    //           worker thread handle lets measurement completion wake the engine promptly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pending = spawnCurrentTrackMeasurement(path, cache, fingerprint, generation, worker);
    // ```
    let pending = spawn_current_track_measurement(
        path.to_path_buf(),
        cache.clone(),
        fingerprint,
        generation,
        worker,
        private_levels,
        on_measured,
        Arc::clone(measurements),
    );
    // What:     Return the pending handle. Tail expression.
    // Why:      The controller stores it and polls for the measured gain without waiting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return pending;
    // ```
    return pending;
}

/// What:
///      `fn spawn_current_track_measurement(...) -> PendingPeakMeasurement`.
///  Spawn a detached worker for one current track.
/// Why:
///       Current-track measurement must not block load,
///  but it should run at normal priority so the exact gain lands soon after a track change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawnCurrentTrackMeasurement(...args): PendingPeakMeasurement { ... }
/// ```
fn spawn_current_track_measurement(
    path: PathBuf,
    cache: CacheHandle,
    fingerprint: Option<u64>,
    generation: u64,
    worker: thread::Thread,
    private_levels: Arc<AtomicBool>,
    on_measured: Option<MeasureNotify>,
    measurements: Arc<CurrentTrackMeasurements>,
) -> PendingPeakMeasurement {
    // What:     `let (sender, receiver) = mpsc::channel::<PeakGainResult>();`. Create
    //           a typed one-shot channel and split it into write/read halves.
    // Why:      The worker sends the measured gain back to the controller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { sender, receiver } = makeChannel<PeakGainResult>();
    // ```
    let (sender, receiver) = mpsc::channel::<PeakGainResult>();
    // What:     `thread::spawn(move || { ... });`. Start an OS thread. `move ||`
    //           takes ownership of `path`, `cache`, `fingerprint`, `generation`, `worker`,
    //           and `sender` into the closure.
    // Why:      Decode and cache the peak without tying up the controller thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // startWorker(() => { /* measure, cache, send */ });
    // ```
    thread::spawn(move || {
        // What:     Stop this worker when a newer track took over, and wait while another measurement runs.
        // Why:      Skipping fast leaves only the playing track's measurement going on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!measurements.waitForTurn(generation)) return;
        // ```
        if !measurements.wait_for_turn(generation) {
            return;
        }
        // What:     Ask the cache first for this track's saved decision.
        // Why:      The controller's thread never waits for the actor, so the worker asks it off that thread;
        //           a cached answer skips the whole-file measurement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cached = cache.getPath(path);
        // ```
        let use_private: bool = private_levels.load(Ordering::Acquire);
        let cached: Option<Decision> = if use_private {
            cache.get_path(&path)
        } else {
            None
        };
        // What:     Measure the track while holding a place; the turn drops when this block ends.
        // Why:      The place is freed for another measurement as soon as this one finishes or fails.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const resolved = await (async () => {
        //   using turn = measurements.startMeasuring();
        //   return cached ?? measureAndStoreGain(...);
        // })();
        // ```
        let resolved_decision: Option<Decision> = {
            let _turn = measurements.start_measuring();
            match cached {
                Some(decision) => Some(decision),
                None => measure_and_store_gain(
                    &path,
                    &cache,
                    fingerprint,
                    use_private,
                    on_measured.as_ref(),
                ),
            }
        };
        // What:     Send the result when a decision exists.
        // Why:      The engine polls the pending handle for this gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (decision) sender.send({ fingerprint, generation, gain: decision.gain, path, decision });
        // ```
        if let Some(decision) = resolved_decision {
            // What:     `let _ = sender.send(PeakGainResult { generation, gain: decision.gain, path, decision });`.
            //           Send the result; `let _ =` discards the error if the controller
            //           already moved to another track and dropped the receiver.
            // Why:      Stale measurements still warm the cache, but do not need a live
            //           consumer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { sender.send({ generation, gain: decision.gain, path, decision }); } catch {}
            // ```
            // The file is looked at again here, on the measuring thread: a result for a file that changed while it
            // was measured carries no version, so the controller's thread need not ask the drive about it.
            let unchanged: Option<u64> = match fingerprint {
                Some(before) if peakcache::fingerprint(&path) == Some(before) => Some(before),
                _ => None,
            };
            let _ = sender.send(PeakGainResult {
                fingerprint: unchanged,
                generation,
                gain: decision.gain,
                path,
                decision,
            });
        }
        // What:     `worker.unpark();`. Wake the controller/engine thread after the
        //           measurement either sent a value or ended without one.
        // Why:      The engine polls pending peak results immediately instead of waiting
        //           for its fallback park timeout.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // worker.postWakeUp();
        // ```
        worker.unpark();
    });
    // What:     `PendingPeakMeasurement::from_receiver(receiver)`. Wrap the channel's
    //           read half. Tail expression returns the pending handle.
    // Why:      Hide raw channel details from the controller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return PendingPeakMeasurement.fromReceiver(receiver);
    // ```
    return PendingPeakMeasurement::from_receiver(receiver);
}

/// What:
///      `fn measure_and_store_gain(...) -> Option<Decision>`.
///  Resolve the current track's decision (probe-or-full),
///  cache it if a fingerprint exists,
///  and return the decision.
/// Why:
///       Shared worker body for the current-track async path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function measureAndStoreGain(path: string, cache: CacheHandle, fingerprint: bigint | null): Decision | null { ... }
/// ```
fn measure_and_store_gain(
    path: &Path,
    cache: &CacheHandle,
    fingerprint: Option<u64>,
    use_private: bool,
    on_measured: Option<&MeasureNotify>,
) -> Option<Decision> {
    // What:     Read the file's size and time before decoding, on the thread that reads it.
    // Why:      a file changed since is not written down with a level of its old content.
    let stamp: Option<FileStamp> = peakcache::file_stamp(path);
    // What:     `let decision = resolve_current(path).ok()?;`. Resolve the foreground
    //           decision and convert `Result` to `Option`; `?` returns `None` on failure.
    // Why:      A failed measurement should not replace the fallback gain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let decision; try { decision = resolveCurrent(path); } catch { return null; }
    // ```
    let refused_before: u64 = crate::files_on_the_drive::refusals();
    let decision = resolve_current(path).ok()?;
    // A reading that an eject ended may have measured only a part of the track.
    if crate::files_on_the_drive::refusals() != refused_before {
        return None;
    }
    // What:     `if let Some(key) = fingerprint { ... }`. Cache only when a fingerprint was
    //           available; this consumes the optional `u64`.
    // Why:      Unstatable files can still produce a gain for this play, but cannot be
    //           memoized safely.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (fingerprint) { ... }
    // ```
    if fingerprint.is_some() && use_private {
        cache.upsert_path(path, decision);
    }
    if let (Some(notify), Some(file_stamp)) = (on_measured, stamp) {
        notify(path, file_stamp, &decision);
    }
    // What:     `Some(decision)`. Tail expression returns the decision, which carries
    //           the gain as well as its path measure.
    // Why:      The controller applies the gain and the row display reads the decision.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return decision;
    // ```
    return Some(decision);
}

/// What:
///      `#[cfg(test)] #[path = "peak_swap_tests.rs"] mod tests;` declares a
///           test-only child module loaded from the sibling file.
/// Why:
///       Keep tests beside this module without adding production code lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // test runner imports peak_swap.unit.test.ts only for tests
/// ```
#[cfg(test)]
#[path = "peak_swap_tests.rs"]
mod tests;
