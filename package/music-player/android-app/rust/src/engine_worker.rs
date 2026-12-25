//! The engine worker thread and the AAudio realtime callback.
//!  The worker owns the decode `Source`,
//!  the SPSC ring producer,
//!  and the open output,
//!  and is the only thread that touches them;
//!  the output's callback (on AAudio's realtime thread) owns the ring consumer
//!  and only runs `engine_worker_render_block`,
//!  which pops,
//!  gates and advances.
//! The device is behind `AudioOutput`,
//!  so this file and what it uses also compile for the tests on the host.
//!  Load and seek both rebuild the output through `reconfigure_output`,
//!  which is how the ring is flushed (the desktop engine's mechanism).
//!
//! Mental model for a TypeScript reader:
//!  this is the audio side of an Android music player written in Rust.
//!  AAudio is Android's native low-latency audio output API
//! (the counterpart to cpal/CoreAudio/WASAPI on desktop).
//!  "SPSC ring" is a single-producer/single-consumer ring buffer:
//!  a fixed-size lock-free queue split into a WRITE end (the producer,
//!  on this worker thread) and a READ end (the consumer,
//!  on AAudio's realtime thread).
//!  The worker decodes audio in chunks and pushes samples into the WRITE end;
//!  AAudio calls our callback on a realtime thread whenever the speakers need more samples,
//!  and that callback pops from the READ end.
//! Because the two ends live on different threads,
//!  the queue is the only thing they share,
//!  and it needs no lock.
//!
//! Realtime-thread rule (the reason the code is shaped this way):
//!  the AAudio callback runs on a hard-realtime thread,
//!  so it must NEVER allocate memory,
//!  take a lock,
//!  or block.
//!  All of those can stall and cause an audible glitch.
//!  That is why decoding
//! (which allocates) happens on this worker thread,
//!  and the callback only pops,
//!  scales samples,
//!  and writes into a buffer AAudio handed it.

/// What:
///      `use std::sync::atomic::Ordering;`.
///  `Ordering` is an enum describing how strictly an atomic read/write is ordered against OTHER memory operations
///           on the same thread.
///  Siblings (variants) range from `Relaxed` (loosest:
///           the access is indivisible but not ordered against anything else) through
///           `Acquire`/`Release` (used to publish/observe data across threads) to `SeqCst` (strictest).
///  An "atomic" operation is one the hardware performs indivisibly,
///  so two threads can touch the value without a lock.
/// Why:
///       Every read/write of the shared `Control` atomics below must pass an `Ordering`;
///  we pass `Acquire`/`Release` to safely hand data between the worker thread and the realtime callback,
///  and `AcqRel` for read-modify-write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no equivalent: JS Atomics don't expose a memory-ordering argument
/// ```
use std::sync::atomic::Ordering;

/// What:
///      `use std::sync::mpsc::{Receiver, TryRecvError};`.
///  `mpsc` is "multi-producer,
///           single-consumer":
///  a thread-safe channel/queue for passing values between threads.
///  `Receiver<T>` is the READ end of that channel (where we pull `Command`s out).
///  `TryRecvError` is the error type returned when a NON-blocking receive cannot produce a value,
///  with two cases:
///  `Empty` (no message right now) and `Disconnected` (every sender is gone).
///  Sibling you might expect:
///  `Sender<T>`,
///  the WRITE end,
///  which lives in `engine.rs` not here.
/// Why:
///       The worker pulls playback commands (load/seek/quit) from the `Receiver`,
///           and distinguishes "nothing queued yet" from "the engine handle was dropped"
///           via the two `TryRecvError` cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the read side of a cross-thread message queue, with EMPTY / DISCONNECTED states
/// ```
use std::sync::mpsc::{
    Receiver,
    TryRecvError,
};

/// What:
///      `use std::sync::Arc;`.
///  `Arc<T>` is an ATOMICALLY reference-counted shared pointer:
///  cloning it bumps a thread-safe counter,
///  and the inner `T` is freed
///           when the last clone drops.
///  Sibling:
///  `Rc<T>`,
///  the same idea but NOT thread-safe (single-thread only).
/// Why:
///       The shared `Control` block must live in two threads at once (this worker
///           and the realtime callback);
///  `Arc` lets both hold a clone of one block.
///           `Rc` would not compile because the block crosses a thread boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // both threads close over the same `control` object; GC handles lifetime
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
///     `use std::sync::atomic::AtomicBool;`.
///     A true-or-false value several threads may read and write without a lock.
/// Why:
///     Each output gets one of its own,
///     raised when the device takes the output away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Flag = { value: boolean };
/// ```
use std::sync::atomic::AtomicBool;

/// What:
///      `use std::thread;`.
///  The standard-library threading module,
///  which provides `thread::sleep` (pause the current thread).
///  We import the MODULE here (and write `thread::sleep` below),
///  not a specific item.
/// Why:
///       The worker naps with `thread::sleep` when there is no work,
///  to top the ring up without burning a CPU core.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no blocking sleep in TS; mentally `await new Promise(r => setTimeout(r, ms))`
/// ```
use std::thread;

/// What:
///      `use std::time::Duration;`.
///  `Duration` is a span of time (seconds plus nanoseconds) used by `thread::sleep` and timers.
///  It is a value type,
///  not a wall-clock instant;
///  sibling you might expect:
///  `Instant`,
///  a point in time.
/// Why:
///       We build a fixed 5-millisecond `Duration` (the idle nap) as a named const
///           below and pass it to `thread::sleep`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS uses a plain number of milliseconds instead of a Duration type
/// ```
use std::time::Duration;

/// What:
///     `use std::time::Instant;`.
///     A point on a clock that never goes back.
/// Why:
///     The loop tells the output's recovery what time it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const now = performance.now();
/// ```
use std::time::Instant;

/// What:
///      `use ringbuf::traits::{Producer, Split};`.
///  These are TRAITS
///           (interfaces):
///  importing them brings their methods into scope.
///  `Split` gives `.split()` (cut one ring buffer into a producer half and a consumer half).
///  `Producer` gives `.push_slice(...)` (write samples into the WRITE end).
///           In Rust a trait's methods are callable only when the trait is in scope.
/// Why:
///       We split the ring buffer,
///  push from the producer on this thread,
///  and each method family needs its trait imported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no equivalent: importing interfaces just to unlock .split()/.pushSlice()/.popSlice()
/// ```
use ringbuf::traits::{
    Producer,
    Split,
};

/// What:
///      `use ringbuf::{HeapProd, HeapRb};`.
///  `HeapRb<T>` is a heap-allocated ring buffer (a fixed-size circular queue).
///  `.split()` yields a `HeapProd<T>` (the WRITE end) and a `HeapCons<T>` (the READ end).
///  The worker holds the `HeapProd<f32>`;
///      the output's callback holds the other half.
///  Both halves can live on different threads
///           (single-producer,
///  single-consumer).
/// Why:
///       A lock-free hand-off of `f32` audio samples from the decode thread to the realtime audio thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a fixed-size lock-free Float32Array queue split into a writer and a reader
/// ```
use ringbuf::{
    HeapProd,
    HeapRb,
};

