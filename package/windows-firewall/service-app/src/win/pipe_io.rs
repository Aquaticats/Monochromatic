//! What:
//!     The service's overlapped pipe helpers built on the shared Windows pipe stream.
//! Why:
//!     A client that never reads or writes must not hold a service worker,
//!     and the timed I/O lives in one shared place.

/// What:
///     `std::time::Duration` is the short wait between drain polls.
/// Why:
///     Draining a slow client polls without spinning the worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // setTimeout delay in milliseconds.
/// ```
use std::time::Duration;
/// What:
///     `std::time::Instant` holds the deadline of one connection's timed operation.
/// Why:
///     Connect,
///     read and write all stop at the connection deadline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() deadline milliseconds.
/// ```
use std::time::Instant;
/// What:
///     `wfwc_service_messages::pipe_io::{ ConnectWait, connect_overlapped_or_event, read_pipe, write_pipe }`
///     are the shared connect,
///     read and write calls.
/// Why:
///     The service and its client share one overlapped pipe implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConnectWait, connectOverlappedOrEvent, readPipe, writePipe } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::pipe_io::{
    ConnectWait,
    connect_overlapped_or_event,
    read_pipe,
    write_pipe,
};
/// What:
///     `windows::Win32::Foundation::HANDLE` is one live pipe or event handle.
/// Why:
///     The helpers pass handles to the shared pipe calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle type.
/// ```
use windows::Win32::Foundation::HANDLE;

/// What:
///     `remaining_millis` returns the milliseconds left before a deadline.
/// Why:
///     The drain poll loop and shared pipe waits use one bounded wait calculation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remainingMillis(deadline: Instant): number | undefined
/// ```
pub(crate) fn remaining_millis(deadline: Instant) -> Option<u32> {
    return wfwc_service_messages::pipe_io::remaining_millis(deadline);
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
    let outcome: ConnectWait = connect_overlapped_or_event(handle, event, stop_event)?;
    // `match` turns the shared wait result into the listener's outcome.
    match outcome {
        ConnectWait::Connected => {
            // `Ok(ConnectOutcome::Connected)` says a client connected.
            return Ok(ConnectOutcome::Connected);
        }
        ConnectWait::Other => {
            // `Ok(ConnectOutcome::Stopped)` says the service stop event ended the wait.
            return Ok(ConnectOutcome::Stopped);
        }
    }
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
    // `read_pipe` with a deadline stops a silent client at the time limit.
    return read_pipe(handle, event, buffer, {
        // `Some(...)` sets the shared read deadline.
        Some(deadline)
    });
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
    // `write_pipe` with a deadline stops a client that never reads.
    return write_pipe(handle, event, buffer, {
        // `Some(...)` sets the shared write deadline.
        Some(deadline)
    });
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
