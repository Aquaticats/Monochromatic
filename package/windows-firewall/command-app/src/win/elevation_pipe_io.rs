//! What:
//!     The one connection stream the console and its raised copy share:
//!     overlapped reads and writes on a local named pipe,
//!     connect waiting that also notices a raised process that died,
//!     and cleanup of a cancelled overlapped call.
//! Why:
//!     One pipe handle carries every confirmed action and result with no files in a writable folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class PipeStream implements Readable, Writable { constructor(handle: HANDLE) }
//! export function connectOverlapped(handle: HANDLE, event: HANDLE, process: HANDLE): boolean;
//! ```

/// What:
///     `std::io::{Read, Write}` are the byte-stream traits the shared frame reader and writer use.
/// Why:
///     Reusing the service's frame helpers gives partial reads and the message size limit.
use std::io::{
    Read,
    Write,
};

/// What:
///     `windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0}` own and wait on native handles.
/// Why:
///     The stream owns its pipe and event handles and waits for overlapped completion.
use windows::Win32::Foundation::{
    CloseHandle,
    HANDLE,
    WAIT_OBJECT_0,
};

/// What:
///     `windows::Win32::Storage::FileSystem::{ReadFile, WriteFile}` move bytes on the connected pipe.
/// Why:
///     Both sides read and write through overlapped calls on the same handle.
use windows::Win32::Storage::FileSystem::{
    ReadFile,
    WriteFile,
};

/// What:
///     `windows::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED}` carry one overlapped operation.
/// Why:
///     A cancelled connect must finish before its stack buffers go away.
use windows::Win32::System::IO::{
    CancelIoEx,
    GetOverlappedResult,
    OVERLAPPED,
};

/// What:
///     `windows::Win32::System::Pipes::ConnectNamedPipe` waits for the raised copy to connect.
/// Why:
///     The server accepts one client on its first pipe instance.
use windows::Win32::System::Pipes::ConnectNamedPipe;

/// What:
///     `windows::Win32::System::Threading::{CreateEventW, ResetEvent, WaitForMultipleObjects, WaitForSingleObject, INFINITE}`
///     create and wait on the overlapped event and the raised process handle.
/// Why:
///     Waiting on both ends as soon as the raised process exits instead of hanging.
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
const ERROR_IO_PENDING_HRESULT: i32 = 0x8007_03e5u32 as i32;
/// What:
///     `PIPE_CONNECTED_HRESULT` is the HRESULT of ERROR_PIPE_CONNECTED (535).
/// Why:
///     ConnectNamedPipe reports an already-connected client with this status.
const PIPE_CONNECTED_HRESULT: i32 = 0x8007_0217u32 as i32;

/// What:
///     `PipeStream` is one connected pipe handle with the event its overlapped I/O waits on.
/// Why:
///     The shared frame reader and writer need ordinary `Read` and `Write` over the pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class PipeStream implements Readable, Writable { handle: HANDLE; event: HANDLE }
/// ```
pub struct PipeStream {
    /// The connected pipe handle owned by this stream.
    handle: HANDLE,
    /// The auto-reset event each overlapped read or write waits on.
    event: HANDLE,
}

/// What:
///     `PipeStream::new` wraps a connected pipe handle and makes its wait event.
/// Why:
///     Both the server after connect and the raised client use one stream implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// static new(handle: HANDLE): Result<PipeStream, string>
/// ```
impl PipeStream {
    /// What:
    ///     `new` creates the wait event and returns the stream that owns the handle.
    /// Why:
    ///     Every overlapped operation on the pipe waits on this one event.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(handle: HANDLE): Result<PipeStream, string>
    /// ```
    pub fn new(handle: HANDLE) -> Result<Self, String> {
        // SAFETY: creates one auto-reset event owned by the stream and closed on drop.
        let created = unsafe { CreateEventW(None, false, false, None) };
        // `match` wraps the event or closes the pipe and reports the error.
        let event: HANDLE = match created {
            Ok(value) => value,
            Err(error) => {
                // SAFETY: the pipe handle is owned here and closed once on this error path.
                let _ = unsafe { CloseHandle(handle) };
                return Err(format!("cannot create the pipe wait event: {error}"));
            }
        };
        return Ok(Self {
            handle,
            event,
        });
    }

    /// What:
    ///     `handle` lends the raw pipe handle for the owner checks.
    /// Why:
    ///     The client and server check each other's process id on the connected handle.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// handle(): HANDLE
    /// ```
    pub fn handle(&self) -> HANDLE {
        return self.handle;
    }
}