/// What:
///      `use crate::decode::Source;`.
///  `crate::` means "from the root of THIS crate" (this Rust package),
///  not an external dependency.
///  `Source` is the TRAIT (the decoder interface with `spec()`/`next_chunk()`/`seek()`)
///  that the worker stores its decoder behind.
/// Why:
///       The worker's `WorkerState` owns a `Box<dyn Source>` so it stays decoder-agnostic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Source } from "./decode";
/// ```
use crate::decode::Source;

/// What:
///      `use crate::engine::{Command, Control};`.
///  From this crate's `engine` module:
///  `Command` is the worker's input enum (`Load`/`Seek`/`SetNormalizationGain`/`Quit`);
///           `Control` is the shared,
///  all-atomic control/telemetry block read by Kotlin
///           and written by the worker and callback.
/// Why:
///       The worker receives `Command`s and reads and writes `Control`'s atomics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command, Control } from "./engine";
/// ```
use crate::engine::{
    Command,
    Control,
};

/// What:
///      `use crate::error::PlayerError;`.
///  Our one app-wide error type (a tagged union of failure cases) from this crate's `error` module.
/// Why:
///       `reconfigure_output` and the AAudio helpers return `PlayerError` so the
///           `?` operator can propagate any failure uniformly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlayerError } from "./error";
/// ```
use crate::error::PlayerError;

/// What:
///  The worker's failure-state reset lives in a sibling module.
/// Why:
///  Keeping those helpers beside the worker leaves this file within the line budget.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { failLoad } from "./engine_worker_failures";
/// ```
#[path = "engine_worker_failures.rs"]
mod engine_worker_failures;
/// What:
///  Bring the failure helper into this module's scope.
/// Why:
///  The load steps call it by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { failLoad } from "./engine_worker_failures";
/// ```
use engine_worker_failures::{fail_load, forget_read_failure, note_read_failure};

/// What:
///  `use crate::engine_worker_gain_order::{apply_late_gain, perform_load};` brings in the
///  host-testable order functions:
///  one runs a load's starting-gain order and one applies a late gain.
/// Why:
///  The worker calls both so the order the host tests check is the order Android runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { applyLateGain, performLoad } from "./engine_worker_gain_order";
/// ```
use crate::engine_worker_gain_order::{
    apply_late_gain,
    perform_load,
};

/// What:
///  The real decoder and AAudio implementation of the host-testable load steps lives in a sibling module.
/// Why:
///  Keeping the output implementation here leaves the worker's own file smaller,
///  while `handle_load` only drives the shared order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeLoadOutput } from "./engine_worker_load_output";
/// ```
#[path = "engine_worker_load_output.rs"]
mod engine_worker_load_output;
/// What:
///  Bring the real load-output type into this module's scope.
/// Why:
///  `handle_load` builds one and hands it to `perform_load`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeLoadOutput } from "./engine_worker_load_output";
/// ```
use engine_worker_load_output::NativeLoadOutput;

/// What:
///      The interface the output is opened through lives in a sibling module.
/// Why:
///      It keeps the device out of this file,
///      so the host compiles and tests the worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AudioOutput } from "./engine_worker_audio_output";
/// ```
#[path = "engine_worker_audio_output.rs"]
mod engine_worker_audio_output;
/// What:
///      `pub(crate) use ...::AudioOutput;` brings the interface into this module and lets the rest of the crate name it.
/// Why:
///      `engine.rs` hands the worker the output it is to use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type { AudioOutput } from "./engine_worker_audio_output";
/// ```
pub(crate) use engine_worker_audio_output::AudioOutput;

/// What:
///      What fills one block of the output lives in a sibling module.
/// Why:
///      It runs on the audio thread and has no device type,
///      so tests run it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { renderBlock } from "./engine_worker_render_block";
/// ```
#[path = "engine_worker_render_block.rs"]
mod engine_worker_render_block;
/// What:
///      `use engine_worker_render_block::render_block;` brings that function into scope.
/// Why:
///      `reconfigure_output` hands it to each new output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { renderBlock } from "./engine_worker_render_block";
/// ```
use engine_worker_render_block::render_block;

/// What:
///     `use sound_output_recovery::{LentRing, RingHome};`.
///     The read end of the sample ring,
///     lent to an output and given back when the output closes,
///     from the package both players use.
/// Why:
///     The worker keeps the home and lends the read end to each output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LentRing, RingHome } from "sound-output-recovery";
/// ```
use sound_output_recovery::{
    LentRing,
    RingHome,
};

/// What:
///     `#[path = "..."] mod engine_worker_lost_output;` attaches a sibling file as a child module.
/// Why:
///     When and how often to open a lost output again is one matter of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as lostOutput from "./engine_worker_lost_output";
/// ```
#[path = "engine_worker_lost_output.rs"]
mod engine_worker_lost_output;

/// What:
///     `use engine_worker_lost_output::{...};`.
///     The record of a stretch without an output and the three functions that act on it.
/// Why:
///     The loop,
///     a seek and a load call them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Recovery, askForOutput, noteLost, tendOutput } from "./engine_worker_lost_output";
/// ```
use engine_worker_lost_output::{
    Recovery,
    ask_for_output,
    note_lost,
    tend_output,
};

/// What:
///      The AAudio implementation of the output,
///      compiled for Android only (`#[cfg(target_os = "android")]`).
/// Why:
///      AAudio does not exist on the host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AaudioOutput } from "./engine_worker_aaudio_output";
/// ```
#[cfg(target_os = "android")]
#[path = "engine_worker_aaudio_output.rs"]
mod engine_worker_aaudio_output;
/// What:
///      `pub(crate) use ...::AaudioOutput;` lets the rest of the crate name the device's output,
///      on Android.
/// Why:
///      `Engine::new` builds its worker with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { AaudioOutput } from "./engine_worker_aaudio_output";
/// ```
#[cfg(target_os = "android")]
pub(crate) use engine_worker_aaudio_output::AaudioOutput;

/// What:
///      `pub(crate) mod test_output;` under `#[cfg(test)]` declares the tests' stand-in output (the sibling file).
/// Why:
///      The worker's tests and the engine's tests both play into it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as testOutput from "./engine_worker_test_output";
/// ```
#[cfg(test)]
#[path = "engine_worker_test_output.rs"]
pub(crate) mod test_output;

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
///      `const IDLE_SLEEP: Duration = Duration::from_millis(5);`.
///  A constant named `IDLE_SLEEP` of type `Duration` (a time span).
///  `Duration::from_millis(5)` is an "associated function" (a static/factory method on the `Duration` type,
///  reached with `::`) that builds a 5-millisecond span.
/// Why:
///       The nap length when the ring is full or nothing is loaded:
///  short enough to keep the ~1s buffer topped up,
///  long enough not to spin a CPU core.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IDLE_SLEEP = 5; // milliseconds; mentally a Duration
/// ```
const IDLE_SLEEP: Duration = Duration::from_millis(5);

