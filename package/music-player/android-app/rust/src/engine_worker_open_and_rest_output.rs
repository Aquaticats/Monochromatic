//! Opening an output around the ring of samples,
//! and starting and resting it as the player is asked to play,
//! pause or has come to a track's end.

/// What:
///      `use super::{...};` takes the output's two interfaces,
///      the worker's state and the function that fills a block from the worker's module.
/// Why:
///      An output is opened into that state,
///      started and rested through its interface,
///      and its callback does nothing but fill blocks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AudioOutput, OutputStream, WorkerState } from "./engine_worker";
/// import { renderBlock } from "./engine_worker_render_block";
/// ```
use super::{
    AudioOutput,
    OutputStream,
    WorkerState,
    engine_worker_render_block::render_block,
};

/// What:
///      `use crate::engine::Control;` is the block of shared flags between the engine and its worker.
/// Why:
///      The play wish and the end of a track are read there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Control } from "./engine";
/// ```
use crate::engine::Control;

/// What:
///      `use crate::error::PlayerError;` is the player's own error.
/// Why:
///      An output that does not open answers with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlayerError } from "./error";
/// ```
use crate::error::PlayerError;

/// What:
///      `use sound_output_recovery::LentRing;` holds the ring's read end and gives it back when it is dropped.
/// Why:
///      An output that is lost leaves the samples it has not played for the next one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LentRing } from "sound-output-recovery";
/// ```
use sound_output_recovery::LentRing;

/// What:
///      `Arc` is a shared pointer several threads may hold,
///      `AtomicBool` a true-or-false value they may read and write without a lock,
///      and `Ordering` says how such a write becomes visible to the others.
/// Why:
///      The audio thread's function keeps its own handle on the shared flags,
///      and every output gets a fresh flag that says it was lost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Flag = { value: boolean }; // objects are shared by reference, and Atomics.load/store read and write them
/// ```
use std::sync::{
    Arc,
    atomic::{
        AtomicBool,
        Ordering,
    },
};

/// What:
///     `fn open_output(...) -> Result<(), PlayerError>` opens an output reading the ring that exists,
///     and succeeds with nothing or fails with the player's error.
/// Why:
///     A lost output is opened again around the same ring,
///     so it goes on with the next sample.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openOutput(state: WorkerState, control: Control, rate: number, channels: number): void
/// ```
pub(super) fn open_output<O: AudioOutput>(
    state: &mut WorkerState<O>,
    control: &Arc<Control>,
    rate: u32,
    channels: u16,
) -> Result<(), PlayerError> {
    // What:     `.and_then(LentRing::borrow)` takes the read end out of its home when there is one.
    //           `let Some(mut ring) = ... else { return Err(...) };` leaves with an error otherwise.
    // Why:      An output without samples to read is not opened.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ring = state.ringHome && LentRing.borrow(state.ringHome); if (!ring) throw new PlayerError();
    // ```
    let Some(mut ring) = state.ring_home.as_ref().and_then(LentRing::borrow) else {
        return Err(PlayerError::Audio("no sample ring".to_owned()));
    };
    // What:     `let mut callback_gain = control.norm.callback_for_output(rate, channels);` builds the new
    //           callback's own gain state from the level the old callback last published, the target the
    //           worker stored and whether the track has been heard.
    // Why:      A new load stored its starting gain in both slots and cleared heard, while a seek leaves a
    //           movement or an unseen start in progress, so a rebuilt output either resumes at the heard
    //           level or snaps to a gain that arrived before the track's first sample.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let callbackGain = control.norm.callbackForOutput(rate, channels);
    // ```
    let mut callback_gain = control
        .norm
        .callback_for_output(rate, channels, control.volume());
    // What:     `let callback_control = Arc::clone(control);`. `Arc::clone(control)` makes
    //           ANOTHER refcounted handle to the SAME shared `Control` block (bumps the
    //           atomic reference count; does not copy the block). `control` is already a
    //           `&Arc<Control>`, so this clones through the borrow.
    // Why:      The realtime callback (built next) must read/write the control atomics, so
    //           it needs its own owned handle that it can keep after this function returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const callbackControl = control; // same shared object, GC-managed
    // ```
    let callback_control = Arc::clone(control);
    // What:     `let callback_channels = channels as usize;`. CAST the `u16` channel count
    //           to `usize` for use as a multiplier/length inside the callback.
    // Why:      The callback computes `frames * channels` as a `usize` sample count; pre-cast
    //           so it is the right width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const callbackChannels = channels;
    // ```
    let callback_channels = channels as usize;
    // What:     `let stream_load = state.loads_handled;` copies the number of the load this output is for.
    // Why:      The callback compares it with the number of loads asked for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const streamLoad = state.loadsHandled;
    // ```
    let stream_load = state.loads_handled;
    // What:     `Arc::new(AtomicBool::new(false))` is a fresh shared flag.
    // Why:      A late report from an older output cannot mark this one as lost.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const flag = { value: false };
    // ```
    let flag = Arc::new(AtomicBool::new(false));
    // A new output gets its own full second before it can be called stalled.
    state.asks_seen = control.callback_asks.load(Ordering::Relaxed);
    state.asks_unchanged_since = None;
    // What:     `let stream = state.output.open(rate, channels, flag, move |out: &mut [f32]| { ... })?;`.
    //           `move |out| { ... }` is a closure (an arrow function) that takes ownership of `ring`,
    //           `callback_control` and `callback_gain`; `out: &mut [f32]` is the lent block to fill,
    //           `ring.consumer.as_mut()` lends the read end to be changed, and the trailing `?` returns the error from this
    //           function when the output does not open.
    // Why:      The output calls it on its audio thread for every block; on the phone that is AAudio.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stream = state.output.open(rate, channels, flag, (out) => {
    //   renderBlock(ring.consumer, out, callbackControl, callbackChannels, callbackGain);
    // });
    // ```
    let stream = state.output.open(
        rate,
        channels,
        Arc::clone(&flag),
        move |out: &mut [f32]| {
            // One relaxed add per requested block: no lock, no clock and no allocation on the audio thread.
            callback_control
                .callback_asks
                .fetch_add(1, Ordering::Relaxed);
            // What:     `render_block(&mut cons, out, &callback_control, callback_channels, &mut callback_gain);`
            //           lends each captured value and the block to the function that fills it.
            // Why:      All that sounds is decided in one place the host tests run.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // renderBlock(cons, out, callbackControl, callbackChannels, callbackGain);
            // ```
            // What:     `out.fill(0.0); return;` writes silence over the block and leaves the closure,
            //           when a later load than this output's has been asked for.
            // Why:      The play wish now belongs to that later track.
            //           One atomic read: the audio thread neither locks nor allocates.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (Atomics.load(callbackControl.loadsRequested, 0) > streamLoad) return out.fill(0);
            // ```
            if callback_control.loads_requested.load(Ordering::Acquire) > stream_load {
                out.fill(0.0);
                return;
            }
            // What:     `if let Some(cons) = ring.consumer.as_mut()` runs the body when the read end is there,
            //           which it is for as long as this function lives.
            // Why:      The record gives the read end home only when the function is destroyed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (ring.consumer) renderBlock(ring.consumer, ...);
            // ```
            if let Some(cons) = ring.consumer.as_mut() {
                render_block(
                    cons,
                    out,
                    &callback_control,
                    callback_channels,
                    &mut callback_gain,
                );
            }
        },
    )?;
    state.stream = Some(stream);
    state.lost = Some(flag);
    state.stream_started = false;
    sync_stream_running(state, control);
    return Ok(());
}

