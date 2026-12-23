//! What:
//!     One overlapped local named-pipe byte stream,
//!     its connect wait and pipe creation shared by the service and the commands.
//! Why:
//!     The service pipes,
//!     the service client and the console's private raised pipe all need the same Windows calls.

/// What:
///     `std::io::Read` is Rust's byte-stream reading trait,
///     the sibling of `Write` and of the built-in slice type `&[u8]`.
/// Why:
///     `impl Read for PipeStream` needs the trait in scope
///     so the console's frame reader can call `read_exact` on the stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a Node `Readable` implements its own `read` method.
/// ```
use std::io::Read;
/// What:
///     `std::time::Instant` holds the deadline of one timed operation.
/// Why:
///     The service and its clients stop a stalled pipe operation at one deadline,
///     while the raised console pipe waits without one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() deadline milliseconds.
/// ```
use std::time::Instant;
/// What:
///     `windows::Win32::Foundation::{ CloseHandle, HANDLE, WAIT_OBJECT_0 }` close a Win32 handle,
///     name the opaque handle type,
///     and name the wait result that means "this handle signalled".
/// Why:
///     `PipeStream::drop` closes its pipe and event through `CloseHandle`,
///     reads and writes take `HANDLE` arguments,
///     and the overlapped waits compare their result with `WAIT_OBJECT_0`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle and wait helpers.
/// ```
use windows::Win32::Foundation::{
    CloseHandle,
    HANDLE,
    WAIT_OBJECT_0,
};
/// What:
///     `windows::Win32::Storage::FileSystem::{ ReadFile, WriteFile }` move bytes on the pipe.
/// Why:
///     The timed pipe uses overlapped reads and writes.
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
///     `windows::Win32::System::IO::{ CancelIoEx, GetOverlappedResult, OVERLAPPED }` carry one overlapped operation.
/// Why:
///     A timed-out operation is cancelled and awaited before its stack buffers leave.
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
///     `windows::Win32::System::Pipes::ConnectNamedPipe` accepts one pipe client.
/// Why:
///     Connect waits overlapped on the pipe event and the other handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 named pipe connect call.
/// ```
use windows::Win32::System::Pipes::ConnectNamedPipe;
/// What:
///     `windows::Win32::System::Threading::{ CreateEventW, ResetEvent, WaitForMultipleObjects, WaitForSingleObject, INFINITE }`
///     create and wait on the overlapped event and the other handle.
/// Why:
///     Each operation waits on its event and connect also notices the other handle ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 event and wait calls.
/// ```
use windows::Win32::System::Threading::{
    CreateEventW,
    INFINITE,
    ResetEvent,
    WaitForMultipleObjects,
    WaitForSingleObject,
};

/// What:
///     `ERROR_IO_PENDING_HRESULT` is the signed HRESULT of Win32 error 997.
/// Why:
///     An overlapped call reports a started operation with this error value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ERROR_IO_PENDING_HRESULT = 0x800703e5 | 0;
/// ```
const ERROR_IO_PENDING_HRESULT: i32 = 0x8007_03e5u32 as i32;
/// What:
///     `PIPE_CONNECTED_HRESULT` is the HRESULT of ERROR_PIPE_CONNECTED (535).
/// Why:
///     ConnectNamedPipe reports an already-connected client with this status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PIPE_CONNECTED_HRESULT = 0x80070217 | 0;
/// ```
const PIPE_CONNECTED_HRESULT: i32 = 0x8007_0217u32 as i32;
/// What:
///     `TIMEOUT_WAIT_MILLIS` is how long Windows treats a wait as timed out.
/// Why:
///     No deadline means waiting until the other handle signals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TIMEOUT_WAIT_MILLIS = 0xFFFFFFFF;
/// ```
const TIMEOUT_WAIT_MILLIS: u32 = u32::MAX;

