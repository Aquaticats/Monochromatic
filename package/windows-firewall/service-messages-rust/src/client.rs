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
///     `windows::Win32::Foundation::{ CloseHandle, HANDLE }` close a native handle and name it.
/// Why:
///     `PipeConnection` owns a pipe handle and an event handle,
///     and `Drop` closes both through `CloseHandle`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A native addon exposes handle objects and closeHandle(handle).
/// type HANDLE = { readonly __handle: unique symbol };
/// ```
use windows::Win32::Foundation::{
    CloseHandle,
    HANDLE,
};
/// What:
///     `windows::Win32::System::Threading::CreateEventW` creates a Win32 event object
///     that an overlapped I/O call can be waited on through.
/// Why:
///     Every overlapped read and write of this client waits on its own event up to the deadline,
///     so `connect_read` and `connect_change` create one event per connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No direct equivalent; a native addon would expose createEvent().
/// const event = createWin32Event(null, false, false, null);
/// ```
use windows::Win32::System::Threading::CreateEventW;

/// What:
///     `crate::client_connect::connect_named_pipe` opens one service pipe inside the time limit
///     and checks that its owner is the system account or administrators.
/// Why:
///     `connect_read` and `connect_change` need a checked pipe handle for the read and changing channels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { connectNamedPipe } from './client_connect';
/// ```
use crate::client_connect::connect_named_pipe;
/// What:
///     `crate::client_pipe::{ TimedClientPipe, read_frame_client }` are the client's timed pipe stream
///     and its frame reader.
/// Why:
///     `PipeConnection::call` writes its request through the timed stream
///     and reads each reply frame through the same stream.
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
///     `crate::frame::{ ... }` are the message names,
///     limits and helpers both ends of a service pipe share.
/// Why:
///     The client opens the two fixed pipe names,
///     checks the same size and time limits and sends and reads frames exactly as the service does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   CHANGE_PIPE_NAME, FrameError, MAX_MESSAGE_BYTES, MESSAGE_TIME_LIMIT_SECONDS,
///   PROTOCOL_VERSION, READ_PIPE_NAME, decodeServerMessage, encodeClientMessage, writeFrame,
/// } from './frame';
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
///     `crate::types::{ ClientMessage, Reply, Request }` are the request envelope,
///     the reply enum and the request variants this client sends.
/// Why:
///     `call` wraps its `Request` in a versioned `ClientMessage`
///     and returns the `Reply` it decoded.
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
        // What: `match self` chooses one arm for the failure variant `self` holds;
        // each arm returns the result of `write!` into `output`.
        // Why: Every client failure gets one plain sentence a person can read.
        // Gotcha: `write!` writes into a `fmt::Formatter`, not to standard output,
        // and returns a `fmt::Result` the function returns directly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (this.kind) {
        //   case 'frame': return this.error.toString();
        //   ...
        // }
        // ```
        match self {
            // What: The shared frame refusal already has its sentence, so print it unchanged.
            // Why: A frame error's own text names the size,
            // version or JSON problem.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // ClientError.Frame(error) => error.toString()
            // ```
            ClientError::Frame(error) => return write!(output, "{error}"),
            // What: `TimedOut` is the deadline passed while reading or writing.
            // Why: The person needs to know the service did not answer in time.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // ClientError.TimedOut => 'the service did not answer within the time limit'
            // ```
            ClientError::TimedOut => {
                return write!(output, "the service did not answer within the time limit");
            }
            // What: `NotRunning` is the pipe name missing.
            // Why: The command tells the person the service is not started.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // ClientError.NotRunning => 'the service is not running'
            // ```
            ClientError::NotRunning => {
                return write!(output, "the service is not running");
            }
            // What: `Busy` is every pipe instance taken until the deadline.
            // Why: The person can retry once another command finishes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // ClientError.Busy => 'the service is busy'
            // ```
            ClientError::Busy => {
                return write!(output, "the service is busy");
            }
            // What: `UntrustedOwner(owner)` carries the owner SID text in `owner`.
            // Why: Naming the owner tells the person which account owns the false pipe.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // ClientError.UntrustedOwner(owner) => `refusing the pipe owned by ${owner}`
            // ```
            ClientError::UntrustedOwner(owner) => {
                return write!(output, "refusing the pipe owned by {owner}");
            }
            // What: `Pipe(message)` carries Windows' own failure text.
            // Why: The operating system's explanation explains a connection failure best.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // ClientError.Pipe(message) => `the service connection failed: ${message}`
            // ```
            ClientError::Pipe(message) => {
                return write!(output, "the service connection failed: {message}");
            }
        }
    }
}

