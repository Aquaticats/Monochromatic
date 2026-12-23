//! What:
//!     The Windows client side of the two service pipes:
//!     connect with one identification-only token,
//!     check that the pipe's owner is the system account or administrators,
//!     send one request and read its replies inside the time limit.
//! Why:
//!     Every wfwc program must use the same safe connection and time limits,
//!     and a false server must not be able to act as the caller.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function callRead(request: Request, onProgress?: (found: number) => void): Reply
//! export function callChange(request: Request, onProgress?: (found: number) => void): Reply
//! ```

/// What:
///     `std::fmt::{ Display, Formatter }` write one plain client failure sentence.
/// Why:
///     Commands show why talking to the service failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a class extends Error overrides toString().
/// ```
use std::fmt::{
    Display,
    Formatter,
};
/// What:
///     `std::time::{ Duration, Instant }` bound connecting,
///     sending and reading.
/// Why:
///     The client never waits past the protocol time limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() deadlines in milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///     `windows::Win32::Foundation::{ CloseHandle, ERROR_IO_PENDING, ERROR_PIPE_BUSY, HANDLE, HLOCAL, LocalFree, WAIT_OBJECT_0 }`
///     are the native handle,
///     error and wait values the client uses.
/// Why:
///     Connecting and each timed read or write check these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle and wait helpers.
/// ```
use windows::Win32::Foundation::{
    CloseHandle,
    HANDLE,
};
/// What:
///     `windows::Win32::System::Threading::CreateEventW` creates the connection wait event.
/// Why:
///     Every overlapped read and write waits on its own event up to the deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 event creation.
/// ```
use windows::Win32::System::Threading::CreateEventW;

/// What:
///     `crate::types::{ ClientMessage, Reply, Request }` are the message values the client sends and reads.
/// Why:
///     The client builder and reply type come from the shared message crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ClientMessage, Reply, Request } from './types';
/// ```
/// What:
///     `crate::client_pipe::{ TimedClientPipe, read_frame_client }` perform timed reads and frame reads.
/// Why:
///     The connection code reads replies through the timed stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TimedClientPipe, readFrameClient } from './client_pipe';
/// ```
/// What:
///     `crate::client_connect::connect_named_pipe` opens a pipe and checks its owner.
/// Why:
///     The connection helpers live in a sibling file under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { connectNamedPipe } from './client_connect';
/// ```
use crate::client_connect::connect_named_pipe;
/// What:
///     `crate::client_pipe::{ TimedClientPipe, read_frame_client }` perform timed reads and frame reads.
/// Why:
///     The connection code reads replies through the timed stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TimedClientPipe, readFrameClient } from './client_pipe';
/// ```
use crate::client_pipe::{
    TimedClientPipe,
    read_frame_client,
};
/// What:
///     `crate::frame::{ CHANGE_PIPE_NAME, FrameError, MAX_MESSAGE_BYTES, MESSAGE_TIME_LIMIT_SECONDS, PROTOCOL_VERSION, READ_PIPE_NAME, decode_server_message, encode_client_message, write_frame }`
///     are the shared framing values and helpers.
/// Why:
///     The client speaks the same versioned framing as the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from './frame';
/// ```
use crate::frame::{
    CHANGE_PIPE_NAME,
    FrameError,
    MAX_MESSAGE_BYTES,
    MESSAGE_TIME_LIMIT_SECONDS,
    PROTOCOL_VERSION,
    READ_PIPE_NAME,
    decode_server_message,
    encode_client_message,
    write_frame,
};
/// What:
///     `crate::types::{ ClientMessage, Reply, Request }` are the message values the client sends and reads.
/// Why:
///     The client builder and reply type come from the shared message crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ClientMessage, Reply, Request } from './types';
/// ```
use crate::types::{
    ClientMessage,
    Reply,
    Request,
};

/// What:
///     `CLIENT_TIME_LIMIT_SECONDS` bounds connecting,
///     sending and each reply read.
/// Why:
///     The protocol's time limit is ten seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLIENT_TIME_LIMIT_SECONDS = 10;
/// ```
pub(crate) const CLIENT_TIME_LIMIT_SECONDS: u64 = MESSAGE_TIME_LIMIT_SECONDS;
/// What:
///     `TRUSTED_PIPE_SIDS` are the SIDs allowed to own a service pipe.
/// Why:
///     Only the system account and administrators may run the service pipe server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRUSTED_PIPE_SIDS = ["S-1-5-18", "S-1-5-32-544"];
/// ```
pub(crate) const TRUSTED_PIPE_SIDS: [&str; 2] = ["S-1-5-18", "S-1-5-32-544"];

