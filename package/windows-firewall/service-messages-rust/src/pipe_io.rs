//! What:
//!     One overlapped local named-pipe byte stream,
//!     its connect wait and pipe creation shared by the service and the commands.
//! Why:
//!     The service pipes,
//!     the service client and the console's private raised pipe all need the same Windows calls.

/// What:
///     `std::io` holds the byte-slice trait used by the pipe readers and writers.
/// Why:
///     The shared frame helpers read and write through ordinary byte slices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Uint8Array`.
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
///     `windows::Win32::Foundation::{ CloseHandle, HANDLE, WAIT_OBJECT_0 }` own handles and test the wait result.
/// Why:
///     Overlapped waits release every native value once.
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
    // `Instant::now()` reads the current monotonic clock.
    let now: Instant = Instant::now();
    if now >= deadline {
        // `None` says the deadline already passed.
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
    // `u32::try_from` narrows to the wait width and `unwrap_or` caps huge waits.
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
    // SAFETY: creates one auto-reset event owned by the caller.
    let created = unsafe { CreateEventW(None, false, false, None) };
    // `match` returns the event or the plain Windows error.
    match created {
        Ok(event) => {
            // `Ok(event)` hands the event handle to the caller.
            return Ok(event);
        }
        Err(error) => {
            // `Err(...)` reports the Windows error text.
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
    // SAFETY: cancels this handle's outstanding overlapped operation.
    let _ = unsafe { CancelIoEx(handle, Some(overlapped as *const OVERLAPPED)) };
    let mut bytes: u32 = 0;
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
    // `match` keeps an absent deadline as the infinite wait.
    match deadline {
        None => {
            // `Some(TIMEOUT_WAIT_MILLIS)` is the infinite wait accepted by WaitForSingleObject.
            return Some(TIMEOUT_WAIT_MILLIS);
        }
        Some(limit) => {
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
    if buffer.is_empty() {
        // `Ok(0)` says an empty request reads no bytes.
        return Ok(0);
    }
    let Some(wait_ms) = wait_millis(deadline) else {
        // `Err(...)` reports the passed deadline as a timed-out read.
        return Err(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "timed out",
        ));
    };
    // SAFETY: the event is a live auto-reset event owned by the connection.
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
        // `Err(...)` reports a failed pipe read.
        return Err(std::io::Error::other("the pipe read failed"));
    }
    if pending {
        // SAFETY: the event is live and the overlapped read belongs to this handle.
        let waited = unsafe { WaitForSingleObject(event, wait_ms) };
        if waited != WAIT_OBJECT_0 {
            cancel_and_complete(handle, &overlapped);
            // `Err(...)` reports the wait ending before bytes arrived.
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "timed out",
            ));
        }
    }
    let mut taken: u32 = 0;
    // SAFETY: the overlapped operation completed and the count is written here.
    if let Err(error) =
        unsafe { GetOverlappedResult(handle, &raw const overlapped, &mut taken, false) }
    {
        // `Err(...)` reports the Windows read error.
        return Err(std::io::Error::other(error.message()));
    }
    if taken == 0 {
        // `Err(...)` reports the other side closing the pipe.
        return Err(std::io::Error::from(std::io::ErrorKind::UnexpectedEof));
    }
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
    if buffer.is_empty() {
        // `Ok(0)` says an empty write sends no bytes.
        return Ok(0);
    }
    let Some(wait_ms) = wait_millis(deadline) else {
        // `Err(...)` reports the passed deadline as a timed-out write.
        return Err(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "timed out",
        ));
    };
    // SAFETY: the event is a live auto-reset event owned by the connection.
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
        // `Err(...)` reports a failed pipe write.
        return Err(std::io::Error::other("the pipe write failed"));
    }
    if pending {
        // SAFETY: the event is live and the overlapped write belongs to this handle.
        let waited = unsafe { WaitForSingleObject(event, wait_ms) };
        if waited != WAIT_OBJECT_0 {
            cancel_and_complete(handle, &overlapped);
            // `Err(...)` reports the wait ending before all bytes went out.
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "timed out",
            ));
        }
    }
    let mut written: u32 = 0;
    // SAFETY: the overlapped operation completed and the count is written here.
    if let Err(error) =
        unsafe { GetOverlappedResult(handle, &raw const overlapped, &mut written, false) }
    {
        // `Err(...)` reports the Windows write error.
        return Err(std::io::Error::other(error.message()));
    }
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