/// What:
///     `remaining_millis` returns the whole milliseconds left before a deadline.
/// Why:
///     Win32 wait calls take a bounded millisecond count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remainingMillis(deadline: Instant): number | undefined
/// ```
pub fn remaining_millis(deadline: Instant) -> Option<u32> {
    // What: `Instant::now()` reads the current monotonic clock as an `Instant`.
    // Why: The wait is the time between this reading and the deadline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = performance.now();
    // ```
    let now: Instant = Instant::now();
    // What: `None` is the absent case of `Option`, here no wait is left.
    // Why: A passed deadline means the caller must stop waiting at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (now >= deadline) return undefined;
    // ```
    if now >= deadline {
        // What: `None` says the deadline already passed.
        // Why: The wait calls take a number of milliseconds and no number fits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What: `saturating_duration_since` cannot go negative when the clock moved back.
    // Why: The wait still gets a bounded positive number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const left = Math.max(0, deadline - Date.now());
    // ```
    let left: std::time::Duration = deadline.saturating_duration_since(now);
    // What: `Some(...)` wraps the present case of `Option`;
    // `u32::try_from` narrows to the wait width and `.unwrap_or` caps a huge wait.
    // Why: Win32 waits take a `u32` millisecond count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.min(left, 0xffffffff);
    // ```
    return Some(u32::try_from(left.as_millis()).unwrap_or(u32::MAX));
}

/// What:
///     `create_pipe_event` creates one auto-reset event used by overlapped pipe waits.
/// Why:
///     Every connection owns one wait event for its read,
///     write and connect calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createPipeEvent(): HANDLE
/// ```
pub fn create_pipe_event() -> Result<HANDLE, String> {
    // What: `unsafe { CreateEventW(None, false, false, None) }` creates a Win32 event
    // with no attributes, manual-reset off, initially unsignalled and no name;
    // the call returns `windows::core::Result<HANDLE>`.
    // Why: Every overlapped pipe call needs its own auto-reset event.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const created = createWin32Event(null, false, false, null);
    // ```
    // SAFETY: creates one auto-reset event owned by the caller.
    let created = unsafe { CreateEventW(None, false, false, None) };
    // What: `match created` picks one arm for the `Result` variant.
    // Why: Creation can fail with a Windows error, and this turns it into a plain `String`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (created instanceof Error) { ... } else { return created; }
    // ```
    match created {
        // What: `Ok(event)` is the success variant, holding the new event handle.
        // Why: The caller owns the event and closes it with its pipe.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // event is the HANDLE
        // ```
        Ok(event) => {
            // What: `Ok(event)` hands the event handle to the caller.
            // Why: The pipe connection needs the event for its overlapped waits.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return event;
            // ```
            return Ok(event);
        }
        // What: `Err(error)` is the failure variant, holding the Windows error.
        // Why: The `windows` crate's error knows its own message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // error is the Windows error
        // ```
        Err(error) => {
            // What: `format!("...{error}")` builds an owned `String` from the error text.
            // Why: Every failure in this module is reported as a plain `String`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return `cannot create the pipe wait event: ${error}`;
            // ```
            return Err(format!("cannot create the pipe wait event: {error}"));
        }
    }
}

/// What:
///     `cancel_and_complete` cancels one overlapped call and waits for Windows to finish it.
/// Why:
///     Returning after CancelIoEx lets Windows write into buffers whose stack frame is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cancelAndComplete(handle: HANDLE, overlapped: OVERLAPPED): void
/// ```
pub fn cancel_and_complete(
    handle: HANDLE,
    overlapped: &OVERLAPPED,
) {
    // What: `CancelIoEx(handle, Some(overlapped as *const OVERLAPPED))` asks Windows
    // to cancel the overlapped call on this handle;
    // `as *const` casts the borrowed struct to a raw pointer the Win32 API takes,
    // and `let _ =` discards the result.
    // Why: A timed-out operation must be cancelled before its stack buffers go away.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // cancelIoEx(handle, overlapped);
    // ```
    // SAFETY: cancels this handle's outstanding overlapped operation.
    let _ = unsafe { CancelIoEx(handle, Some(overlapped as *const OVERLAPPED)) };
    // What: `let mut bytes: u32 = 0` is a local counter the Win32 call fills in.
    // Why: `GetOverlappedResult` needs somewhere to write how many bytes moved.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let bytes = 0;
    // ```
    let mut bytes: u32 = 0;
    // What: `GetOverlappedResult(..., true)` waits for the cancelled call's final
    // status; `&mut bytes` lends the counter for writing and the result is discarded.
    // Why: Returning while Windows still writes into the stack buffer would let it corrupt memory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // getOverlappedResult(handle, overlapped, bytes, true);
    // ```
    // SAFETY: waits until the cancelled operation really completed before its buffers leave the stack.
    let _ =
        unsafe { GetOverlappedResult(handle, overlapped as *const OVERLAPPED, &mut bytes, true) };
}

/// What:
///     `wait_millis` turns an optional deadline into one wait count.
/// Why:
///     Untimed reads wait forever while timed reads stop at their deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitMillis(deadline: Instant | undefined): number | undefined
/// ```
fn wait_millis(deadline: Option<Instant>) -> Option<u32> {
    // What: `match deadline` picks an arm for the optional deadline;
    // `None` is the absent case and `Some(limit)` the present one.
    // Why: An untimed pipe waits forever while a timed one stops at its deadline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!deadline) { ... } else { ... }
    // ```
    match deadline {
        // What: `None` means no deadline was set.
        // Why: The untimed console pipe waits until the other side acts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // no deadline
        // ```
        None => {
            // What: `Some(TIMEOUT_WAIT_MILLIS)` is the infinite wait accepted by WaitForSingleObject.
            // Why: The caller waits without a bound.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return TIMEOUT_WAIT_MILLIS;
            // ```
            return Some(TIMEOUT_WAIT_MILLIS);
        }
        // What: `Some(limit)` is the present case, naming the deadline `limit`.
        // Why: The wait count is computed from that deadline.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // limit is the deadline
        // ```
        Some(limit) => {
            // What: `remaining_millis(limit)` turns the deadline into the wait count.
            // Why: A passed deadline yields `None` so the caller reports a timeout.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return remainingMillis(limit);
            // ```
            return remaining_millis(limit);
        }
    }
}

/// What:
///     `read_pipe` reads available bytes into `buffer` through one overlapped wait.
/// Why:
///     The service,
///     its client and the raised console pipe share one partial-read implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readPipe(handle: HANDLE, event: HANDLE, buffer: Uint8Array, deadline?: Instant): number
/// ```
pub fn read_pipe(
    handle: HANDLE,
    event: HANDLE,
    buffer: &mut [u8],
    deadline: Option<Instant>,
) -> std::io::Result<usize> {
    // What: `buffer.is_empty()` checks whether the caller's slice has zero bytes.
    // Why: A zero-byte read has nothing to fill and completes at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (buffer.length === 0) return 0;
    // ```
    if buffer.is_empty() {
        // `Ok(0)` says an empty request reads no bytes.
        return Ok(0);
    }
    // What: `let Some(wait_ms) = wait_millis(deadline) else { ... }` is a let-else:
    // when the optional wait count is absent (`None`), the `else` block must return.
    // Why: A passed deadline means the read cannot start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waitMs = waitMillis(deadline);
    // if (waitMs === undefined) return Err(timedOut());
    // ```
    let Some(wait_ms) = wait_millis(deadline) else {
        // `Err(...)` reports the passed deadline as a timed-out read.
        return Err(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "timed out",
        ));
    };
    // What: `ResetEvent(event)` clears the auto-reset event before the new overlapped call.
    // Why: The event must be unsignalled so the wait below observes only this call's completion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // resetEvent(event);
    // ```
    // SAFETY: the event is a live auto-reset event owned by the connection.
    let _ = unsafe { ResetEvent(event) };
    // What: `OVERLAPPED { hEvent: event, ..OVERLAPPED::default() }` builds the Win32
    // overlapped control block with its event handle and every other field zeroed;
    // `..OVERLAPPED::default()` is struct update syntax filling the rest from a default value.
    // Why: `ReadFile` fills the offsets and status into this block while the read is pending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const overlapped: OVERLAPPED = { ...defaultOverlapped(), hEvent: event };
    // ```
    let mut overlapped: OVERLAPPED = OVERLAPPED {
        hEvent: event,
        ..OVERLAPPED::default()
    };
    // What: `ReadFile(handle, Some(buffer), None, Some(&mut overlapped))` starts one
    // overlapped read into the borrowed slice;
    // `Some(...)` wraps the buffer pointer and the overlapped block for Win32.
    // Why: The read may return at once or stay pending on the event.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = readFile(handle, buffer, null, overlapped);
    // ```
    // SAFETY: the handle is open and the slice and overlapped outlive the call.
    let started = unsafe { ReadFile(handle, Some(buffer), None, Some(&mut overlapped)) };
    // What: `match &started` inspects the result by reference;
    // `Ok(())` means the read completed at once and `Err(error)` compares the
    // error's HRESULT code with `ERROR_IO_PENDING_HRESULT` to spot a pending read.
    // Why: Only a started operation that is not pending is a real error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pending = started.ok || started.error.code === ERROR_IO_PENDING_HRESULT;
    // ```
    let pending: bool = match &started {
        Ok(()) => false,
        Err(error) => error.code().0 == ERROR_IO_PENDING_HRESULT,
    };
    // What: `!pending && started.is_err()` is the failed-at-once case.
    // Why: A pending read will complete on the event; any other error failed the pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!pending && started instanceof Error) return Err(pipeReadFailed());
    // ```
    if !pending && started.is_err() {
        // `Err(...)` reports a failed pipe read.
        return Err(std::io::Error::other("the pipe read failed"));
    }
    // What: Pending reads wait on the event for at most `wait_ms` milliseconds.
    // Why: A read that returned at once has nothing left to wait for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pending) { ... }
    // ```
    if pending {
        // SAFETY: the event is live and the overlapped read belongs to this handle.
        // What: `WaitForSingleObject(event, wait_ms)` blocks until the event signals or the wait ends.
        // Why: The read completes when Windows signals the overlapped event.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const waited = waitForSingleObject(event, waitMs);
        // ```
        let waited = unsafe { WaitForSingleObject(event, wait_ms) };
        // What: `waited != WAIT_OBJECT_0` means the wait did not return "this event signalled".
        // Why: A different result is a timeout, and the pending read must be cancelled.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (waited !== WAIT_OBJECT_0) { ... }
        // ```
        if waited != WAIT_OBJECT_0 {
            // What: `cancel_and_complete(handle, &overlapped)` borrows the overlapped block,
            // cancels the pending read and waits for Windows to release the buffer.
            // Why: Returning while the read is still pending would let Windows write to a dead stack frame.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // cancelAndComplete(handle, overlapped);
            // ```
            cancel_and_complete(handle, &overlapped);
            // `Err(...)` reports the wait ending before bytes arrived.
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "timed out",
            ));
        }
    }
    // What: `let mut taken: u32 = 0` is the output counter for bytes read.
    // Why: `GetOverlappedResult` writes the byte count into it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let taken = 0;
    // ```
    let mut taken: u32 = 0;
    // What: `if let Err(error) = unsafe { GetOverlappedResult(...) }` runs the block
    // only when Windows reports a completed read failed;
    // `&raw const overlapped` takes a raw pointer to the struct without a reference,
    // and `&mut taken` lends the counter for writing.
    // Why: A failed overlapped read is reported as an I/O error with Windows' message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = getOverlappedResult(handle, overlapped, taken, false);
    // if (result instanceof Error) return Err(pipeError(result.message));
    // ```
    // SAFETY: the overlapped operation completed and the count is written here.
    if let Err(error) =
        unsafe { GetOverlappedResult(handle, &raw const overlapped, &mut taken, false) }
    {
        // `Err(...)` reports the Windows read error.
        return Err(std::io::Error::other(error.message()));
    }
    // What: `taken == 0` means Windows read zero bytes after the wait.
    // Why: On a byte-mode pipe that means the other side closed its end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (taken === 0) return Err(new Error('unexpected end of file'));
    // ```
    if taken == 0 {
        // `Err(...)` reports the other side closing the pipe.
        return Err(std::io::Error::from(std::io::ErrorKind::UnexpectedEof));
    }
    // What: `taken as usize` widens the byte count to the slice length type;
    // `Ok(...)` wraps it as the read result.
    // Why: `Read::read` returns `usize` bytes read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return taken;
    // ```
    // `Ok(...)` wraps the byte count Windows read.
    return Ok(taken as usize);
}

