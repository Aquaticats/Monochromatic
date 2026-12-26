//! The overlapped Win32 pipe operations every Windows file shares.
//!
//! Each operation is given a deadline and,
//! on the owner's side,
//! a stop event,
//! so a stalled peer or a quitting owner never holds a thread past its bound.

/// Imports the deadline type.
/// What:
///     `Instant` is a monotonic point in time,
///     the sibling of `SystemTime` that cannot jump with the clock.
/// Why:
///     Every pipe read,
/// write and connect is bounded by one such point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // performance.now() milliseconds.
/// ```
use std::time::Instant;
/// Imports the result of waiting for one or more Win32 handles.
/// What:
///     `WAIT_EVENT` is the integer a wait call answers with,
///     and the constants below name the values this module reads.
/// Why:
///     Reads and writes check whether the pipe event,
/// the stop event or a timeout ended the wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAIT_OBJECT_0 = 0;
/// const WAIT_TIMEOUT = 258;
/// ```
use windows::Win32::Foundation::{
    CloseHandle,
    HANDLE,
    WAIT_EVENT,
    WAIT_OBJECT_0,
    WAIT_TIMEOUT,
};
/// Imports the Win32 file read and write calls.
/// What:
///     `ReadFile` reads pipe bytes;
///     `WriteFile` writes pipe bytes.
/// Why:
///     The pipe's overlapped reads and writes go through these two calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 file I/O calls.
/// ```
use windows::Win32::Storage::FileSystem::{
    ReadFile,
    WriteFile,
};
/// Imports the Win32 overlapped I/O control block and its completion calls.
/// What:
///     `OVERLAPPED` carries one pending operation's event and offsets;
///     `CancelIoEx` cancels a pending operation on a handle;
///     `GetOverlappedResult` waits for its final byte count.
/// Why:
///     A bounded operation must cancel and wait for Windows to release its buffer before returning.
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
/// Imports the Win32 event and wait calls.
/// What:
///     `CreateEventW` makes an event a pending overlapped operation signals;
///     `ResetEvent` clears it before a new operation;
///     `WaitForMultipleObjects` waits for the first of one or two handles.
/// Why:
///     Every operation needs its event and a wait that can also observe the owner's stop event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 event and wait calls.
/// ```
use windows::Win32::System::Threading::{
    CreateEventW,
    ResetEvent,
    WaitForMultipleObjects,
};

/// What:
///     `ERROR_IO_PENDING` is the Win32 code of an overlapped call that started but has not finished.
/// Why:
///     A read,
///     write or connect returning this code is pending on its event rather than failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ERROR_IO_PENDING = 997;
/// ```
pub(crate) const ERROR_IO_PENDING: u32 = 997;

/// What:
///     `win32_code` extracts the low 16-bit Win32 error number from a `windows` crate error.
/// Why:
///     Windows error codes arrive wrapped in an HRESULT,
///     and comparisons need the plain number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function win32Code(error: Error): number { return (error.hresult as number) & 0xffff; }
/// ```
pub(crate) fn win32_code(error: &windows::core::Error) -> u32 {
    // What:     `error.code().0` is the signed 32-bit HRESULT; masking keeps the low 16 bits.
    // Why:      `ERROR_IO_PENDING` and the pipe codes are supplied as plain Win32 numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (error.code as number) & 0xffff;
    // ```
    return (error.code().0 as u32) & 0xFFFF;
}

/// What:
///     `OwnedHandle` closes one Win32 handle automatically when it goes out of scope.
///     It is a wrapper around the raw pointer because Rust cannot tell an owned handle from a borrowed one.
/// Why:
///     Pipe and token handles must be closed on every success and failure path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class OwnedHandle { constructor(private handle: number) {} close() { closeHandle(this.handle); } }
/// ```
pub(crate) struct OwnedHandle {
    /// The handle value as an integer so this owner may cross threads like the closures that own it.
    raw: usize,
}

/// Methods of `OwnedHandle`.
impl OwnedHandle {
    /// What:
    ///     `new` wraps `raw` as the handle this value now owns.
    /// Why:
    ///     A Win32 call just returned a handle or wrote one into a slot.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(raw: number): OwnedHandle { return new OwnedHandle(raw); }
    /// ```
    pub(crate) fn new(raw: HANDLE) -> OwnedHandle {
        // What:     Returns the wrapper holding the raw handle.
        // Why:      Its drop closes the handle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new OwnedHandle(raw);
        // ```
        return OwnedHandle {
            raw: raw.0 as usize,
        };
    }

