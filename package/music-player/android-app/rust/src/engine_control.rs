//! The playback engine's shared lock-free state:
//! the `Control` block that the JNI thread,
//! the decode worker and the realtime callback read and write,
//! and the `MILLIS_PER_SEC` constant that turns its durations into seconds.
//! The type lives in its own file so each engine file stays within the code-line budget.

/// What:
///      `use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};`.
///           Lock-free shared cells plus the memory-ordering enum.
///  An `AtomicBool` / `AtomicU32` / `AtomicU64` is a `bool` / 32-bit / 64-bit unsigned integer
///           that MULTIPLE THREADS may read and write at the same time without a lock
///           or a data race;
///  reads and writes go through `.load()` / `.store()` methods,
///           never `=`.
///  Siblings the reader might expect:
///  `AtomicI32`/`AtomicI64`
///           (signed),
///  `AtomicUsize` (pointer-width);
///  we pick the unsigned fixed-width ones because the values are sample rates,
///  channel counts,
///  frame counters,
///           and bit-patterns of `f32`s,
///  all naturally non-negative.
///  `Ordering` is an enum picking how strongly a given atomic access synchronizes with others
///           (its variants `Relaxed`/`Acquire`/`Release` appear below).
/// Why:
///       Three threads (JNI/main,
///  decode worker,
///  realtime callback) share playback state with no lock so the realtime path never blocks;
///  atomics are how they hand values across thread boundaries safely.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no equivalent: JS is single-threaded.
/// // mentally: shared cells read/written via Atomics.load / Atomics.store,
/// // never plain assignment, with an Ordering arg saying how synchronized.
/// ```
use std::sync::atomic::{
    AtomicBool,
    AtomicU32,
    AtomicU64,
    Ordering,
};

/// What:
///      `use crate::engine_worker_late_gain::TrackGain;`
///           brings the shared normalization gain value into the control block.
///  It holds the target,
///  the last published level and the heard flag in atomic cells.
///  Its sibling a set of loose fields here would repeat the same stores in Android-only code
///  that host tests cannot reach.
/// Why:
///       The control block owns one `TrackGain` so the worker and the realtime callback share
///  the gain state without a lock,
///  and the host nextest run drives the same gain pipeline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TrackGain } from "./engine_worker_late_gain";
/// ```
use crate::engine_worker_late_gain::TrackGain;

/// What:
///      `pub(crate) const MILLIS_PER_SEC: f64 = 1000.0;`.
///  A compile-time constant named `MILLIS_PER_SEC`.
///  `pub(crate)` = visible to every module in THIS crate
///           but not to outside crates (sibling visibilities:
///  bare `pub` is fully public,
///           no modifier is private to this module).
///  `f64` is a 64-bit IEEE-754 floating point number (Rust's "double");
///  its sibling `f32` is the 32-bit "single".
/// Why:
///       We pick `f64` (not `f32`) because durations are computed and divided in
///           seconds where the extra precision avoids drift;
///  the constant converts the worker's millisecond duration into the seconds Kotlin reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MILLIS_PER_SEC = 1000; // TS number is already an f64
/// ```
pub(crate) const MILLIS_PER_SEC: f64 = 1000.0;