/// What:
///     `ClientError` is every way a client call fails before a final reply arrives.
/// Why:
///     Commands show a plain sentence for each failure without panicking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClientError = { kind: 'frame'; error: FrameError } | { kind: 'timed_out' } | { kind: 'untrusted_owner' } | { kind: 'pipe'; message: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ClientError {
    /// A message frame or body was refused.
    Frame(
        /// The shared frame refusal.
        FrameError,
    ),
    /// Connecting,
    /// sending or reading passed the time limit.
    TimedOut,
    /// The service pipe does not exist:
    /// the service is not running.
    NotRunning,
    /// Every service pipe instance stayed busy until the time limit.
    Busy,
    /// The pipe's owner is not the system account or administrators.
    UntrustedOwner(
        /// The owner SID text when one could be read.
        String,
    ),
    /// The pipe connection failed.
    Pipe(
        /// The operating system's text.
        String,
    ),
}

/// What:
///     `impl Display for ClientError` writes one plain failure sentence.
/// Why:
///     Callers show the sentence directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// toString(): string
/// ```
impl Display for ClientError {
    /// What:
    ///     `fmt` writes the sentence for one client failure.
    /// Why:
    ///     Each failure names what went wrong.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fmt(f: Formatter): Result
    /// ```
    fn fmt(
        &self,
        output: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        match self {
            ClientError::Frame(error) => return write!(output, "{error}"),
            ClientError::TimedOut => {
                return write!(output, "the service did not answer within the time limit");
            }
            ClientError::NotRunning => {
                return write!(output, "the service is not running");
            }
            ClientError::Busy => {
                return write!(output, "the service is busy");
            }
            ClientError::UntrustedOwner(owner) => {
                return write!(output, "refusing the pipe owned by {owner}");
            }
            ClientError::Pipe(message) => {
                return write!(output, "the service connection failed: {message}");
            }
        }
    }
}

/// Marks `ClientError` as a standard error so callers return it through `?`.
impl std::error::Error for ClientError {}

/// What:
///     `remaining_millis` turns a deadline into a whole millisecond wait.
/// Why:
///     Win32 wait calls take a millisecond count bounded by the deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remainingMillis(deadline: number): number
/// ```
pub(crate) fn remaining_millis(deadline: Instant) -> Option<u32> {
    let now: Instant = Instant::now();
    if now >= deadline {
        return None;
    }
    let left: Duration = deadline.saturating_duration_since(now);
    return Some(u32::try_from(left.as_millis()).unwrap_or(u32::MAX));
}

/// What:
///     `PipeConnection` owns one connected service pipe and its wait event.
/// Why:
///     A client keeps its connection for one request and frees both handles on drop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PipeConnection { constructor(handle: HANDLE, event: HANDLE) }
/// ```
pub struct PipeConnection {
    /// The connected pipe handle.
    handle: HANDLE,
    /// The event used for overlapped waits.
    event: HANDLE,
    /// The deadline for the current frame exchange.
    deadline: Instant,
}

/// What:
///     `impl Drop for PipeConnection` closes the connection and event once.
/// Why:
///     Every call releases its native handles on success and failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// close(): void { CloseHandle(this.handle); CloseHandle(this.event); }
/// ```
impl Drop for PipeConnection {
    /// What:
    ///     `drop` closes both owned handles.
    /// Why:
    ///     A command makes many calls without leaking handles.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// drop(): void
    /// ```
    fn drop(&mut self) {
        // SAFETY: both handles are owned by this connection and closed once.
        unsafe {
            let _ = CloseHandle(self.handle);
            let _ = CloseHandle(self.event);
        }
    }
}

