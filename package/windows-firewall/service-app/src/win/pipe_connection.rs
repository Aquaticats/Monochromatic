//! What:
//!     One connected pipe's timed byte stream,
//!     creation,
//!     rights check and reply sending.
//! Why:
//!     The pipe connection work lives in a sibling file under the repository line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Pipe connection helpers.
//! ```

/// What:
///     `std::io::{ ErrorKind, Read, Write }` are the byte-stream traits and error kinds the timed pipe uses.
/// Why:
///     The shared frame helpers read and write through the timed pipe wrapper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Readable, Writable } from 'node:stream';
/// ```
use std::io::{
    ErrorKind,
    Read,
    Write,
};
/// What:
///     `std::thread` sleeps between availability polls for a slow client.
/// Why:
///     A client sending nothing must not spin the worker thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Worker thread sleep for pipe polling.
/// ```
use std::thread;
/// What:
///     `std::time::{ Duration, Instant }` bound one connection's send and reply window.
/// Why:
///     Every connection has a deadline for sending its message and reading its reply.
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
///     `crate::win::pipe::ChannelKind` says whether a request arrived on the read or changing pipe.
/// Why:
///     The channel allowed-request check compares request kinds against the pipe kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChannelKind } from './pipe';
/// ```
use crate::win::pipe::ChannelKind;
/// What:
///     `wfwc_service_messages::{ PROTOCOL_VERSION, Reply, Request, ServerMessage, encode_server_message, write_frame }`
///     are the versioned reply values and framing helpers.
/// Why:
///     Connection code refuses or answers with the shared message values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::{
    PROTOCOL_VERSION,
    Reply,
    Request,
    ServerMessage,
    encode_server_message,
    write_frame,
};
/// What:
///     `windows::Win32::Foundation::{ CloseHandle, ERROR_SUCCESS, HANDLE, HLOCAL, LocalFree, INVALID_HANDLE_VALUE }`
///     own and release native handles and converted descriptors.
/// Why:
///     Pipe instance creation and the client token check release every native value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle and memory helpers.
/// ```
use windows::Win32::Foundation::{
    CloseHandle,
    HANDLE,
    HLOCAL,
    INVALID_HANDLE_VALUE,
    LocalFree,
};
/// What:
///     `windows::Win32::Security::Authorization::{ ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1 }`
///     build the pipe permission descriptor from SDDL.
/// Why:
///     Each channel gets its one explicit permission list at pipe creation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 SDDL conversion.
/// ```
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW,
    SDDL_REVISION_1,
};
/// What:
///     `windows::Win32::Security::{ GetTokenInformation, PSECURITY_DESCRIPTOR, RevertToSelf, SECURITY_ATTRIBUTES, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation }`
///     read the connected client's raised-rights token and hold the pipe descriptor.
/// Why:
///     The changing channel checks the client token and the pipe creation takes its DACL.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 security calls and descriptor wrapper.
/// ```
use windows::Win32::Security::{
    GetTokenInformation,
    PSECURITY_DESCRIPTOR,
    RevertToSelf,
    SECURITY_ATTRIBUTES,
    TOKEN_ELEVATION,
    TOKEN_QUERY,
    TokenElevation,
};
/// What:
///     `windows::Win32::Storage::FileSystem::{ PIPE_ACCESS_DUPLEX, ReadFile, WriteFile }` create and move bytes on one pipe.
/// Why:
///     The timed pipe handles one two-way byte stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 pipe I/O calls.
/// ```
use windows::Win32::Storage::FileSystem::{
    PIPE_ACCESS_DUPLEX,
    ReadFile,
    WriteFile,
};
/// What:
///     `windows::Win32::System::Pipes::{ CreateNamedPipeW, ImpersonateNamedPipeClient, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS, PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT, PeekNamedPipe }`
///     create a local pipe,
///     reject remote clients,
///     peek bytes and impersonate the client.
/// Why:
///     The channel rules use these pipe primitives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 named pipe calls and flags.
/// ```
use windows::Win32::System::Pipes::{
    CreateNamedPipeW,
    ImpersonateNamedPipeClient,
    PIPE_READMODE_BYTE,
    PIPE_REJECT_REMOTE_CLIENTS,
    PIPE_TYPE_BYTE,
    PIPE_UNLIMITED_INSTANCES,
    PIPE_WAIT,
    PeekNamedPipe,
};
/// What:
///     `windows::Win32::System::Threading::{ GetCurrentThread, OpenThreadToken }` open the impersonated client token.
/// Why:
///     The changing channel checks the token of the connected client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 thread token calls.
/// ```
use windows::Win32::System::Threading::{
    GetCurrentThread,
    OpenThreadToken,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR }` own and lend UTF-16 strings.
/// Why:
///     Pipe creation takes wide names and SDDL text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // UTF-16 string helpers for the Win32 boundary.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `PIPE_BUFFER_BYTES` is the kernel buffer size for one pipe direction.
/// Why:
///     A full answers reply fits without stalling the writer on ordinary replies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PIPE_BUFFER_BYTES = 64 * 1024;
/// ```
const PIPE_BUFFER_BYTES: u32 = 64 * 1024;

