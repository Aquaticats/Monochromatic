//! The seam between the worker and the device's audio output,
//! so the worker's own logic is compiled and tested on the host,
//! where there is no AAudio.
//! The device's side is `engine_worker_aaudio_output.rs`,
//! the tests' stand-in `engine_worker_test_output.rs`.

/// What:
///  `use crate::error::PlayerError;`.
///  The crate's one app-wide error type,
///  a tagged union of failure cases.
/// Why:
///  Opening an output can fail,
///  and the failure travels in the player's own error enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlayerError } from "./error";
/// ```
use crate::error::PlayerError;

/// What:
///     `use std::sync::Arc;` and `use std::sync::atomic::AtomicBool;`,
///     written as one path each.
///     A shared pointer to a true-or-false value several threads may read and write without a lock.
/// Why:
///     The output raises it when the device takes the output away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Flag = { value: boolean };
/// ```
use std::sync::{
    Arc,
    atomic::AtomicBool,
};

/// What:
///      `pub(crate) trait OutputStream { ... }` declares an interface for one open output's
///      starting and pausing,
///      visible inside this crate.
///      `start` asks the device to make its callback sound;
///      `pause` asks it to rest without throwing away what it buffers;
///      `finish` asks it to rest once that has been heard.
/// Why:
///      These calls belong to the worker thread,
///      and only the device and the tests' stand-in know how to make them.
///      The worker sees one open stream type with these three actions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface OutputStream {
///   start(): void; // throws on refusal
///   pause(): void; // throws on refusal
///   finish(): void; // throws on refusal
/// }
/// ```
pub(crate) trait OutputStream {
    /// Asks the device to start taking samples;
    /// succeeds when the stream already runs.
    fn start(&self) -> Result<(), PlayerError>;

    /// Asks the device to rest without flushing its buffers;
    /// succeeds when the stream already rests.
    fn pause(&self) -> Result<(), PlayerError>;

    /// Asks the device to play what it has buffered and then to rest;
    /// succeeds when the stream already rests.
    fn finish(&self) -> Result<(), PlayerError>;
}

/// What:
///      `pub(crate) trait AudioOutput { ... }` declares an interface,
///      visible inside this crate.
///      `type Stream` is a type each implementation chooses:
///      its value is one open output,
///      and dropping it closes that output.
///      `open<Render>` takes the function that fills each block.
///      `FnMut(&mut [f32])` is a function that may change what it holds and fills a lent run of floats,
///      `Send` allows it to move to the audio thread,
///      `'static` says it borrows nothing short-lived.
///      `Result<Self::Stream, PlayerError>` is the stream or the error (Rust has no throw).
/// Why:
///      The worker decides when an output is opened and closed and what fills it;
///      only the opening itself differs between the phone and a test.
///      A type parameter and no boxed interface value,
///      so the audio thread calls `render` directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface AudioOutput<Stream extends OutputStream & Disposable> {
///   open(rate: number, channels: number, lost: Flag, render: (out: Float32Array) => void): Stream;
/// }
/// ```
pub(crate) trait AudioOutput {
    /// One open output;
    /// dropping it closes it.
    type Stream: OutputStream;

    /// Opens an output that calls `render` for each block of interleaved samples;
    /// it rests until the worker asks it to start.
    fn open<Render>(
        &mut self,
        rate: u32,
        channels: u16,
        lost: Arc<AtomicBool>,
        render: Render,
    ) -> Result<Self::Stream, PlayerError>
    where
        Render: FnMut(&mut [f32]) + Send + 'static;
}