/// The request,
/// progress and reply operations of `PipeConnection`.
impl PipeConnection {
    /// What:
    ///     `call` sends one request and returns its final reply,
    ///     calling `on_progress` for searching counts.
    /// Why:
    ///     One client entry handles progress frames and the final value with the one time limit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// call(request: Request, onProgress: (found: number) => void): Reply
    /// ```
    pub fn call(
        &mut self,
        request: Request,
        mut on_progress: impl FnMut(u32),
    ) -> Result<Reply, ClientError> {
        let message: ClientMessage = ClientMessage {
            version: PROTOCOL_VERSION,
            request,
        };
        let body: Vec<u8> = encode_client_message(&message).map_err(ClientError::Frame)?;
        if body.len() > MAX_MESSAGE_BYTES {
            return Err(ClientError::Frame(FrameError::TooLarge {
                found: body.len(),
                limit: MAX_MESSAGE_BYTES,
            }));
        }
        self.deadline = Instant::now() + Duration::from_secs(CLIENT_TIME_LIMIT_SECONDS);
        let mut pipe: TimedClientPipe = TimedClientPipe {
            handle: self.handle,
            event: self.event,
            deadline: self.deadline,
        };
        write_frame(&mut pipe, body.as_slice()).map_err(ClientError::Frame)?;
        loop {
            self.deadline = Instant::now() + Duration::from_secs(CLIENT_TIME_LIMIT_SECONDS);
            pipe.deadline = self.deadline;
            let reply_body: Vec<u8> = read_frame_client(&mut pipe)?;
            let reply = decode_server_message(reply_body.as_slice()).map_err(ClientError::Frame)?;
            match reply.reply {
                Reply::StillSearching {
                    found,
                } => {
                    on_progress(found);
                }
                other => return Ok(other),
            }
        }
    }
}

/// What:
///     `connect_read` connects to the read channel and checks its owner.
/// Why:
///     Programs that only read the service state use this one entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectRead(): PipeConnection
/// ```
pub fn connect_read() -> Result<PipeConnection, ClientError> {
    let handle: HANDLE = connect_named_pipe(READ_PIPE_NAME)?;
    // SAFETY: creates one auto-reset event for this connection's overlapped waits.
    let event: HANDLE = unsafe { CreateEventW(None, false, false, None) }
        .map_err(|error| return ClientError::Pipe(error.message()))?;
    return Ok(PipeConnection {
        handle,
        event,
        deadline: Instant::now(),
    });
}

/// What:
///     `connect_change` connects to the changing channel and checks its owner.
/// Why:
///     Programs that change answers use the administrator-only channel through this entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectChange(): PipeConnection
/// ```
pub fn connect_change() -> Result<PipeConnection, ClientError> {
    let handle: HANDLE = connect_named_pipe(CHANGE_PIPE_NAME)?;
    // SAFETY: creates one auto-reset event for this connection's overlapped waits.
    let event: HANDLE = unsafe { CreateEventW(None, false, false, None) }
        .map_err(|error| return ClientError::Pipe(message_error(&error)))?;
    return Ok(PipeConnection {
        handle,
        event,
        deadline: Instant::now(),
    });
}

/// What:
///     `message_error` returns one Windows error's plain message text.
/// Why:
///     Event creation failure keeps Windows' own explanation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function messageError(error: unknown): string
/// ```
fn message_error(error: &windows::core::Error) -> String {
    return error.message();
}

/// What:
///     `call_read` sends one read-channel request and returns its final reply.
/// Why:
///     Read-only callers need no explicit connection handling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function callRead(request: Request): Reply
/// ```
pub fn call_read(request: Request) -> Result<Reply, ClientError> {
    let mut connection: PipeConnection = connect_read()?;
    return connection.call(request, |_found| {});
}

/// What:
///     `call_change` sends one changing-channel request and returns its final reply.
/// Why:
///     Changing callers need no explicit connection handling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function callChange(request: Request): Reply
/// ```
pub fn call_change(request: Request) -> Result<Reply, ClientError> {
    let mut connection: PipeConnection = connect_change()?;
    return connection.call(request, |_found| {});
}

/// What:
///     `call_change_with_progress` sends one changing request and reports searching progress.
/// Why:
///     A slow folder search tells the person it is still going with the number found so far.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function callChangeWithProgress(request: Request, onProgress: (found: number) => void): Reply
/// ```
pub fn call_change_with_progress(
    request: Request,
    on_progress: impl FnMut(u32),
) -> Result<Reply, ClientError> {
    let mut connection: PipeConnection = connect_change()?;
    return connection.call(request, on_progress);
}

/// What:
///     `mod tests` declares the sidecar Windows client tests.
/// Why:
///     The owner check and time limit is tested on Windows against a real pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `client_tests.rs` beside `client.rs`.
/// ```
#[cfg(all(test, windows))]
#[path = "client_tests.rs"]
mod tests;