/// What:
///     `create_pipe_instance` builds one local byte-mode pipe instance with the given SDDL permission list.
/// Why:
///     Each accepted connection gets a fresh instance whose permissions match its channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createPipeInstance(pipeName: string, sddl: string): HANDLE
/// ```
pub(crate) fn create_pipe_instance(
    pipe_name: &str,
    sddl: &str,
) -> Result<HANDLE, String> {
    let mut descriptor: PSECURITY_DESCRIPTOR = PSECURITY_DESCRIPTOR::default();
    let wide_sddl: HSTRING = HSTRING::from(sddl);
    // SAFETY: the SDDL string outlives the call and the descriptor is freed below.
    let converted = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            PCWSTR(wide_sddl.as_ptr()),
            SDDL_REVISION_1,
            &mut descriptor,
            None,
        )
    };
    if let Err(error) = converted {
        return Err(format!("cannot build the pipe permission list: {error}"));
    }
    let attrs: SECURITY_ATTRIBUTES = SECURITY_ATTRIBUTES {
        nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: descriptor.0,
        bInheritHandle: windows::core::BOOL(0),
    };
    let name: HSTRING = HSTRING::from(pipe_name);
    let mode = PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS;
    // SAFETY: the name, attributes and descriptor all outlive the creation call.
    let handle: HANDLE = unsafe {
        CreateNamedPipeW(
            PCWSTR(name.as_ptr()),
            PIPE_ACCESS_DUPLEX,
            mode,
            PIPE_UNLIMITED_INSTANCES,
            PIPE_BUFFER_BYTES,
            PIPE_BUFFER_BYTES,
            0,
            Some(&attrs),
        )
    };
    // SAFETY: the descriptor was allocated by the conversion and is freed once.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(descriptor.0)));
    }
    if handle == INVALID_HANDLE_VALUE {
        return Err("cannot create a service pipe".to_string());
    }
    return Ok(handle);
}
/// What:
///     `client_has_raised_rights` reports whether the connected client's token is elevated.
/// Why:
///     The changing channel refuses a non-elevated administrator before reading any request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clientHasRaisedRights(pipe: HANDLE): boolean
/// ```
pub(crate) fn client_has_raised_rights(handle: HANDLE) -> bool {
    // SAFETY: the handle is a connected pipe instance owned by this worker.
    if unsafe { ImpersonateNamedPipeClient(handle) }.is_err() {
        return false;
    }
    let mut token: HANDLE = HANDLE::default();
    // SAFETY: the current thread is valid and the token handle is closed below.
    let opened = unsafe { OpenThreadToken(GetCurrentThread(), TOKEN_QUERY, true, &mut token) };
    let mut elevated: bool = false;
    if opened.is_ok() {
        let mut elevation: TOKEN_ELEVATION = TOKEN_ELEVATION::default();
        let mut returned: u32 = 0;
        // SAFETY: the buffer is one TOKEN_ELEVATION value and the token is valid.
        let read = unsafe {
            GetTokenInformation(
                token,
                TokenElevation,
                Some((&raw mut elevation).cast()),
                std::mem::size_of::<TOKEN_ELEVATION>() as u32,
                &mut returned,
            )
        };
        elevated = read.is_ok() && elevation.TokenIsElevated != 0;
        // SAFETY: the token came from OpenThreadToken and is closed once.
        unsafe {
            let _ = CloseHandle(token);
        }
    }
    // SAFETY: always give the thread's own token back after impersonation.
    let _ = unsafe { RevertToSelf() };
    return elevated;
}
/// What:
///     `TimedPipe` reads and writes one connected pipe handle under a single send-or-reply deadline.
/// Why:
///     The shared frame helpers need ordinary Read and Write implementations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TimedPipe implements Readable, Writable { constructor(handle: HANDLE, deadline: number) }
/// ```
pub(crate) struct TimedPipe {
    /// The connected pipe instance owned by the worker.
    pub(crate) handle: HANDLE,
    /// The instant after which reading or writing ends the connection.
    pub(crate) deadline: Instant,
}
/// What:
///     `impl Read for TimedPipe` waits for bytes with PeekNamedPipe and a short sleep until the deadline.
/// Why:
///     A client sending nothing must be disconnected after the time limit,
///     not block a worker forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// read(buffer: Uint8Array): number
/// ```
impl Read for TimedPipe {
    /// What:
    ///     `read` takes whatever bytes are already available,
    ///     or times out at the deadline.
    /// Why:
    ///     `read_frame` calls this through `read_exact` until the whole frame arrives.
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
        loop {
            if Instant::now() >= self.deadline {
                return Err(std::io::Error::new(
                    ErrorKind::TimedOut,
                    "the client sent too little within the time limit",
                ));
            }
            let mut available: u32 = 0;
            // SAFETY: the handle is connected and the out parameter receives the byte count.
            let peek =
                unsafe { PeekNamedPipe(self.handle, None, 0, None, Some(&mut available), None) };
            if let Err(error) = peek {
                return Err(std::io::Error::other(format!(
                    "the client connection failed: {error}"
                )));
            }
            if available == 0 {
                thread::sleep(Duration::from_millis(5));
                continue;
            }
            let wanted: usize = std::cmp::min(available as usize, buffer.len());
            let mut got: u32 = 0;
            // SAFETY: the handle is connected and the slice has room for wanted bytes.
            let read = unsafe {
                ReadFile(
                    self.handle,
                    Some(&mut buffer[..wanted]),
                    Some(&mut got),
                    None,
                )
            };
            if let Err(error) = read {
                return Err(std::io::Error::other(format!(
                    "the client connection failed: {error}"
                )));
            }
            if got == 0 {
                return Err(std::io::Error::from(ErrorKind::UnexpectedEof));
            }
            return Ok(got as usize);
        }
    }
}
/// What:
///     `impl Write for TimedPipe` writes bytes to the connected pipe while its deadline has not passed.
/// Why:
///     `write_frame` sends the versioned reply through this writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// write(buffer: Uint8Array): number
/// ```
impl Write for TimedPipe {
    /// What:
    ///     `write` sends one chunk of the reply and returns its byte count.
    /// Why:
    ///     `write_all` loops over chunks until the full frame is sent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// write(buffer: Uint8Array): number
    /// ```
    fn write(
        &mut self,
        buffer: &[u8],
    ) -> std::io::Result<usize> {
        if Instant::now() >= self.deadline {
            return Err(std::io::Error::new(
                ErrorKind::TimedOut,
                "the client took too long to read its reply",
            ));
        }
        let mut written: u32 = 0;
        // SAFETY: the handle is connected and the slice is valid for the call.
        let write = unsafe { WriteFile(self.handle, Some(buffer), Some(&mut written), None) };
        if let Err(error) = write {
            return Err(std::io::Error::other(format!(
                "the client connection failed: {error}"
            )));
        }
        return Ok(written as usize);
    }