/// What:
///     `write_pipe` writes `buffer` through one overlapped wait.
/// Why:
///     The service,
///     its client and the raised console pipe share one partial-write implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writePipe(handle: HANDLE, event: HANDLE, buffer: Uint8Array, deadline?: Instant): number
/// ```
pub fn write_pipe(
    handle: HANDLE,
    event: HANDLE,
    buffer: &[u8],
    deadline: Option<Instant>,
) -> std::io::Result<usize> {
    // What: `buffer.is_empty()` checks whether there are zero bytes to write.
    // Why: An empty write has nothing to send and completes at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (buffer.length === 0) return 0;
    // ```
    if buffer.is_empty() {
        // `Ok(0)` says an empty write sends no bytes.
        return Ok(0);
    }
    // What: Let-else extracts the optional wait count; absent means the deadline passed.
    // Why: A passed deadline means the write cannot start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const waitMs = waitMillis(deadline);
    // if (waitMs === undefined) return Err(timedOut());
    // ```
    let Some(wait_ms) = wait_millis(deadline) else {
        // `Err(...)` reports the passed deadline as a timed-out write.
        return Err(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "timed out",
        ));
    };
    // What: Clear the auto-reset event before the new overlapped write.
    // Why: The wait below must observe only this write's completion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // resetEvent(event);
    // ```
    // SAFETY: the event is a live auto-reset event owned by the connection.
    let _ = unsafe { ResetEvent(event) };
    // What: Build the overlapped control block with this event and all other fields defaulted.
    // Why: `WriteFile` fills the status into this block while the write is pending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const overlapped: OVERLAPPED = { ...defaultOverlapped(), hEvent: event };
    // ```
    let mut overlapped: OVERLAPPED = OVERLAPPED {
        hEvent: event,
        ..OVERLAPPED::default()
    };
    // What: `WriteFile(handle, Some(buffer), None, Some(&mut overlapped))` starts one
    // overlapped write from the read-only slice;
    // `Some(...)` wraps the buffer pointer and the overlapped block for Win32.
    // Why: The write may return at once or stay pending on the event.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = writeFile(handle, buffer, null, overlapped);
    // ```
    // SAFETY: the handle is open and the slice and overlapped outlive the call.
    let started = unsafe { WriteFile(handle, Some(buffer), None, Some(&mut overlapped)) };
    // What: `match &started` reads the result by reference and checks whether a failure
    // carries the pending HRESULT.
    // Why: Only a started operation that is not pending is a real error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pending = started.ok || started.error.code === ERROR_IO_PENDING_HRESULT;
    // ```
    let pending: bool = match &started {
        Ok(()) => false,
        Err(error) => error.code().0 == ERROR_IO_PENDING_HRESULT,
    };
    // What: `!pending && started.is_err()` is the failed-at-once case.
    // Why: A pending write will complete on the event; any other error failed the pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!pending && started instanceof Error) return Err(pipeWriteFailed());
    // ```
    if !pending && started.is_err() {
        // `Err(...)` reports a failed pipe write.
        return Err(std::io::Error::other("the pipe write failed"));
    }
    // What: A pending write waits on the event for at most `wait_ms` milliseconds.
    // Why: A write that returned at once has nothing left to wait for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pending) { ... }
    // ```
    if pending {
        // What: Block until the event signals or the wait ends.
        // Why: The write completes when Windows signals the overlapped event.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const waited = waitForSingleObject(event, waitMs);
        // ```
        // SAFETY: the event is live and the overlapped write belongs to this handle.
        let waited = unsafe { WaitForSingleObject(event, wait_ms) };
        // What: Any result other than `WAIT_OBJECT_0` is a timeout.
        // Why: A timed-out write must be cancelled before the slice leaves the stack.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (waited !== WAIT_OBJECT_0) { ... }
        // ```
        if waited != WAIT_OBJECT_0 {
            // What: Cancel the pending write and wait for Windows to release the buffer.
            // Why: Returning while Windows still reads the slice would be unsafe.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // cancelAndComplete(handle, overlapped);
            // ```
            cancel_and_complete(handle, &overlapped);
            // `Err(...)` reports the wait ending before all bytes went out.
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "timed out",
            ));
        }
    }
    // What: `let mut written: u32 = 0` is the output counter for bytes written.
    // Why: `GetOverlappedResult` writes the byte count into it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let written = 0;
    // ```
    let mut written: u32 = 0;
    // What: `if let Err(error) = unsafe { GetOverlappedResult(...) }` runs only when the
    // completed write failed; `&raw const overlapped` takes a raw pointer and
    // `&mut written` lends the counter for writing.
    // Why: A failed overlapped write keeps Windows' error text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = getOverlappedResult(handle, overlapped, written, false);
    // if (result instanceof Error) return Err(pipeError(result.message));
    // ```
    // SAFETY: the overlapped operation completed and the count is written here.
    if let Err(error) =
        unsafe { GetOverlappedResult(handle, &raw const overlapped, &mut written, false) }
    {
        // `Err(...)` reports the Windows write error.
        return Err(std::io::Error::other(error.message()));
    }
    // What: `written as usize` widens the byte count to the slice length type;
    // `Ok(...)` wraps it as the write result.
    // Why: `Write::write` returns `usize` bytes written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return written;
    // ```
    // `Ok(...)` wraps the byte count Windows wrote.
    return Ok(written as usize);
}

