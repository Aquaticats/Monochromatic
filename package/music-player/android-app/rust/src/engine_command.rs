//! The commands the playback engine sends to its worker thread:
//! loading a track,
//! playing and pausing,
//! setting the late normalization gain,
//! seeking and quitting.
//! They live in their own file so each engine file stays within the code-line budget.

/// What:
///      `pub(crate) enum Command { ... }`.
///  A SUM TYPE:
///  a `Command` value is exactly ONE of the listed variants at a time.
///  Two variants are tuple-style
///           (`Name(types...)`),
///  wrapping inner data.
///  These are the worker inputs that need the worker's OWNED state (the open file and the output stream);
///  the volume knob deliberately skips this enum and writes an atomic instead.
/// Why:
///       Only commands that touch state the worker exclusively owns travel down the channel;
///  play and pause also wake a worker that waits for commands while the output rests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Command =
///   | { kind: "load"; file: FileHandle; startingGain: number }
///   | { kind: "setGain"; gain: number }
///   | { kind: "seek"; positionSec: number }
///   | { kind: "quit" };
/// ```
pub(crate) enum Command {
    /// What:
    ///      `Load(std::fs::File, f32)`.
    ///  A tuple variant carrying TWO inner values:
    ///           a `std::fs::File` (an OWNED open file handle,
    ///  here backed by a duplicate of the `content://` fd Kotlin passed),
    ///  and an `f32` starting gain.
    ///  Whether to play is not carried:
    ///      `Engine` writes that itself,
    ///      in the order its caller speaks.
    ///  `std::fs::File` owns its fd and closes it on drop.
    ///  The gain is `f32` (not `f64`) because the audio engine and Kotlin's `Float` both use 32-bit floats.
    /// Why:
    ///       Opening and building the output needs the worker's owned state,
    ///  so loading is a command,
    ///  not an atomic write;
    ///      the starting gain travels with it so the worker stores it at the ordered step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "load"; file: FileHandle; startingGain: number }
    /// ```
    Load(
        /// What:
        ///      First field `.0` of the `Load` variant:
        ///  an OWNED `std::fs::File`
        ///           (a handle that owns its underlying OS file descriptor and closes it on drop;
        ///  here it wraps a DUPLICATE of the `content://` fd Kotlin passed across JNI).
        ///  Siblings the reader might expect:
        ///  the bare `RawFd`/`OwnedFd` integer handle,
        ///  or a borrowed `&File`.
        /// Why:
        ///       The worker must OWN the open file so it can decode from it and close
        ///           it deterministically when the load is replaced or the worker quits.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // the `file: FileHandle` payload of { kind: "load" }
        /// ```
        Box<dyn monochromatic_audio_decode::source::MediaSource>,
        /// The held file the source reads,
        /// when the load reads one.
        Option<monochromatic_file_read_ahead::HeldFile>,
        /// What:
        ///      Second field `.1` of the `Load` variant:
        ///  an `f32` starting gain (32-bit float;
        ///      sibling `f64` would need needless precision for a normalization gain).
        /// Why:
        ///       The new track's first sample must already be scaled by the gain given with this load.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // the `startingGain: number` payload of { kind: "load" }
        /// ```
        f32,
    ),
    /// Playing was asked for.
    /// The wish itself is already written;
    /// this wakes the worker to start a resting stream or open one that would not open.
    Play,
    /// Pausing was asked for.
    /// The wish itself is already written;
    /// this wakes the worker to pause the stream on its own thread.
    Pause,
    /// What:
    ///      `SetNormalizationGain(f32)`.
    ///  A tuple variant wrapping one `f32` gain,
    ///  sent when a measurement resolves after its track already started.
    /// Why:
    ///       The late gain goes through the same command queue as the load,
    ///      so the load is handled first and cannot overwrite it,
    ///      while queue order keeps it behind the load it belongs to.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "setGain"; gain: number }
    /// ```
    SetNormalizationGain(
        /// What:
        ///      The unnamed field `.0` of the `SetNormalizationGain` variant:
        ///  the resolved gain as an `f32` (sibling `f64` declined to match the audio path's 32-bit floats).
        /// Why:
        ///       The worker stores it after the load it belongs to.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // the `gain: number` payload of { kind: "setGain" }
        /// ```
        f32,
    ),
    /// What:
    ///      `Seek(f64)`.
    ///  A tuple variant wrapping one `f64` (the target position in seconds;
    ///  `f64` not `f32` for sub-millisecond precision over long tracks).
    /// Why:
    ///       Repositioning the source and flushing the ring is worker-owned work.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "seek"; positionSec: number }
    /// ```
    Seek(
        /// What:
        ///      Unnamed field `.0` of the `Seek` variant:
        ///  the target position in SECONDS as an `f64` (64-bit IEEE double;
        ///  sibling `f32` is the 32-bit float,
        ///  too coarse for sub-millisecond accuracy over long tracks).
        /// Why:
        ///       `f64` (not `f32`) keeps repositioning sample-accurate even on hour-long files.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // the `positionSec: number` payload of { kind: "seek" }
        /// ```
        f64,
    ),
    /// What:
    ///      `Quit`.
    ///  A UNIT variant (no payload):
    ///  just a tag telling the worker to stop.
    /// Why:
    ///       Dropping the worker's owned state closes the AAudio stream,
    ///  so quitting is a command that lets the worker tear itself down cleanly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { kind: "quit" }
    /// ```
    Quit,
}