/// What:
///      `struct WorkerState<O: AudioOutput> { ... }` (`O` is whichever output the worker was built with) declares a record type holding everything the
///           worker thread owns across iterations.
///  Fields:
///           - `source: Option<Box<dyn Source>>`.
///  `Box<dyn Source>` is an OWNING pointer to a heap-allocated value that implements the `Source` trait,
///  where the exact decoder type is erased ("dyn" = dynamic dispatch).
///  `Option<T>` is Rust's "value or nothing" (it has no `null`);
///  `Some(x)` carries a value,
///             `None` is empty.
///  Siblings of `Box<T>`:
///  `Rc<T>`/`Arc<T>` (shared,
///  refcounted).
///           - `stream: Option<O::Stream>` (`O::Stream` is the type this kind of output gives for one open output).
///  The current AAudio stream,
///  owned,
///  or `None`.
///           - `prod: Option<HeapProd<f32>>`.
///  The ring's WRITE end,
///  owned,
///  or `None`.
///           - `pending: Vec<f32>`.
///  A growable,
///  heap-allocated,
///  OWNED array of `f32` samples.
///  Siblings:
///  `&[f32]` (a borrowed view) and `[f32; N]` (a fixed-size stack array);
///  we use `Vec` because the length varies per chunk and we own it.
///           - `pending_pos: usize`.
///  A read cursor (an index) into `pending`.
/// Why:
///       Keeping one struct lets the worker carry the decoder,
///  output stream,
///  ring producer,
///  and the leftover-samples carryover across loop iterations.
///  `Box`
///           (not `Rc`/`Arc`) because only this thread ever touches the source.
///  `Vec`
///           (not `&[f32]`) because the carryover must outlive the decode call that produced it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WorkerState {
///   source: Source | null = null;
///   stream: AudioStream | null = null;
///   prod: RingProducer | null = null;
///   pending: number[] = [];
///   pendingPos = 0;
/// }
/// ```
struct WorkerState<O: AudioOutput> {
    /// What:
    ///      `output: O` is the value that opens outputs:
    ///      AAudio on the phone,
    ///      a stand-in in tests.
    /// Why:
    ///      A load and a seek each open a new one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// output: AudioOutput;
    /// ```
    output: O,
    /// What:
    ///      `source: Option<Box<dyn Source>>`.
    ///  The decoder for the loaded track,
    ///  or `None` when nothing is loaded.
    ///  `Box<dyn Source>` is an owning heap pointer behind the `Source` interface (the concrete decoder type is
    ///           hidden).
    ///  The backing file is a `dup`-ed `content://` Android file descriptor.
    ///  Sibling you might expect:
    ///  `&dyn Source` (a borrow) but we OWN it so it lives as long as the track is loaded.
    /// Why:
    ///       The worker pulls chunks from this each pump;
    ///  wrapping in `Option` lets "nothing loaded" be a first-class state rather than a null pointer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// source: Source | null;
    /// ```
    source: Option<Box<dyn Source>>,
    /// What:
    ///      `stream: Option<O::Stream>` (`O::Stream` is the type this kind of output gives for one open output).
    ///  The current AAudio output stream,
    ///  owned,
    ///           or `None` before the first track.
    ///  Dropping the `AudioStream` value closes the stream and stops the realtime callback firing.
    /// Why:
    ///       We rebuild this per track (load/seek),
    ///  and storing it in `Option` lets us set it to `None` to tear the old one down before opening a new one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stream: AudioStream | null;
    /// ```
    stream: Option<O::Stream>,
    /// What:
    ///      `prod: Option<HeapProd<f32>>`.
    ///  The ring buffer's WRITE end for `f32` samples,
    ///  owned,
    ///  or `None`.
    ///  The decode pump pushes into this.
    /// Why:
    ///       Recreated per track alongside the stream;
    ///  `Option` models the "no ring
    ///           yet" state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// prod: RingProducer | null;
    /// ```
    prod: Option<HeapProd<f32>>,
    /// What:
    ///      `pending: Vec<f32>`.
    ///  An OWNED,
    ///  growable array of leftover decoded samples
    ///           that a full ring could not accept yet (backpressure carryover).
    ///  `Vec<f32>`
    ///           (not `&[f32]` borrowed,
    ///  not `[f32; N]` fixed-size) because the length varies and the worker owns these bytes until they are pushed.
    /// Why:
    ///       When the ring is full mid-chunk,
    ///  we stash the unpushed tail here and retry next pump instead of dropping or re-decoding audio.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pending: number[];
    /// ```
    pending: Vec<f32>,
    /// What:
    ///      `pending_pos: usize`.
    ///  A read cursor (index) into `pending`:
    ///  how many of its samples have already been pushed into the ring.
    ///  `usize` because it is an array index (siblings `u32`/`u64`/`i32`;
    ///  std indexing wants `usize`).
    /// Why:
    ///       Lets us resume pushing the carryover from where we left off without reallocating or shifting the `Vec`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pendingPos: number;
    /// ```
    pending_pos: usize,
    /// What:
    ///      `loads_handled: u64`.
    ///  How many `Command::Load` requests the worker has started handling,
    ///           counting the one in progress.
    /// Why:
    ///       Kotlin counts the loads it queues;
    /// this count names the load a failure belongs to,
    ///  because the worker handles loads in the order they were queued.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// loadsHandled: number;
    /// ```
    loads_handled: u64,
    /// The place the current ring's read end comes home to;
    /// nothing while no ring exists.
    ring_home: Option<RingHome>,
    /// The flag the open output raises when the device takes it away.
    lost: Option<Arc<AtomicBool>>,
    /// The stretch without an output that is running,
    /// if one is.
    recovery: Option<Recovery>,
}

/// What:
///      `impl<O: AudioOutput> WorkerState<O> { ... }`.
///  An `impl` block attaches methods/associated functions to the `WorkerState` type.
///  Here it holds just the constructor.
/// Why:
///       Group the "how to build a fresh WorkerState" function with the type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WorkerState { /* methods, e.g. a constructor, go here */ }
/// ```
impl<O: AudioOutput> WorkerState<O> {
    /// What:
    ///      `fn new(output: O) -> WorkerState<O>`.
    ///  An ASSOCIATED function (no `self` parameter,
    ///           so it is called as `WorkerState::new(output)`,
    ///  like a static factory) that returns a fresh,
    ///  empty `WorkerState`.
    /// Why:
    ///       One place that defines the "nothing loaded" starting state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static create(): WorkerState { return new WorkerState(); }
    /// ```
    fn new(output: O) -> WorkerState<O> {
        // What:     `WorkerState { source: None, stream: None, prod: None, pending: Vec::new(), pending_pos: 0 }`.
        //           Construct the struct. `None` is the empty case of `Option` for the
        //           three owning slots. `Vec::new()` is an associated function (reached
        //           with `::`) that makes an empty, zero-capacity growable array.
        //           `pending_pos: 0` starts the cursor at the front. There is no trailing
        //           `;`, so this struct literal is the function's TAIL EXPRESSION and
        //           therefore its return value.
        // Why:      Hand back a worker state with nothing loaded and an empty carryover.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { source: null, stream: null, prod: null, pending: [], pendingPos: 0 };
        // ```
        return WorkerState {
            output,
            source: None,
            stream: None,
            prod: None,
            pending: Vec::new(),
            pending_pos: 0,
            loads_handled: 0,
            ring_home: None,
            lost: None,
            recovery: None,
        };
    }
}

