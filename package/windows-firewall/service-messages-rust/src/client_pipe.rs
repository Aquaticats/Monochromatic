//! What:
//!     The timed overlapped byte stream and frame reading of the Windows service client.
//! Why:
//!     Every client exchange reads and writes through one stream that stops waiting at the deadline,
//!     so a stalled service cannot hold a command past the time limit.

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
///     `TimedClientPipe`'s `Read` and `Write` implementations call these two
///     so client and service share one timed overlapped implementation.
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
///     `TimedClientPipe` implements these two traits so the shared frame reader
///     and `write_frame` can work over the timed stream.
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
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // implements Node's Readable read(buffer): number method
/// ```
impl Read for TimedClientPipe {
    /// What:
    ///     `read` starts one overlapped read and waits until it completes or times out.
    /// Why:
    ///     A service that sends nothing must not hold the caller.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// read(buffer: Uint8Array): number
    /// ```
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> std::io::Result<usize> {
        // What: `&mut self` lends this stream mutably so the read can update it,
        // and `buffer: &mut [u8]` is the caller's byte slice the read fills in.
        // Why: `Read` requires exactly this signature;
        // the frame reader passes its header or body buffer here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // read(buffer: Uint8Array): number
        // ```
        // What: `return read_pipe(...)` hands the shared timed read the handles,
        // the buffer and a `Some(self.deadline)` optional deadline;
        // `Some(...)` is the present case of `Option`.
        // Why: One shared implementation of timed overlapped reads serves the client and service.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return readPipe(this.handle, this.event, buffer, this.deadline);
        // ```
        return read_pipe(self.handle, self.event, buffer, {
            // What: `Some(...)` sets this read's deadline to the connection's deadline.
            // Why: A service that sends nothing must not hold the caller.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.deadline
            // ```
            Some(self.deadline)
        });
    }
}

/// What:
///     `impl Write for TimedClientPipe` waits overlapped for one write up to the deadline.
/// Why:
///     A service that never reads the request cannot hold the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // implements Node's Writable write(buffer): number method
/// ```
impl Write for TimedClientPipe {
    /// What:
    ///     `write` sends one overlapped chunk and waits for completion or timeout.
    /// Why:
    ///     The shared frame writer sends the prefix and body through this.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// write(buffer: Uint8Array): number
    /// ```
    fn write(
        &mut self,
        buffer: &[u8],
    ) -> std::io::Result<usize> {
        // What: `&mut self` lends the stream mutably,
        // and `buffer: &[u8]` borrows the bytes to send read-only.
        // Why: `Write` requires this signature;
        // the frame writer sends its prefix and body through it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // write(buffer: Uint8Array): number
        // ```
        // What: `return write_pipe(...)` hands the shared timed write the handles,
        // the read-only buffer and the `Some(self.deadline)` optional deadline.
        // Why: One shared implementation of timed overlapped writes serves the client and service.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return writePipe(this.handle, this.event, buffer, this.deadline);
        // ```
        return write_pipe(self.handle, self.event, buffer, {
            // What: `Some(...)` sets this write's deadline to the connection's deadline.
            // Why: A service that never reads the request cannot hold the caller.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.deadline
            // ```
            Some(self.deadline)
        });
    }

