//! What:
//!     Overlapped,
//!     time-limited pipe I/O and the connected client's user key.
//! Why:
//!     A client that never reads or never writes must not hold a service thread,
//!     and one user must not take every connection place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function connectOverlapped(handle: HANDLE, event: HANDLE, deadline: Instant): boolean
//! export function readOverlapped(handle: HANDLE, event: HANDLE, buffer: Uint8Array, deadline: Instant): number
//! export function writeOverlapped(handle: HANDLE, event: HANDLE, buffer: Uint8Array, deadline: Instant): number
//! export function clientUserKey(handle: HANDLE): string | undefined
//! ```

/// What:
///     `std::time::{ Duration, Instant }` bound every overlapped wait.
/// Why:
///     Connect,
///     read and write all stop at the connection deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Wall-clock deadlines for pipe I/O.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///     `windows::Win32::Foundation::{ CloseHandle, ERROR_IO_PENDING, ERROR_SUCCESS, HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT }`
///     are the native handle,
///     pending status and wait results.
/// Why:
///     Each overlapped operation checks these exact values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle and wait results.
/// ```
use windows::Win32::Foundation::{
    HANDLE,
    WAIT_OBJECT_0,
};
/// What:
///     `windows::Win32::Storage::FileSystem::{ ReadFile, WriteFile }` move bytes on one connected pipe.
/// Why:
///     The timed stream uses overlapped versions of both calls.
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
///     `windows::Win32::System::IO::{ CancelIoEx, GetOverlappedResult, OVERLAPPED }` start,
///     wait and cancel one overlapped operation.
/// Why:
///     A stalled client is cancelled at the deadline instead of blocking the worker.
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
///     `windows::Win32::System::Pipes::{ ConnectNamedPipe, ImpersonateNamedPipeClient }`
///     connect one client and impersonate it for the token read.
/// Why:
///     Connecting and the per-user key both need these pipe operations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 named pipe calls.
/// ```
use windows::Win32::System::Pipes::ConnectNamedPipe;
/// What:
///     `windows::Win32::System::Threading::{ GetCurrentThread, OpenThreadToken, ResetEvent, WaitForSingleObject }`
///     wait on the operation's event and open the impersonated user token.
/// Why:
///     Every operation waits up to its remaining deadline,
///     and the key comes from the client token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 thread and event waits.
/// ```
use windows::Win32::System::Threading::{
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
/// const ERROR_IO_PENDING_HRESULT = 0x800703E5 | 0;
/// ```
const ERROR_IO_PENDING_HRESULT: i32 = 0x8007_03e5u32 as i32;
/// What:
///     `PIPE_CONNECTED_HRESULT` is the HRESULT of ERROR_PIPE_CONNECTED (535).
/// Why:
///     ConnectNamedPipe reports an already-connected client with this success status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PIPE_CONNECTED_HRESULT = 0x80070217 | 0;
/// ```
const PIPE_CONNECTED_HRESULT: i32 = 0x8007_0217u32 as i32;

/// What:
///     `remaining_millis` returns the milliseconds left before a deadline,
///     or `None` when passed.
/// Why:
///     Win32 waits take a bounded millisecond count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remainingMillis(deadline: Instant): number | undefined
/// ```
fn remaining_millis(deadline: Instant) -> Option<u32> {
    let now: Instant = Instant::now();
    if now >= deadline {
        return None;
    }
    let left: Duration = deadline.saturating_duration_since(now);
    return Some(u32::try_from(left.as_millis()).unwrap_or(u32::MAX));
}

/// What:
///     `connect_overlapped` waits for one client to connect or returns false at the deadline.
/// Why:
///     A connecting client that never finishes must not hold the listener for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectOverlapped(handle: HANDLE, event: HANDLE, deadline: Instant): boolean
/// ```
/// What:
///     `cancel_and_complete` cancels one overlapped operation and waits until Windows finishes it.
/// Why:
///     Leaving after CancelIoEx lets Windows write into a buffer whose stack frame is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cancelAndComplete(handle: HANDLE, overlapped: OVERLAPPED): void
/// ```
fn cancel_and_complete(
    handle: HANDLE,
    overlapped: &OVERLAPPED,
) {
    // SAFETY: cancels this handle's outstanding overlapped operation.
    let _ = unsafe { CancelIoEx(handle, Some(overlapped as *const OVERLAPPED)) };
    let mut bytes: u32 = 0;
    // SAFETY: waits until the cancelled operation really completed before its buffers leave the stack.
    let _ =
        unsafe { GetOverlappedResult(handle, overlapped as *const OVERLAPPED, &mut bytes, true) };
}

/// What:
///     `ConnectOutcome` says whether a client connected or the stop event ended the wait.
/// Why:
///     The listener keeps one instance waiting until a client or a stop arrives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ConnectOutcome = 'connected' | 'stopped';
/// ```
pub(crate) enum ConnectOutcome {
    /// A client connected.
    Connected,
    /// The stop event ended the wait.
    Stopped,
}

/// What:
///     `connect_overlapped_until` waits for a client or the stop event with no time limit.
/// Why:
///     The pipe name always has one waiting instance until the service stops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectOverlappedUntil(handle: HANDLE, event: HANDLE, stopEvent: HANDLE): ConnectOutcome
/// ```
pub(crate) fn connect_overlapped_until(
    handle: HANDLE,
    event: HANDLE,
    stop_event: HANDLE,
) -> Result<ConnectOutcome, String> {
    // SAFETY: the event is a live auto-reset event owned by the listener.
    let _ = unsafe { ResetEvent(event) };
    let mut overlapped: OVERLAPPED = OVERLAPPED {
        hEvent: event,
        ..OVERLAPPED::default()
    };
    // SAFETY: the pipe handle is open and the overlapped value outlives the call.
    let started = unsafe { ConnectNamedPipe(handle, Some(&mut overlapped)) };
    let pending: bool = match &started {
        Ok(()) => false,
        Err(error) => {
            if error.code().0 == PIPE_CONNECTED_HRESULT {
                return Ok(ConnectOutcome::Connected);
            }
            error.code().0 == ERROR_IO_PENDING_HRESULT
        }
    };
    if !pending && started.is_err() {
        return Err(format!("ConnectNamedPipe failed: {:?}", started.err()));
    }
    if pending {
        // SAFETY: both events are live handles owned by the listener.
        let waited = unsafe { WaitForMultipleObjects(&[event, stop_event], false, INFINITE) };
        if waited.0 == WAIT_OBJECT_0.0 + 1 {
            cancel_and_complete(handle, &overlapped);
            return Ok(ConnectOutcome::Stopped);
        }
        if waited != WAIT_OBJECT_0 {
            cancel_and_complete(handle, &overlapped);
            return Err("ConnectNamedPipe wait failed".to_string());
        }
        let mut transferred: u32 = 0;
        // SAFETY: the overlapped call completed and the count is written here.
        if let Err(error) =
            unsafe { GetOverlappedResult(handle, &raw const overlapped, &mut transferred, false) }
        {
            return Err(format!("ConnectNamedPipe failed: {}", error.message()));
        }
    }
    return Ok(ConnectOutcome::Connected);
}

/// What:
///     `read_overlapped` reads available bytes into `buffer` up to the deadline.
/// Why:
///     A client sending nothing ends at the deadline and never blocks a worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readOverlapped(handle: HANDLE, event: HANDLE, buffer: Uint8Array, deadline: Instant): number
/// ```
pub(crate) fn read_overlapped(
    handle: HANDLE,
    event: HANDLE,
    buffer: &mut [u8],
    deadline: Instant,
) -> std::io::Result<usize> {
    if buffer.is_empty() {
        return Ok(0);
    }
    let Some(wait_ms) = remaining_millis(deadline) else {
        return Err(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "the client sent too little within the time limit",
        ));
    };
    // SAFETY: the event is a live auto-reset event owned by the worker.
    let _ = unsafe { ResetEvent(event) };
    let mut overlapped: OVERLAPPED = OVERLAPPED {
        hEvent: event,
        ..OVERLAPPED::default()
    };
    // SAFETY: the handle is open and the slice and overlapped outlive the call.
    let started = unsafe { ReadFile(handle, Some(buffer), None, Some(&mut overlapped)) };
    let pending: bool = match &started {
        Ok(()) => false,
        Err(error) => error.code().0 == ERROR_IO_PENDING_HRESULT,
    };
    if !pending && started.is_err() {
        return Err(std::io::Error::other("the client connection failed"));
    }
    if pending {
        // SAFETY: the event is live and the overlapped read belongs to this handle.
        let waited = unsafe { WaitForSingleObject(event, wait_ms) };
        if waited != WAIT_OBJECT_0 {
            cancel_and_complete(handle, &overlapped);
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "the client sent too little within the time limit",
            ));
        }
    }
    let mut taken: u32 = 0;
    // SAFETY: the overlapped operation completed and the count is written here.
    if let Err(error) =
        unsafe { GetOverlappedResult(handle, &raw const overlapped, &mut taken, false) }
    {
        return Err(std::io::Error::other(error.message()));
    }
    if taken == 0 {
        return Err(std::io::Error::from(std::io::ErrorKind::UnexpectedEof));
    }
    return Ok(taken as usize);
}

