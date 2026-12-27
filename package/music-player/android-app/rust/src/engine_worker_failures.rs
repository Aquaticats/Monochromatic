//! What:
//!  The worker's failure-state reset.
//! Why:
//!  It sits beside the worker's playback logic so each file stays within the line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // failLoad(state, control)
//! ```

/// What:
///  `use std::sync::atomic::Ordering;`.
///  An enum describing how strictly an atomic read or write is ordered against other memory operations,
///  with siblings ranging from `Relaxed` through `Acquire`/`Release` to `SeqCst`.
/// Why:
///  Resetting the shared track facts stores each flag with `Release` ordering.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no equivalent: JS Atomics don't expose a memory-ordering argument
/// ```
use std::sync::atomic::Ordering;

/// What:
///  `use std::sync::Arc;`.
///  An atomically reference-counted shared pointer,
///  whose sibling `Rc` is single-thread only.
/// Why:
///  The worker and the realtime callback both hold the shared `Control` block through `Arc`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // both threads close over the same control object; GC handles lifetime
/// ```
use std::sync::Arc;

/// What:
///  `use crate::engine::Control;`.
///  The shared all-atomic control and telemetry block read by Kotlin and written by the worker.
/// Why:
///  `fail_load` resets the track facts and failed-load sequence that live in this block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Control } from "./engine";
/// ```
use crate::engine::Control;
/// Import the cause the failure carries to Kotlin.
use crate::error::PlayerErrorCause;

/// What:
///  `use super::AudioOutput;`.
///  The interface the worker opens its output through.
/// Why:
///  `WorkerState` is written over it,
///  so naming that type names the interface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AudioOutput } from "./engine_worker_audio_output";
/// ```
use super::AudioOutput;

/// What:
///  `use super::WorkerState;`.
///  The worker's owned playback state declared by its parent module.
/// Why:
///  `fail_load` reads the load sequence number that `WorkerState` carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WorkerState } from "./engine_worker";
/// ```
use super::WorkerState;

/// What:
///      `fn fail_load<O: AudioOutput>(state: &WorkerState<O>, control: &Arc<Control>)`.
///  `<O: AudioOutput>` is a type parameter:
///      whichever output the worker was built with.
///  Resets every track fact the previous track left in `control` (silent,
///           not ended,
///  no rate,
///  no channels,
///  no length,
///  no position) and then publishes this load's sequence number as the failed one.
/// Why:
///       A load whose file opens but does not decode used to return with the
///           previous track's duration and play state still in `control`,
///  and nothing told Kotlin;
///  the deck then showed a stale length and playback stalled in silence.
///  The sequence number is stored last so a reader
///           that sees it also sees the reset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function failLoad(state: WorkerState, control: Control): void { ... }
/// ```
pub(super) fn fail_load<O: AudioOutput>(
    state: &WorkerState<O>,
    control: &Arc<Control>,
    cause: PlayerErrorCause,
) {
    control.ended.store(false, Ordering::Release);
    control.decode_done.store(false, Ordering::Release);
    forget_read_failure(control);
    control.rate.store(0, Ordering::Release);
    control.channels.store(0, Ordering::Release);
    control.start_frame.store(0, Ordering::Release);
    control.frames_played.store(0, Ordering::Release);
    control.duration_ms.store(0, Ordering::Release);
    control
        .failed_cause
        .store(cause.code(), Ordering::Release);
    control
        .failed_load
        .store(state.loads_handled, Ordering::Release);
}

/// What:
///     `fn note_read_failure(control: &Control)` borrows the shared block read-only (`&`) and sets both flags;
///     atomics can be written through such a borrow.
/// Why:
///     The callback then pauses,
///     once,
///     where it would have ended the track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteReadFailure(control: Control): void { control.readFailed = control.pauseForFailedRead = true; }
/// ```
pub(super) fn note_read_failure(control: &Control) {
    // The pause is noted first, so whoever sees the failure sees that its pause is still to come.
    control.pause_for_failed_read.store(true, Ordering::Release);
    control.read_failed.store(true, Ordering::Release);
}

/// What:
///     `fn forget_read_failure(control: &Control)` clears both flags.
/// Why:
///     A new track or a seek starts reading afresh.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function forgetReadFailure(control: Control): void { control.readFailed = control.pauseForFailedRead = false; }
/// ```
pub(super) fn forget_read_failure(control: &Control) {
    control
        .pause_for_failed_read
        .store(false, Ordering::Release);
    control.read_failed.store(false, Ordering::Release);
}
