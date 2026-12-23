//! What:
//!     The timed overlapped byte stream and frame reading of the Windows service client.
//! Why:
//!     The client connection code stays in a sibling file under the repository line limit.

/// What:
///     `crate::client::ClientError` is the client failure value.
/// Why:
///     The timed stream and connection share the one failure type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ClientError } from './client';
/// ```
use crate::client::ClientError;
/// What:
///     `crate::frame::{ FrameError, MAX_MESSAGE_BYTES }` are the shared frame limits and refusal.
/// Why:
///     The client refuses empty,
///     oversized or malformed frames.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FrameError, MAX_MESSAGE_BYTES } from './frame';
/// ```
use crate::frame::{
    FrameError,
    MAX_MESSAGE_BYTES,
};
/// What:
///     `crate::pipe_io::{ read_pipe, write_pipe }` move bytes through the shared overlapped pipe calls.
/// Why:
///     The client and service use one timed read and write implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readPipe, writePipe } from './pipe_io';
/// ```
use crate::pipe_io::{
    read_pipe,
    write_pipe,
};
/// What:
///     `std::io::{ Read, Write }` let the shared frame helpers work over the timed client pipe.
/// Why:
///     Client and service use one frame format and one size limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Readable, Writable } from 'node:stream';
/// ```
use std::io::{
    Read,
    Write,
};
/// What:
///     `std::time::Instant` holds the deadline of one connection read or write.
/// Why:
///     Every overlapped wait stops at the deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() deadlines in milliseconds.
/// ```
use std::time::Instant;
/// What:
///     `windows::Win32::Foundation::HANDLE` is the native pipe and event handle.
/// Why:
///     Overlapped reads and writes take these handles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle type.
/// ```
use windows::Win32::Foundation::HANDLE;

/// What:
///     `TimedClientPipe` performs one overlapped read or write under a deadline.
/// Why:
///     A stalled service or client cannot hold the call past the time limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TimedClientPipe implements Readable, Writable { constructor(handle: HANDLE, event: HANDLE, deadline: number) }
/// ```
pub(crate) struct TimedClientPipe {
    /// The connected pipe handle.
    pub(crate) handle: HANDLE,
    /// The auto-reset event used for overlapped waits.
    pub(crate) event: HANDLE,
    /// The instant after which one read or write fails as timed out.
    pub(crate) deadline: Instant,
}

/// What:
///     `impl Read for TimedClientPipe` waits overlapped for bytes up to the deadline.
/// Why:
///     The shared frame reader reads its four-byte prefix and body through this.
impl Read for TimedClientPipe {
    /// What:
    ///     `read` starts one overlapped read and waits until it completes or times out.
    /// Why:
    ///     A service that sends nothing must not hold the caller.
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> std::io::Result<usize> {
        return read_pipe(self.handle, self.event, buffer, {
            // `Some(...)` sets this read's deadline to the connection's deadline.
            Some(self.deadline)
        });
    }
}

/// What:
///     `impl Write for TimedClientPipe` waits overlapped for one write up to the deadline.
/// Why:
///     A service that never reads the request cannot hold the caller.
impl Write for TimedClientPipe {
    /// What:
    ///     `write` sends one overlapped chunk and waits for completion or timeout.
    /// Why:
    ///     The shared frame writer sends the prefix and body through this.
    fn write(
        &mut self,
        buffer: &[u8],
    ) -> std::io::Result<usize> {
        return write_pipe(self.handle, self.event, buffer, {
            // `Some(...)` sets this write's deadline to the connection's deadline.
            Some(self.deadline)
        });
    }

    /// What:
    ///     `flush` does nothing because every write completes before returning.
    /// Why:
    ///     The pipe has no user-space buffer.
    fn flush(&mut self) -> std::io::Result<()> {
        // `Ok(())` reports there was nothing left to flush.
        return Ok(());
    }
}

/// What:
///     `read_frame_client` reads one length-prefixed frame from the timed pipe.
/// Why:
///     The client reads the same frame format the service writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readFrameClient(pipe: Readable): Uint8Array
/// ```
pub(crate) fn read_frame_client(pipe: &mut TimedClientPipe) -> Result<Vec<u8>, ClientError> {
    let mut header: [u8; 4] = [0u8; 4];
    if let Err(error) = pipe.read_exact(&mut header) {
        if error.kind() == std::io::ErrorKind::TimedOut {
            // `Err(ClientError::TimedOut)` reports the read deadline passing.
            return Err(ClientError::TimedOut);
        }
        // `Err(...)` wraps the frame I/O failure.
        return Err(ClientError::Frame(FrameError::Io(error.to_string())));
    }
    let length: usize = u32::from_be_bytes(header) as usize;
    if length == 0 {
        // `Err(...)` reports an empty frame.
        return Err(ClientError::Frame(FrameError::Empty));
    }
    if length > MAX_MESSAGE_BYTES {
        // `Err(...)` reports a frame past the shared size limit.
        return Err(ClientError::Frame(FrameError::TooLarge {
            found: length,
            limit: MAX_MESSAGE_BYTES,
        }));
    }
    let mut body: Vec<u8> = vec![0u8; length];
    if let Err(error) = pipe.read_exact(&mut body) {
        if error.kind() == std::io::ErrorKind::TimedOut {
            // `Err(ClientError::TimedOut)` reports the body read deadline passing.
            return Err(ClientError::TimedOut);
        }
        // `Err(...)` wraps the body I/O failure.
        return Err(ClientError::Frame(FrameError::Io(error.to_string())));
    }
    // `Ok(body)` wraps the frame body bytes.
    return Ok(body);
}
