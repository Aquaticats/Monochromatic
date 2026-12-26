//! The worker's implementation of the load-output seam.
//!  It closes the old decoder and output,
//!  opens the new decoder,
//!  publishes the new track's facts,
//!  and starts the output for the shared `perform_load` order in `engine_worker_gain_order`.

/// What:
///      `use std::sync::atomic::Ordering;`.
///  Imports the memory-ordering enum for atomic stores,
///  with variants from `Relaxed` through `Acquire`/`Release` to `SeqCst`.
/// Why:
///       Publishing the new track's sample rate,
///      channels and length to Kotlin and the realtime callback uses `Release`,
///      and the normalization-gain slot uses `Relaxed`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no equivalent: JS Atomics don't expose a memory-ordering argument
/// ```
use std::sync::atomic::Ordering;

/// What:
///      `use crate::decode::{self, AudioSpec, Source};`.
///  Imports the decoder module,
///      its stream descriptor `AudioSpec`,
///      and its `Source` trait.
/// Why:
///       `prepare_new_source` opens a decoder and reads its spec,
///      and `start_new_output` stores the decoder behind the trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as decode from "./decode";
/// import type { AudioSpec, Source } from "./decode";
/// ```
use crate::decode::{
    self,
    AudioSpec,
    Source,
};

/// What:
///      `use crate::engine::{Control, MILLIS_PER_SEC};`.
///  Imports the shared atomic control block and the milliseconds-per-second constant.
/// Why:
///       The load output publishes track facts into `Control` and converts duration seconds to milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Control, MILLIS_PER_SEC } from "./engine";
/// ```
use crate::engine::{
    Control,
    MILLIS_PER_SEC,
};

/// What:
///      `use crate::engine_worker_gain_order::{LoadOutput, NormalizationGainTarget};`.
///  Imports the host-testable load-output trait and gain-slot trait.
/// Why:
///       This module implements both for the real worker and control block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LoadOutput, NormalizationGainTarget } from "./engine_worker_gain_order";
/// ```
use crate::engine_worker_gain_order::{
    LoadOutput,
    NormalizationGainTarget,
};

/// What:
///      `use super::{fail_load, reconfigure_output, AudioOutput, WorkerState};`.
///  Imports the parent worker's state type,
///      its output builder,
///      and its failed-load reset.
/// Why:
///       The load steps use the worker's own state and output path rather than a second copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { failLoad, reconfigureOutput, AudioOutput, WorkerState } from "./engine_worker";
/// ```
use super::{
    AudioOutput,
    WorkerState,
    ask_for_output,
    fail_load,
    forget_read_failure,
    new_ring,
    reconfigure_output,
};

/// What:
///     `use std::time::Instant;`.
///     A point on a clock that never goes back.
/// Why:
///     An attempt to open the output is dated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const now = performance.now();
/// ```
use std::time::Instant;

/// What:
///      `use symphonia::core::formats::probe::Hint;`.
///  Imports the container-probe hint passed as empty when opening a file descriptor.
/// Why:
///       `decode::open_media_source` needs the hint argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Hint } from "symphonia/formats/probe";
/// ```
use symphonia::core::formats::probe::Hint;

/// What:
///      `pub(super) struct NativeLoadOutput<'worker, O: AudioOutput> { ... }`.
///  `'worker` names how long the borrows last,
///      and `O` is the worker's kind of output.
///  The real worker's load-output implementation,
///  holding exclusive access to the worker state and shared access to the control block for one load.
///  `file` is the file descriptor duplicate handed over by Kotlin until the decoder-open step consumes it;
/// Why:
///       `perform_load` drives the gain order through this value while the worker's state stays borrowed safely.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeLoadOutput {
///   constructor(state: WorkerState, control: Control, file: File) {}
///   closeOldOutput(): void { ... }
///   storeStartingGain(gain: number): void { ... }
///   ...
/// }
/// ```
pub(super) struct NativeLoadOutput<'worker, O: AudioOutput> {
    /// Exclusive borrow of the worker's owned decoder,
    /// output stream,
    /// ring producer and carryover.
    pub(super) state: &'worker mut WorkerState<O>,
    /// Shared borrow of the atomic control block read by Kotlin and the realtime callback.
    pub(super) control: &'worker std::sync::Arc<Control>,
    /// The open file waiting for the decoder-open step,
    /// or `None` after that step took it.
    pub(super) file: Option<Box<dyn symphonia::core::io::MediaSource>>,
}

/// What:
///      `struct PreparedNativeSource { ... }`.
///  The value passed from `prepare_new_source` to `start_new_output`:
///  the opened decoder and the stream description read from it.
/// Why:
///       `perform_load` hands the prepared decoder to the output-start step only after the gain is stored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PreparedNativeSource = { source: Source; spec: AudioSpec };
/// ```
pub(crate) struct PreparedNativeSource {
    /// The opened decoder that will supply samples after the output starts.
    source: Box<dyn Source>,
    /// Sample rate,
    /// channels and duration read before the output is built.
    spec: AudioSpec,
}