/// What:
///     `write_overlapped` writes `buffer` up to the deadline.
/// Why:
///     A client that never reads its reply cannot hold a worker for ever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeOverlapped(handle: HANDLE, event: HANDLE, buffer: Uint8Array, deadline: Instant): number
/// ```
pub(crate) fn write_overlapped(
    handle: HANDLE,
    event: HANDLE,
    buffer: &[u8],
    deadline: Instant,
) -> std::io::Result<usize> {
    let Some(wait_ms) = remaining_millis(deadline) else {
        return Err(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "the client took too long to read its reply",
        ));
    };
    // SAFETY: the event is a live auto-reset event owned by the worker.
    let _ = unsafe { ResetEvent(event) };
    let mut overlapped: OVERLAPPED = OVERLAPPED {
        hEvent: event,
        ..OVERLAPPED::default()
    };
    // SAFETY: the handle is open and the slice and overlapped outlive the call.
    let started = unsafe { WriteFile(handle, Some(buffer), None, Some(&mut overlapped)) };
    let pending: bool = match &started {
        Ok(()) => false,
        Err(error) => error.code().0 == ERROR_IO_PENDING_HRESULT,
    };
    if !pending && started.is_err() {
        return Err(std::io::Error::other("the client connection failed"));
    }
    if pending {
        // SAFETY: the event is live and the overlapped write belongs to this handle.
        let waited = unsafe { WaitForSingleObject(event, wait_ms) };
        if waited != WAIT_OBJECT_0 {
            cancel_and_complete(handle, &overlapped);
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "the client took too long to read its reply",
            ));
        }
    }
    let mut written: u32 = 0;
    // SAFETY: the overlapped operation completed and the count is written here.
    if let Err(error) =
        unsafe { GetOverlappedResult(handle, &raw const overlapped, &mut written, false) }
    {
        return Err(std::io::Error::other(error.message()));
    }
    return Ok(written as usize);
}