    /// What:
    ///     `flush` does nothing because each pipe write reaches the kernel immediately.
    /// Why:
    ///     `write_frame` flushes after its two writes and the pipe has no user-space buffer.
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
///     `refused_message` builds a refused reply envelope in the current protocol version.
/// Why:
///     Nonsense,
///     an unknown version or a disallowed channel gets a plain refusal instead of silence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusedMessage(reason: string): ServerMessage
/// ```
pub(crate) fn refused_message(reason: String) -> ServerMessage {
    return ServerMessage {
        version: PROTOCOL_VERSION,
        reply: Reply::Refused {
            reason,
        },
    };
}
/// What:
///     `send_reply` encodes and writes one reply envelope within the worker's reply window.
/// Why:
///     Every client receives exactly one versioned reply or its connection closes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sendReply(pipe: TimedPipe, reply: ServerMessage): void
/// ```
pub(crate) fn send_reply(
    pipe: &mut TimedPipe,
    reply: ServerMessage,
) {
    let body: Vec<u8> = match encode_server_message(&reply) {
        Ok(body) => body,
        Err(_) => return,
    };
    let _written = write_frame(pipe, body.as_slice());
}
/// What:
///     `request_allowed_on_channel` says whether one request belongs on the channel it arrived on.
/// Why:
///     The read pipe never changes state and the changing pipe never serves read requests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requestAllowedOnChannel(request: Request, channel: ChannelKind): boolean
/// ```
pub(crate) fn request_allowed_on_channel(
    request: &Request,
    channel: ChannelKind,
) -> bool {
    let is_change: bool = matches!(
        request,
        Request::PutAnswer { .. }
            | Request::DeleteAnswer { .. }
            | Request::ChangeAnswer { .. }
            | Request::OpenPort { .. }
            | Request::DeleteOtherRule { .. }
            | Request::ChangeOtherRule { .. }
            | Request::Undo
            | Request::SwitchRecordingOn
    );
    return match channel {
        ChannelKind::Read => !is_change,
        ChannelKind::Change => is_change,
    };
}
