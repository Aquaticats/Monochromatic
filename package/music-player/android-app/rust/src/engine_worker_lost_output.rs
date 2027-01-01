//! Opening the output again after the device took it away,
//! or after it would not open for a seek:
//! when to try,
//! how long to wait,
//! and when the app is told.
//! All of it runs on the worker's thread;
//! the audio thread only raises a flag or is closed.

/// What:
///     `use std::sync::atomic::Ordering;`.
///     How strictly a read or write of a shared flag or counter is ordered against other memory.
/// Why:
///     The flags here are read by the threads that serve Kotlin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // nothing to import: one thread
/// ```
use std::sync::atomic::Ordering;

/// What:
///     `use std::sync::Arc;`.
///     A shared pointer counted safely across threads (its sibling `Rc` stays on one thread).
/// Why:
///     The function that opens an output takes the shared control block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // nothing to import
/// ```
use std::sync::Arc;

/// What:
///     `use std::time::Instant;`.
///     A point on a clock that never goes back.
/// Why:
///     The next attempt is set at a point in time,
///     and a test hands in points of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // performance.now() and plain numbers of milliseconds
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///     `use crate::engine::Control;`.
///     The block of shared flags and counters.
/// Why:
///     The play wish is read from it and what failed is published into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Control } from "./engine";
/// ```
use crate::engine::Control;

/// What:
///     `use super::{AudioOutput, WorkerState, open_output};`.
///     Three names from the worker module this file belongs to.
/// Why:
///     An attempt opens the worker's output around the ring it already has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AudioOutput, WorkerState, openOutput } from "./engine_worker";
/// ```
use super::{
    AudioOutput,
    WorkerState,
    open_output,
    sync_stream_running,
};

/// What:
///     `pub(super) use sound_output_recovery::{...};`.
///     Brings the waits,
///     the telling and the record of one stretch from the package both players use
///     (`package/music-player/sound-output-recovery`),
///     and lends the names on to the worker.
/// Why:
///     The desktop player waits and tells by the same rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Recovery, FIRST_RETRY_WAIT } from "sound-output-recovery";
/// ```
pub(super) use sound_output_recovery::{
    Recovery,
    SETTLE_AFTER_LOSS,
};

/// How long an open output may go without asking the callback for samples,
/// while a track plays and is neither draining nor paused,
/// before the output counts as lost.
///
/// The owner's rule for round 2;
/// a choice,
/// not a measurement.
const NOT_ASKED_FOR_SAMPLES_FOR_LOSS: Duration = Duration::from_secs(1);

/// What:
///     The other waits of the same package,
///     for the sidecar tests only (`#[cfg(test)]`).
/// Why:
///     The tests walk through every wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { FIRST_RETRY_WAIT } from "sound-output-recovery";
/// ```
#[cfg(test)]
pub(super) use sound_output_recovery::{
    FIRST_RETRY_WAIT,
    LONGEST_RETRY_WAIT,
    TELL_AFTER,
};

/// What:
///     `fn note_lost<O: AudioOutput>(...)`:
///     `<O: AudioOutput>` says it works for any output type `O`,
///     `&mut WorkerState<O>` lends the worker's state to be changed.
/// Why:
///     A stream the device disconnected calls its function no more and must be closed by another thread
///     than the one that reported it;
///     this is that thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noteLost<O>(state: WorkerState<O>, now: number): void
/// ```
pub(super) fn note_lost<O: AudioOutput>(
    state: &mut WorkerState<O>,
    now: Instant,
) {
    // What:     `.as_ref()` looks into the optional flag without taking it, `.is_some_and(|flag| ...)` is true
    //           only when there is one and the closure `|flag| ...` says so.
    // Why:      No flag means no open output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!state.lost?.value) return;
    // ```
    let lost = state
        .lost
        .as_ref()
        .is_some_and(|flag| return flag.load(Ordering::Acquire));
    if !lost {
        return;
    }
    // What:     Setting the fields to `None` ("nothing") destroys what they held.
    // Why:      Destroying the stream closes it, which sends the ring's read end home.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // state.stream?.close(); state.stream = undefined; state.lost = undefined;
    // ```
    state.stream = None;
    state.lost = None;
    state.stream_started = false;
    tracing::warn!("the output was disconnected");
    state.recovery = Some(Recovery::starting_at(now, SETTLE_AFTER_LOSS));
}