/// What:
///     `PipeStream` owns one connected pipe handle and the event its overlapped calls wait on.
/// Why:
///     The console and its raised copy need ordinary `Read` and `Write` over an untimed pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PipeStream implements Readable, Writable { constructor(handle: HANDLE) }
/// ```
pub struct PipeStream {
    /// The connected pipe handle owned by this stream.
    pub handle: HANDLE,
    /// The auto-reset event each overlapped read or write waits on.
    pub event: HANDLE,
}

/// What:
///     `impl PipeStream` holds the constructor that wraps a connected handle
///     and creates the stream's wait event.
/// Why:
///     Both ends of the console's private pipe create their stream through this one path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PipeStream {
///   static new(handle: HANDLE): PipeStream
/// }
/// ```
impl PipeStream {
    /// What:
    ///     `new` wraps a connected pipe handle and creates its wait event.
    /// Why:
    ///     Both ends of the console's private pipe use one stream implementation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(handle: HANDLE): PipeStream
    /// ```
    pub fn new(handle: HANDLE) -> Result<Self, String> {
        // What: `match create_pipe_event()` turns the event creation result into either
        // the handle or an early error return.
        // Why: A stream without a wait event cannot perform overlapped I/O.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const event = createPipeEvent();
        // if (event instanceof Error) { closeHandle(handle); return Err(event); }
        // ```
        let event: HANDLE = match create_pipe_event() {
            // What: `Ok(value)` is the success variant, binding the handle to `value`.
            // Why: The expression yields the handle for the stream field.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // value is the HANDLE
            // ```
            Ok(value) => value,
            // What: `Err(error)` is the failure variant, holding a plain message `String`.
            // Why: The handle would leak without a close here.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // error is the message
            // ```
            Err(error) => {
                // SAFETY: the pipe handle is owned here and closed once on this error path.
                // What: `CloseHandle(handle)` releases the pipe this `new` just received.
                // Why: The caller gave up ownership when it called `new`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // closeHandle(handle);
                // ```
                let _ = unsafe { CloseHandle(handle) };
                // `Err(...)` reports the missing wait event.
                return Err(error);
            }
        };
        // What: `Self { handle, event }` builds the stream value that owns both handles;
        // `Ok(...)` wraps it as success.
        // Why: The caller keeps the stream for its read, write and close lifetime.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new PipeStream(handle, event);
        // ```
        // `Ok(...)` wraps the stream that owns both handles.
        return Ok(Self {
            handle,
            event,
        });
    }
}