/// What:
///      `pub(crate) struct Control { ... }`.
///  A record type holding the shared lock-free playback state and telemetry.
///  Every field is an atomic (see the imports above),
///  so any of the three threads may touch any field at any time without a lock.
///  `pub(crate)` = visible crate-wide,
///  not to outside crates.
/// Why:
///       This is the ENTIRE shared surface between threads:
///  the worker writes track facts,
///  the realtime callback writes progress,
///  the main thread writes play/volume intent,
///  and Kotlin polls everything.
///  One atomic-only struct keeps the realtime audio path off any lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Control {
///   playing: SharedBool; volumeBits: SharedU32; rate: SharedU32; channels: SharedU32;
///   startFrame: SharedU64; framesPlayed: SharedU64; durationMs: SharedU64;
///   decodeDone: SharedBool; ended: SharedBool; norm: TrackGain;
/// }
/// ```
pub(crate) struct Control {
    /// What:
    ///      `pub(crate) playing: AtomicBool`.
    ///  A thread-safe boolean "play gate":
    ///           true means the callback drains the ring buffer to the speaker,
    ///  false means it emits silence.
    ///  `AtomicBool` (not a plain `bool`) so the realtime callback can read it while the main thread flips it.
    /// Why:
    ///       Play/pause must take effect on the very next audio buffer with no queue round trip,
    ///  so it lives here as an atomic rather than as a `Command`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// playing: SharedBool;
    /// ```
    pub(crate) playing: AtomicBool,
    /// What:
    ///      `pub(crate) volume_bits: AtomicU32`.
    ///  The user volume stored as the RAW 32 BITS of an `f32`,
    ///  not as a number you can do math on.
    ///  `f32` has no atomic type,
    ///  so we keep its bit-pattern in an `AtomicU32` (sibling
    ///           `AtomicU64` would waste half the cell) and reinterpret it with `f32::from_bits` when reading.
    /// Why:
    ///       The realtime callback multiplies every sample by this gain;
    ///  storing it as atomic bits lets the main thread change volume mid-playback losslessly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// volumeBits: SharedU32; // raw bits of an f32 gain
    /// ```
    pub(crate) volume_bits: AtomicU32,
    /// What:
    ///      `pub(crate) rate: AtomicU32`.
    ///  The loaded track's output sample rate in Hz,
    ///  or 0 when nothing is loaded.
    ///  `AtomicU32` (a 32-bit unsigned integer;
    ///           siblings `AtomicU64`/`AtomicUsize`) is plenty:
    ///  sample rates are small positive numbers like 44100 or 48000.
    /// Why:
    ///       `position_sec` divides the played-frame count by this rate to get seconds,
    ///           and the worker writes it on load/seek.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rate: SharedU32; // Hz, 0 = nothing loaded
    /// ```
    pub(crate) rate: AtomicU32,
    /// What:
    ///      `pub(crate) channels: AtomicU32`.
    ///  The loaded track's channel count
    ///           (1 = mono,
    ///  2 = stereo,
    ///  ...).
    ///  Same `AtomicU32` choice and reasoning as `rate`:
    ///  a small non-negative integer shared across threads.
    /// Why:
    ///       The output and frame math need to know how many samples make one frame.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels: SharedU32;
    /// ```
    pub(crate) channels: AtomicU32,
    /// What:
    ///      `pub(crate) start_frame: AtomicU64`.
    ///  The frame index the current stream STARTED at (the seek target),
    ///  added to `frames_played` to get the true position.
    ///  `AtomicU64` (a 64-bit unsigned integer;
    ///  sibling `AtomicU32` would overflow) because frame counts on a long track can exceed 4 billion.
    /// Why:
    ///       After a seek we restart the played-frame counter at zero,
    ///  so we must add the seek base back to report an absolute position.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startFrame: SharedU64; // seek base, added to framesPlayed
    /// ```
    pub(crate) start_frame: AtomicU64,
    /// What:
    ///      `pub(crate) frames_played: AtomicU64`.
    ///  How many frames the realtime callback has ACTUALLY played since the last load/seek.
    ///  `AtomicU64` for the same overflow reason as `start_frame` (a 32-bit sibling would wrap).
    /// Why:
    ///       The callback bumps this each buffer;
    ///  `position_sec` reads it to report how far into the track we are.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// framesPlayed: SharedU64;
    /// ```
    pub(crate) frames_played: AtomicU64,
    /// What:
    ///      `pub(crate) duration_ms: AtomicU64`.
    ///  The loaded track's total length in MILLISECONDS,
    ///  or 0 when unknown.
    ///  `AtomicU64` because a long track in milliseconds easily exceeds the `AtomicU32` (~4.29 million ms ≈ 71 min)
    ///           ceiling.
    /// Why:
    ///       Kotlin polls this (converted to seconds via `MILLIS_PER_SEC`) for the progress bar's total length.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// durationMs: SharedU64; // 0 = unknown
    /// ```
    pub(crate) duration_ms: AtomicU64,
    /// What:
    ///      `pub(crate) decode_done: AtomicBool`.
    ///  Set true by the WORKER when the decoder hits end-of-file or errors.
    ///  `AtomicBool` so the realtime callback can observe it without a lock.
    /// Why:
    ///       The callback needs to know "no more samples are coming" so it can decide
    ///           the track ended once the ring buffer also drains.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decodeDone: SharedBool;
    /// ```
    pub(crate) decode_done: AtomicBool,
    /// What:
    ///      `pub(crate) ended: AtomicBool`.
    ///  Set true by the CALLBACK once `decode_done` is true AND the ring buffer has drained,
    ///  i.e. the track truly finished sounding.
    ///  `AtomicBool` shared with the main thread's poller.
    /// Why:
    ///       Kotlin polls this to fire its one `onTrackEnded`;
    ///  separating it from `decode_done` means "decoder finished" and "audio finished" are distinct.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ended: SharedBool;
    /// ```
    pub(crate) ended: AtomicBool,
    /// What:
    ///      `pub(crate) read_failed: AtomicBool`,
    ///      a yes or no shared between threads without a lock.
    /// Why:
    ///       Decoding stopped because the file could not be read,
    ///      so the drained track is not over.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readFailed: SharedBool;
    /// ```
    pub(crate) read_failed: AtomicBool,
    /// Set with `read_failed` and taken once by the callback,
    /// which pauses then;
    /// a later play is not paused again
    /// before the worker has tried the read.
    pub(crate) pause_for_failed_read: AtomicBool,
    /// What:
    ///      `pub(crate) norm: TrackGain` is the loaded track's normalization gain state:
    ///  its target,
    ///  the level the callback last published and the heard flag,
    ///  each in an atomic cell.
    ///  Its sibling would be separate fields on this block,
    ///  which only Android compiles and so no host test could drive;
    ///  one `TrackGain` keeps those three cells host-testable.
    /// Why:
    ///       The worker and the realtime callback share this gain without a lock,
    ///  and a rebuilt output reads all three values to decide whether to slide or start at a gain.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// norm: TrackGain;
    /// ```
    pub(crate) norm: TrackGain,
    /// What:
    ///      `pub(crate) failed_load: AtomicU64`.
    ///  The 1-based sequence number of the most recent `Command::Load` whose
    ///           file the worker could NOT open for playback (it did not decode,
    /// had no rate or channels,
    /// or no output could be built),
    /// or 0 when none has failed.
    ///  Written by the worker,
    ///  read by Kotlin.
    /// Why:
    ///       `nativeEngineLoad` returns as soon as the load is queued,
    ///  so a decode that fails later on the worker thread has no other way back to Kotlin;
    ///  the sequence number lets Kotlin tell the load it is waiting for from an older one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// failedLoad: SharedU64; // 0 = none failed
    /// ```
    pub(crate) failed_load: AtomicU64,
    /// The cause code of the last failed load,
    /// stored before `failed_load` publishes its number.
    pub(crate) failed_cause: AtomicU32,
    /// What:
    ///     `loads_requested: AtomicU64` counts the loads the engine's caller has asked for,
    ///     written before the load is queued for the worker.
    /// Why:
    ///     An output built for an earlier load stays silent once a later one is asked for,
    ///     so the play or pause given with the later load cannot make the earlier track sound.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// loadsRequested: SharedU64;
    /// ```
    pub(crate) loads_requested: AtomicU64,
    /// How many loads the worker has finished with,
    /// started or failed.
    /// From then the published position and length are that load's,
    /// not those of the track before it.
    pub(crate) handled_load: AtomicU64,
    /// Raw bits of the second the last seek asked for,
    /// as an `f64`.
    /// Until the worker takes that seek up,
    /// `position_sec` reports this second,
    /// so a restored,
    /// paused track never reads as 0 while its seek is still queued.
    pub(crate) owed_seek_bits: AtomicU64,
    /// How many seeks the caller has asked for;
    /// a count with `seeks_handled` tells whether one still waits.
    pub(crate) seeks_requested: AtomicU64,
    /// How many seeks the worker has taken up,
    /// applied or refused.
    pub(crate) seeks_handled: AtomicU64,
    /// Whether the latest attempt to open the output again was refused,
    /// so nothing can sound whatever the play wish says.
    pub(crate) output_refused: AtomicBool,
    /// How many times the output stayed away long enough for the app to be told.
    pub(crate) output_failures: AtomicU64,
    /// Whether the failure last counted followed a play,
    /// a seek or a load.
    pub(crate) output_failure_asked: AtomicBool,
    /// What:
    ///     `callback_asks: AtomicU64` counts the buffers the open output asked the
    ///     realtime callback to fill.
    /// Why:
    ///     A stream the system silently stops calling is told apart from a live one
    ///     by whether this counter still moves while a track plays.
    ///     The callback adds one with `Relaxed`;
    ///     no lock,
    ///     no clock and no allocation.
    pub(crate) callback_asks: AtomicU64,
}