/// What:
///      `pub(crate) fn worker_run<O: AudioOutput>(rx: Receiver<Command>, control: Arc<Control>, output: O)`.
///           `pub(crate)` means "visible everywhere inside THIS crate,
///  but not exported to other crates" (a narrower visibility than plain `pub`).
///  This is the worker thread's entry point.
///  `rx: Receiver<Command>` is the READ end of the command channel,
///  taken BY VALUE (the worker now owns it).
///  `control: Arc<Control>` is a shared,
///  refcounted handle to the control block,
///  also taken by value
///           (the caller handed us our own clone).
///  The function returns nothing (no `->`).
/// Why:
///       This runs on the dedicated worker thread:
///  it drains commands,
///  decodes audio into the ring,
///  and naps when idle.
///  Returning ends the thread and drops the AAudio stream (stopping audio).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function workerRun(rx: Receiver<Command>, control: Control): void { ... }
/// ```
pub(crate) fn worker_run<O: AudioOutput>(
    rx: Receiver<Command>,
    control: Arc<Control>,
    output: O,
) {
    // What:     `let mut state = WorkerState::new(output);`. Declare a LOCAL variable `state`
    //           and call the `WorkerState::new(output)` associated function to fill it. `mut`
    //           marks it MUTABLE (Rust variables are read-only by default); we need it
    //           because every command/pump mutates `state`'s fields.
    // Why:      Hold the worker's owned playback state for the whole thread lifetime.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let state = WorkerState.create();
    // ```
    let mut state = WorkerState::new(output);
    // What:     `loop { ... }`. Rust's infinite loop (equivalent to `while (true)`). It
    //           runs until something inside `return`s out of the function.
    // Why:      The worker runs forever, one iteration per "drain commands, pump, maybe
    //           nap" cycle, until told to quit or the channel dies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { ... }
    // ```
    loop {
        // What:     `loop { ... }`. An INNER infinite loop that drains all currently
        //           queued commands before doing any decode work. It exits via `break`
        //           (out of this inner loop only) or `return` (out of the whole function).
        // Why:      Process every pending command in one batch so state is up to date
        //           before we pump audio.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (true) { /* drain all queued commands */ }
        // ```
        loop {
            // What:     `match rx.try_recv() { ... }`. `rx.try_recv()` is a NON-blocking
            //           receive: it returns `Result<Command, TryRecvError>` immediately,
            //           either `Ok(command)` if one is queued or `Err(...)` if not.
            //           `match` then inspects that result and runs the matching arm,
            //           binding the inner value. This is how Rust unpacks success/failure
            //           without exceptions.
            // Why:      Pull the next command if there is one, otherwise decide whether to
            //           stop draining (empty) or end the thread (disconnected).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const res = rx.tryRecv(); // { ok: true, value } | { ok: false, error }
            // ```
            match rx.try_recv() {
                // What:     `Ok(Command::Load(file, starting_gain)) => handle_load(...)`.
                //           One match arm. `Ok(...)` is the success case of `Result`;
                //           inside it `Command::Load(file, starting_gain)` matches the `Load`
                //           variant of the `Command` enum and binds its three payloads:
                //           `file` (a `std::fs::File`, moved out) and
                //           `starting_gain` (an `f32`).
                //           The arm calls `handle_load`, passing `&mut state` (an
                //           EXCLUSIVE borrow: lending `state` mutably) and `&control` (a
                //           SHARED read-only borrow).
                // Why:      A `Load` command means "open this file at this starting gain and (maybe) start
                //           playing"; we delegate to `handle_load`.
                // Gotcha:   `&mut state` lends `state` to `handle_load` mutably; while that
                //           borrow is active no other code may touch `state`. `file` is
                //           MOVED into `handle_load` (the channel no longer owns it).
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (cmd.kind === "load") handleLoad(state, control, cmd.file, cmd.startingGain);
                // ```
                Ok(Command::Load(file, starting_gain)) => handle_load_boxed(&mut state, &control, file, starting_gain),
                // What:     `Ok(Command::SetNormalizationGain(gain)) => apply_late_gain(control.as_ref(), gain)`.
                //           Matches the gain variant inside `Ok`, binds the `f32` gain, and applies it on the
                //           worker thread so it stays ordered behind the load it belongs to. `as_ref()` borrows
                //           the `Control` inside the shared `Arc` without moving the handle.
                // Why:      A late gain goes through the same command queue as the load instead of writing the
                //           shared slot directly, so the load cannot overwrite it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (cmd.kind === "setGain") applyLateGain(control, cmd.gain);
                // ```
                Ok(Command::SetNormalizationGain(gain)) => apply_late_gain(control.as_ref(), gain),
                // What:     `Ok(Command::Seek(position_sec)) => handle_seek(&mut state, &control, position_sec)`.
                //           Match the `Seek` variant inside `Ok`, binding its single `f64`
                //           payload (seconds) to `position_sec`. `f64` is a 64-bit
                //           floating-point number (sibling `f32`, the 32-bit float); we
                //           use `f64` for a precise seek position. Calls `handle_seek` with
                //           the same `&mut state` / `&control` borrows.
                // Why:      A `Seek` command repositions the loaded track.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (cmd.kind === "seek") handleSeek(state, control, cmd.positionSec);
                // ```
                Ok(Command::Seek(position_sec)) => {
                    // Apply the seek, then note it taken up so a reader stops reporting the asked second only now.
                    handle_seek(&mut state, &control, position_sec);
                    control.seeks_handled.fetch_add(1, Ordering::AcqRel);
                }
                // What:     `Ok(Command::Quit) => return`. Match the `Quit` variant (no
                //           payload) inside `Ok`. The arm is the bare keyword `return`,
                //           which exits `worker_run` entirely (and thus ends the thread).
                // Why:      A `Quit` command stops the worker; returning drops `state`,
                //           which drops the `AudioStream`, which stops audio.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (cmd.kind === "quit") return;
                // ```
                // What:     `Ok(Command::Play) => ask_for_output(...)` handles the word that playing was asked for.
                // Why:      An output that would not open is tried at once when a person presses play.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (cmd.kind === "play") askForOutput(state, control, performance.now());
                // ```
                Ok(Command::Play) => ask_for_output(&mut state, &control, Instant::now()),
                Ok(Command::Quit) => return,
                // What:     `Err(TryRecvError::Empty) => break`. Match the failure case
                //           `Err(...)` whose inner error is `TryRecvError::Empty` (the
                //           queue is momentarily empty). `break` exits the INNER drain
                //           loop only, not the outer worker loop.
                // Why:      No more commands queued right now, so stop draining and go pump
                //           audio.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (e === "empty") break; // nothing queued; go decode
                // ```
                Err(TryRecvError::Empty) => break,
                // What:     `Err(TryRecvError::Disconnected) => return`. Match the failure
                //           case whose inner error is `Disconnected` (every `Sender` was
                //           dropped, so no command can ever arrive again). The arm
                //           `return`s out of the whole function.
                // Why:      The engine handle is gone; shut the worker down (and its stream).
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (e === "disconnected") return; // engine dropped; end thread
                // ```
                Err(TryRecvError::Disconnected) => return,
            }
        }
        // What:     `tend_output(...)` notices a disconnected output and opens it again when that is due.
        //           `Instant::now()` reads the clock.
        // Why:      The device's own thread may not close its stream; this thread does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // tendOutput(state, control, performance.now());
        // ```
        tend_output(&mut state, &control, Instant::now());
        // What:     `let did_work = if state.source.is_some() { pump(&mut state, &control) } else { false };`.
        //           An `if`/`else` used as an EXPRESSION (its value is assigned to
        //           `did_work`). `state.source.is_some()` returns `true` when the `Option`
        //           holds a value (a track is loaded). When true we call `pump(...)`
        //           (passing `&mut state` exclusive borrow and `&control` shared borrow),
        //           whose `bool` result becomes `did_work`; otherwise `did_work` is
        //           `false`. Both arms must yield the same type (`bool`).
        // Why:      Only decode when something is loaded; otherwise there is no work, so
        //           we will nap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const didWork = state.source !== null ? pump(state, control) : false;
        // ```
        let did_work = if state.source.is_some() {
            pump(&mut state, &control)
        } else {
            false
        };
        // What:     `if !did_work { thread::sleep(IDLE_SLEEP); }`. `!did_work` is logical
        //           NOT (the `!` operator) on the `bool`. When no work happened, call
        //           `thread::sleep(IDLE_SLEEP)` to block this thread for the 5ms `Duration`.
        // Why:      Avoid busy-looping a CPU core when the ring is full or nothing is
        //           loaded; nap briefly, then re-check.
        // Gotcha:   `thread::sleep` BLOCKS the whole thread synchronously; it is NOT TS's
        //           async `setTimeout`. Nothing else runs on this thread during the nap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!didWork) await new Promise(r => setTimeout(r, IDLE_SLEEP));
        // ```
        if !did_work {
            thread::sleep(IDLE_SLEEP);
        }
    }
}

