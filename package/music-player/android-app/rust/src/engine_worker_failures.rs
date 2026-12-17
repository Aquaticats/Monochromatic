//! What:
//!  The worker's failure-state reset and audio-error conversion.
//! Why:
//!  Both helpers sit beside the worker's playback logic so each file stays within the line budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // failLoad(state, control) and audioError(error)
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

/// What:
///  `use crate::error::PlayerError;`.
///  The crate's one app-wide error type,
///  a tagged union of failure cases.
/// Why:
///  `audio_error` converts an AAudio error into the player's own error enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlayerError } from "./error";
/// ```
use crate::error::PlayerError;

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
///      `fn fail_load(state: &WorkerState, control: &Arc<Control>)`.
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
pub(super) fn fail_load(
    state: &WorkerState,
    control: &Arc<Control>,
) {
    control.playing.store(false, Ordering::Release);
    control.ended.store(false, Ordering::Release);
    control.decode_done.store(false, Ordering::Release);
    control.rate.store(0, Ordering::Release);
    control.channels.store(0, Ordering::Release);
    control.start_frame.store(0, Ordering::Release);
    control.frames_played.store(0, Ordering::Release);
    control.duration_ms.store(0, Ordering::Release);
    control
        .failed_load
        .store(state.loads_handled, Ordering::Release);
}

/// What:
///      `fn audio_error<E: std::fmt::Debug>(error: E) -> PlayerError`.
///  A GENERIC function:
///  `<E: std::fmt::Debug>` introduces one type parameter `E` constrained
///           (the `:` is a trait BOUND) to types that implement `std::fmt::Debug` (the
///           developer-facing `{:?}` formatting trait).
///  `error: E` takes any such value BY VALUE;
///  it returns a `PlayerError`.
/// Why:
///       AAudio builder/stream calls return DIFFERENT error types;
///  one generic helper turns any of them into our single `PlayerError` so callers can `?` them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function audioError(error: unknown): PlayerError { return new PlayerError(`${error}`); }
/// ```
pub(super) fn audio_error<E: std::fmt::Debug>(error: E) -> PlayerError {
    // What:     `PlayerError::Audio(format!("{error:?}"))`. `format!(...)` is a MACRO (the `!`
    //           marks it) that builds an owned `String` from a template; `{error:?}` formats
    //           `error` with its `Debug` representation. `PlayerError::Audio(...)` wraps that
    //           string in the `Audio` variant of our error enum. No trailing `;`, so this is
    //           the TAIL EXPRESSION the function returns.
    // Why:      Flatten the opaque AAudio error to readable text and hand it back as our
    //           `Audio` error case.
    // Gotcha:   `format!` ALLOCATES a `String`; that is fine here because `audio_error` runs
    //           on the worker thread (during setup), never inside the realtime callback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new PlayerError({ kind: "audio", message: String(error) });
    // ```
    return PlayerError::Audio(format!("{error:?}"));
}
