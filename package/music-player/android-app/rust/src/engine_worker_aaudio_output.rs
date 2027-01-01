//! The device side of the worker's output:
//!  an AAudio stream whose callback hands each buffer to the worker's render function.
//! Android alone compiles this file,
//! so nothing here runs in a test on the host:
//! keep it to opening the stream,
//! and put every decision about what sounds into `engine_worker_render_block.rs`.

/// What:
///      `use std::os::raw::c_void;`.
///  `c_void` is Rust's stand-in for C's `void` type,
///  used only inside raw-pointer types like `*mut c_void` ("a pointer to memory of unknown type").
///  The `::` segments are a module path:
///  crate `std`,
///  module `os`,
///  module `raw`,
///  type `c_void`.
///  Siblings you might expect in `std::os::raw`:
///  `c_char`,
///  `c_int`,
///  etc. (the C primitive mirrors);
///  we need only the opaque-pointer one.
/// Why:
///       AAudio's data callback hands us the speaker buffer as a raw `*mut c_void`
///           (a bare memory address with no type),
///  which we later reinterpret as `f32` samples;
///  this import names that pointer's element type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // no import: think of an untyped ArrayBuffer you later view as Float32Array
/// ```
use std::os::raw::c_void;

/// What:
///      `use ndk::audio::{ ... };`.
///  `ndk` is the Rust binding to Android's NDK
///           (Native Development Kit).
///  This pulls in several AAudio types at once:
///           `AudioCallbackResult` (an enum the data callback returns:
///  `Continue` or `Stop`),
///  `AudioDirection` (input vs output),
///  `AudioFormat` (the sample format,
///  e.g. PCM float),
///  `AudioPerformanceMode` (latency-vs-power hint),
///           `AudioStream` (an open stream handle),
///  `AudioStreamBuilder` (the builder used to configure and open a stream),
///  and `AudioStreamState` (the stream's current state,
///  which tells a running stream from one that already rests).
/// Why:
///       We build,
///  configure,
///  open,
///  start,
///  pause,
///  and run an AAudio output stream below,
///  which needs all of these types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AudioCallbackResult, AudioDirection, AudioFormat, AudioPerformanceMode, AudioStream, AudioStreamBuilder, AudioStreamState } from "ndk-audio";
/// ```
use ndk::audio::{
    AudioCallbackResult,
    AudioDirection,
    AudioFormat,
    AudioPerformanceMode,
    AudioStream,
    AudioStreamBuilder,
    AudioStreamState,
};

/// What:
///      `use super::{AudioOutput, OutputStream};`.
///      The interfaces the worker opens its output through and starts or pauses it through.
/// Why:
///      This file is their implementation for the device.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AudioOutput, OutputStream } from "./engine_worker_audio_output";
/// ```
use super::{
    AudioOutput,
    OutputStream,
};

/// What:
///     A shared pointer,
///     a true-or-false value several threads may use without a lock,
///     and the ordering each access takes.
/// Why:
///     The error function raises the flag the worker watches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Flag = { value: boolean };
/// ```
use std::sync::{
    Arc,
    atomic::{
        AtomicBool,
        Ordering,
    },
};

/// What:
///  `use crate::error::PlayerError;`.
///  The crate's one app-wide error type,
///  a tagged union of failure cases.
/// Why:
///  `audio_error` converts an AAudio error into the player's own error enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlayerError } from "./error";
/// ```
use crate::error::PlayerError;

/// What:
///      `pub(crate) struct AaudioOutput;` a type with no fields,
///      visible inside this crate.
/// Why:
///      The worker needs a value that knows how to open an AAudio stream;
///      there is nothing to remember.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AaudioOutput implements AudioOutput {}
/// ```
pub(crate) struct AaudioOutput;

