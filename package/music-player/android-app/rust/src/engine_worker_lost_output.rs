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
///     `use std::time::{Duration, Instant};`.
///     A length of time,
///     and a point on a clock that never goes back.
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
};

/// How long after an output was lost a track that plays stays silent before the output is opened again.
///
/// Pulled headphones lose the output,
/// and Android also sends a broadcast on which Kotlin pauses.
/// The two arrive in no fixed order;
/// opening only after this time leaves the pause room to arrive first.
/// The value is a choice,
/// not a measurement.
pub(super) const SETTLE_AFTER_LOSS: Duration = Duration::from_millis(1000);

/// The wait after the first refused attempt;
/// each further wait doubles.
/// A choice,
/// not a measurement.
pub(super) const FIRST_RETRY_WAIT: Duration = Duration::from_millis(100);

/// The longest wait between two attempts.
/// A choice,
/// not a measurement.
pub(super) const LONGEST_RETRY_WAIT: Duration = Duration::from_secs(5);

/// How long the output has to stay away,
/// while the track is to play,
/// before the app is told.
/// A choice,
/// not a measurement.
pub(super) const TELL_AFTER: Duration = Duration::from_secs(5);

/// What:
///     A record of one stretch without an output.
///     `u32` is a 32-bit count that cannot be negative (its sibling `u64` is wider than a count of attempts needs).
/// Why:
///     The worker keeps trying across many turns of its loop and has to remember how far it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Recovery = { since: number; nextTry: number; wait: number; refusals: number; told: boolean };
/// ```
pub(super) struct Recovery {
    /// When the current stretch of trying began.
    since: Instant,
    /// The earliest point for the next attempt of a track that plays.
    next_try: Instant,
    /// The wait that follows the next refusal.
    wait: Duration,
    /// How many attempts in a row were refused.
    refusals: u32,
    /// Whether the app has been told about this stretch.
    told: bool,
    /// Whether a play,
    /// a seek or a load asked for the output during this stretch.
    /// A failure nobody asked for is told by the system,
    /// any other in the app.
    asked: bool,
}

/// The ways a stretch without an output begins and begins anew.
impl Recovery {
    /// What:
    ///     An associated function building a record whose first attempt is due after `delay`.
    ///     `now + delay` adds a length of time to a point in time.
    /// Why:
    ///     A lost output waits for [`SETTLE_AFTER_LOSS`];
    ///     a seek that needs an output does not wait.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static startingAt(now: number, delay: number): Recovery
    /// ```
    pub(super) fn starting_at(
        now: Instant,
        delay: Duration,
    ) -> Recovery {
        return Recovery {
            since: now,
            next_try: now + delay,
            wait: FIRST_RETRY_WAIT,
            refusals: 0,
            told: false,
            asked: false,
        };
    }

    /// A person or the player asked for something:
    /// count and waits start over.
    /// An output that is still settling keeps its point in time.
    fn ask_again(
        &mut self,
        now: Instant,
    ) {
        self.since = now;
        self.wait = FIRST_RETRY_WAIT;
        self.told = false;
        self.asked = true;
        if self.refusals > 0 {
            self.next_try = now;
        }
    }
}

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
    let lost = state.lost.as_ref().is_some_and(|flag| return flag.load(Ordering::Acquire));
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
    note_lost(state, now);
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
        now >= recovery.next_try
    } else {
        recovery.refusals == 0
    };
    if due {
        attempt(state, control, now);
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
    let settling = recovery.refusals == 0 && now < recovery.next_try;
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
            recovery.refusals += 1;
            recovery.next_try = now + recovery.wait;
            // `.min(...)` keeps the smaller of the two.
            recovery.wait = (recovery.wait * 2).min(LONGEST_RETRY_WAIT);
            if !recovery.told && now.duration_since(recovery.since) >= TELL_AFTER {
                recovery.told = true;
                // Stored before the count rises, so whoever sees the new count reads its answer.
                control.output_failure_asked.store(recovery.asked, Ordering::Release);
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