/// What:
///      `impl<O: AudioOutput> LoadOutput for NativeLoadOutput<'_, O> { ... }`.
///  Implements each load step over the real worker state,
///      decoder and output.
/// Why:
///       `perform_load` calls these methods in the shared order,
///      and the host test checks that order with a fake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // NativeLoadOutput implements LoadOutput
/// ```
impl<O: AudioOutput> LoadOutput for NativeLoadOutput<'_, O> {
    /// What:
    ///      `type Prepared = PreparedNativeSource;` the opened decoder and its stream spec.
    /// Why:
    ///       Start-new-output needs both values from the open step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Prepared = PreparedNativeSource
    /// ```
    type Prepared = PreparedNativeSource;

    /// What:
    ///      `type Failure = ();` the empty unit type stands for every load refusal.
    /// Why:
    ///       Kotlin learns of a failed load through `failed_load`,
    ///      not through the error value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Failure = void
    /// ```
    type Failure = ();

    /// What:
    ///      `fn close_old_output(&mut self)` drops the old output stream,
    ///      ring producer,
    ///      decoder and carryover.
    /// Why:
    ///       Closing the old stream stops its callback before the new starting gain replaces the old track's gain.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// closeOldOutput(): void {
    ///   this.state.stream = null;
    ///   this.state.prod = null;
    ///   this.state.source = null;
    ///   this.state.pending.clear();
    ///   this.state.pendingPos = 0;
    /// }
    /// ```
    fn close_old_output(&mut self) {
        // What:     `self.state.stream = None;` drops the old AAudio stream, closing it and stopping its callback.
        // Why:      The old track must stop before its gain slot changes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.state.stream = null;
        // ```
        self.state.stream = None;
        self.state.lost = None;
        self.state.asks_unchanged_since = None;
        self.state.ring_home = None;
        // What:     `self.state.prod = None;` drops the old ring producer.
        // Why:      The old ring has no consumer once the old stream closed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.state.prod = null;
        // ```
        self.state.prod = None;
        // What:     `self.state.source = None;` drops the old decoder.
        // Why:      The old track is being replaced.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.state.source = null;
        // ```
        self.state.source = None;
        // What:     `self.state.pending.clear();` empties the carryover samples from the old track.
        // Why:      Old samples must not play under the new track's gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.state.pending.length = 0;
        // ```
        self.state.pending.clear();
        // What:     `self.state.pending_pos = 0;` resets the carryover cursor.
        // Why:      The emptied carryover starts at its front.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.state.pendingPos = 0;
        // ```
        self.state.pending_pos = 0;
    }

    /// What:
    ///      `fn store_starting_gain(&mut self, gain: f32)` writes the load's starting gain into the control block.
    /// Why:
    ///       The new output's first callback reads the starting gain from this slot.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storeStartingGain(gain: number): void { this.control.storeNormalizationGain(gain); }
    /// ```
    fn store_starting_gain(
        &mut self,
        gain: f32,
    ) {
        // What:     `self.control.store_track_starting_gain(gain);` writes the starting gain as both the
        //           published level and the target.
        // Why:      The new track begins at this gain before its stream is built, even if the previous track
        //           was in the middle of a slow level movement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.control.storeTrackStartingGain(gain);
        // ```
        self.control.store_track_starting_gain(gain);
    }

    /// What:
    ///      `fn prepare_new_source(&mut self) -> Result<PreparedNativeSource, ()>` opens the decoder,
    ///      reads its spec,
    ///      and refuses a zero rate or zero channels.
    /// Why:
    ///       A file that does not open is abandoned before any output starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// prepareNewSource(): PreparedNativeSource {
    ///   const source = decode.openMediaSource(this.file.take(), new Hint());
    ///   const spec = source.spec();
    ///   if (spec.rate === 0 || spec.channels === 0) throw undefined;
    ///   return { source, spec };
    /// }
    /// ```
    fn prepare_new_source(&mut self) -> Result<Self::Prepared, Self::Failure> {
        // What:     `let file = match self.file.take() { Some(file) => file, None => return Err(()) };` takes the
        //           file out of the `Option`, leaving `None`, and fails if it was already consumed.
        // Why:      The decoder takes ownership of the file once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const file = this.file; this.file = null; if (file === null) throw undefined;
        // ```
        let file = match self.file.take() {
            // What:     `Some(file) => file` unwraps the present file value.
            // Why:      Hand the owned file to the decoder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // file = the owned file
            // ```
            Some(file) => file,
            // What:     `None => return Err(())` returns the failure case when no file remains.
            // Why:      One load opens its file once.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (file === null) throw undefined;
            // ```
            None => return Err(()),
        };
        // What:     `let source = match decode::open_media_source(file, Hint::new()) { ... };` moves the
        //           file into a heap box and asks the decoder stack to probe it with an empty hint.
        // Why:      Both path and descriptor loads share the decoder-open tail; a failure means this load is bad.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let source;
        // try { source = decode.openMediaSource(file, new Hint()); }
        // catch { return; }
        // ```
        let source = match decode::open_media_source(file, Hint::new()) {
            // What:     `Ok(source) => source` unwraps the opened decoder.
            // Why:      Continue to read the stream spec.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // source = the opened decoder
            // ```
            Ok(source) => source,
            // What:     `Err(_) => return Err(())` discards the decoder error and returns the load failure.
            // Why:      The worker reports the failed load through `failed_load`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // catch { return; }
            // ```
            Err(_) => return Err(()),
        };
        // What:     `let spec = source.spec();` copies the decoder's sample rate, channel count and duration.
        // Why:      The output builder needs rate and channels, and Kotlin reads the duration.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const spec = source.spec();
        // ```
        let spec = source.spec();
        // What:     `if spec.rate == 0 || spec.channels == 0 { return Err(()); }` refuses a stream with no usable
        //           format.
        // Why:      Zero rate or channels cannot build an output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (spec.rate === 0 || spec.channels === 0) throw undefined;
        // ```
        if spec.rate == 0 || spec.channels == 0 {
            return Err(());
        }
        // What:     `return Ok(PreparedNativeSource { source, spec });` wraps the decoder and spec in the success
        //           case for `start_new_output`.
        // Why:      The next load step builds the output from these values.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { source, spec };
        // ```
        return Ok(PreparedNativeSource {
            source,
            spec,
        });
    }

    /// What:
    ///      `fn start_new_output(&mut self, prepared: PreparedNativeSource) -> Result<(), ()>` publishes the new
    ///           track's facts,
    ///      stores the decoder,
    ///      and builds and starts the AAudio output.
    /// Why:
    ///       The starting gain is already stored when this step runs,
    ///      so the first new callback plays at it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startNewOutput(prepared: PreparedNativeSource): void {
    ///   this.control.publish(prepared.spec);
    ///   this.state.source = prepared.source;
    ///   if (!reconfigureOutput(this.state, this.control, prepared.spec.rate, prepared.spec.channels)) throw undefined;
    /// }
    /// ```
    fn start_new_output(
        &mut self,
        prepared: Self::Prepared,
    ) -> Result<(), Self::Failure> {
        // What:     `let PreparedNativeSource { source, spec } = prepared;` DESTRUCTURES the prepared record into
        //           its two owned fields.
        // Why:      The decoder goes into the worker state and the spec feeds the telemetry and output builder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { source, spec } = prepared;
        // ```
        let PreparedNativeSource {
            source,
            spec,
        } = prepared;
        // What:     `self.control.rate.store(spec.rate, Ordering::Release);` publishes the new sample rate.
        // Why:      Kotlin and the realtime callback read the rate for position and buffer math.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Atomics.store(this.control.rate, 0, spec.rate);
        // ```
        self.control.rate.store(spec.rate, Ordering::Release);
        // What:     `self.control.channels.store(spec.channels as u32, Ordering::Release);` widens the `u16`
        //           channel count to the atomic's `u32` and publishes it.
        // Why:      Position and frame math need the channel count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Atomics.store(this.control.channels, 0, spec.channels);
        // ```
        self.control
            .channels
            .store(spec.channels as u32, Ordering::Release);
        // What:     `self.control.start_frame.store(0, Ordering::Release);` resets the seek base to frame zero.
        // Why:      A fresh load starts at the beginning.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Atomics.store(this.control.startFrame, 0, 0);
        // ```
        self.control.start_frame.store(0, Ordering::Release);
        // What:     `self.control.frames_played.store(0, Ordering::Release);` resets the played-frame counter.
        // Why:      The new track has played nothing yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Atomics.store(this.control.framesPlayed, 0, 0);
        // ```
        self.control.frames_played.store(0, Ordering::Release);
        // What:     `self.control.duration_ms.store((spec.duration_secs * MILLIS_PER_SEC) as u64, Ordering::Release);`
        //           converts seconds to truncated milliseconds and publishes the track length.
        // Why:      Kotlin's seek bar reads the length in milliseconds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Atomics.store(this.control.durationMs, 0, Math.trunc(spec.durationSecs * MILLIS_PER_SEC));
        // ```
        self.control.duration_ms.store(
            (spec.duration_secs * MILLIS_PER_SEC) as u64,
            Ordering::Release,
        );
        // What:     `self.control.decode_done.store(false, Ordering::Release);` clears the old decoded-done flag.
        // Why:      The new track has more samples to decode.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Atomics.store(this.control.decodeDone, 0, 0);
        // ```
        self.control.decode_done.store(false, Ordering::Release);
        // What:     `forget_read_failure(self.control)` calls the worker's helper.
        // Why:      The new track has not failed to be read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // forgetReadFailure(this.control);
        // ```
        forget_read_failure(self.control);
        // What:     `self.control.ended.store(false, Ordering::Release);` clears the old ended flag.
        // Why:      The new track has not ended.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Atomics.store(this.control.ended, 0, 0);
        // ```
        self.control.ended.store(false, Ordering::Release);
        // What:     `self.state.source = Some(source);` moves the new decoder into the worker state.
        // Why:      The pump decodes from this source once the output starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.state.source = source;
        // ```
        self.state.source = Some(source);
        // What:     `if reconfigure_output(self.state, self.control, spec.rate, spec.channels).is_err() { return
        //           Err(()); }` builds and starts the AAudio output and returns a load failure when it fails.
        // Why:      A failed output start leaves no stream or ring producer; `perform_load` abandons the load.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { reconfigureOutput(this.state, this.control, spec.rate, spec.channels); }
        // catch { return Err; }
        // ```
        // What:     `if self.state.recovery.is_some()` asks whether an output is already being opened again.
        //           Then the ring is made and the same attempt is used, and the load succeeds either way.
        // Why:      An output that went away is no fault of this file, so the track is kept and tried
        //           again instead of being reported as unplayable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (state.recovery) { newRing(); askForOutput(); return; }
        // ```
        if self.state.recovery.is_some() {
            new_ring(self.state, spec.rate, spec.channels);
            ask_for_output(self.state, self.control, Instant::now());
        } else if reconfigure_output(self.state, self.control, spec.rate, spec.channels).is_err() {
            return Err(());
        }
        // What:     `return Ok(());` reports that the new output started.
        // Why:      Complete the successful load.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    ///      `fn abandon_load(&mut self, _failure: ())` resets the track facts and drops the decoder.
    /// Why:
    ///       A failed open or output start publishes its load number and leaves the engine idle.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// abandonLoad(_failure: void): void { failLoad(this.state, this.control); this.state.source = null; }
    /// ```
    fn abandon_load(
        &mut self,
        _failure: (),
    ) {
        // What:     `fail_load(self.state, self.control);` resets playing, ended, rate, channels, position,
        //           duration and decode flags, then publishes this load's failure number.
        // Why:      Kotlin reports the failed load and the deck keeps no stale track facts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // failLoad(this.state, this.control);
        // ```
        fail_load(self.state, self.control);
        // What:     `self.state.source = None;` drops any decoder installed before the output start failed.
        // Why:      No source remains when no output consumes it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.state.source = null;
        // ```
        self.state.source = None;
    }
}