/// One turn of the worker's loop:
/// notices a loss and makes the attempt that is due.
///
/// A track that plays is tried at the set points in time.
/// A paused one is tried once,
/// silent either way,
/// and then waits for a play,
/// a seek or a load.
pub(super) fn tend_output<O: AudioOutput>(
    state: &mut WorkerState<O>,
    control: &Arc<Control>,
    now: Instant,
) {
    note_output_stopped_asking(state, control, now);
    note_lost(state, now);
    sync_stream_running(state, control);
    // What:     `let Some(recovery) = ... else { return; };` takes the value out of the optional,
    //           or leaves the function when there is none.
    // Why:      With an output open there is nothing to do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recovery = state.recovery; if (recovery === undefined) return;
    // ```
    let Some(recovery) = state.recovery.as_ref() else {
        return;
    };
    let playing = control.playing.load(Ordering::Acquire);
    let due = if playing {
        recovery.is_due(now)
    } else {
        recovery.refusals() == 0
    };
    if due {
        attempt(state, control, now);
    }
}

/// Watches the open output's ask counter and raises its lost flag when it
/// has not asked for samples for one second while a track plays.
///
/// Pause is told apart by the play gate,
/// draining by the decode-done and ended flags,
/// and a slow drive by the callback still asking while the ring is empty.
fn note_output_stopped_asking<O: AudioOutput>(
    state: &mut WorkerState<O>,
    control: &Arc<Control>,
    now: Instant,
) {
    let Some(flag) = state.lost.clone() else {
        state.asks_unchanged_since = None;
        return;
    };
    let asks = control.callback_asks.load(Ordering::Relaxed);
    let playing = control.playing.load(Ordering::Acquire);
    let draining =
        control.decode_done.load(Ordering::Acquire) || control.ended.load(Ordering::Acquire);
    if !state.stream_started || !playing || draining || state.recovery.is_some() {
        state.asks_seen = asks;
        state.asks_unchanged_since = None;
        return;
    }
    if asks != state.asks_seen {
        state.asks_seen = asks;
        state.asks_unchanged_since = Some(now);
        return;
    }
    let Some(since) = state.asks_unchanged_since else {
        state.asks_unchanged_since = Some(now);
        return;
    };
    if now.duration_since(since) >= NOT_ASKED_FOR_SAMPLES_FOR_LOSS {
        flag.store(true, Ordering::Release);
    }
}

/// A play,
/// a seek or a load asks for the output at once.
/// Only an output still settling after a loss makes them wait,
/// while the track is to play.
pub(super) fn ask_for_output<O: AudioOutput>(
    state: &mut WorkerState<O>,
    control: &Arc<Control>,
    now: Instant,
) {
    // A press, a seek or a load starts a fresh second on the open stream.
    state.asks_seen = control.callback_asks.load(Ordering::Relaxed);
    state.asks_unchanged_since = None;
    sync_stream_running(state, control);
    // What:     `.as_mut()` borrows the value inside the optional to change it.
    // Why:      With no stretch running there is nothing to ask for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (state.recovery === undefined) return;
    // ```
    let Some(recovery) = state.recovery.as_mut() else {
        return;
    };
    recovery.ask_again(now);
    let settling = recovery.is_settling(now);
    if settling && control.playing.load(Ordering::Acquire) {
        return;
    }
    attempt(state, control, now);
}

/// Opens the output once,
/// around the ring the worker already has,
/// and notes how it went.
fn attempt<O: AudioOutput>(
    state: &mut WorkerState<O>,
    control: &Arc<Control>,
    now: Instant,
) {
    // Nothing is loaded after a load that failed: there is no track to sound.
    if state.source.is_none() {
        return;
    }
    let rate = control.rate.load(Ordering::Acquire);
    // `as u16` narrows the stored count back to the type the output takes.
    let channels = control.channels.load(Ordering::Acquire) as u16;
    // What:     `match` takes the two forms of a result: `Ok(())` success, `Err(error)` failure.
    // Why:      A failure sets the next attempt instead of ending the track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { openOutput(); } catch (error) { ... }
    // ```
    match open_output(state, control, rate, channels) {
        Ok(()) => {
            state.recovery = None;
            control.output_refused.store(false, Ordering::Release);
        }
        Err(error) => {
            tracing::warn!(cause = %error, "the output did not open again");
            control.output_refused.store(true, Ordering::Release);
            let Some(recovery) = state.recovery.as_mut() else {
                return;
            };
            recovery.refused(now);
            if let Some(asked) = recovery.take_due_telling(now) {
                // Stored before the count rises, so whoever sees the new count reads its answer.
                control.output_failure_asked.store(asked, Ordering::Release);
                control.output_failures.fetch_add(1, Ordering::AcqRel);
            }
        }
    }
}

/// What:
///     `#[cfg(test)] #[path = "..."] mod tests;` attaches a sibling file of tests,
///     compiled by the test runner only.
/// Why:
///     The tests hand in the points in time and need no waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // engine_worker_lost_output.test.ts
/// ```
#[cfg(test)]
#[path = "engine_worker_lost_output_tests.rs"]
mod tests;