/// Building and cleaning up one shared pipe stream.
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
        let event: HANDLE = match create_pipe_event() {
            Ok(value) => value,
            Err(error) => {
                // SAFETY: the pipe handle is owned here and closed once on this error path.
                let _ = unsafe { CloseHandle(handle) };
                // `Err(...)` reports the missing wait event.
                return Err(error);
            }
        };
        // `Ok(...)` wraps the stream that owns both handles.
        return Ok(Self {
            handle,
            event,
        });
    }
}

/// Closing both handles of one shared pipe stream.
impl Drop for PipeStream {
    /// What:
    ///     `drop` releases the pipe and its wait event.
    /// Why:
    ///     Closing the pipe is how the other side learns this side ended.
    fn drop(&mut self) {
        // SAFETY: both handles are owned by this stream and closed once.
        unsafe {
            let _ = CloseHandle(self.handle);
            let _ = CloseHandle(self.event);
        }
    }
}

/// Reading one untimed chunk from a shared pipe stream.
impl Read for PipeStream {
    /// What:
    ///     `read` waits until at least one byte arrives or the other side closes the pipe.
    /// Why:
    ///     The shared frame reader needs partial reads to work exactly once each.
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> std::io::Result<usize> {
        return read_pipe(self.handle, self.event, buffer, None);
    }
}

/// Writing one untimed chunk to a shared pipe stream.
impl std::io::Write for PipeStream {
    /// What:
    ///     `write` waits until all bytes in the slice are written.
    /// Why:
    ///     Each frame reaches the other side whole even when the pipe buffer fills.
    fn write(
        &mut self,
        buffer: &[u8],
    ) -> std::io::Result<usize> {
        return write_pipe(self.handle, self.event, buffer, None);
    }

    /// What:
    ///     `flush` does nothing because each write already completed.
    /// Why:
    ///     Overlapped pipes have no user buffer left to push after `write` returns.
    fn flush(&mut self) -> std::io::Result<()> {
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
    // SAFETY: the event is a live auto-reset event owned by the caller.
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
                // `ConnectWait::Connected` says a client was already waiting.
                return Ok(ConnectWait::Connected);
            }
            error.code().0 == ERROR_IO_PENDING_HRESULT
        }
    };
    if !pending && started.is_err() {
        // `Err(...)` reports why ConnectNamedPipe failed.
        return Err(format!("ConnectNamedPipe failed: {:?}", started.err()));
    }
    if pending {
        // SAFETY: both handles are live and owned by the caller.
        let waited = unsafe { WaitForMultipleObjects(&[event, other], false, INFINITE) };
        if waited.0 == WAIT_OBJECT_0.0 + 1 {
            cancel_and_complete(handle, &overlapped);
            // `ConnectWait::Other` says the other handle ended the wait.
            return Ok(ConnectWait::Other);
        }
        if waited != WAIT_OBJECT_0 {
            cancel_and_complete(handle, &overlapped);
            // `Err(...)` reports the connect wait failing.
            return Err("ConnectNamedPipe wait failed".to_string());
        }
        let mut transferred: u32 = 0;
        // SAFETY: the overlapped call completed and the count is written here.
        if let Err(error) =
            unsafe { GetOverlappedResult(handle, &raw const overlapped, &mut transferred, false) }
        {
            // `Err(...)` reports the Windows connect error.
            return Err(format!("ConnectNamedPipe failed: {}", error.message()));
        }
    }
    // `ConnectWait::Connected` says a client connected.
    return Ok(ConnectWait::Connected);
}

/// What:
///     `crate::pipe_create::{ PIPE_BUFFER_BYTES, create_local_pipe }` create one local pipe.
/// Why:
///     The service and the console's raised pipe use this one pipe creation helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { PIPE_BUFFER_BYTES, createLocalPipe } from './pipe_create'
/// ```
pub use crate::pipe_create::{
    PIPE_BUFFER_BYTES,
    create_local_pipe,
};
