//! What the worker thread owns between its turns:
//! the decoder,
//! the output stream,
//! the sample ring's write end,
//! the carryover samples a full ring did not take,
//! and the counters and recovery state beside them.
//! It lives apart from the worker loop so each file stays within the code-line budget.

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
/// Points of time.
use std::time::Instant;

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
///      `use monochromatic_sound_engine::RingProducer;`.
///  The ring's write end with its format,
///  carryover samples,
///  play gate and staged next song,
///  from the shared sound engine crate.
/// Why:
///      Both players write samples into their ring through this one part
///      instead of keeping a copy of its carryover and push logic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RingProducer } from "monochromatic-sound-engine";
/// ```
use monochromatic_sound_engine::RingProducer;

/// What:
///     `use sound_output_recovery::RingHome;`.
///     The place the ring's read end goes home to while no output holds it.
/// Why:
///     Each output borrows the read end from this home and returns it when it closes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { RingHome } from "sound-output-recovery";
/// ```
use sound_output_recovery::RingHome;

/// What:
///     `use super::engine_worker_audio_output::AudioOutput;`.
///     The interface the worker opens its output through.
/// Why:
///     `WorkerState` is generic over whichever output implementation it is built with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AudioOutput } from "./engine_worker_audio_output";
/// ```
use super::engine_worker_audio_output::AudioOutput;

/// What:
///     `use super::engine_worker_lost_output::Recovery;`.
///     The record of a stretch without an output that is being tried again.
/// Why:
///     The state keeps whether a recovery stretch is running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Recovery } from "./engine_worker_lost_output";
/// ```
use super::engine_worker_lost_output::Recovery;

/// What:
///      `pub(super) struct WorkerState<O: AudioOutput> { ... }` (`O` is whichever output the worker was built with) declares a record type holding everything the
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
///           - `producer: RingProducer`.
///  The ring's write end and carryover samples,
///  from the shared sound engine crate.
///  The decode pump asks it to push.
/// Why:
///       Keeping one struct lets the worker carry the decoder,
///  output stream,
///  ring producer,
///  and its carryover across loop iterations.
///  `Box`
///           (not `Rc`/`Arc`) because only this thread ever touches the source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WorkerState {
///   source: Source | null = null;
///   stream: AudioStream | null = null;
///   producer: RingProducer = new RingProducer();
/// }
/// ```
pub(super) struct WorkerState<O: AudioOutput> {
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
    pub(super) output: O,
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
    pub(super) source: Option<Box<dyn Source>>,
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
    pub(super) stream: Option<O::Stream>,
    /// Whether the open output was asked to start and has not been asked to pause since;
    /// `false` while no output is open or while its stream rests.
    pub(super) stream_started: bool,
    /// What:
    ///      `producer: RingProducer`.
    ///  The shared ring producer owns the write end,
    ///  the loaded format and the carryover samples a full ring did not take.
    ///  The decode pump pushes through it.
    /// Why:
    ///       One value stands in place of the separate write end,
    ///      pending samples and cursor;
    ///  `RingProducer` models the "no ring yet" state itself.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// producer: RingProducer;
    /// ```
    pub(super) producer: RingProducer,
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
    pub(super) loads_handled: u64,
    /// The place the current ring's read end comes home to;
    /// nothing while no ring exists.
    pub(super) ring_home: Option<RingHome>,
    /// The flag the open output raises when the device takes it away.
    pub(super) lost: Option<Arc<AtomicBool>>,
    /// The callback ask count last seen for the open output.
    pub(super) asks_seen: u64,
    /// When `asks_seen` last changed while the open output was to play;
    /// `None` until the first turn observes the stream and on every new open.
    pub(super) asks_unchanged_since: Option<Instant>,
    /// The stretch without an output that is running,
    /// if one is.
    pub(super) recovery: Option<Recovery>,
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
    pub(super) fn new(output: O) -> WorkerState<O> {
        // What:     `WorkerState { source: None, stream: None, producer: RingProducer::new() }`.
        //           Construct the struct. `None` is the empty case of `Option` for the
        //           two owning slots. `RingProducer::new()` starts with no ring, no track and
        //           no carryover. There is no trailing `;`, so this struct literal is the
        //           function's TAIL EXPRESSION and therefore its return value.
        // Why:      Hand back a worker state with nothing loaded and an empty carryover.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { source: null, stream: null, producer: new RingProducer() };
        // ```
        return WorkerState {
            output,
            source: None,
            stream: None,
            stream_started: false,
            producer: RingProducer::new(),
            loads_handled: 0,
            ring_home: None,
            lost: None,
            asks_seen: 0,
            asks_unchanged_since: None,
            recovery: None,
        };
    }
}