/// What:
///     `impl std::error::Error for ClientError` marks this enum as a standard error;
///     the empty body takes every trait default because `Display` above is the only required method.
/// Why:
///     Callers return `ClientError` through `?` and box it as `dyn Error` in their own error types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every class that extends Error is a standard error.
/// class ClientError extends Error {}
/// ```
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
    // What: Read the current moment as an `Instant` to compare with the deadline.
    // Why: The wait is the time left between this read and the deadline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = performance.now();
    // ```
    let now: Instant = Instant::now();
    // What: `None` is the absent case of `Option`, meaning no wait is left.
    // Why: A passed deadline means a wait would return at once;
    // the caller turns that into a timeout.
    // Gotcha: `Option<T>` is Rust's null-free "maybe a value";
    // TS would use `T | undefined`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (now >= deadline) return undefined;
    // ```
    if now >= deadline {
        return None;
    }
    // What: `saturating_duration_since` subtracts the two instants and clamps a negative
    // difference to zero rather than panicking.
    // Why: A non-negative `Duration` is what the wait calls take.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const left: number = Math.max(0, deadline - now);
    // ```
    let left: Duration = deadline.saturating_duration_since(now);
    // What: `Some(...)` wraps the present case of `Option`.
    // `u32::try_from(...)` narrows the millisecond count from `u128` (the width
    // `as_millis` returns) to the `u32` Win32 waits take,
    // and `.unwrap_or(u32::MAX)` substitutes the largest wait if it does not fit.
    // Why: A very long remaining time is capped to the longest wait Win32 accepts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.min(left, 0xffffffff);
    // ```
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
        // What: `unsafe { ... }` runs Win32 calls the compiler cannot prove safe,
        // and `let _ =` discards each close result.
        // Why: Closing a handle cannot fail in a way this cleanup can act on.
        // Gotcha: The `unsafe` block is required even though the calls are safe here;
        // the comment above names why they are.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // closeHandle(this.handle);
        // closeHandle(this.event);
        // ```
        // SAFETY: both handles are owned by this connection and closed once.
        unsafe {
            // What: Close the Win32 pipe handle and ignore its result.
            // Why: The connection is done and the kernel object must be released.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // closeHandle(this.handle);
            // ```
            let _ = CloseHandle(self.handle);
            // What: Close the Win32 wait event and ignore its result.
            // Why: The event belongs to this connection and must be released with it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // closeHandle(this.event);
            // ```
            let _ = CloseHandle(self.event);
        }
    }
}

