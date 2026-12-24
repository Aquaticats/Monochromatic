//! What one block of the speaker gets:
//!  silence while paused,
//!  otherwise the next decoded samples from the ring at the current volume and level,
//!  silence for what the ring lacks,
//!  the end-of-track flag,
//!  and the position moved by the frames played.
//!
//! It runs on the audio thread of the device,
//! so it never decodes,
//! allocates,
//! locks,
//! blocks or logs.
//! It takes a plain slice and no device type,
//! so the tests on the host run the same code the phone runs.

/// What:
///      `use std::sync::atomic::Ordering;`.
///      The argument of every atomic read and write that says how it is ordered against other memory operations.
/// Why:
///      The play gate,
///      the decode and end flags and the frame counter are shared with other threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no equivalent: JS Atomics don't expose a memory-ordering argument
/// ```
use std::sync::atomic::Ordering;

/// What:
///      `use ringbuf::HeapCons;`.
///      The read end of the ring buffer of samples.
///      Its sibling `HeapProd` is the write end,
///      which stays on the worker thread.
/// Why:
///      The block is filled from this end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the reader of a fixed-size lock-free Float32Array queue
/// ```
use ringbuf::HeapCons;

/// What:
///      `use ringbuf::traits::Consumer;`.
///      The interface that gives the read end its `pop_slice` method.
/// Why:
///      Rust only lets a method of an interface be called where the interface is imported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no equivalent: an import that unlocks .popSlice()
/// ```
use ringbuf::traits::Consumer;

/// What:
///      `use crate::engine::Control;`.
///      The block of atomic values shared by the engine,
///      the worker and this code.
/// Why:
///      It holds the play gate,
///      the volume,
///      the gain,
///      the flags and the counter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Control } from "./engine";
/// ```
use crate::engine::Control;

/// What:
///      `use crate::engine_worker_late_gain::CallbackGain;`.
///      The gain state this audio thread owns alone.
/// Why:
///      A late gain moves the level smoothly across blocks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CallbackGain } from "./engine_worker_late_gain";
/// ```
use crate::engine_worker_late_gain::CallbackGain;

