//! The empty ring of samples a load and a seek begin with.
//!
//! It closes the output that is open,
//! forgets the ring that output read,
//! and makes a new one for about a second of sound,
//! never below the Android floor.

/// What:
///      `use super::{AudioOutput, WorkerState};`.
///      The trait of an output,
///      and everything the worker thread remembers between two turns.
/// Why:
///      The ring's write end and its read end's home live in that state,
///      which is generic over the output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AudioOutput, WorkerState } from "./engine_worker";
/// ```
use super::{
    AudioOutput,
    WorkerState,
};

/// What:
///      `const MIN_RING: usize = 8192;`.
///  A compile-time constant named `MIN_RING` of type `usize`.
///  `usize` is the unsigned integer wide enough to address any
///           byte/index in memory on this platform (32 bits on a 32-bit OS,
///  64 bits on a 64-bit OS);
///  siblings the reader might expect:
///  `u32`,
///  `u64`,
///  `i32`,
///  `i64`.
///           `8192` is the floor capacity,
///  in samples,
///  for the ring buffer.
/// Why:
///       `usize` (not `u32`/`u64`) because this number is used as a buffer length and
///           every std collection sizing API wants `usize`;
///  mixing widths forces casts.
///           A floor keeps the ring big enough to ride out scheduling jitter even for a
///           degenerate low-rate/mono track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MIN_RING = 8192; // minimum ring capacity in samples
/// ```
const MIN_RING: usize = 8192;

/// What:
///     `fn new_ring(...)` closes the open output and replaces the sample ring with an empty one.
/// Why:
///     A load and a seek must not play samples decoded before them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newRing(state: WorkerState, rate: number, channels: number): void
/// ```
pub(super) fn new_ring<O: AudioOutput>(
    state: &mut WorkerState<O>,
    rate: u32,
    channels: u16,
) {
    // What:     `state.stream = None;`. Drop the previous AAudio stream by assigning the
    //           empty `Option`. Dropping the stream closes it and stops its callback.
    // Why:      Stop the old track's output before opening the new stream, freeing the old
    //           consumer the callback held.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // state.stream = null;
    // ```
    state.stream = None;
    state.lost = None;
    state.stream_started = false;
    state.asks_unchanged_since = None;
    // What:     `let capacity = ((rate as usize) * (channels as usize)).max(MIN_RING);`.
    //           `rate as usize` and `channels as usize` CAST the `u32`/`u16` to `usize`
    //           (pointer-wide) so the multiply produces a `usize` length. `.max(MIN_RING)`
    //           returns whichever is larger, the product or the 8192-sample floor.
    // Why:      Size the ring to about one second of interleaved audio (rate times
    //           channels), but never below `MIN_RING` for degenerate low-rate/mono tracks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const capacity = Math.max(rate * channels, MIN_RING);
    // ```
    let capacity = ((rate as usize) * (channels as usize)).max(MIN_RING);
    // What:     `state.producer.new_ring(capacity)` replaces the write end and returns
    //           the read end's home.
    // Why:      The shared ring producer drops the old write end and builds the new ring;
    //           Android keeps its own capacity floor and its own stream closing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // state.ringHome = state.producer.newRing(capacity);
    // ```
    let home = state.producer.new_ring(capacity);
    state.ring_home = Some(home);
}