    /// What:
    ///     `flush` does nothing because every write completes before returning.
    /// Why:
    ///     The pipe has no user-space buffer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// flush(): void {}
    /// ```
    fn flush(&mut self) -> std::io::Result<()> {
        // What: `Ok(())` is the success case of `Result` holding no value,
        // the unit value `()`.
        // Why: There is nothing left to flush after each completed write.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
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
    // What: `[0u8; 4]` is a fixed array of four zero bytes, a stack buffer for the prefix;
    // the type is `[u8; 4]`, a sibling of `Vec<u8>`.
    // Why: The prefix is always four bytes and needs no allocation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let header = new Uint8Array(4);
    // ```
    let mut header: [u8; 4] = [0u8; 4];
    // What: `if let Err(error) = pipe.read_exact(&mut header)` runs the block only when
    // reading the four bytes fails,
    // binding the I/O error to `error`;
    // `&mut header` lends the array to read into.
    // Why: A read failure must become a client error, not a panic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { pipe.readExact(header); } catch (error) { ... }
    // ```
    if let Err(error) = pipe.read_exact(&mut header) {
        // What: `error.kind()` names the `io::ErrorKind`, compared with `TimedOut`.
        // Why: A deadline that passed is reported as `TimedOut` to the caller,
        // not as a general frame failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (error.code === 'timed_out') { ... }
        // ```
        if error.kind() == std::io::ErrorKind::TimedOut {
            // What: `Err(ClientError::TimedOut)` reports the read deadline passing.
            // Why: The caller knows the service did not answer in time.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return Err(ClientError.TimedOut);
            // ```
            return Err(ClientError::TimedOut);
        }
        // What: `error.to_string()` copies the OS error text into an owned `String`,
        // wrapped in `FrameError::Io` and then `ClientError::Frame`.
        // Why: Any other read failure keeps Windows' explanation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Err(ClientError.Frame({ kind: 'io', message: error.toString() }));
        // ```
        return Err(ClientError::Frame(FrameError::Io(error.to_string())));
    }
    // What: `u32::from_be_bytes(header)` reads the four prefix bytes as a big-endian 32-bit
    // number and `as usize` widens it to an index width.
    // Why: `write_frame` writes the length big-endian, and the body size is used as an index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const length = (header[0] << 24) | (header[1] << 16) | (header[2] << 8) | header[3];
    // ```
    let length: usize = u32::from_be_bytes(header) as usize;
    // What: A zero length is refused as an empty frame.
    // Why: No message can be zero bytes long.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (length === 0) return Err(ClientError.Frame({ kind: 'empty' }));
    // ```
    if length == 0 {
        // What: `Err(...)` reports an empty frame.
        // Why: The caller distinguishes an empty frame from bad JSON.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Err(ClientError.Frame({ kind: 'empty' }));
        // ```
        return Err(ClientError::Frame(FrameError::Empty));
    }
    // What: Check the announced length against the shared size limit before allocating.
    // Why: A client cannot make the client process allocate an unbounded body.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (length > MAX_MESSAGE_BYTES) return Err(...);
    // ```
    if length > MAX_MESSAGE_BYTES {
        // What: `Err(...)` reports a frame past the shared size limit.
        // Why: Both ends of the pipe agree on `MAX_MESSAGE_BYTES`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Err(ClientError.Frame({ kind: 'too_large', found: length, limit: MAX_MESSAGE_BYTES }));
        // ```
        return Err(ClientError::Frame(FrameError::TooLarge {
            found: length,
            limit: MAX_MESSAGE_BYTES,
        }));
    }
    // What: `vec![0u8; length]` allocates a growable vector of `length` zero bytes;
    // `mut` marks it writable.
    // Why: `read_exact` needs a full body buffer to fill.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const body = new Uint8Array(length);
    // ```
    let mut body: Vec<u8> = vec![0u8; length];
    // What: Read exactly `length` body bytes into the vector, handling a failure.
    // Why: A truncated body must fail instead of returning partial bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { pipe.readExact(body); } catch (error) { ... }
    // ```
    if let Err(error) = pipe.read_exact(&mut body) {
        // What: Again distinguish a passed deadline from another I/O failure.
        // Why: The body read can time out just as the prefix read did.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (error.code === 'timed_out') { ... }
        // ```
        if error.kind() == std::io::ErrorKind::TimedOut {
            // What: `Err(ClientError::TimedOut)` reports the body read deadline passing.
            // Why: The caller knows the service stopped sending mid-frame.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return Err(ClientError.TimedOut);
            // ```
            return Err(ClientError::TimedOut);
        }
        // What: `Err(...)` wraps the body I/O failure with the OS text.
        // Why: A dropped pipe keeps Windows' explanation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Err(ClientError.Frame({ kind: 'io', message: error.toString() }));
        // ```
        return Err(ClientError::Frame(FrameError::Io(error.to_string())));
    }
    // What: `Ok(body)` wraps the frame body bytes as success.
    // Why: `PipeConnection::call` decodes these reply bytes into a server message next.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return body;
    // ```
    return Ok(body);
}