/// What:
///      `impl Control { ... }`.
///  The methods that belong to the `Control` struct (its constructor and two convenience readers).
///  An `impl` block is where Rust hangs a type's methods,
///  separate from the field declarations above.
/// Why:
///       Group `Control`'s construction and its float-reading helpers with the type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Control { static new(): Control; volume(): number; normGain(): number; }
/// ```
impl Control {
    /// What:
    ///      `pub(crate) fn new() -> Control`.
    ///  An associated CONSTRUCTOR function (no `self` parameter) that builds and returns a fresh `Control`.
    ///  The `-> Control` is the return type;
    ///  `pub(crate)` keeps it crate-visible.
    /// Why:
    ///       Give the engine one place to spin up the shared state with sane defaults.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): Control { ... }
    /// ```
    pub(crate) fn new() -> Control {
        // What:     `Control { ... }`. A struct literal that constructs the value field by
        //           field. There is no trailing `;`, so this whole expression is the
        //           function's TAIL EXPRESSION and becomes the return value.
        // Why:      Hand back a fully-initialized control with unity volume/gain and
        //           nothing loaded yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Control(/* all fields below */);
        // ```
        return Control {
            // What:     `playing: AtomicBool::new(false)`. `AtomicBool::new(false)` is the
            //           WRAPPER CONSTRUCTOR that builds an atomic boolean cell holding
            //           `false`. The `::new` is an associated function (like a static
            //           factory), not a method on an existing value.
            // Why:      Start paused: nothing should sound until Kotlin asks to play.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // playing: makeSharedBool(false),
            // ```
            playing: AtomicBool::new(false),
            // What:     `volume_bits: AtomicU32::new(1.0f32.to_bits())`. Build an
            //           `AtomicU32` cell. Its initial value is `1.0f32.to_bits()`:
            //           `1.0f32` is the float literal one as an `f32` (the `f32` suffix
            //           pins the type), and `.to_bits()` reinterprets that float as its raw
            //           `u32` bit-pattern (NOT the integer 1).
            // Why:      Unity gain (1.0) means "leave samples untouched"; we store its bits
            //           because the cell holds bits, not a float.
            // Gotcha:   `.to_bits()` is a REINTERPRET, not a cast: `1.0f32.to_bits()` is
            //           `0x3F800000`, not `1`. Reading it back needs `f32::from_bits`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // volumeBits: makeSharedU32(f32ToBits(1.0)), // bits of 1.0, not the integer 1
            // ```
            volume_bits: AtomicU32::new(1.0f32.to_bits()),
            // What:     `rate: AtomicU32::new(0)`. Wrapper constructor: an `AtomicU32`
            //           starting at 0.
            // Why:      0 is the "nothing loaded" sentinel that `position_sec` checks.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // rate: makeSharedU32(0),
            // ```
            rate: AtomicU32::new(0),
            // What:     `channels: AtomicU32::new(0)`. Wrapper constructor: an `AtomicU32`
            //           starting at 0.
            // Why:      No channel count is known until a track loads.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // channels: makeSharedU32(0),
            // ```
            channels: AtomicU32::new(0),
            // What:     `start_frame: AtomicU64::new(0)`. Wrapper constructor: a 64-bit
            //           atomic frame counter starting at 0 (sibling `AtomicU32::new` would
            //           be the 32-bit version we deliberately avoid here).
            // Why:      No seek has happened, so the seek base is zero.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // startFrame: makeSharedU64(0),
            // ```
            start_frame: AtomicU64::new(0),
            // What:     `frames_played: AtomicU64::new(0)`. Wrapper constructor: a 64-bit
            //           atomic counter starting at 0.
            // Why:      Nothing has played yet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // framesPlayed: makeSharedU64(0),
            // ```
            frames_played: AtomicU64::new(0),
            // What:     `duration_ms: AtomicU64::new(0)`. Wrapper constructor: a 64-bit
            //           atomic starting at 0.
            // Why:      Duration is unknown until a track is probed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // durationMs: makeSharedU64(0),
            // ```
            duration_ms: AtomicU64::new(0),
            // What:     `decode_done: AtomicBool::new(false)`. Wrapper constructor: an
            //           atomic boolean starting `false`.
            // Why:      The decoder has not finished (there is nothing to decode yet).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // decodeDone: makeSharedBool(false),
            // ```
            decode_done: AtomicBool::new(false),
            // What:     `ended: AtomicBool::new(false)`. Wrapper constructor: an atomic
            //           boolean starting `false`.
            // Why:      No track has ended yet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // ended: makeSharedBool(false),
            // ```
            ended: AtomicBool::new(false),
            // Why:      Nothing has failed to be read yet.
            read_failed: AtomicBool::new(false),
            // Why:      There is nothing to pause for yet.
            pause_for_failed_read: AtomicBool::new(false),
            // What:     `norm: TrackGain::new()`. Wrapper constructor: builds the three atomic
            //           cells holding the ceiling target, the ceiling level and an unheard flag.
            // Why:      No track ever plays at full level before its measurement, and the first
            //           load's starting gain replaces both slots.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // norm: TrackGain.new(),
            // ```
            norm: TrackGain::new(),
            // What:     `failed_load: AtomicU64::new(0)`. Wrapper constructor: an atomic counter
            //           starting at 0.
            // Why:      No load has failed yet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // failedLoad: makeSharedU64(0),
            // ```
            failed_load: AtomicU64::new(0),
            failed_cause: AtomicU32::new(0),
            // What:     Another atomic counter starting at 0.
            // Why:      Nothing has been asked for yet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // loadsRequested: makeSharedU64(0),
            // ```
            loads_requested: AtomicU64::new(0),
            handled_load: AtomicU64::new(0),
            owed_seek_bits: AtomicU64::new(0),
            seeks_requested: AtomicU64::new(0),
            seeks_handled: AtomicU64::new(0),
            output_refused: AtomicBool::new(false),
            output_failures: AtomicU64::new(0),
            output_failure_asked: AtomicBool::new(false),
            callback_asks: AtomicU64::new(0),
        };
    }

