//! What:
//!     The timed overlapped byte stream and frame reading of the Windows service client.
//! Why:
//!     The client connection code stays in a sibling file under the repository line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class TimedClientPipe implements Readable, Writable { constructor(handle, event, deadline) }
//! ```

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
///     `crate::client::{ CLIENT_TIME_LIMIT_SECONDS, ClientError, remaining_millis }` are the time limit and helper.
/// Why:
///     The timed stream and connection share the one client time limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CLIENT_TIME_LIMIT_SECONDS, ClientError, remainingMillis } from './client';
/// ```
use crate::client::{
    ClientError,
    remaining_millis,
};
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
///     `windows::Win32::Foundation::HANDLE` is the native pipe and event handle.
/// Why:
///     Overlapped reads and writes take these handles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle type.
/// ```
use windows::Win32::Foundation::{
    HANDLE,
    WAIT_OBJECT_0,
};
/// What:
///     `windows::Win32::Storage::FileSystem::{ ReadFile, WriteFile }` move bytes on the pipe.
/// Why:
///     The timed stream reads and writes through these calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 pipe I/O calls.
/// ```
use windows::Win32::Storage::FileSystem::{
    ReadFile,
    WriteFile,
};
/// What:
///     `windows::Win32::System::IO::{ CancelIoEx, GetOverlappedResult, OVERLAPPED }` carry timed I/O.
/// Why:
///     A stalled read or write is cancelled at the deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 overlapped I/O calls.
/// ```
use windows::Win32::System::IO::{
    CancelIoEx,
    GetOverlappedResult,
    OVERLAPPED,
};
/// What:
///     `windows::Win32::System::Threading::{ ResetEvent, WaitForSingleObject }` wait on the overlapped event.
/// Why:
///     Each operation waits up to the remaining deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 event wait calls.
/// ```
use windows::Win32::System::Threading::{
    ResetEvent,
    WaitForSingleObject,
};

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
/// read(buffer: Uint8Array): number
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
        if buffer.is_empty() {
            return Ok(0);
        }
        let Some(wait_ms) = remaining_millis(self.deadline) else {
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "timed out",
            ));
        };
        // SAFETY: the event is a live auto-reset event owned by the connection.
        let _ = unsafe { ResetEvent(self.event) };
        let mut overlapped: OVERLAPPED = OVERLAPPED {
            hEvent: self.event,
            ..OVERLAPPED::default()
        };
        // SAFETY: the handle is open and the slice and overlapped outlive the call.
        let started = unsafe { ReadFile(self.handle, Some(buffer), None, Some(&mut overlapped)) };
        let pending: bool = match &started {
            Ok(()) => false,
            Err(error) => error.code().0 == 0x8007_03e5u32 as i32,
        };
        if !pending && started.is_err() {
            return Err(std::io::Error::other("the service connection failed"));
        }
        if pending {
            // SAFETY: the event is live and the overlapped read belongs to this handle.
            let waited = unsafe { WaitForSingleObject(self.event, wait_ms) };
            if waited != WAIT_OBJECT_0 {
                // SAFETY: cancel this handle's outstanding overlapped operation.
                let _ = unsafe { CancelIoEx(self.handle, Some(&raw const overlapped)) };
                let mut cancelled_bytes: u32 = 0;
                // SAFETY: waits until Windows really finished writing before the stack buffer leaves.
                let _ = unsafe {
                    GetOverlappedResult(
                        self.handle,
                        &raw const overlapped,
                        &mut cancelled_bytes,
                        true,
                    )
                };
                return Err(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    "timed out",
                ));
            }
        }
        let mut taken: u32 = 0;
        // SAFETY: the overlapped operation completed and the count is written here.
        if let Err(error) =
            unsafe { GetOverlappedResult(self.handle, &raw const overlapped, &mut taken, false) }
        {
            return Err(std::io::Error::other(error.message()));
        }
        if taken == 0 {
            return Err(std::io::Error::from(std::io::ErrorKind::UnexpectedEof));
        }
        return Ok(taken as usize);
    }
}
/// What:
///     `impl Write for TimedClientPipe` waits overlapped for one write up to the deadline.
/// Why:
///     A service that never reads the request cannot hold the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write(buffer: Uint8Array): number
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
        let Some(wait_ms) = remaining_millis(self.deadline) else {
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "timed out",
            ));
        };
        // SAFETY: the event is a live auto-reset event owned by the connection.
        let _ = unsafe { ResetEvent(self.event) };
        let mut overlapped: OVERLAPPED = OVERLAPPED {
            hEvent: self.event,
            ..OVERLAPPED::default()
        };
        // SAFETY: the handle is open and the slice and overlapped outlive the call.
        let started = unsafe { WriteFile(self.handle, Some(buffer), None, Some(&mut overlapped)) };
        let pending: bool = match &started {
            Ok(()) => false,
            Err(error) => error.code().0 == 0x8007_03e5u32 as i32,
        };
        if !pending && started.is_err() {
            return Err(std::io::Error::other("the service connection failed"));
        }
        if pending {
            // SAFETY: the event is live and the overlapped write belongs to this handle.
            let waited = unsafe { WaitForSingleObject(self.event, wait_ms) };
            if waited != WAIT_OBJECT_0 {
                // SAFETY: cancel this handle's outstanding overlapped operation.
                let _ = unsafe { CancelIoEx(self.handle, Some(&raw const overlapped)) };
                let mut cancelled_bytes: u32 = 0;
                // SAFETY: waits until Windows really finished writing before the stack buffer leaves.
                let _ = unsafe {
                    GetOverlappedResult(
                        self.handle,
                        &raw const overlapped,
                        &mut cancelled_bytes,
                        true,
                    )
                };
                return Err(std::io::Error::new(
                    std::io::ErrorKind::TimedOut,
                    "timed out",
                ));
            }
        }
        let mut written: u32 = 0;
        // SAFETY: the overlapped operation completed and the count is written here.
        if let Err(error) =
            unsafe { GetOverlappedResult(self.handle, &raw const overlapped, &mut written, false) }
        {
            return Err(std::io::Error::other(error.message()));
        }
        return Ok(written as usize);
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
            return Err(ClientError::TimedOut);
        }
        return Err(ClientError::Frame(FrameError::Io(error.to_string())));
    }
    let length: usize = u32::from_be_bytes(header) as usize;
    if length == 0 {
        return Err(ClientError::Frame(FrameError::Empty));
    }
    if length > MAX_MESSAGE_BYTES {
        return Err(ClientError::Frame(FrameError::TooLarge {
            found: length,
            limit: MAX_MESSAGE_BYTES,
        }));
    }
    let mut body: Vec<u8> = vec![0u8; length];
    if let Err(error) = pipe.read_exact(&mut body) {
        if error.kind() == std::io::ErrorKind::TimedOut {
            return Err(ClientError::TimedOut);
        }
        return Err(ClientError::Frame(FrameError::Io(error.to_string())));
    }
    return Ok(body);
}