/// What:
///      `fn handle_load(state: &mut WorkerState, control: &Arc<Control>, file: std::fs::File, starting_gain: f32)`.
///           A private function (no `pub`).
///  `state: &mut WorkerState` is an EXCLUSIVE borrow (we mutate the worker state).
///  `control: &Arc<Control>` is a SHARED read-only borrow of the refcounted control handle.
///  `file: std::fs::File` is taken BY VALUE (the worker now owns the open file).
///  `starting_gain: f32` is the gain the new track begins at.
/// Why:
///       Count this load and hand its file,
///      and starting gain to the shared load order,
///  which closes the old output,
///  stores the starting gain,
///  opens the new decoder and starts its output.
///  Any failure leaves the engine idle (no source,
///  silent).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleLoad(state: WorkerState, control: Control, file: File, startingGain: number): void {
///   state.loadsHandled += 1;
///   performLoad(new NativeLoadOutput(state, control, file), startingGain);
/// }
/// ```
fn handle_load_boxed<O: AudioOutput>(
    state: &mut WorkerState<O>,
    control: &Arc<Control>,
    file: Box<dyn symphonia::core::io::MediaSource>,
    starting_gain: f32,
) {
    // What:     `state.loads_handled += 1;`. Count this load before any failure below.
    // Why:      A failure names its load by this number, and Kotlin counts queued loads the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // state.loadsHandled += 1;
    // ```
    state.loads_handled += 1;
    // What:     `note_lost(state, Instant::now());` looks at the open output's flag.
    // Why:      A loss not yet noticed would be forgotten when the load closes the old output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // noteLost(state, performance.now());
    // ```
    note_lost(state, Instant::now());
    // What:     `let mut output = NativeLoadOutput { state, control, file: Some(file) };` builds the
    //           load-output implementation that wraps this worker's state and the opened file.
    // Why:      The shared load order drives the worker's real decoder and AAudio steps through it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const output = new NativeLoadOutput(state, control, file);
    // ```
    let mut output = NativeLoadOutput {
        state,
        control,
        file: Some(file),
    };
    // What:     `perform_load(&mut output, starting_gain);` runs the shared load order: close the old output,
    //           store the starting gain, prepare the new decoder, and start its output.
    // Why:      One ordering function is used by Android and checked by the host tests.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // performLoad(output, starting_gain);
    // ```
    perform_load(&mut output, starting_gain);
    // Kotlin shows the new track's name only now, when the published seconds are this load's.
    control.handled_load.store(state.loads_handled, Ordering::Release);
}

/// The same load for whatever the decoder can read from,
/// boxed here.
/// The tests hand over an open file;
/// the app hands over a track that is being read into memory.
#[cfg(test)]
fn handle_load<O: AudioOutput>(
    state: &mut WorkerState<O>,
    control: &Arc<Control>,
    file: impl symphonia::core::io::MediaSource + 'static,
    starting_gain: f32,
) {
    handle_load_boxed(state, control, Box::new(file), starting_gain);
}