    /// What:
    ///      `pub(crate) fn volume(&self) -> f32`.
    ///  A reader method.
    ///  `&self` is a READ-ONLY BORROW of the `Control` (it lends the struct to the method
    ///           without transferring ownership and without allowing mutation).
    ///  Returns an `f32` (the 32-bit float;
    ///  sibling `f64` is the wider double).
    /// Why:
    ///       The callback wants the volume as a usable float,
    ///  not raw bits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// volume(): number { ... }
    /// ```
    pub(crate) fn volume(&self) -> f32 {
        // What:     `f32::from_bits(self.volume_bits.load(Ordering::Relaxed))`. Inner part
        //           first: `self.volume_bits.load(Ordering::Relaxed)` atomically READS the
        //           `u32` out of the cell; `Ordering::Relaxed` means "no synchronization
        //           with other memory, just give me a non-torn value" (siblings: `Acquire`
        //           pairs with a `Release` store to make prior writes visible; `Relaxed`
        //           is fine here because volume needs no happens-before relationship).
        //           `f32::from_bits(...)` reinterprets those bits back into the original
        //           `f32`. No trailing `;`, so this is the function's tail expression and
        //           the return value.
        // Why:      Convert the stored bit-pattern back into the gain the callback applies.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return bitsToF32(Atomics.load(this.volumeBits, 0));
        // ```
        return f32::from_bits(self.volume_bits.load(Ordering::Relaxed));
    }
}

/// Polls the engine state without locking.
impl super::Engine {
    /// What:
    ///      `pub fn play_when_ready(&self) -> bool`.
    ///  A read-only-borrow poller returning a plain `bool`:
    ///  the last play INTENT Kotlin asked for (its `playWhenReady`),
    ///           true from a play / load-and-play request until a pause.
    /// Why:
    ///       Lets Kotlin distinguish "the user wants playback" from "audio is actually
    ///           sounding" (which `is_playing` reports).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// playWhenReady(): boolean { ... }
    /// ```
    pub fn play_when_ready(&self) -> bool {
        // What:     `self.play_intent`. Read the plain (non-atomic) boolean field directly.
        //           No trailing `;`, so this bare field access is the tail expression and
        //           the return value.
        // Why:      Hand back the stored intent unchanged.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.playIntent;
        // ```
        return self.play_intent;
    }
}