/// What:
///      `fn sync_stream_running<O: AudioOutput>(state: &mut WorkerState<O>, control: &Control)`
///      asks the open output to start when the player is to play and is neither paused nor ended,
///      to pause when the player is paused,
///      and to play out what it holds when the track has ended.
///      `&mut WorkerState<O>` lends the worker's state to be changed;
///      `&Control` lends the shared flags to read.
/// Why:
///      Starting and pausing are asked for on the worker's thread,
///      never in the audio callback,
///      and this one place keeps the stream's state matched to the player's wish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function syncStreamRunning(state: WorkerState, control: Control): void {
///   if (!state.stream) { state.streamStarted = false; return; }
///   const play = Atomics.load(control.playing) && !Atomics.load(control.ended);
///   if (play && !state.streamStarted) { state.stream.start(); state.streamStarted = true; }
///   else if (!play && state.streamStarted) {
///     if (Atomics.load(control.ended)) state.stream.finish(); else state.stream.pause();
///     state.streamStarted = false;
///   }
/// }
/// ```
pub(super) fn sync_stream_running<O: AudioOutput>(
    state: &mut WorkerState<O>,
    control: &Control,
) {
    if state.stream.is_none() {
        state.stream_started = false;
        return;
    }
    let should_play =
        control.playing.load(Ordering::Acquire) && !control.ended.load(Ordering::Acquire);
    if should_play && !state.stream_started {
        let result = match state.stream.as_ref() {
            Some(stream) => stream.start(),
            None => return,
        };
        match result {
            Ok(()) => state.stream_started = true,
            Err(error) => {
                tracing::warn!(cause = %error, "the output would not start");
                if let Some(flag) = state.lost.as_ref() {
                    flag.store(true, Ordering::Release);
                }
            }
        }
    } else if !should_play && state.stream_started {
        // A pause is silent at once; the end of a track is still in the device's buffer and is to be heard.
        let ended = control.ended.load(Ordering::Acquire);
        let result = match state.stream.as_ref() {
            Some(stream) if ended => stream.finish(),
            Some(stream) => stream.pause(),
            None => return,
        };
        match result {
            Ok(()) => state.stream_started = false,
            Err(error) => {
                tracing::warn!(cause = %error, ended, "the output would not rest");
                if let Some(flag) = state.lost.as_ref() {
                    flag.store(true, Ordering::Release);
                }
            }
        }
    }
}