    /// What:
    ///     `raw` lends the wrapped handle to a Win32 call.
    /// Why:
    ///     Win32 functions take `HANDLE` by value while this wrapper still owns it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get value(): number { return this.raw; }
    /// ```
    pub(crate) fn raw(&self) -> HANDLE {
        // What:     `HANDLE` is `Copy`, so this returns a copy of the pointer.
        // Why:      The caller reads the handle without taking ownership.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.raw;
        // ```
        return HANDLE(self.raw as _);
    }
}

/// What:
///     `Drop for OwnedHandle` closes the handle through `CloseHandle`.
/// Why:
///     Closing a named pipe tells Windows the pipe can go and releases the kernel object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A finalizer or explicit close in a finally block.
/// ```
impl Drop for OwnedHandle {
    /// What:
    ///     `drop` closes the wrapped handle once.
    /// Why:
    ///     Leaking a pipe or token handle would keep the name or kernel object alive.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// close(): void { closeHandle(this.raw); }
    /// ```
    fn drop(&mut self) {
        // What:     `CloseHandle(self.raw)` releases the Win32 object; `let _` discards a cleanup failure.
        // Why:      Drop cannot report an error, and the handle must be closed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // closeHandle(this.raw);
        // ```
        // SAFETY: this wrapper owns the handle and closes it once.
        let _ = unsafe { CloseHandle(HANDLE(self.raw as _)) };
    }
}

/// What:
///     `OwnedEvent` owns one Win32 auto-reset event and closes it on drop.
/// Why:
///     Each overlapped pipe handle waits on one event created for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class OwnedEvent { constructor(private handle: number) {} }
/// ```
pub(crate) struct OwnedEvent {
    /// The event handle value as an integer so the holder and server thread may cross threads.
    raw: usize,
}

/// Methods of `OwnedEvent`.
impl OwnedEvent {
    /// What:
    ///     `raw` lends the event handle to a wait or overlapped call.
    /// Why:
    ///     Win32 calls take the handle by value while this value still owns it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get value(): number { return this.raw; }
    /// ```
    pub(crate) fn raw(&self) -> HANDLE {
        // What:     Returns a copy of the handle pointer.
        // Why:      The call uses it without owning it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.raw;
        // ```
        return HANDLE(self.raw as _);
    }
}

/// What:
///     `Drop for OwnedEvent` closes the event handle.
/// Why:
///     An event left open leaks a kernel handle for the life of the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A finalizer or explicit close.
/// ```
impl Drop for OwnedEvent {
    /// What:
    ///     `drop` closes the event once.
    /// Why:
    ///     Every handle this module creates must be released.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// close(): void { closeHandle(this.raw); }
    /// ```
    fn drop(&mut self) {
        // What:     `CloseHandle(self.raw)` releases the event; a failure cannot be acted on here.
        // Why:      Drop must close the event exactly once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // closeHandle(this.raw);
        // ```
        // SAFETY: this wrapper owns the event and closes it once.
        let _ = unsafe { CloseHandle(HANDLE(self.raw as _)) };
    }
}

/// What:
///     `create_event` creates one auto-reset event,
///     initially unsignalled.
/// Why:
///     Overlapped pipe operations and the owner's stop request both signal an event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createEvent(): OwnedEvent
/// ```
pub(crate) fn create_event() -> Result<OwnedEvent, String> {
    // What:     `CreateEventW(None, false, false, None)` creates an unnamed auto-reset event.
    // Why:      One event is enough for one pipe handle's overlapped calls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const created = createWin32Event(null, false, false, null);
    // ```
    // SAFETY: the call creates a new event with no external pointer preconditions.
    let created = unsafe { CreateEventW(None, false, false, None) };
    // What:     `match created` turns the Win32 result into an owned event or a message.
    // Why:      Failure leaves no event to wait on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (created instanceof Error) throw created; else return new OwnedEvent(created);
    // ```
    return match created {
        Ok(raw) => Ok(OwnedEvent {
            raw: raw.0 as usize,
        }),
        Err(error) => Err(format!("cannot create the pipe wait event: {error}")),
    };
}