/// What:
///      `impl AudioOutput for AaudioOutput { ... }` says how this type fulfils the interface.
/// Why:
///      The worker calls `open` without knowing it talks to AAudio.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // AaudioOutput implements AudioOutput
/// ```
impl AudioOutput for AaudioOutput {
    /// What:
    ///      `type Stream = AudioStream;` names what an open output is here.
    ///      Dropping the value closes the stream and stops its callback.
    /// Why:
    ///      The worker keeps it for as long as the output should sound.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Stream = AudioStream
    /// ```
    type Stream = AudioStream;

    /// What:
    ///      `fn open<Render>(...)` opens a resting stream of float samples at this rate and channel count.
    ///      `<Render>` is a type parameter standing for the function handed in:
    ///      `FnMut(&mut [f32])` is a function that may change what it holds and fills a lent run of floats,
    ///      `Send` allows it to move to another thread,
    ///      `'static` says it borrows nothing that could end before it does.
    ///      `u32` and `u16` are unsigned whole numbers of 32 and 16 bits.
    ///      The answer is `Result`:
    ///      the stream,
    ///      or the error that stopped it (Rust has no throw).
    /// Why:
    ///      A load and a seek each build a new output around a new ring.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// open(rate: number, channels: number, render: (out: Float32Array) => void): AudioStream
    /// ```
    fn open<Render>(
        &mut self,
        rate: u32,
        channels: u16,
        lost: Arc<AtomicBool>,
        mut render: Render,
    ) -> Result<AudioStream, PlayerError>
    where
        Render: FnMut(&mut [f32]) + Send + 'static,
    {
        // What:     `let channel_count = channels as usize;` converts the `u16` count to the length type.
        // Why:      The callback multiplies it by a frame count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const channelCount = channels;
        // ```
        let channel_count = channels as usize;
        // What:     `let stream = AudioStreamBuilder::new() ... .open_stream().map_err(audio_error)?;`.
        //           A BUILDER chain: `AudioStreamBuilder::new()` makes a builder (returning a
        //           `Result`, so `.map_err(audio_error)?` converts and propagates any error),
        //           then each `.direction(...)`, `.format(...)`, `.sample_rate(...)`,
        //           `.channel_count(...)`, `.performance_mode(...)`, `.data_callback(...)` sets
        //           one option and returns the builder for the next call, and `.open_stream()`
        //           finally opens the configured AAudio stream. The whole expression's value is
        //           bound to `stream`. Each call is annotated on its own line below.
        // Why:      Configure and open the output stream at this track's rate/format with our
        //           realtime data callback.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stream = new AudioStreamBuilder()
        //   .direction("output").format("pcmFloat").sampleRate(rate).channelCount(channels)
        //   .performanceMode("lowLatency").dataCallback((stream, data, frames) => audioCallback(...))
        //   .openStream();
        // ```
        let stream = AudioStreamBuilder::new()
            // What:     `.map_err(audio_error)?`. `AudioStreamBuilder::new()` returns a
            //           `Result<AudioStreamBuilder, _>`. `.map_err(audio_error)` converts any
            //           error into our `PlayerError` by passing it to the `audio_error` helper
            //           (named function used as a value). The trailing `?` then unwraps the `Ok`
            //           builder or RETURNS the `Err` from `open` early.
            // Why:      Creating the builder can fail (no AAudio support); convert and propagate.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // builder creation throws a PlayerError on failure
            // ```
            .map_err(audio_error)?
            // What:     `.direction(AudioDirection::Output)`. Set the stream direction to the
            //           `Output` variant of the `AudioDirection` enum (sibling: `Input`).
            // Why:      We are playing audio, so the stream must be an output stream.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // .direction("output")
            // ```
            .direction(AudioDirection::Output)
            // What:     `.format(AudioFormat::PCM_Float)`. Set the sample format to the
            //           `PCM_Float` variant of `AudioFormat` (32-bit float samples). Siblings you
            //           might expect: `PCM_I16` (16-bit integer), etc.
            // Why:      Our ring holds `f32` samples, so the stream must expect float samples;
            //           this keeps the callback a straight memory copy with no format conversion.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // .format("pcmFloat")
            // ```
            .format(AudioFormat::PCM_Float)
            // What:     `.sample_rate(rate as i32)`. Set the stream's sample rate. `rate as i32`
            //           CASTS the `u32` rate to `i32` (a 32-bit SIGNED integer; sibling `u32` is
            //           unsigned) because AAudio's binding takes an `i32` here.
            // Why:      Open the device at this track's native rate; AAudio resamples to the
            //           hardware clock, so the engine never resamples.
            // Gotcha:   `as i32` is a width/signedness cast; an enormous `u32` would wrap to a
            //           negative `i32`, but real sample rates are tiny so it is safe here.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // .sampleRate(rate)
            // ```
            .sample_rate(rate as i32)
            // What:     `.channel_count(channels as i32)`. Set the channel count. `channels as i32`
            //           CASTS the `u16` count to the `i32` the AAudio binding wants.
            // Why:      Open the stream with the track's channel count (mono/stereo/etc.).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // .channelCount(channels)
            // ```
            .channel_count(channels as i32)
            // What:     `.performance_mode(AudioPerformanceMode::LowLatency)`. Set the
            //           performance hint to the `LowLatency` variant of `AudioPerformanceMode`
            //           (siblings: `None` (default) and `PowerSaving`).
            // Why:      A music player wants small, snappy buffers (low latency) over maximum
            //           power saving.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // .performanceMode("lowLatency")
            // ```
            .performance_mode(AudioPerformanceMode::LowLatency)
            // What:     `.data_callback(Box::new(move |...| { ... }))` registers the function AAudio calls on its
            //           realtime thread. `Box::new(...)` puts it on the heap behind an owning pointer, once, while
            //           the stream is being built. `move` hands `render` and `channel_count` to it.
            //           `data: *mut c_void` is a bare address of untyped memory, `frames: i32` how many frames
            //           AAudio wants, and `_stream: &AudioStream` the stream lent to it, unused.
            // Why:      AAudio asks for samples here; this turns its bare address into a slice and hands it on.
            //           `render` has its type fixed while compiling, so calling it adds no indirection, no
            //           allocation and no lock.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // .dataCallback((_stream, data, frames) => { render(new Float32Array(data, 0, frames * channels)); })
            // ```
            .data_callback(Box::new(
                move |_stream: &AudioStream, data: *mut c_void, frames: i32| {
                    // What:     `(frames.max(0) as usize) * channel_count`. `.max(0)` raises a negative count
                    //           to 0, `as usize` converts the signed `i32` to the unsigned length type.
                    // Why:      The buffer holds this many interleaved samples.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const total = Math.max(frames, 0) * channelCount;
                    // ```
                    let total = (frames.max(0) as usize) * channel_count;
                    // SAFETY: for a PCM_Float output stream AAudio guarantees `data` points to
                    // `frames * channels` writable f32 slots.
                    // What:     `unsafe { std::slice::from_raw_parts_mut(data as *mut f32, total) }`.
                    //           `data as *mut f32` reads the address as one of floats, and
                    //           `from_raw_parts_mut` makes a slice of `total` floats over that memory.
                    //           `unsafe` marks that we, not the compiler, promise the address and length.
                    // Why:      Everything after this line works on a bounds-checked slice.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const out = new Float32Array(data, 0, total);
                    // ```
                    let out = unsafe { std::slice::from_raw_parts_mut(data as *mut f32, total) };
                    // What:     `render(out);` calls the function the worker handed in.
                    // Why:      It fills the block.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // render(out);
                    // ```
                    render(out);
                    // What:     `return AudioCallbackResult::Continue;` answers AAudio with the `Continue`
                    //           variant (its sibling `Stop` would end the stream).
                    // Why:      The stream lives until the worker drops it.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return "continue";
                    // ```
                    return AudioCallbackResult::Continue;
                },
            ))
            // What:     `.open_stream()`. Finalize the builder and actually OPEN the configured
            //           AAudio stream. Returns `Result<AudioStream, _>`.
            // Why:      Turn the accumulated configuration into a live stream we can start.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // .openStream()
            // ```
            // What:     `.error_callback(Box::new(move |_stream, _error| ...))` hands AAudio a function it calls,
            //           on a thread of its own, when the stream fails or the device disconnects it.
            //           `Box::new` puts the function on the heap, `_name` marks an unused argument.
            // Why:      A disconnected stream calls the data function no more, and this is the only notice.
            //           It only raises a flag: AAudio forbids closing the stream from this thread, so the
            //           worker does that.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // .errorCallback(() => { lost.value = true; })
            // ```
            .error_callback(Box::new(move |_stream: &AudioStream, _error| {
                lost.store(true, Ordering::Release);
            }))
            .open_stream()
            // What:     `.map_err(audio_error)?`. Convert any open-stream error into our
            //           `PlayerError` via the `audio_error` helper, then `?` unwraps the `Ok`
            //           stream or returns the `Err` from `open` early.
            // Why:      Opening can fail (device busy, bad config); surface it as our error.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // openStream throws a PlayerError on failure
            // ```
            .map_err(audio_error)?;
        // What:     `return Ok(stream);` wraps the resting stream in the success variant of `Result`.
        // Why:      Opening only makes the stream ready; the worker starts it on the worker thread
        //           when the player is to play, so a loaded or paused player leaves AAudio resting
        //           and no wake lock is held.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return stream;
        // ```
        return Ok(stream);
    }
}