/// What:
///      `fn handle_seek(state: &mut WorkerState, control: &Arc<Control>, position_sec: f64)`.
///           A private function.
///  `&mut WorkerState` is an exclusive borrow (we mutate it);
///           `&Arc<Control>` a shared read-only borrow;
///  `position_sec: f64` is the target position in seconds (a 64-bit float;
///  sibling `f32` would lose seek precision).
/// Why:
///       Reposition the loaded source and rebuild the output (which flushes the ring).
///           The play gate is left untouched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleSeek(state: WorkerState, control: Control, positionSec: number): void { ... }
/// ```
fn handle_seek<O: AudioOutput>(
    state: &mut WorkerState<O>,
    control: &Arc<Control>,
    position_sec: f64,
) {
    // What:     `note_lost(state, Instant::now());` looks at the open output's flag.
    // Why:      A loss not yet noticed would be forgotten when the seek replaces the output,
    //           and the new one would open without the settle time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // noteLost(state, performance.now());
    // ```
    note_lost(state, Instant::now());
    // What:     `let (rate, channels) = match state.source.as_mut() { ... };`. The left
    //           side `(rate, channels)` is TUPLE DESTRUCTURING: the `match` yields a
    //           `(u32, u16)` pair and binds each element to a name. `state.source.as_mut()`
    //           turns `&mut Option<Box<dyn Source>>` into `Option<&mut Box<dyn Source>>`
    //           (a mutable borrow of the inside, WITHOUT moving the source out), so we can
    //           call mutating methods on the decoder while it stays in `state`.
    // Why:      Get a mutable handle to the decoder if one is loaded, and read back its
    //           post-seek rate/channels; if nothing is loaded, return early.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let rate: number, channels: number;
    // if (state.source === null) return;
    // ```
    let (rate, channels) = match state.source.as_mut() {
        // What:     `Some(source) => { ... }`. The present-value arm: unwrap `Some` and
        //           bind the inner `&mut Box<dyn Source>` to `source`. The block then
        //           seeks and reads the spec, and its final expression is the arm's value.
        // Why:      We have a loaded decoder; seek it and compute the pair to return.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // { const source = state.source; /* seek + read spec */ }
        // ```
        Some(source) => {
            // What:     `if let Err(error) = source.seek(position_sec) { ... }`. Call the
            //           decoder's `seek`; a refused seek logs its cause and exits
            //           `handle_seek` before any position or flag is changed.
            // Why:      A rejected seek leaves the audio where it was, so publishing the
            //           requested time or clearing `ended` would report a position the
            //           audio never reached.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!trySeek(source, positionSec)) return;
            // ```
            if let Err(error) = source.seek(position_sec) {
                tracing::warn!(cause = %error, "seek rejected");
                // A retry that could not even seek pauses again, where a silent "playing" would stay.
                if control.read_failed.load(Ordering::Acquire) {
                    note_read_failure(control);
                }
                return;
            }
            // What:     `let spec = source.spec();`. Read the decoder's `AudioSpec` (a COPY
            //           with `rate`/`channels`/`duration_secs`) AFTER seeking.
            // Why:      The seek may have re-derived the format; we need the current
            //           rate/channels to rebuild the ring.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const spec = source.spec();
            // ```
            let spec = source.spec();
            // What:     `(spec.rate, spec.channels)`. A TUPLE literal `(a, b)` pairing the
            //           `u32` rate and `u16` channel count. No trailing `;`, so it is the
            //           block's TAIL EXPRESSION, hence this arm's value, hence what the
            //           outer `(rate, channels)` destructures.
            // Why:      Hand the post-seek format back out of the `match`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // value of this branch: [spec.rate, spec.channels]
            // ```
            (spec.rate, spec.channels)
        }
        // What:     `None => return`. The empty arm: when no source is loaded, `return`
        //           exits `handle_seek` entirely (there is nothing to seek).
        // Why:      A seek with nothing loaded is a no-op.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // if no source: return;
        // ```
        None => return,
    };
    // What:     `if rate == 0 || channels == 0 { return; }`. Guard against an invalid
    //           post-seek format (zero rate or zero channels). `||` is logical OR; both
    //           comparisons mirror TS exactly.
    // Why:      An unplayable format after seeking should abort the rebuild.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (rate === 0 || channels === 0) return;
    // ```
    if rate == 0 || channels == 0 {
        return;
    }
    // What:     `state.pending.clear();`. Empty the carryover `Vec<f32>` in place.
    // Why:      Pre-seek leftover samples are stale; drop them so only post-seek audio plays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // state.pending.length = 0;
    // ```
    state.pending.clear();
    // What:     `state.pending_pos = 0;`. Reset the carryover cursor to the front (plain
    //           integer assignment).
    // Why:      With `pending` cleared, the cursor must restart at 0.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // state.pendingPos = 0;
    // ```
    state.pending_pos = 0;
    // What:     `control.decode_done.store(false, Ordering::Release);`. Atomically clear the
    //           `decode_done` flag with `Release` ordering.
    // Why:      After seeking there is more to decode, even if we had hit EOF before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // Atomics.store(control.decodeDone, 0, 0 /* false */);
    // ```
    control.decode_done.store(false, Ordering::Release);
    // Why:      A seek reads the file again, so an earlier failed read no longer holds.
    forget_read_failure(control);
    // What:     `control.ended.store(false, Ordering::Release);`. Atomically clear the
    //           `ended` flag with `Release` ordering.
    // Why:      A seek un-ends a track that had finished.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // Atomics.store(control.ended, 0, 0 /* false */);
    // ```
    control.ended.store(false, Ordering::Release);
    // What:     `let clamped = if position_sec > 0.0 { position_sec } else { 0.0 };`. An
    //           `if`/`else` used as an expression: when the requested position is positive,
    //           use it; otherwise use `0.0`. `0.0` is an `f64` literal. Both arms yield `f64`.
    // Why:      Never store a negative start position; clamp it up to zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clamped = positionSec > 0 ? positionSec : 0;
    // ```
    let clamped = if position_sec > 0.0 {
        position_sec
    } else {
        0.0
    };
    // What:     `control.start_frame.store((clamped * rate as f64).round() as u64, Ordering::Release);`.
    //           Convert the seek position (seconds) into a frame index: `rate as f64` CASTS
    //           the `u32` rate to `f64` so the multiply is in floating point; `.round()`
    //           rounds to the nearest whole frame; `as u64` then CASTS that float to a
    //           64-bit unsigned integer. `.store(...)` writes it atomically with `Release`.
    // Why:      The position counter is in frames; publish where the new stream begins so
    //           the reported position includes the seek offset.
    // Gotcha:   `.round()` here is float rounding (nearest, ties away from zero), THEN
    //           `as u64` truncates/saturates; chain order matters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // Atomics.store(control.startFrame, 0, Math.round(clamped * rate));
    // ```
    control
        .start_frame
        .store((clamped * rate as f64).round() as u64, Ordering::Release);
    // What:     `control.frames_played.store(0, Ordering::Release);`. Atomically reset the
    //           played-frame counter to `0` with `Release`.
    // Why:      The new (post-seek) stream has played nothing yet; the offset lives in
    //           `start_frame`, so this counts only frames since the seek.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // Atomics.store(control.framesPlayed, 0, 0);
    // ```
    control.frames_played.store(0, Ordering::Release);
    // What:     `new_ring(state, rate, channels);` closes the old output and makes an empty ring.
    // Why:      Samples decoded before the seek must not be heard.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // newRing(state, rate, channels);
    // ```
    new_ring(state, rate, channels);
    let now = Instant::now();
    // What:     `if state.recovery.is_none()` starts a stretch of trying due at once
    //           (`Duration::ZERO` is a length of no time) unless one is running already.
    // Why:      The seek's output is opened by the same attempt as a lost one, so one that will not open
    //           keeps the track and its position and is tried again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // state.recovery ??= Recovery.startingAt(now, 0);
    // askForOutput(state, control, now);
    // ```
    if state.recovery.is_none() {
        state.recovery = Some(Recovery::starting_at(now, Duration::ZERO));
    }
    ask_for_output(state, control, now);
}

