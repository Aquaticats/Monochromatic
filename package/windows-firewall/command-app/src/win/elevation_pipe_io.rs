//! What:
//!     The command's connection stream to its raised copy,
//!     built on the shared overlapped local pipe stream,
//!     and the bounded reader that waits for one answer frame.
//! Why:
//!     The console and its raised copy share the pipe implementation with the service,
//!     while one answer read stops at its deadline.

/// What:
///     `std::io::Read` is Rust's byte-stream reading trait,
///     the sibling of `Write` and of a byte slice.
/// Why:
///     The bounded reader implements it so the shared frame reader can read through the deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a Node `Readable` has a `read` method.
/// ```
use std::io::Read;
/// What:
///     `std::time::Instant` is one point on the monotonic clock.
/// Why:
///     The reader computes one deadline that bounds prefix and body together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a `performance.now()` timestamp.
/// ```
use std::time::Instant;
/// What:
///     `wfwc_service_messages::pipe_io::PipeStream` is the shared overlapped local pipe stream.
/// Why:
///     The console and its raised copy read and write frames through the same stream code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { PipeStream } from 'wfwc-service-messages';
/// ```
pub use wfwc_service_messages::pipe_io::PipeStream;
/// What:
///     `wfwc_service_messages::pipe_io::read_pipe` reads bytes with an optional deadline.
/// Why:
///     The bounded reader reuses the shared overlapped read that already handles timeouts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readPipe } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::pipe_io::read_pipe;
/// What:
///     `wfwc_service_messages::pipe_io::{ ConnectWait, connect_overlapped_or_event }`
///     wait for the raised copy or notice it ending.
/// Why:
///     A cancelled permission window or a crashed raised copy must not hang the console.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConnectWait, connectOverlappedOrEvent } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::pipe_io::{
    ConnectWait,
    connect_overlapped_or_event,
};
/// What:
///     `windows::Win32::Foundation::HANDLE` is one live pipe,
///     event or process handle.
/// Why:
///     The connect wait takes the server handle,
///     its event and the raised process handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle type.
/// ```
use windows::Win32::Foundation::HANDLE;

/// What:
///     `ConnectFailure` is why waiting for the raised copy to connect stopped:
///     it ended without connecting or the wait failed.
/// Why:
///     Callers choose no-answer from this value instead of reading error words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ConnectFailure =
///   | { kind: 'no_answer' }
///   | { kind: 'failed'; message: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ConnectFailure {
    /// The raised process ended before connecting to the console pipe.
    NoAnswer,
    /// Creating or waiting on the pipe failed.
    Failed(
        /// What failed.
        String,
    ),
}

/// What:
///     `DeadlineReader` reads from one connected pipe stream
///     and reports `TimedOut` once its fixed deadline passes.
/// Why:
///     The answer reader turns a passed deadline into a silent ending
///     while the rest of the exchange stays on the same stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class DeadlineReader implements Readable { constructor(stream: PipeStream, deadline: number) }
/// ```
pub struct DeadlineReader<'a> {
    /// The connected raised-copy stream this reader borrows.
    stream: &'a mut PipeStream,
    /// The instant after which one read fails as timed out.
    deadline: Instant,
}

/// What:
///     `DeadlineReader::new` fixes one deadline for reading one answer frame.
/// Why:
///     Prefix and body share the same wait,
///     so a short prefix cannot extend the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// static new(stream: PipeStream, deadline: number): DeadlineReader
/// ```
impl<'a> DeadlineReader<'a> {
    /// What:
    ///     `new` wraps the borrowed stream with the deadline it reads under.
    /// Why:
    ///     The frame prefix and body both use this one deadline.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(stream, deadline) { this.stream = stream; this.deadline = deadline; }
    /// ```
    pub fn new(
        stream: &'a mut PipeStream,
        deadline: Instant,
    ) -> Self {
        return Self {
            stream,
            deadline,
        };
    }
}

/// What:
///     `impl Read for DeadlineReader` passes the deadline to the shared overlapped pipe read.
/// Why:
///     The answer reader sees `TimedOut` when the raised copy says nothing until the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// read(buffer: Uint8Array): number { return readPipe(this.stream.handle, this.stream.event, buffer, this.deadline); }
/// ```
impl Read for DeadlineReader<'_> {
    /// What:
    ///     `read` waits for bytes on the borrowed pipe or its deadline.
    /// Why:
    ///     The shared frame reader fills prefix and body through this call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// read(buffer: Uint8Array): number
    /// ```
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> std::io::Result<usize> {
        return read_pipe(
            self.stream.handle,
            self.stream.event,
            buffer,
            Some(self.deadline),
        );
    }
}

/// What:
///     `connect_overlapped` waits for the raised copy to connect,
///     or gives up when the raised process ends first.
/// Why:
///     A cancelled permission window or a crashed raised copy leaves no client,
///     so the console never hangs on an empty pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectOverlapped(handle: HANDLE, event: HANDLE, process: HANDLE): Result<void, ConnectFailure>
/// ```
pub fn connect_overlapped(
    handle: HANDLE,
    event: HANDLE,
    process: HANDLE,
) -> Result<(), ConnectFailure> {
    let outcome: ConnectWait =
        connect_overlapped_or_event(handle, event, process).map_err(ConnectFailure::Failed)?;
    // `match` maps the shared wait result to this caller's answer.
    match outcome {
        ConnectWait::Connected => {
            // `Ok(())` says the raised copy connected.
            return Ok(());
        }
        ConnectWait::Other => {
            // `NoAnswer` reports that the raised process ended before connecting.
            return Err(ConnectFailure::NoAnswer);
        }
    }
}