/// What:
///     `impl PipeConnection` holds the call operation that sends one request and reads its progress and final replies.
/// Why:
///     `call_read`,
///     `call_change` and `call_change_with_progress` all share this one request-and-reply exchange.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PipeConnection {
///   call(request: Request, onProgress: (found: number) => void, onStillWorking: () => void): Reply
/// }
/// ```
impl PipeConnection {
    /// What:
    ///     `call` sends one request and returns its final reply,
    ///     calling `on_progress` for searching counts and `on_still_working` for a still-working word.
    /// Why:
    ///     One client entry skips every word on the way and waits for the final value with the one time limit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// call(request: Request, onProgress: (found: number) => void, onStillWorking: () => void): Reply
    /// ```
    pub fn call(
        &mut self,
        request: Request,
        mut on_progress: impl FnMut(u32),
        mut on_still_working: impl FnMut(),
    ) -> Result<Reply, ClientError> {
        // What: Build a `ClientMessage` from the current protocol version and this request.
        // Why: Every frame the service accepts has this versioned envelope.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const message: ClientMessage = { version: PROTOCOL_VERSION, request };
        // ```
        let message: ClientMessage = ClientMessage {
            version: PROTOCOL_VERSION,
            request,
        };
        // What: `&message` lends the message to the encoder;
        // `.map_err(ClientError::Frame)` converts a `FrameError` into this call's `ClientError`,
        // and `?` returns that error to the caller early instead of unwrapping.
        // Why: Every failure in this function is reported as `Result`, never as a panic.
        // Gotcha: `?` in a function returning `Result` is like `if (x instanceof Error) return x;
        // throw` — it propagates, not swallows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const body: Uint8Array = encodeClientMessage(message);
        // if (body instanceof Error) throw new ClientError.Frame(body);
        // ```
        let body: Vec<u8> = encode_client_message(&message).map_err(ClientError::Frame)?;
        // What: Check the encoded body's length against `MAX_MESSAGE_BYTES`.
        // Why: `encode_client_message` already checks it,
        // and this repeated check keeps the limit in this call's own code path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (body.length > MAX_MESSAGE_BYTES) throw new ClientError.Frame(...);
        // ```
        if body.len() > MAX_MESSAGE_BYTES {
            // What: `Err(...)` constructs the failure case of `Result`.
            // `FrameError::TooLarge { found, limit }` records both lengths.
            // Why: A body the encoder let through past the limit must still be refused.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return Err(ClientError.Frame({ kind: 'too_large', found: body.length, limit: MAX_MESSAGE_BYTES }));
            // ```
            return Err(ClientError::Frame(FrameError::TooLarge {
                found: body.len(),
                limit: MAX_MESSAGE_BYTES,
            }));
        }
        // What: Set the connection deadline to now plus the client time limit.
        // Why: The write and every reply read share this one bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.deadline = Date.now() + CLIENT_TIME_LIMIT_SECONDS * 1000;
        // ```
        self.deadline = Instant::now() + Duration::from_secs(CLIENT_TIME_LIMIT_SECONDS);
        // What: Wrap the connection's handles in a `TimedClientPipe` carrying the deadline.
        // Why: The frame writer and reader take a `Read + Write` stream,
        // and this struct supplies the timed implementation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let pipe: TimedClientPipe = { handle: this.handle, event: this.event, deadline: this.deadline };
        // ```
        let mut pipe: TimedClientPipe = TimedClientPipe {
            handle: self.handle,
            event: self.event,
            deadline: self.deadline,
        };
        // What: `&mut pipe` lends the stream mutably so the writer can advance it;
        // `.map_err(ClientError::Frame)?` converts and propagates a write failure.
        // Why: The request must reach the service before any reply can be read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writeFrame(pipe, body);
        // ```
        write_frame(&mut pipe, body.as_slice()).map_err(ClientError::Frame)?;
        // What: `loop { ... }` repeats until an arm returns,
        // because a folder search sends `StillSearching` replies before the final one.
        // Why: The caller gets one final `Reply` no matter how many progress frames arrive.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (true) { ... }
        // ```
        loop {
            // What: Give each reply read its own fresh full time limit.
            // Why: A reply that arrives in time shows the service is alive;
            // a slow search must not time out because earlier progress used the budget.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.deadline = Date.now() + CLIENT_TIME_LIMIT_SECONDS * 1000;
            // ```
            self.deadline = Instant::now() + Duration::from_secs(CLIENT_TIME_LIMIT_SECONDS);
            // What: `pipe.deadline` is a field write on the stream.
            // Why: The stream's next read uses this deadline.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // pipe.deadline = this.deadline;
            // ```
            pipe.deadline = self.deadline;
            // What: Read one frame from the timed stream and propagate a client error.
            // Why: The service sends each reply as one length-prefixed frame.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const replyBody: Uint8Array = readFrameClient(pipe);
            // ```
            let reply_body: Vec<u8> = read_frame_client(&mut pipe)?;
            // What: Decode the reply bytes into a `ServerMessage` and convert a frame error.
            // Why: A version or JSON failure in a reply must reach the caller as a client error.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const reply = decodeServerMessage(replyBody);
            // ```
            let reply = decode_server_message(reply_body.as_slice()).map_err(ClientError::Frame)?;
            // What: `match reply.reply` picks the reply variant;
            // `StillSearching { found }` destructures the count,
            // `StillWorking` reports the word on the way,
            // and `other => return Ok(other)` is the catch-all final-reply arm.
            // Why: Progress and still-working frames are reported then skipped;
            // every other reply ends the call.
            // Gotcha: `other` moves the matched value, so it can be returned directly.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // switch (reply.reply.kind) {
            //   case 'still_searching': onProgress(reply.reply.found); break;
            //   case 'still_working': onStillWorking(); break;
            //   default: return reply.reply;
            // }
            // ```
            match reply.reply {
                Reply::StillSearching {
                    found,
                } => {
                    // What: Call the caller's progress callback with the number found so far.
                    // Why: A slow folder search tells the person it is still going.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // onProgress(found);
                    // ```
                    on_progress(found);
                }
                Reply::StillWorking => {
                    // What: Call the caller's still-working callback.
                    // Why: A slow taken request shows one line while the client waits for its real answer.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // onStillWorking();
                    // ```
                    on_still_working();
                }
                // What: `Ok(other)` wraps any final reply as success and returns it.
                // Why: The service has answered the request completely.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return other;
                // ```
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
    // What: `connect_named_pipe(READ_PIPE_NAME)?` opens the read pipe and propagates its error.
    // Why: Read callers talk to the read channel under the current user's ordinary rights.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle: HANDLE = connectNamedPipe(READ_PIPE_NAME);
    // ```
    let handle: HANDLE = connect_named_pipe(READ_PIPE_NAME)?;
    // What: `unsafe { CreateEventW(None, false, false, None) }` creates an auto-reset event
    // that starts unsignalled;
    // `.map_err(|error| return ...)` is a closure that turns a creation error into
    // `ClientError::Pipe` with Windows' message,
    // and `?` returns it from this function.
    // Why: Each overlapped wait needs its own event, and without one the connection cannot read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const event: HANDLE = createEvent(null, false, false, null);
    // if (event instanceof Error) return Err(ClientError.Pipe(event.message));
    // ```
    // SAFETY: creates one auto-reset event for this connection's overlapped waits.
    let event: HANDLE = unsafe { CreateEventW(None, false, false, None) }
        .map_err(|error| return ClientError::Pipe(error.message()))?;
    // What: `Ok(PipeConnection { ... })` wraps the finished connection as the success case.
    // Why: The handles and the initial deadline are the whole state a connection needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Ok(new PipeConnection(handle, event, Date.now()));
    // ```
    return Ok(PipeConnection {
        handle,
        event,
        // What: Start with the current moment; `call` replaces it on each exchange.
        // Why: No exchange is in progress yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // deadline: Date.now()
        // ```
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
    // What: Open the changing pipe and propagate its error.
    // Why: Changing answers needs the administrator-only channel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handle: HANDLE = connectNamedPipe(CHANGE_PIPE_NAME);
    // ```
    let handle: HANDLE = connect_named_pipe(CHANGE_PIPE_NAME)?;
    // What: Create the auto-reset wait event;
    // `.map_err(|error| return ...)` turns a failure into `ClientError::Pipe`
    // carrying `message_error(&error)`;
    // `&error` borrows the error only for that call.
    // Why: The changing channel's reads need a wait event as the read channel's do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const event: HANDLE = createEvent(null, false, false, null);
    // if (event instanceof Error) return Err(ClientError.Pipe(messageError(event)));
    // ```
    // SAFETY: creates one auto-reset event for this connection's overlapped waits.
    let event: HANDLE = unsafe { CreateEventW(None, false, false, None) }
        .map_err(|error| return ClientError::Pipe(message_error(&error)))?;
    // What: Wrap the handles and an initial deadline as the connection.
    // Why: The caller can use the connection directly after this returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Ok(new PipeConnection(handle, event, Date.now()));
    // ```
    return Ok(PipeConnection {
        handle,
        event,
        // What: No deadline applies before the first request.
        // Why: `call` sets a real deadline before every exchange.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // deadline: Date.now()
        // ```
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
    // What: `error.message()` asks the `windows` error for its plain sentence,
    // and the `return` hands that owned `String` to the caller.
    // Why: Event creation failure keeps Windows' own explanation for the person.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return error.message;
    // ```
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
    return call_read_with_still_working(request, || {});
}

/// What:
///     `call_read_with_still_working` sends one read request and reports each still-working word.
/// Why:
///     A command shows the word once while it keeps waiting for the read request's real answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function callReadWithStillWorking(request: Request, onStillWorking: () => void): Reply
/// ```
pub fn call_read_with_still_working(
    request: Request,
    on_still_working: impl FnMut(),
) -> Result<Reply, ClientError> {
    // What: Connect to the read pipe and propagate the failure if it cannot.
    // Why: `call` needs a live connection with a wait event.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let connection: PipeConnection = connectRead();
    // ```
    let mut connection: PipeConnection = connect_read()?;
    // What: `|_found| {}` is a closure that ignores its argument and does nothing.
    // Why: A caller of `call_read` needs no searching progress,
    // only the final reply.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return connection.call(request, () => {}, onStillWorking);
    // ```
    return connection.call(request, |_found| {}, on_still_working);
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
    // What: Connect to the changing pipe and propagate the failure.
    // Why: Changing a rule needs the administrator-only pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let connection: PipeConnection = connectChange();
    // ```
    let mut connection: PipeConnection = connect_change()?;
    // What: Pass no-op progress closures and return the call's result.
    // Why: A changing caller that wants no progress needs only the final reply.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return connection.call(request, () => {}, () => {});
    // ```
    return connection.call(request, |_found| {}, || {});
}

/// What:
///     `call_change_with_progress` sends one changing request and reports searching progress
///     and still-working words.
/// Why:
///     A slow folder search tells the person it is still going,
///     and a taken change stays visibly worked on until its real answer arrives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function callChangeWithProgress(request: Request, onProgress: (found: number) => void,
///   onStillWorking: () => void): Reply
/// ```
pub fn call_change_with_progress(
    request: Request,
    on_progress: impl FnMut(u32),
    on_still_working: impl FnMut(),
) -> Result<Reply, ClientError> {
    // What: Connect to the changing pipe and propagate a connect failure.
    // Why: The changing request needs the administrator-only channel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let connection: PipeConnection = connectChange();
    // ```
    let mut connection: PipeConnection = connect_change()?;
    // What: Hand the caller's callbacks to `call` and return its result.
    // Why: A slow search and a still-working word both reach their caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return connection.call(request, onProgress, onStillWorking);
    // ```
    return connection.call(request, on_progress, on_still_working);
}

/// What:
///     `mod tests` declares the sidecar Windows test module `client_tests.rs`,
///     which checks a real pipe's owner and the fast missing-pipe refusal.
/// Why:
///     Opening real Windows pipes and reading their owner SIDs only runs on Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `client_tests.rs` beside `client.rs`.
/// ```
#[cfg(all(test, windows))]
#[path = "client_tests.rs"]
mod tests;