/// What:
///      `impl OutputStream for AudioStream { ... }` gives one open AAudio stream the worker's
///      start and pause actions.
/// Why:
///      AAudio's `request_start` and `request_pause` are the device calls behind them,
///      and this file is where the device lives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // AudioStream implements OutputStream
/// ```
impl OutputStream for AudioStream {
    /// What:
    ///      `fn start(&self) -> Result<(), PlayerError>` asks AAudio to take samples,
    ///      or answers success when the stream already runs.
    /// Why:
    ///      A stream that pauses and plays again must not call `request_start` on a stream
    ///      that is already starting or started,
    ///      because AAudio answers that with an invalid-state error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// start(): void {
    ///   if (state() === "starting" || state() === "started") return;
    ///   requestStart(); // throws a PlayerError on failure
    /// }
    /// ```
    fn start(&self) -> Result<(), PlayerError> {
        match self.state() {
            AudioStreamState::Starting | AudioStreamState::Started => return Ok(()),
            _ => {}
        }
        // What:     `self.request_start().map_err(audio_error)` starts the stream and turns an AAudio
        //           refusal into the player's error.
        // Why:      Starting is asynchronous; the state becomes Starting or Started at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { requestStart(); } catch (error) { throw toPlayerError(error); }
        // ```
        match self.request_start().map_err(audio_error) {
            Ok(()) => return Ok(()),
            Err(error) => {
                // What:     A second state read tells a lost race from a real refusal.
                // Why:      Another transition may have started the stream between the read above and the call.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (state() === "starting" || state() === "started") return;
                // throw error;
                // ```
                match self.state() {
                    AudioStreamState::Starting | AudioStreamState::Started => return Ok(()),
                    _ => return Err(error),
                }
            }
        }
    }

