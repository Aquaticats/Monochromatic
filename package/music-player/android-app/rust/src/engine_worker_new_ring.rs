//! The empty ring of samples a load and a seek begin with.
//!
//! It closes the output that is open,
//! forgets the ring that output read,
//! and makes a new one for about a second of sound.

/// What:
///      `use std::sync::Arc;`.
///      A value with several owners on several threads;
///      its sibling `Rc` stays on one thread.
/// Why:
///      The worker and the output that is open both hold the place the ring's read end lives in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared by reference.
/// ```
use std::sync::Arc;

/// What:
///     `use std::sync::Mutex;`.
///     A lock that lets one thread at a time use the value inside.
/// Why:
///     The ring's read end is sent home through it when a stream closes,
///     never on the audio thread's block path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // nothing to import: one thread
/// ```
use std::sync::Mutex;

/// What:
///      `use ringbuf::traits::Split;`.
///      The trait whose `.split()` cuts one ring into its write end and its read end.
///      In Rust a trait's methods are callable only when the trait is in scope.
/// Why:
///      The two ends go to two threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no equivalent: a method needs no import
/// ```
use ringbuf::traits::Split;

/// What:
///      `use ringbuf::HeapRb;`.
///      A queue of fixed size on the heap that needs no lock between one writer and one reader.
/// Why:
///      The decoded samples wait in it for the speaker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a fixed-size lock-free Float32Array queue
/// ```
use ringbuf::HeapRb;

/// What:
///      `use super::{AudioOutput, WorkerState};`.
///      The trait of an output,
///      and everything the worker thread remembers between two turns.
/// Why:
///      The ring's two ends are fields of that state,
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
    // What:     `state.prod = None;`. Drop the previous ring producer (the old WRITE end).
    // Why:      We are about to build a brand-new ring; discard the stale producer first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // state.prod = null;
    // ```
    state.prod = None;
    state.lost = None;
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
    // What:     `let ring = HeapRb::<f32>::new(capacity);`. Allocate a heap ring buffer of
    //           `capacity` `f32` slots. `::<f32>` is the "turbofish" syntax that pins the
    //           element type, and `::new(...)` is the associated constructor.
    // Why:      The shared lock-free queue between this decode thread and the audio thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ring = new RingBuffer<number>(capacity);
    // ```
    let ring = HeapRb::<f32>::new(capacity);
    // What:     `let (prod, cons) = ring.split();`. `ring.split()` CONSUMES the ring and
    //           returns its two halves, TUPLE-DESTRUCTURED into `prod` (the `HeapProd<f32>`
    //           write end) and `cons` (the `HeapCons<f32>` read end).
    // Why:      `prod` stays with the worker to push samples; `cons` is moved into the
    //           home that lends it to each output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { prod, cons } = ring.split();
    // ```
    let (prod, cons) = ring.split();
    // What:     `Arc::new(Mutex::new(Some(cons)))` puts the read end into a shared, locked slot.
    //           `state.prod = Some(prod)` keeps the write end.
    // Why:      An output borrows the read end from there and gives it back when it closes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // state.ringHome = { consumer: cons }; state.prod = prod;
    // ```
    state.ring_home = Some(Arc::new(Mutex::new(Some(cons))));
    state.prod = Some(prod);
}