/// What:
///      `fn reconfigure_output(state: &mut WorkerState, control: &Arc<Control>, rate: u32, channels: u16) -> Result<(), PlayerError>`.
///           A private function.
///  `&mut WorkerState` exclusive borrow (we replace its stream/prod).
///  `&Arc<Control>` shared borrow.
///  `rate: u32` the sample rate;
///           `channels: u16` the channel count (a small unsigned count;
///  siblings `u8`/`u32`).
///           Returns `Result<(), PlayerError>`:
///  success carries the empty unit `()` (like `void`),
///  failure carries our error.
///  The signature is split across lines for width.
/// Why:
///       Drop the old output and build a fresh ring + AAudio stream at the track's rate,
///           moving the new consumer into the stream's data callback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reconfigureOutput(state: WorkerState, control: Control, rate: number, channels: number): void { ... }
/// ```
fn reconfigure_output<O: AudioOutput>(
    state: &mut WorkerState<O>,
    control: &Arc<Control>,
    rate: u32,
    channels: u16,
) -> Result<(), PlayerError> {
    new_ring(state, rate, channels);
    // What:     `open_output(...)` answers success or failure; `if let Err(error)` runs on failure only,
    //           and `return Err(error)` passes it on.
    // Why:      A load whose output will not open at all leaves no ring behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { openOutput(); } catch (error) { state.prod = undefined; throw error; }
    // ```
    if let Err(error) = open_output(state, control, rate, channels) {
        state.prod = None;
        state.ring_home = None;
        return Err(error);
    }
    return Ok(());
}

/// What:
///     `fn new_ring(...)` closes the open output and replaces the sample ring with an empty one.
/// Why:
///     A load and a seek must not play samples decoded before them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function newRing(state: WorkerState, rate: number, channels: number): void
/// ```
fn new_ring<O: AudioOutput>(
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
fn open_output<O: AudioOutput>(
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
    let mut callback_gain = control.norm.callback_for_output(rate, channels);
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
    let stream = state.output.open(rate, channels, Arc::clone(&flag), move |out: &mut [f32]| {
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
            render_block(cons, out, &callback_control, callback_channels, &mut callback_gain);
        }
    })?;
    state.stream = Some(stream);
    state.lost = Some(flag);
    return Ok(());
}