    /// What:
    ///      `fn pause(&self) -> Result<(), PlayerError>` asks AAudio to freeze the stream's data flow
    ///      without flushing its buffers,
    ///      or answers success when it does not run.
    /// Why:
    ///      AAudio documents that pause keeps buffered data and `request_start` resumes after it,
    ///      so Play goes on with the next sample and nothing is lost or repeated.
    ///      `request_stop` would play the buffered data out first,
    ///      so the player would keep sounding
    ///      after Pause;
    ///      a stream already resting needs no call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pause(): void {
    ///   if (state() !== "starting" && state() !== "started") return;
    ///   requestPause(); // throws a PlayerError on failure
    /// }
    /// ```
    fn pause(&self) -> Result<(), PlayerError> {
        match self.state() {
            AudioStreamState::Starting | AudioStreamState::Started => {}
            _ => return Ok(()),
        }
        // What:     `self.request_pause().map_err(audio_error)` freezes the stream and turns an AAudio
        //           refusal into the player's error.
        // Why:      The callback stops being asked for samples, so Android's AudioMix wake lock is released.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { requestPause(); } catch (error) { throw toPlayerError(error); }
        // ```
        match self.request_pause().map_err(audio_error) {
            Ok(()) => return Ok(()),
            Err(error) => {
                // What:     A second state read tells a race into a resting state from a real refusal.
                // Why:      AAudio may have reached a resting state while the request was refused.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (isResting(state())) return;
                // throw error;
                // ```
                match self.state() {
                    AudioStreamState::Pausing
                    | AudioStreamState::Paused
                    | AudioStreamState::Open
                    | AudioStreamState::Stopped
                    | AudioStreamState::Flushed
                    | AudioStreamState::Stopping => return Ok(()),
                    _ => return Err(error),
                }
            }
        }
    }