/// What:
///      `impl NormalizationGainTarget for Control { ... }`.
///  Implements the gain slot over the shared control block's atomic float bits.
/// Why:
///       The worker applies a load's starting gain and a late gain to the same slot the realtime callback reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Control implements NormalizationGainTarget
/// ```
impl NormalizationGainTarget for Control {
    /// What:
    ///      `fn store_normalization_gain(&self, gain: f32)` stores the gain as the track's target only.
    /// Why:
    ///       The realtime callback reads this slot on every audio buffer and moves toward a late gain at most
    ///       one decibel per second once a sample has been heard.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storeNormalizationGain(gain: number): void { this.norm.storeNormalizationGain(gain); }
    /// ```
    fn store_normalization_gain(
        &self,
        gain: f32,
    ) {
        // What:     `self.norm.store_normalization_gain(gain);` delegates to the shared track gain's target store.
        // Why:      The control block keeps the gain state in one host-tested value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.norm.storeNormalizationGain(gain);
        // ```
        self.norm.store_normalization_gain(gain);
    }

    /// What:
    ///      `fn store_track_starting_gain(&self, gain: f32)` stores the new track's starting gain as both
    ///      the published level and the target and clears the heard flag.
    /// Why:
    ///       A new track starts at its own level at once and has not been heard yet,
    ///      so a gain arriving before its first sample becomes its starting level.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// storeTrackStartingGain(gain: number): void { this.norm.storeTrackStartingGain(gain); }
    /// ```
    fn store_track_starting_gain(
        &self,
        gain: f32,
    ) {
        // What:     `self.norm.store_track_starting_gain(gain);` writes both slots and clears the heard flag.
        // Why:      The new track starts at its own gain and its first arriving gain snaps instead of sliding.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.norm.storeTrackStartingGain(gain);
        // ```
        self.norm.store_track_starting_gain(gain);
    }
}