/// What:
///      `pub(super) fn render_block(...)` fills `out`,
///      the interleaved samples of one block.
///      `pub(super)` means the parent module (the worker) can call it.
///      `&mut` lends a value to be changed,
///      `&` lends it to be read only.
///      `&mut [f32]` is a view of a run of 32-bit floats that someone else owns
///      (its sibling `Vec<f32>` would own them,
///      and this code may not allocate).
///      `usize` is the unsigned integer used for lengths (not `u32` or `i32`).
/// Why:
///      The device's callback and the tests' stand-in both hand their buffer to this one function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renderBlock(cons, out: Float32Array, control, channels: number, gainState): void
/// ```
pub(super) fn render_block(
    cons: &mut HeapCons<f32>,
    out: &mut [f32],
    control: &Control,
    channels: usize,
    gain_state: &mut CallbackGain,
) {
    // What:     `if !control.playing.load(Ordering::Acquire) { ... }`. `control.playing.load(Ordering::Acquire)`
    //           atomically READS the play gate; `Acquire` pairs with the engine's `Release`
    //           writes. `!` negates it: the block runs when we are PAUSED.
    // Why:      When paused we must output silence and NOT drain the ring, so the buffered
    //           audio survives for a seamless resume.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (Atomics.load(control.playing, 0) === 0) { ... }
    // ```
    if !control.playing.load(Ordering::Acquire) {
        // What:     `out.fill(0.0);`. `.fill(0.0)` writes the `f32` value `0.0` into every
        //           slot of the `out` slice (the speaker buffer).
        // Why:      Output pure silence this cycle while paused.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // out.fill(0);
        // ```
        out.fill(0.0);
        // What:     `return;` leaves the function early with no value.
        // Why:      This block is finished (silence), and nothing may be taken from the ring.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return;
    }
    // What:     `let popped = cons.pop_slice(out);`. `pop_slice(out)` pops up to `out.len()`
    //           samples from the ring's read end STRAIGHT into the `out` buffer and returns
    //           how many were actually available (a `usize`). `out` is `&mut [f32]`, lent to
    //           the popper to write into.
    // Why:      Copy decoded audio from the ring into the speaker buffer in one move (no
    //           allocation, realtime-safe).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const popped = cons.popSlice(out);
    // ```
    let popped = cons.pop_slice(out);
    // What:     `let volume = control.volume();` atomically reads the user's volume, including
    //           any ducking the main thread applied.
    // Why:      The volume applies at full strength to this block while the normalization level
    //           moves at its own limited rate inside `gain_state`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const volume = control.volume();
    // ```
    let volume = control.volume();
    // What:     `control.norm.process_block(gain_state, &mut out[..popped], volume);` scales each whole popped
    //           frame by the current level times the volume, snaps when the track is unheard or moves the level
    //           at most one decibel per played second toward the target, publishes the new level and marks the
    //           track heard once a whole frame played.
    // Why:      The callback runs one host-tested path over the shared gain state, so this path allocates
    //           nothing, takes no lock, and logs nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // control.norm.processBlock(gainState, out.subarray(0, popped), volume);
    // ```
    control
        .norm
        .process_block(gain_state, &mut out[..popped], volume);
    // What:     `for sample in &mut out[..popped] { *sample = (*sample).clamp(-1.0, 1.0); }` visits
    //           every popped sample through a mutable reference (`&mut`) and hard-limits it to the
    //           valid output range. `*sample` dereferences the borrow to read and write the `f32`.
    // Why:      This is the final clamp of a sample to -1..1, kept here after the volume and the
    //           normalization level so a clipped master cannot push samples past full scale.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < popped; i++) out[i] = Math.max(-1, Math.min(1, out[i]));
    // ```
    for sample in &mut out[..popped] {
        *sample = (*sample).clamp(-1.0, 1.0);
    }
    // What:     `let total = out.len();` reads how many samples the buffer holds, a `usize`.
    // Why:      Fewer popped than this means the ring under-ran.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const total = out.length;
    // ```
    let total = out.len();
    // What:     `if popped < total { ... }`. Compare popped samples to the total requested.
    //           Fewer popped than requested means the ring under-ran (not enough decoded yet).
    // Why:      Detect underrun so we can zero the tail and possibly flag end-of-track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (popped < total) { ... }
    // ```
    if popped < total {
        // What:     `out[popped..].fill(0.0);`. `out[popped..]` is the SLICE from index
        //           `popped` to the end (range syntax). `.fill(0.0)` writes `0.0` into every
        //           slot of that tail.
        // Why:      Output silence for the unfilled tail instead of leaving stale/garbage data.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // out.fill(0, popped); // zero from `popped` to the end
        // ```
        out[popped..].fill(0.0);
        // What:     `if control.decode_done.load(Ordering::Acquire) { ... }`. Atomically READ
        //           the `decode_done` flag with `Acquire`. True means the decoder is finished.
        // Why:      An underrun WHILE decoding is done means the track has fully drained, i.e.
        //           it ended.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (Atomics.load(control.decodeDone, 0) !== 0) { ... }
        // ```
        if control.decode_done.load(Ordering::Acquire) {
            // What:     `control.ended.store(true, Ordering::Release);`. Atomically set the
            //           `ended` flag to `true` with `Release`, publishing it to Kotlin's
            //           pollers.
            // Why:      Signal "track ended" so the controller can advance to the next track.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // Atomics.store(control.ended, 0, 1 /* true */);
            // ```
            // What:     `.load` reads a shared yes or no; `.swap(false, ...)` writes `false` and answers what
            //           was there, in one step, so only one block acts on it.
            // Why:      A file that could not be read pauses the player at the last sound heard; only a file that
            //           was read to its end ends the track.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!control.readFailed) control.ended = true;
            // else if (takeOnce(control.pauseForFailedRead)) control.playing = false;
            // ```
            if !control.read_failed.load(Ordering::Acquire) {
                control.ended.store(true, Ordering::Release);
            } else if control.pause_for_failed_read.swap(false, Ordering::AcqRel) {
                control.playing.store(false, Ordering::Release);
            }
        }
    }
    // What:     `if let Some(played_frames) = popped.checked_div(channels) { ... }`.
    //           `checked_div` divides `popped` (a SAMPLE count) by `channels`, returning
    //           `None` when `channels == 0` (a checked divide that cannot divide-by-zero)
    //           and `Some(played_frames)` otherwise, where `played_frames` is the FRAME
    //           count (samples per frame equals channels). The `if let` runs the body only
    //           on `Some`. The name differs from the `frames` callback parameter so the
    //           played count never shadows the requested one.
    // Why:      Only advance the played-frame counter when channels is valid; `checked_div`
    //           folds the zero-guard and the divide into one call (no separate `> 0` check).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const playedFrames = channels > 0 ? Math.floor(popped / channels) : null;
    // if (playedFrames !== null) { ... }
    // ```
    if let Some(played_frames) = popped.checked_div(channels) {
        // What:     `control.frames_played.fetch_add(played_frames as u64, Ordering::AcqRel);`.
        //           `as u64` CASTS the `usize` frame count to the atomic's 64-bit width.
        //           `.fetch_add(delta, ordering)` atomically ADDS the delta to the counter
        //           (a read-modify-write). `Ordering::AcqRel` is both Acquire and Release at
        //           once, correct for a read-modify-write that both observes and publishes.
        // Why:      Advance the position counter by the frames we just played, so Kotlin's
        //           polled position moves forward.
        // Gotcha:   `fetch_add` is an ATOMIC increment (not a plain `+=`); it returns the OLD
        //           value, which we ignore here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Atomics.add(control.framesPlayed, 0, playedFrames);
        // ```
        control
            .frames_played
            .fetch_add(played_frames as u64, Ordering::AcqRel);
    }
}