    /// What:
    ///      `fn finish(&self) -> Result<(), PlayerError>` asks AAudio to play what it has buffered and to stop then,
    ///      or answers success when the stream does not run.
    /// Why:
    ///      A track ends for the worker when its last samples are handed over,
    ///      and the device has not played them yet.
    ///      AAudio documents that a stop comes after the buffered data has been played,
    ///      where a pause would freeze the end of the track unheard.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finish(): void {
    ///   if (state() !== "starting" && state() !== "started") return;
    ///   requestStop(); // throws a PlayerError on failure
    /// }
    /// ```
    fn finish(&self) -> Result<(), PlayerError> {
        match self.state() {
            AudioStreamState::Starting | AudioStreamState::Started => {}
            _ => return Ok(()),
        }
        match self.request_stop().map_err(audio_error) {
            Ok(()) => return Ok(()),
            // A stream that came to rest by itself meanwhile needs no stop; any other refusal is an error.
            Err(error) => match self.state() {
                AudioStreamState::Starting | AudioStreamState::Started => return Err(error),
                _ => return Ok(()),
            },
        }
    }
}

/// What:
///      `fn audio_error<E: std::fmt::Debug>(error: E) -> PlayerError`.
///  A GENERIC function:
///  `<E: std::fmt::Debug>` introduces one type parameter `E` constrained
///           (the `:` is a trait BOUND) to types that implement `std::fmt::Debug` (the
///           developer-facing `{:?}` formatting trait).
///  `error: E` takes any such value BY VALUE;
///  it returns a `PlayerError`.
/// Why:
///       AAudio builder/stream calls return DIFFERENT error types;
///  one generic helper turns any of them into our single `PlayerError` so callers can `?` them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function audioError(error: unknown): PlayerError { return new PlayerError(`${error}`); }
/// ```
fn audio_error<E: std::fmt::Debug>(error: E) -> PlayerError {
    // What:     `PlayerError::Audio(format!("{error:?}"))`. `format!(...)` is a MACRO (the `!`
    //           marks it) that builds an owned `String` from a template; `{error:?}` formats
    //           `error` with its `Debug` representation. `PlayerError::Audio(...)` wraps that
    //           string in the `Audio` variant of our error enum. No trailing `;`, so this is
    //           the TAIL EXPRESSION the function returns.
    // Why:      Flatten the opaque AAudio error to readable text and hand it back as our
    //           `Audio` error case.
    // Gotcha:   `format!` ALLOCATES a `String`; that is fine here because `audio_error` runs
    //           on the worker thread (during setup), never inside the realtime callback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new PlayerError({ kind: "audio", message: String(error) });
    // ```
    return PlayerError::Audio(format!("{error:?}"));
}