/// What:
///     `drain_before_close` waits briefly for the client to consume written bytes,
///     then returns so the handle can close.
/// Why:
///     FlushFileBuffers has no time limit;
///     polling available bytes bounded by the deadline avoids holding a worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function drainBeforeClose(handle: HANDLE, deadline: Instant): void
/// ```
pub(crate) fn drain_before_close(
    handle: HANDLE,
    deadline: Instant,
) {
    loop {
        let Some(_left) = remaining_millis(deadline) else {
            return;
        };
        let mut available: u32 = 0;
        // SAFETY: the handle is connected and the out parameter receives the byte count.
        let peek = unsafe {
            windows::Win32::System::Pipes::PeekNamedPipe(
                handle,
                None,
                0,
                None,
                Some(&mut available),
                None,
            )
        };
        if peek.is_err() || available == 0 {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// What:
///     `client_user_key` lives in the sibling `pipe_user_key` module.
/// Why:
///     The token inspection keeps its own file under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { clientUserKey } from './pipe_user_key';
/// ```
pub(crate) use crate::win::pipe_user_key::client_user_key;
/// What:
///     `raw_handle_connected` peeks a stored pipe handle to see whether its client is still there.
/// Why:
///     A client that left just before a slow change is applied must leave nothing changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rawHandleConnected(raw: number): boolean
/// ```
pub(crate) fn raw_handle_connected(raw: usize) -> bool {
    if raw == 0 {
        return true;
    }
    let handle: HANDLE = HANDLE(raw as *mut std::ffi::c_void);
    let mut available: u32 = 0;
    // SAFETY: the handle is a connected pipe owned by its worker until it closes.
    let peek = unsafe {
        windows::Win32::System::Pipes::PeekNamedPipe(
            handle,
            None,
            0,
            None,
            Some(&mut available),
            None,
        )
    };
    return peek.is_ok();
}