/// What:
///     `impl Drop for PipeStream` closes the pipe and its wait event once.
/// Why:
///     A closed stream tells the other side the conversation ended.
impl Drop for PipeStream {
    /// What:
    ///     `drop` releases both native handles.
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

/// What:
///     `cancel_and_complete` cancels one overlapped call and waits for Windows to finish it.
/// Why:
///     Returning after CancelIoEx lets Windows write into buffers whose stack frame is gone.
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
///     `impl Read for PipeStream` waits overlapped for bytes from the other side.
/// Why:
///     The shared frame reader needs partial reads to work exactly once each.
impl Read for PipeStream {
    /// What:
    ///     `read` waits until at least one byte arrives or the other side closes the pipe.
    /// Why:
    ///     A half-written frame stays pending until its remaining bytes arrive.
    fn read(
        &mut self,
        buffer: &mut [u8],
    ) -> std::io::Result<usize> {
        if buffer.is_empty() {
            return Ok(0);
        }
        // SAFETY: the event is a live auto-reset event owned by this stream.
        let _ = unsafe { ResetEvent(self.event) };
        let mut overlapped: OVERLAPPED = OVERLAPPED {
            hEvent: self.event,
            ..OVERLAPPED::default()
        };
        // SAFETY: the handle is connected and the slice and overlapped outlive the call.
        let started = unsafe { ReadFile(self.handle, Some(buffer), None, Some(&mut overlapped)) };
        let pending: bool = match &started {
            Ok(()) => false,
            Err(error) => error.code().0 == ERROR_IO_PENDING_HRESULT,
        };
        if !pending && let Err(error) = started {
            return Err(std::io::Error::other(format!(
                "the pipe read failed: {error}"
            )));
        }
        if pending {
            // SAFETY: the event is live and the overlapped read belongs to this handle.
            let waited = unsafe { WaitForSingleObject(self.event, INFINITE) };
            if waited != WAIT_OBJECT_0 {
                cancel_and_complete(self.handle, &overlapped);
                return Err(std::io::Error::other("the pipe read wait failed"));
            }
        }
        let mut taken: u32 = 0;
        // SAFETY: the overlapped operation completed and the count is written here.
        if let Err(error) =
            unsafe { GetOverlappedResult(self.handle, &raw const overlapped, &mut taken, false) }
        {
            return Err(std::io::Error::other(format!(
                "the pipe read failed: {}",
                error.message()
            )));
        }
        if taken == 0 {
            return Err(std::io::Error::from(std::io::ErrorKind::UnexpectedEof));
        }
        return Ok(taken as usize);
    }
}

/// What:
///     `impl Write for PipeStream` waits overlapped until all bytes are written.
/// Why:
///     Each frame reaches the other side whole even when the pipe buffer fills.
impl Write for PipeStream {
    /// What:
    ///     `write` writes one part of a frame and reports how many bytes went out.
    /// Why:
    ///     The frame writer loops until its whole message is sent.
    fn write(
        &mut self,
        buffer: &[u8],
    ) -> std::io::Result<usize> {
        if buffer.is_empty() {
            return Ok(0);
        }
        // SAFETY: the event is a live auto-reset event owned by this stream.
        let _ = unsafe { ResetEvent(self.event) };
        let mut overlapped: OVERLAPPED = OVERLAPPED {
            hEvent: self.event,
            ..OVERLAPPED::default()
        };
        // SAFETY: the handle is connected and the slice and overlapped outlive the call.
        let started = unsafe { WriteFile(self.handle, Some(buffer), None, Some(&mut overlapped)) };
        let pending: bool = match &started {
            Ok(()) => false,
            Err(error) => error.code().0 == ERROR_IO_PENDING_HRESULT,
        };
        if !pending && let Err(error) = started {
            return Err(std::io::Error::other(format!(
                "the pipe write failed: {error}"
            )));
        }
        if pending {
            // SAFETY: the event is live and the overlapped write belongs to this handle.
            let waited = unsafe { WaitForSingleObject(self.event, INFINITE) };
            if waited != WAIT_OBJECT_0 {
                cancel_and_complete(self.handle, &overlapped);
                return Err(std::io::Error::other("the pipe write wait failed"));
            }
        }
        let mut written: u32 = 0;
        // SAFETY: the overlapped operation completed and the count is written here.
        if let Err(error) =
            unsafe { GetOverlappedResult(self.handle, &raw const overlapped, &mut written, false) }
        {
            return Err(std::io::Error::other(format!(
                "the pipe write failed: {}",
                error.message()
            )));
        }
        return Ok(written as usize);
    }

    /// What:
    ///     `flush` does nothing because each write already waited for Windows to finish it.
    /// Why:
    ///     Overlapped pipes have no user buffer left to push after `write` returns.
    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

/// What:
///     `connect_overlapped` waits for the raised copy to connect,
///     or gives up when the raised process ends first.
/// Why:
///     A cancelled permission window or a crashed raised copy leaves no client,
///     so the console never hangs on an empty pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectOverlapped(handle: HANDLE, event: HANDLE, process: HANDLE): Result<void, string>
/// ```
pub fn connect_overlapped(
    handle: HANDLE,
    event: HANDLE,
    process: HANDLE,
) -> Result<(), String> {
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
                return Ok(());
            }
            error.code().0 == ERROR_IO_PENDING_HRESULT
        }
    };
    if !pending {
        if let Err(error) = started {
            return Err(format!("ConnectNamedPipe failed: {error}"));
        }
        return Ok(());
    }
    // SAFETY: both handles are live and owned by the caller.
    let waited = unsafe { WaitForMultipleObjects(&[event, process], false, INFINITE) };
    if waited != WAIT_OBJECT_0 {
        cancel_and_complete(handle, &overlapped);
        return Err("the raised part did not answer".to_string());
    }
    let mut transferred: u32 = 0;
    // SAFETY: the overlapped call completed and the count is written here.
    if let Err(error) =
        unsafe { GetOverlappedResult(handle, &raw const overlapped, &mut transferred, false) }
    {
        return Err(format!("ConnectNamedPipe failed: {}", error.message()));
    }
    return Ok(());
}