/// What:
///     `impl Drop for PipeStream` closes both owned handles automatically when the stream goes out of scope.
/// Why:
///     Closing the pipe is how the other side learns this side ended,
///     and the event must not leak.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No special syntax: the caller calls closeHandle in a finally block.
/// ```
impl Drop for PipeStream {
    /// What:
    ///     `drop` releases the pipe and its wait event.
    /// Why:
    ///     Closing the pipe is how the other side learns this side ended.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// close(): void { closeHandle(this.handle); closeHandle(this.event); }
    /// ```
    fn drop(&mut self) {
        // What: `unsafe { ... }` runs the two Win32 close calls the compiler cannot prove;
        // `let _ =` discards results this cleanup cannot act on.
        // Why: The stream owns both handles and must release them when it goes out of scope.
        // Gotcha: `Drop::drop` runs automatically at scope end,
        // unlike a TypeScript `close()` the caller must remember to call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // closeHandle(this.handle);
        // closeHandle(this.event);
        // ```
        // SAFETY: both handles are owned by this stream and closed once.
        unsafe {
            // What: Close the connected pipe handle.
            // Why: The other side learns this side ended from the close.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // closeHandle(this.handle);
            // ```
            let _ = CloseHandle(self.handle);
            // What: Close the auto-reset wait event.
            // Why: The event belongs to this stream and must not leak.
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
///     `impl Read for PipeStream` makes the shared untimed pipe stream readable by the frame helpers.
/// Why:
///     The console and its raised copy read frames through the same `Read` interface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // implements Node's Readable read(buffer): number method
/// ```
impl Read for PipeStream {
    /// What:
    ///     `read` waits until at least one byte arrives or the other side closes the pipe.
    /// Why:
    ///     The shared frame reader needs partial reads to work exactly once each.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// read(buffer: Uint8Array): number
    /// ```
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> std::io::Result<usize> {
        // What: `read_pipe(..., None)` calls the shared read with no deadline,
        // so it waits until bytes arrive or the other side closes.
        // Why: The console's pipe is untimed, unlike the service pipes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return readPipe(this.handle, this.event, buffer, undefined);
        // ```
        return read_pipe(self.handle, self.event, buffer, None);
    }
}

/// What:
///     `impl std::io::Write for PipeStream` makes the shared untimed pipe stream writable by the frame helpers.
/// Why:
///     The console and its raised copy write frames through the same `Write` interface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // implements Node's Writable write(buffer): number method
/// ```
impl std::io::Write for PipeStream {
    /// What:
    ///     `write` waits until all bytes in the slice are written.
    /// Why:
    ///     Each frame reaches the other side whole even when the pipe buffer fills.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// write(buffer: Uint8Array): number
    /// ```
    fn write(
        &mut self,
        buffer: &[u8],
    ) -> std::io::Result<usize> {
        // What: `write_pipe(..., None)` calls the shared write with no deadline,
        // so it waits until the bytes are sent.
        // Why: The console's pipe is untimed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return writePipe(this.handle, this.event, buffer, undefined);
        // ```
        return write_pipe(self.handle, self.event, buffer, None);
    }

    /// What:
    ///     `flush` does nothing because each write already completed.
    /// Why:
    ///     Overlapped pipes have no user buffer left to push after `write` returns.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// flush(): void {}
    /// ```
    fn flush(&mut self) -> std::io::Result<()> {
        // What: `Ok(())` is the success case of `Result` with the unit value `()`.
        // Why: Nothing is left to flush after each write completed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        // `Ok(())` reports there was nothing left to flush.
        return Ok(());
    }
}

/// What:
///     `ConnectWait` says whether a client connected or the other handle ended the wait.
/// Why:
///     The service listener waits on its stop event and the console waits on its raised process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ConnectWait = 'connected' | 'other';
/// ```
pub enum ConnectWait {
    /// A client connected to the pipe instance.
    Connected,
    /// The other handle ended the wait before a client connected.
    Other,
}

/// What:
///     `connect_overlapped_or_event` waits for a client or the other handle.
/// Why:
///     Both console and service connect waits share one overlapped implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectOverlappedOrEvent(handle: HANDLE, event: HANDLE, other: HANDLE): ConnectWait
/// ```
pub fn connect_overlapped_or_event(
    handle: HANDLE,
    event: HANDLE,
    other: HANDLE,
) -> Result<ConnectWait, String> {
    // What: `ResetEvent(event)` clears the auto-reset event before waiting on it.
    // Why: The wait must observe only this connect's completion.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // resetEvent(event);
    // ```
    // SAFETY: the event is a live auto-reset event owned by the caller.
    let _ = unsafe { ResetEvent(event) };
    // What: Build the overlapped block with this event and the rest defaulted.
    // Why: `ConnectNamedPipe` fills the status into this block while pending.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const overlapped: OVERLAPPED = { ...defaultOverlapped(), hEvent: event };
    // ```
    let mut overlapped: OVERLAPPED = OVERLAPPED {
        hEvent: event,
        ..OVERLAPPED::default()
    };
    // What: `ConnectNamedPipe(handle, Some(&mut overlapped))` waits overlapped for a client to
    // connect, `Some` wrapping the block for Win32.
    // Why: The wait can end on a client or on the other handle, so it cannot block here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const started = connectNamedPipe(handle, overlapped);
    // ```
    // SAFETY: the pipe handle is open and the overlapped value outlives the call.
    let started = unsafe { ConnectNamedPipe(handle, Some(&mut overlapped)) };
    // What: `match &started` reads the result by reference;
    // the `Ok(())` arm means it connected at once,
    // and the `Err(error)` arm checks the HRESULT for an already-connected client
    // or for a pending operation.
    // Why: Both success forms must become `pending = false` or an early connected answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let pending = false;
    // if (started instanceof Error) {
    //   if (started.code === PIPE_CONNECTED_HRESULT) return Connected;
    //   pending = started.code === ERROR_IO_PENDING_HRESULT;
    // }
    // ```
    let pending: bool = match &started {
        Ok(()) => false,
        Err(error) => {
            // What: `error.code().0 == PIPE_CONNECTED_HRESULT` checks for an already-waiting client.
            // Why: Windows reports that case as an error even though it succeeded.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (error.code === PIPE_CONNECTED_HRESULT) return Connected;
            // ```
            if error.code().0 == PIPE_CONNECTED_HRESULT {
                // `ConnectWait::Connected` says a client was already waiting.
                return Ok(ConnectWait::Connected);
            }
            error.code().0 == ERROR_IO_PENDING_HRESULT
        }
    };
    // What: `!pending && started.is_err()` is the failed-at-once case.
    // Why: A connect failure other than pending or already-connected must be reported.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!pending && started instanceof Error) return Err(...);
    // ```
    if !pending && started.is_err() {
        // What: `format!("...{:?}", started.err())` formats the optional error in debug form.
        // Why: `started.err()` is an `Option`, and the message keeps its full detail.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return `ConnectNamedPipe failed: ${String(started.error)}`;
        // ```
        // `Err(...)` reports why ConnectNamedPipe failed.
        return Err(format!("ConnectNamedPipe failed: {:?}", started.err()));
    }
    // What: A pending connect waits for either the event (client) or `other` (stop).
    // Why: The listener must stop when the service stops even if no client comes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pending) { ... }
    // ```
    if pending {
        // What: `WaitForMultipleObjects(&[event, other], false, INFINITE)` waits on the array
        // of two handles, returns at the first signalled one (`false`),
        // and waits forever (`INFINITE`); `&[...]` borrows the temporary array.
        // Why: The two handles are the client arrival and the other side ending.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const waited = waitForMultipleObjects([event, other], false, INFINITE);
        // ```
        // SAFETY: both handles are live and owned by the caller.
        let waited = unsafe { WaitForMultipleObjects(&[event, other], false, INFINITE) };
        // What: `waited.0 == WAIT_OBJECT_0.0 + 1` checks the second handle in the array.
        // Why: The second handle is `other`, meaning no client came and the wait must end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (waited === WAIT_OBJECT_0 + 1) { ... }
        // ```
        if waited.0 == WAIT_OBJECT_0.0 + 1 {
            // What: Cancel the pending connect and wait for Windows to release its block.
            // Why: Returning while the connect is pending would let Windows write to dead stack memory.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // cancelAndComplete(handle, overlapped);
            // ```
            cancel_and_complete(handle, &overlapped);
            // `ConnectWait::Other` says the other handle ended the wait.
            return Ok(ConnectWait::Other);
        }
        // What: Any other wait result is a wait failure.
        // Why: A failed wait is not a client connect and must cancel the pending call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (waited !== WAIT_OBJECT_0) { ... }
        // ```
        if waited != WAIT_OBJECT_0 {
            cancel_and_complete(handle, &overlapped);
            // `Err(...)` reports the connect wait failing.
            return Err("ConnectNamedPipe wait failed".to_string());
        }
        // What: `let mut transferred: u32 = 0` receives the completed connect's byte count.
        // Why: `GetOverlappedResult` needs an output variable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let transferred = 0;
        // ```
        let mut transferred: u32 = 0;
        // What: Read the completed overlapped result, checking for a Windows error.
        // Why: A connect that completed with an error must be reported.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const result = getOverlappedResult(handle, overlapped, transferred, false);
        // if (result instanceof Error) return Err(`ConnectNamedPipe failed: ${result.message}`);
        // ```
        // SAFETY: the overlapped call completed and the count is written here.
        if let Err(error) =
            unsafe { GetOverlappedResult(handle, &raw const overlapped, &mut transferred, false) }
        {
            // `Err(...)` reports the Windows connect error.
            return Err(format!("ConnectNamedPipe failed: {}", error.message()));
        }
    }
    // What: `ConnectWait::Connected` is the success outcome wrapped in `Ok`.
    // Why: The caller now has a connected pipe instance.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Connected;
    // ```
    // `ConnectWait::Connected` says a client connected.
    return Ok(ConnectWait::Connected);
}

/// What:
///     `crate::pipe_create::{ PIPE_BUFFER_BYTES, create_local_pipe }` create one local pipe
///     and name its kernel buffer size.
/// Why:
///     The service and the console's raised pipe import `create_local_pipe`
///     from this module instead of reaching into `pipe_create`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { PIPE_BUFFER_BYTES, createLocalPipe } from './pipe_create'
/// ```
pub use crate::pipe_create::{
    PIPE_BUFFER_BYTES,
    create_local_pipe,
};