/// What:
///      `fn pump(state: &mut WorkerState, control: &Control) -> bool`.
///  A private function.
///  `&mut WorkerState` exclusive borrow (we mutate `pending`/`prod`).
///           `&Control` is a shared READ-ONLY borrow of the control block directly (note:
///           NOT `&Arc<Control>` here,
///  just `&Control`;
///  the `Arc` deref-coerces to a plain reference).
///  Returns a `bool`:
///  did any samples get accepted this call?
/// Why:
///       Push one unit of decoded audio (carryover first,
///  then a fresh chunk) and report
///           whether work happened,
///  so the caller knows whether to nap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pump(state: WorkerState, control: Control): boolean { ... }
/// ```
fn pump<O: AudioOutput>(
    state: &mut WorkerState<O>,
    control: &Control,
) -> bool {
    // What:     `let mut did_work = false;`. A MUTABLE local boolean, initially `false`.
    //           `mut` because we OR new progress into it below.
    // Why:      Accumulate whether any samples were pushed during this pump.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let didWork = false;
    // ```
    let mut did_work = false;
    // What:     `if state.pending_pos < state.pending.len() { ... }`. `state.pending.len()`
    //           returns the `Vec`'s length as a `usize`. The `<` compares the read cursor to
    //           the length; true means there is still carryover to push first. Comparison is
    //           TS-identical.
    // Why:      Drain the backpressure carryover before decoding anything new, so samples
    //           stay in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (state.pendingPos < state.pending.length) { ... }
    // ```
    if state.pending_pos < state.pending.len() {
        // What:     `let pushed = match state.prod.as_mut() { ... };`. `state.prod.as_mut()`
        //           turns `&mut Option<HeapProd<f32>>` into `Option<&mut HeapProd<f32>>` (a
        //           mutable borrow of the inner producer without moving it out). `match`
        //           unpacks it: a producer exists or it does not.
        // Why:      Get a mutable handle to the ring's write end to push carryover, or bail
        //           if there is no ring.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let pushed: number;
        // if (state.prod === null) return false;
        // ```
        let pushed = match state.prod.as_mut() {
            // What:     `Some(prod) => prod.push_slice(&state.pending[state.pending_pos..])`.
            //           Unwrap `Some` binding the producer to `prod`. `&state.pending[state.pending_pos..]`
            //           borrows a SLICE of the carryover from the cursor to the end (the `..`
            //           is range/slice syntax with no TS equivalent; `&` lends it read-only).
            //           `push_slice(...)` copies as many of those samples into the ring as
            //           fit and returns the count pushed (a `usize`). That count is the arm's
            //           value, assigned to `pushed`.
            // Why:      Push the not-yet-accepted carryover into the freed ring space.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // pushed = prod.pushSlice(state.pending.slice(state.pendingPos));
            // ```
            Some(prod) => prod.push_slice(&state.pending[state.pending_pos..]),
            // What:     `None => return false`. No ring producer exists; `return false` exits
            //           `pump` reporting "no work" (false).
            // Why:      Without a ring there is nowhere to push; report idle.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // if no producer: return false;
            // ```
            None => return false,
        };
        // What:     `state.pending_pos += pushed;`. Advance the carryover cursor by the
        //           number of samples just pushed. `+=` is TS-identical integer increment.
        // Why:      Record how much of the carryover the ring accepted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // state.pendingPos += pushed;
        // ```
        state.pending_pos += pushed;
        // What:     `did_work |= pushed > 0;`. `pushed > 0` is a boolean (did we push
        //           anything?). `|=` is the OR-assign operator: set `did_work` to true if it
        //           or the right side is true. Both operators exist in TS.
        // Why:      Mark that work happened if at least one sample went in.
        // Gotcha:   `|=` on a `bool` here is logical-or-assign; on integers `|=` would be
        //           BITWISE or, but both operands are `bool` so it behaves like `||=`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // didWork ||= pushed > 0;
        // ```
        did_work |= pushed > 0;
        // What:     `if state.pending_pos < state.pending.len() { return did_work; }`. If the
        //           cursor still has not reached the end, the ring filled up mid-carryover;
        //           `return did_work` exits early (more carryover remains for next pump).
        // Why:      The ring is full, so stop here; do not decode a fresh chunk on top.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (state.pendingPos < state.pending.length) return didWork;
        // ```
        if state.pending_pos < state.pending.len() {
            return did_work;
        }
        // What:     `state.pending.clear();`. The carryover was fully pushed; empty the `Vec`.
        // Why:      Free the carryover buffer so the next chunk can reuse `pending`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // state.pending.length = 0;
        // ```
        state.pending.clear();
        // What:     `state.pending_pos = 0;`. Reset the now-empty carryover cursor to 0.
        // Why:      Keep the cursor consistent with the emptied `pending`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // state.pendingPos = 0;
        // ```
        state.pending_pos = 0;
    }
    // What:     `if control.decode_done.load(Ordering::Acquire) { return did_work; }`.
    //           `control.decode_done.load(Ordering::Acquire)` is the atomic READ of the
    //           "fully decoded" flag. `Acquire` ordering pairs with the `Release` writes
    //           elsewhere so we observe everything published before the flag was set. If the
    //           track is fully decoded, `return did_work`.
    // Why:      Once decoding is finished there is nothing more to read from the source;
    //           skip the decode step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (Atomics.load(control.decodeDone, 0) !== 0) return didWork;
    // ```
    if control.decode_done.load(Ordering::Acquire) {
        return did_work;
    }
    // What:     `let chunk = match state.source.as_mut() { ... };`. `state.source.as_mut()`
    //           gives `Option<&mut Box<dyn Source>>` (a mutable borrow of the decoder
    //           without moving it). `match` unpacks: decode the next chunk, or bail if no
    //           source.
    // Why:      Pull the next block of decoded samples, handling EOF/errors and the
    //           no-source case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let chunk: number[];
    // if (state.source === null) return false;
    // ```
    let chunk = match state.source.as_mut() {
        // What:     `Some(source) => match source.next_chunk() { ... }`. Unwrap `Some`
        //           binding the decoder to `source`, then a NESTED `match` on
        //           `source.next_chunk()`, which returns `Result<Vec<f32>, PlayerError>` (a
        //           fresh owned sample buffer or an error).
        // Why:      Ask the decoder for more audio and branch on success vs failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { chunk = source.nextChunk(); } catch { /* mark done, return */ }
        // ```
        Some(source) => match source.next_chunk() {
            // What:     `Ok(chunk) => chunk`. Success arm: unwrap `Ok` and bind the decoded
            //           `Vec<f32>` to `chunk`; the bare `chunk` is the arm's value (the
            //           samples we will push).
            // Why:      Use the freshly decoded samples.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // chunk = decoded samples
            // ```
            Ok(chunk) => chunk,
            // What:     `Err(_) => { control.decode_done.store(true, Ordering::Release); return did_work; }`.
            //           Failure arm: `Err(_)` matches and DISCARDS the error. We atomically
            //           set `decode_done` to `true` (with `Release`, publishing it) and then
            //           `return did_work`.
            // Why:      A decode error (including EOF surfaced as an error) means no more
            //           audio; flag done so the callback can later mark the track ended.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // catch { Atomics.store(control.decodeDone, 0, 1); return didWork; }
            // ```
            Err(error) => {
                if error.is_failed_read() {
                    tracing::warn!(cause = %error, "the file could not be read; pausing, not ending");
                    // Noted before `decode_done`, so the callback that sees the one sees the other.
                    note_read_failure(control);
                }
                control.decode_done.store(true, Ordering::Release);
                return did_work;
            }
        },
        // What:     `None => return false`. No source loaded; `return false` reports idle.
        // Why:      Nothing to decode without a source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // if no source: return false;
        // ```
        None => return false,
    };
    // What:     `if chunk.is_empty() { ... }`. `.is_empty()` returns `true` when the `Vec`
    //           has zero elements.
    // Why:      An empty chunk signals end-of-stream (the decoder produced no more samples).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (chunk.length === 0) { ... }
    // ```
    if chunk.is_empty() {
        // What:     `control.decode_done.store(true, Ordering::Release);`. Atomically flag
        //           decoding finished, with `Release` ordering so the callback observes it.
        // Why:      Tell the rest of the engine the track is fully decoded.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // Atomics.store(control.decodeDone, 0, 1 /* true */);
        // ```
        control.decode_done.store(true, Ordering::Release);
        // What:     `return did_work;`. Exit `pump`, reporting whatever progress the
        //           carryover push made earlier.
        // Why:      Nothing decoded this call; hand back the accumulated `did_work`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return didWork;
        // ```
        return did_work;
    }
    // What:     `let pushed = match state.prod.as_mut() { ... };`. As before, `as_mut()`
    //           gives `Option<&mut HeapProd<f32>>`; `match` pushes the fresh chunk if a
    //           producer exists, else bails.
    // Why:      Push the just-decoded chunk into the ring.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let pushed: number;
    // if (state.prod === null) return false;
    // ```
    let pushed = match state.prod.as_mut() {
        // What:     `Some(prod) => prod.push_slice(&chunk)`. Unwrap `Some` to `prod`, then
        //           `push_slice(&chunk)` copies as many of `chunk`'s samples into the ring as
        //           fit, returning the count pushed. `&chunk` lends the whole `Vec` read-only
        //           as a slice.
        // Why:      Move the fresh samples into the ring for the callback to play.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // pushed = prod.pushSlice(chunk);
        // ```
        Some(prod) => prod.push_slice(&chunk),
        // What:     `None => return false`. No producer; `return false` reports idle.
        // Why:      Nowhere to push without a ring.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // if no producer: return false;
        // ```
        None => return false,
    };
    // What:     `did_work |= pushed > 0;`. OR into `did_work` whether this push moved any
    //           samples (`pushed > 0`). `|=` on bools is logical-or-assign.
    // Why:      Mark progress if the fresh chunk was at least partly accepted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // didWork ||= pushed > 0;
    // ```
    did_work |= pushed > 0;
    // What:     `if pushed < chunk.len() { ... }`. Compare how many samples were accepted to
    //           the chunk's length. If fewer than all fit, the ring filled mid-chunk.
    // Why:      Stash the unaccepted tail as carryover instead of dropping or re-decoding it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pushed < chunk.length) { ... }
    // ```
    if pushed < chunk.len() {
        // What:     `state.pending = chunk;`. MOVE the whole `chunk` `Vec` into the `pending`
        //           field (ownership transfers; `chunk` is consumed). The unpushed tail lives
        //           on as carryover.
        // Why:      Keep the leftover samples so the next pump resumes from `pending_pos`.
        // Gotcha:   This MOVES `chunk` (no copy); `chunk` is unusable afterward in Rust.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // state.pending = chunk;
        // ```
        state.pending = chunk;
        // What:     `state.pending_pos = pushed;`. Set the carryover cursor to `pushed`, the
        //           count already accepted, so the next pump starts at the first unpushed
        //           sample.
        // Why:      Resume pushing exactly where the ring stopped accepting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // state.pendingPos = pushed;
        // ```
        state.pending_pos = pushed;
    }
    // What:     `did_work`. The bare variable as the function's TAIL EXPRESSION (no trailing
    //           `;`), so its `bool` value is what `pump` returns.
    // Why:      Report to `worker_run` whether any samples were accepted this call (false
    //           means "nap").
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return didWork;
    // ```
    return did_work;
}

/// What:
///      `#[cfg(test)] #[path = "engine_worker_tests.rs"] mod tests;`.
///  Test-only submodule for the worker's failure paths.
/// Why:
///      The rejection and failed-output guards live beside the worker code without inflating this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // engine_worker_tests.rs, run only by the test runner
/// ```
#[cfg(test)]
#[path = "engine_worker_tests.rs"]
mod tests;

/// What:
///      `#[cfg(test)]` builds the module only for tests,
///      and `#[path]` names its file.
/// Why:
///      A seek into a part of a file that cannot be read is tried with a drive that fails.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import "./engine_worker_unreadable_part.test";
/// ```
#[cfg(test)]
#[path = "engine_worker_unreadable_part_tests.rs"]
mod unreadable_part_tests;