/// What:
///     `create_stop_event` creates one manual-reset event,
///     initially unsignalled,
///     that stays signalled once the owner asks its server thread to stop.
/// Why:
///     The server loop checks the stop event repeatedly and an auto-reset event would lose the signal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createStopEvent(): OwnedEvent
/// ```
pub(crate) fn create_stop_event() -> Result<OwnedEvent, String> {
    // What:     `CreateEventW(None, true, false, None)` creates an unnamed manual-reset event.
    // Why:      Every check and wait must keep seeing that the owner quit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const created = createWin32Event(null, true, false, null);
    // ```
    // SAFETY: the call creates a new event with no external pointer preconditions.
    let created = unsafe { CreateEventW(None, true, false, None) };
    // What:     Turns the Win32 result into an owned manual-reset event or a message.
    // Why:      Without the event the server cannot be asked to stop promptly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (created instanceof Error) throw created; else return new OwnedEvent(created);
    // ```
    return match created {
        Ok(raw) => Ok(OwnedEvent {
            raw: raw.0 as usize,
        }),
        Err(error) => Err(format!("cannot create the pipe stop event: {error}")),
    };
}

/// What:
///     `remaining_millis` returns the whole milliseconds left until `deadline`,
///     or nothing once it has passed.
/// Why:
///     Win32 waits take a bounded `u32` millisecond count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remainingMillis(deadline: number): number | undefined {
///   const left = deadline - performance.now();
///   return left <= 0 ? undefined : Math.min(Math.floor(left), 0xffffffff);
/// }
/// ```
pub(crate) fn remaining_millis(deadline: Instant) -> Option<u32> {
    // What:     `now` reads the monotonic clock at this moment.
    // Why:      The wait is the distance from now to the deadline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = performance.now();
    // ```
    let now: Instant = Instant::now();
    // What:     `if now >= deadline` checks whether the deadline has already passed.
    // Why:      A passed deadline is no wait at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (now >= deadline) return undefined;
    // ```
    if now >= deadline {
        // What:     `None` reports no time left.
        // Why:      The caller treats it as a timeout before starting the call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What:     `left` is the nonnegative time remaining.
    // Why:      `saturating_duration_since` never underflows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const left = deadline - now;
    // ```
    let left: std::time::Duration = deadline.saturating_duration_since(now);
    // What:     `u32::try_from(left.as_millis()).unwrap_or(u32::MAX)` narrows and caps the wait.
    // Why:      Win32 takes a 32-bit millisecond count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.min(left, 0xffffffff);
    // ```
    return Some(u32::try_from(left.as_millis()).unwrap_or(u32::MAX));
}

/// What:
///     `PipeFailure` says why one bounded pipe operation ended without completing.
/// Why:
///     The server and the client treat timeouts,
///     closures and real failures differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PipeFailure = { kind: 'timedOut' } | { kind: 'stopped' } | { kind: 'closed' } | { kind: 'failed'; reason: string };
/// ```
#[derive(Debug)]
pub(crate) enum PipeFailure {
    /// The deadline passed before the operation completed.
    TimedOut,
    /// The owner asked its server thread to stop.
    Stopped,
    /// The other side closed the pipe.
    Closed,
    /// Windows or the protocol refused the operation,
    /// with the message saying why.
    Failed(
        /// The diagnostic sentence explaining the failure.
        String,
    ),
}

/// What:
///     `Display for PipeFailure` writes one short human-readable reason for a log line.
/// Why:
///     The tracing lines name why a hand-over or a client request ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function failureText(failure: PipeFailure): string { ... }
/// ```
impl std::fmt::Display for PipeFailure {
    /// What:
    ///     `fmt` writes the failure's own words.
    /// Why:
    ///     Tracing's `%failure` prints it without a debug wrapper.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// toString(): string { ... }
    /// ```
    fn fmt(
        &self,
        formatter: &mut std::fmt::Formatter<'_>,
    ) -> std::fmt::Result {
        // What:     `match self` chooses the message for each failure kind.
        // Why:      Each kind has a distinct diagnostic sentence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (this.kind) { ... }
        // ```
        return match self {
            PipeFailure::TimedOut => formatter.write_str("the pipe operation timed out"),
            PipeFailure::Stopped => formatter.write_str("the pipe server stopped"),
            PipeFailure::Closed => formatter.write_str("the other side closed the pipe"),
            PipeFailure::Failed(reason) => formatter.write_str(reason),
        };
    }
}

/// What:
///     `WaitResult` names which of the handles a wait observed ended it.
/// Why:
///     The caller distinguishes a signalled operation event from the stop event and from a timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WaitResult = 'event' | 'stop' | 'timeout';
/// ```
pub(crate) enum WaitResult {
    /// The operation's own event signalled.
    Event,
    /// The owner's stop event signalled.
    Stop,
    /// The timeout passed before either event signalled.
    Timeout,
}

/// What:
///     `wait_on_event_or_stop` waits until `event` signals,
///     the optional `stop_event` signals,
///     or `timeout_ms` passes.
/// Why:
///     A read on the owner's pipe must also stop promptly when the player quits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitOnEventOrStop(event: HANDLE, stopEvent: HANDLE | null, timeoutMs: number): WaitResult
/// ```
pub(crate) fn wait_on_event_or_stop(
    event: HANDLE,
    stop_event: Option<HANDLE>,
    timeout_ms: u32,
) -> Result<WaitResult, String> {
    // What:     `handles` holds the operation event and, when given, the stop event.
    // Why:      `WaitForMultipleObjects` array order maps each result to a handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const handles = stopEvent ? [event, stopEvent] : [event];
    // ```
    let handles: Vec<HANDLE> = match stop_event {
        Some(stop) => vec![event, stop],
        None => vec![event],
    };
    // What:     `waited` is the wait's answer as a Win32 wait code.
    // Why:      The match below reads which handle or timeout won.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waited = waitForMultipleObjects(handles, false, timeoutMs);
    // ```
    // SAFETY: every handle in the slice is live for this call.
    let waited: WAIT_EVENT = unsafe {
        WaitForMultipleObjects(
            handles.as_slice(),
            false,
            timeout_ms,
        )
    };
    // What:     `if waited == WAIT_OBJECT_0` checks the first handle, the operation event.
    // Why:      That is the normal completion signal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (waited === WAIT_OBJECT_0) return 'event';
    // ```
    if waited == WAIT_OBJECT_0 {
        // What:     Returns the operation-event outcome.
        // Why:      The caller reads the overlapped result next.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'event';
        // ```
        return Ok(WaitResult::Event);
    }
    // What:     `if stop_event.is_some() && waited.0 == WAIT_OBJECT_0.0 + 1` checks the second handle.
    // Why:      The second handle exists only when a stop event was passed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (stopEvent && waited === WAIT_OBJECT_0 + 1) return 'stop';
    // ```
    if stop_event.is_some() && waited.0 == WAIT_OBJECT_0.0 + 1 {
        // What:     Returns the stop-event outcome.
        // Why:      The owner is quitting and the server cancels the operation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'stop';
        // ```
        return Ok(WaitResult::Stop);
    }
    // What:     `if waited == WAIT_TIMEOUT` checks that the timeout ended the wait.
    // Why:      A timeout is not an error; the caller decides whether to retry or give up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (waited === WAIT_TIMEOUT) return 'timeout';
    // ```
    if waited == WAIT_TIMEOUT {
        // What:     Returns the timeout outcome.
        // Why:      The caller reports a bounded wait ending.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'timeout';
        // ```
        return Ok(WaitResult::Timeout);
    }
    // What:     Any other wait result is a wait failure.
    // Why:      The caller must not treat it as a completed operation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new Error(`wait failed: ${waited}`);
    // ```
    return Err(format!("the pipe wait failed with code {}", waited.0));
}

/// What:
///     `cancel_and_complete` cancels one pending overlapped call and waits for Windows to finish it.
/// Why:
///     Returning while a pending call still points at this stack's buffers would let Windows write into freed memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cancelAndComplete(handle: HANDLE, overlapped: OVERLAPPED): void
/// ```
pub(crate) fn cancel_and_complete(
    handle: HANDLE,
    overlapped: &OVERLAPPED,
) {
    // What:     `CancelIoEx(handle, Some(overlapped))` cancels this handle's pending call.
    // Why:      A timed-out or stopped operation must be ended before its buffers leave.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // cancelIoEx(handle, overlapped);
    // ```
    // SAFETY: the handle is open and the overlapped block belongs to the pending call.
    let _ = unsafe { CancelIoEx(handle, Some(overlapped as *const OVERLAPPED)) };
    // What:     `transferred` receives bytes transferred for the cancelled operation.
    // Why:      `GetOverlappedResult` writes the count here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let transferred = 0;
    // ```
    let mut transferred: u32 = 0;
    // What:     `GetOverlappedResult(..., true)` waits until the cancelled call completes.
    // Why:      The buffer must stay valid until Windows stops touching it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // getOverlappedResult(handle, overlapped, transferred, true);
    // ```
    // SAFETY: waits for the cancelled operation to finish before the overlapped block leaves.
    let _ = unsafe {
        GetOverlappedResult(handle, overlapped as *const OVERLAPPED, &mut transferred, true)
    };
}

/// What:
///     `read_pipe` reads one chunk into `buffer` through an overlapped call before `deadline`.
/// Why:
///     The client's answer and the server's request both need bounded partial reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readPipe(handle: HANDLE, event: HANDLE, buffer: Uint8Array, deadline: Instant, stopEvent?: HANDLE): number
/// ```
pub(crate) fn read_pipe(
    handle: HANDLE,
    event: HANDLE,
    buffer: &mut [u8],
    deadline: Instant,
    stop_event: Option<HANDLE>,
) -> Result<usize, PipeFailure> {
    // What:     `if buffer.is_empty()` handles a zero-byte read without a Win32 call.
    // Why:      Nothing can be read into an empty slice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (buffer.length === 0) return 0;
    // ```
    if buffer.is_empty() {
        // What:     Returns zero read bytes.
        // Why:      The caller asked for none.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 0;
        // ```
        return Ok(0);
    }
    // What:     `wait_ms` is the milliseconds left before the deadline, or nothing when passed.
    // Why:      `remaining_millis` translates the deadline to the Win32 wait width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waitMs = remainingMillis(deadline);
    // ```
    let wait_ms: u32 = match remaining_millis(deadline) {
        Some(left) => left,
        None => return Err(PipeFailure::TimedOut),
    };
    // What:     Clears the auto-reset event before starting a new operation.
    // Why:      The wait must observe only this read's completion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // resetEvent(event);
    // ```
    // SAFETY: the event is a live auto-reset event for this handle.
    let _ = unsafe { ResetEvent(event) };
    // What:     `overlapped` is the Win32 control block for this read, tied to `event`.
    // Why:      `ReadFile` fills its status and byte count while the read is pending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const overlapped = { ...defaultOverlapped(), hEvent: event };
    // ```
    let mut overlapped: OVERLAPPED = OVERLAPPED {
        hEvent: event,
        ..OVERLAPPED::default()
    };
    // What:     `started` starts one overlapped read into `buffer`.
    // Why:      It completes at once or stays pending on `event`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = readFile(handle, buffer, null, overlapped);
    // ```
    // SAFETY: the handle is open and the buffer and overlapped block outlive the call.
    let started = unsafe { ReadFile(handle, Some(buffer), None, Some(&mut overlapped)) };
    // What:     `pending` records whether Windows answered `ERROR_IO_PENDING`.
    // Why:      Only a pending operation needs the event wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let pending = false;
    // if (started instanceof Error) {
    //   if (win32Code(started) === ERROR_IO_PENDING) pending = true;
    //   else return { kind: 'failed', reason: started.message };
    // }
    // ```
    let pending: bool = match started {
        Ok(()) => false,
        Err(error) => {
            // What:     `win32_code(&error) == ERROR_IO_PENDING` checks for a pending read.
            // Why:      Pending is success that has not finished yet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (win32Code(error) === ERROR_IO_PENDING) { pending = true; } else { return failure; }
            // ```
            if win32_code(&error) == ERROR_IO_PENDING {
                true
            } else {
                // What:     Returns the immediate Windows read failure.
                // Why:      The caller reports the read could not start.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { kind: 'failed', reason: `the pipe read failed: ${error.message}` };
                // ```
                return Err(PipeFailure::Failed(format!("the pipe read failed: {error}")));
            }
        }
    };
    // What:     `if pending` runs the wait and cancellation path for a pending read.
    // Why:      An immediate read has no event to wait for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pending) { ... }
    // ```
    if pending {
        // What:     `waited` is which handle or timeout ended the wait.
        // Why:      The read is complete only when the event handled it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const waited = waitOnEventOrStop(event, stopEvent, waitMs);
        // ```
        let waited: WaitResult = match wait_on_event_or_stop(event, stop_event, wait_ms) {
            Ok(found) => found,
            Err(reason) => {
                // What:     Cancels the still-pending read before returning the wait failure.
                // Why:      The buffer must not leave while Windows may write it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // cancelAndComplete(handle, overlapped);
                // return { kind: 'failed', reason };
                // ```
                cancel_and_complete(handle, &overlapped);
                return Err(PipeFailure::Failed(reason));
            }
        };
        // What:     `match waited` handles event completion, stop and timeout.
        // Why:      Only the event arm leaves the read to collect its byte count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (waited === 'stop') { cancelAndComplete(...); return { kind: 'stopped' }; }
        // if (waited === 'timeout') { cancelAndComplete(...); return { kind: 'timedOut' }; }
        // ```
        match waited {
            WaitResult::Event => {}
            WaitResult::Stop => {
                // What:     Cancels the read because the owner is stopping.
                // Why:      The server thread can end quickly on quit.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // cancelAndComplete(handle, overlapped);
                // return { kind: 'stopped' };
                // ```
                cancel_and_complete(handle, &overlapped);
                return Err(PipeFailure::Stopped);
            }
            WaitResult::Timeout => {
                // What:     Cancels the read because its deadline passed.
                // Why:      A stalled peer must not hold the thread longer.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // cancelAndComplete(handle, overlapped);
                // return { kind: 'timedOut' };
                // ```
                cancel_and_complete(handle, &overlapped);
                return Err(PipeFailure::TimedOut);
            }
        }
    }
    // What:     `taken` receives the completed read's byte count.
    // Why:      `GetOverlappedResult` writes the count here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let taken = 0;
    // ```
    let mut taken: u32 = 0;
    // What:     Collects the completed operation's byte count.
    // Why:      A failed completed read keeps Windows' explanation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const completed = getOverlappedResult(handle, overlapped, taken, false);
    // if (completed instanceof Error) return { kind: 'failed', reason: completed.message };
    // ```
    if let Err(error) =
        unsafe { GetOverlappedResult(handle, &raw const overlapped, &mut taken, false) }
    {
        // What:     Returns the completed read's Windows failure.
        // Why:      The caller logs or ends the hand-over.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'failed', reason: `the pipe read failed: ${error.message}` };
        // ```
        return Err(PipeFailure::Failed(format!("the pipe read failed: {error}")));
    }
    // What:     `if taken == 0` means the other side closed the pipe.
    // Why:      A zero-byte completed read on a pipe is end of file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (taken === 0) return { kind: 'closed' };
    // ```
    if taken == 0 {
        // What:     Returns the closed outcome.
        // Why:      The caller knows the peer disconnected.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'closed' };
        // ```
        return Err(PipeFailure::Closed);
    }
    // What:     Returns the byte count widened to `usize`, the sibling of `u32` and `u64`.
    // Why:      A slice length is host-sized; a pipe read fits it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return taken;
    // ```
    return Ok(taken as usize);
}

/// What:
///     `write_pipe` writes one chunk from `buffer` through an overlapped call before `deadline`.
/// Why:
///     The request,
///     the answer byte and the server's ack all use bounded writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writePipe(handle: HANDLE, event: HANDLE, buffer: Uint8Array, deadline: Instant, stopEvent?: HANDLE): number
/// ```
pub(crate) fn write_pipe(
    handle: HANDLE,
    event: HANDLE,
    buffer: &[u8],
    deadline: Instant,
    stop_event: Option<HANDLE>,
) -> Result<usize, PipeFailure> {
    // What:     `if buffer.is_empty()` handles a zero-byte write without a Win32 call.
    // Why:      Nothing needs to be sent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (buffer.length === 0) return 0;
    // ```
    if buffer.is_empty() {
        // What:     Returns zero written bytes.
        // Why:      The empty write completed immediately.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 0;
        // ```
        return Ok(0);
    }
    // What:     `wait_ms` is the milliseconds left before the deadline.
    // Why:      The wait calls take a 32-bit millisecond count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waitMs = remainingMillis(deadline);
    // ```
    let wait_ms: u32 = match remaining_millis(deadline) {
        Some(left) => left,
        None => return Err(PipeFailure::TimedOut),
    };
    // What:     Clears the auto-reset event before starting a new write.
    // Why:      The wait must observe only this write's completion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // resetEvent(event);
    // ```
    // SAFETY: the event is a live auto-reset event for this handle.
    let _ = unsafe { ResetEvent(event) };
    // What:     `overlapped` is this write's Win32 control block, tied to `event`.
    // Why:      `WriteFile` fills its status and byte count while pending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const overlapped = { ...defaultOverlapped(), hEvent: event };
    // ```
    let mut overlapped: OVERLAPPED = OVERLAPPED {
        hEvent: event,
        ..OVERLAPPED::default()
    };
    // What:     Starts one overlapped write from `buffer`.
    // Why:      It completes at once or stays pending on `event`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = writeFile(handle, buffer, null, overlapped);
    // ```
    // SAFETY: the handle is open and the buffer and overlapped block outlive the call.
    let started = unsafe { WriteFile(handle, Some(buffer), None, Some(&mut overlapped)) };
    // What:     `pending` records whether Windows answered `ERROR_IO_PENDING`.
    // Why:      Only a pending write needs the event wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let pending = false;
    // if (started instanceof Error) {
    //   if (win32Code(started) === ERROR_IO_PENDING) pending = true;
    //   else return failure;
    // }
    // ```
    let pending: bool = match started {
        Ok(()) => false,
        Err(error) => {
            // What:     Checks for the pending code before reporting a failure.
            // Why:      Pending means the write is under way on the event.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (win32Code(error) === ERROR_IO_PENDING) { pending = true; } else { return failure; }
            // ```
            if win32_code(&error) == ERROR_IO_PENDING {
                true
            } else {
                // What:     Returns the immediate Windows write failure.
                // Why:      The caller reports the write could not start.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return { kind: 'failed', reason: `the pipe write failed: ${error.message}` };
                // ```
                return Err(PipeFailure::Failed(format!("the pipe write failed: {error}")));
            }
        }
    };
    // What:     `if pending` runs the wait and cancellation path for a pending write.
    // Why:      An immediate write has no event to wait for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pending) { ... }
    // ```
    if pending {
        // What:     `waited` is which handle or timeout ended the wait.
        // Why:      The write is complete only when the event handled it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const waited = waitOnEventOrStop(event, stopEvent, waitMs);
        // ```
        let waited: WaitResult = match wait_on_event_or_stop(event, stop_event, wait_ms) {
            Ok(found) => found,
            Err(reason) => {
                // What:     Cancels the pending write before reporting the wait failure.
                // Why:      Windows must not read the slice after this function returns.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // cancelAndComplete(handle, overlapped);
                // return { kind: 'failed', reason };
                // ```
                cancel_and_complete(handle, &overlapped);
                return Err(PipeFailure::Failed(reason));
            }
        };
        // What:     Handles event completion, stop and timeout separately.
        // Why:      Stop and timeout must cancel the pending write.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (waited === 'stop') { ... } else if (waited === 'timeout') { ... }
        // ```
        match waited {
            WaitResult::Event => {}
            WaitResult::Stop => {
                // What:     Cancels the write because the owner is stopping.
                // Why:      The server thread can end promptly on quit.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // cancelAndComplete(handle, overlapped);
                // return { kind: 'stopped' };
                // ```
                cancel_and_complete(handle, &overlapped);
                return Err(PipeFailure::Stopped);
            }
            WaitResult::Timeout => {
                // What:     Cancels the write because its deadline passed.
                // Why:      A stalled peer must not hold the thread longer.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // cancelAndComplete(handle, overlapped);
                // return { kind: 'timedOut' };
                // ```
                cancel_and_complete(handle, &overlapped);
                return Err(PipeFailure::TimedOut);
            }
        }
    }
    // What:     `written` receives the completed write's byte count.
    // Why:      `GetOverlappedResult` writes the count here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let written = 0;
    // ```
    let mut written: u32 = 0;
    // What:     Collects the completed operation's byte count.
    // Why:      A failed completed write keeps Windows' explanation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const completed = getOverlappedResult(handle, overlapped, written, false);
    // if (completed instanceof Error) return failure;
    // ```
    if let Err(error) =
        unsafe { GetOverlappedResult(handle, &raw const overlapped, &mut written, false) }
    {
        // What:     Returns the completed write's Windows failure.
        // Why:      The caller logs or ends the hand-over.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'failed', reason: `the pipe write failed: ${error.message}` };
        // ```
        return Err(PipeFailure::Failed(format!("the pipe write failed: {error}")));
    }
    // What:     Returns the written byte count widened to `usize`.
    // Why:      The caller loops over the remaining slice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return written;
    // ```
    return Ok(written as usize);
}

/// What:
///     `write_all_pipe` writes every byte of `bytes` before `deadline`.
/// Why:
///     A request or an answer byte must reach the other side whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeAllPipe(handle: HANDLE, event: HANDLE, bytes: Uint8Array, deadline: Instant, stopEvent?: HANDLE): void
/// ```
pub(crate) fn write_all_pipe(
    handle: HANDLE,
    event: HANDLE,
    bytes: &[u8],
    deadline: Instant,
    stop_event: Option<HANDLE>,
) -> Result<(), PipeFailure> {
    // What:     `sent` is how many bytes have left so far.
    // Why:      The loop continues from there after a partial write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let sent = 0;
    // ```
    let mut sent: usize = 0;
    // What:     `while sent < bytes.len()` repeats until every byte is written.
    // Why:      A pipe write may accept only part of a large request.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (sent < bytes.length) { ... }
    // ```
    while sent < bytes.len() {
        // What:     `part` writes the remaining slice and reports its byte count or failure.
        // Why:      Each write is bounded by the same deadline and stop event.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const part = writePipe(handle, event, bytes.subarray(sent), deadline, stopEvent);
        // ```
        let part: usize = write_pipe(handle, event, &bytes[sent..], deadline, stop_event)?;
        // What:     `if part == 0` checks for a write that moved nothing.
        // Why:      That would loop forever.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (part === 0) return { kind: 'closed' };
        // ```
        if part == 0 {
            // What:     Reports the pipe as closed.
            // Why:      The other side stopped accepting bytes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { kind: 'closed' };
            // ```
            return Err(PipeFailure::Closed);
        }
        // What:     Advances `sent` by the bytes this write moved.
        // Why:      The next iteration sends the rest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sent += part;
        // ```
        sent += part;
    }
    // What:     `Ok(())` reports that every byte was written.
    // Why:      The caller can now wait for the answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
///     `read_exact_pipe` fills `buffer` completely before `deadline`.
/// Why:
///     Each request field and the one-byte answer must arrive whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readExactPipe(handle: HANDLE, event: HANDLE, buffer: Uint8Array, deadline: Instant, stopEvent?: HANDLE): void
/// ```
pub(crate) fn read_exact_pipe(
    handle: HANDLE,
    event: HANDLE,
    buffer: &mut [u8],
    deadline: Instant,
    stop_event: Option<HANDLE>,
) -> Result<(), PipeFailure> {
    // What:     `filled` is how many bytes of `buffer` have arrived.
    // Why:      The loop reads into the unfilled tail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let filled = 0;
    // ```
    let mut filled: usize = 0;
    // What:     `while filled < buffer.len()` repeats until the buffer is full.
    // Why:      A pipe read may deliver only part of the requested bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (filled < buffer.length) { ... }
    // ```
    while filled < buffer.len() {
        // What:     `part` reads into the unfilled tail and reports its byte count or failure.
        // Why:      Each read is bounded by the same deadline and stop event.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const part = readPipe(handle, event, buffer.subarray(filled), deadline, stopEvent);
        // ```
        let part: usize = read_pipe(handle, event, &mut buffer[filled..], deadline, stop_event)?;
        // What:     Advances `filled` by the bytes that arrived.
        // Why:      The next read fills the rest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // filled += part;
        // ```
        filled += part;
    }
    // What:     `Ok(())` reports that the buffer is full.
    // Why:      The caller can decode the field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}
