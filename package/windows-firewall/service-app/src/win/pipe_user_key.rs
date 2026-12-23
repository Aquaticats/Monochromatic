//! What:
//!     Finding the user of a connected pipe client from its token or its process owner.
//! Why:
//!     A client can choose an anonymous or dynamic connection context,
//!     so its place key must come from its process owner when the token is hidden.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function clientConnectionKey(handle: HANDLE): string
//! ```

/// What:
///     `windows::Win32::Foundation::{ CloseHandle, HANDLE }` own and release native handles.
/// Why:
///     The thread token,
///     process handle and client token are closed once each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle type.
/// ```
use windows::Win32::Foundation::{
    CloseHandle,
    HANDLE,
};
/// What:
///     `windows::Win32::Security::{ GetTokenInformation, PSID, RevertToSelf, TOKEN_QUERY, TokenImpersonationLevel, TokenUser }`
///     read the connected client's user SID and impersonation level.
/// Why:
///     The thread token and the client process token both yield the user SID this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 client token calls.
/// ```
use windows::Win32::Security::{
    GetTokenInformation,
    PSID,
    RevertToSelf,
    TOKEN_QUERY,
    TokenImpersonationLevel,
    TokenUser,
};
/// What:
///     `windows::Win32::System::Pipes::{ GetNamedPipeClientProcessId, ImpersonateNamedPipeClient }`
///     identify the client thread and the process that owns the pipe handle.
/// Why:
///     The process owner cannot be chosen by the client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 named pipe client calls.
/// ```
use windows::Win32::System::Pipes::{
    GetNamedPipeClientProcessId,
    ImpersonateNamedPipeClient,
};
/// What:
///     `windows::Win32::System::Threading::{ GetCurrentThread, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION }`
///     open the thread token and the client process token.
/// Why:
///     The token SID identifies the user behind the connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 process and thread token calls.
/// ```
use windows::Win32::System::Threading::{
    GetCurrentThread,
    OpenProcess,
    OpenProcessToken,
    OpenThreadToken,
    PROCESS_QUERY_LIMITED_INFORMATION,
};

/// What:
///     `AlignedTokenBuffer` holds one TOKEN_USER record with the alignment the API needs.
/// Why:
///     An unaligned byte buffer made Windows write a record Rust could not read safely.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A 16-byte aligned buffer for TOKEN_USER.
/// ```
#[repr(align(16))]
struct AlignedTokenBuffer {
    /// The raw bytes Windows fills with TOKEN_USER.
    bytes: [u8; 256],
}

/// What:
///     `sid_from_token` reads the user SID text from one open token handle.
/// Why:
///     Both the thread token and the client process token yield the same hex key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sidFromToken(token: HANDLE): string | undefined
/// ```
fn sid_from_token(token: HANDLE) -> Option<String> {
    let mut buffer = AlignedTokenBuffer {
        bytes: [0u8; 256],
    };
    let mut returned: u32 = 0;
    // SAFETY: the aligned buffer receives one TOKEN_USER record and the token is valid.
    let read = unsafe {
        GetTokenInformation(
            token,
            TokenUser,
            Some(buffer.bytes.as_mut_ptr().cast()),
            buffer.bytes.len() as u32,
            &mut returned,
        )
    };
    if read.is_err() {
        return None;
    }
    // SAFETY: the aligned buffer holds TOKEN_USER with a valid SID pointer.
    let sid: PSID = unsafe {
        (*(buffer
            .bytes
            .as_ptr()
            .cast::<windows::Win32::Security::TOKEN_USER>()))
        .User
        .Sid
    };
    if sid.0.is_null() {
        return None;
    }
    // SAFETY: the first two bytes are the SID revision and subauthority count.
    let count: usize = unsafe { *(sid.0.cast::<u8>().add(1)) } as usize;
    let length: usize = 8 + 4 * count;
    if length > buffer.bytes.len() {
        return None;
    }
    // SAFETY: the SID has 8 + 4*count bytes allocated in the token buffer.
    let bytes: &[u8] = unsafe { std::slice::from_raw_parts(sid.0.cast::<u8>(), length) };
    let mut text: String = String::new();
    for byte in bytes {
        text.push_str(format!("{byte:02x}").as_str());
    }
    return Some(text);
}

/// What:
///     `client_thread_identity` reads the impersonated thread token's user SID.
/// Why:
///     A client using a normal impersonation level keeps its honest user bucket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clientThreadIdentity(handle: HANDLE): string | undefined
/// ```
fn client_thread_identity(handle: HANDLE) -> Option<String> {
    // SAFETY: the handle is a connected pipe instance owned by the listener.
    if unsafe { ImpersonateNamedPipeClient(handle) }.is_err() {
        return None;
    }
    let mut token: HANDLE = HANDLE::default();
    // SAFETY: the current thread is valid and the token handle is closed below.
    let opened = unsafe { OpenThreadToken(GetCurrentThread(), TOKEN_QUERY, true, &mut token) };
    let mut key: Option<String> = None;
    if opened.is_ok() {
        let mut level: u32 = 0;
        let mut level_returned: u32 = 0;
        // SAFETY: the buffer is one impersonation level value and the token is valid.
        let level_read = unsafe {
            GetTokenInformation(
                token,
                TokenImpersonationLevel,
                Some((&raw mut level).cast()),
                std::mem::size_of::<u32>() as u32,
                &mut level_returned,
            )
        };
        if level_read.is_ok() && level != 0 {
            key = sid_from_token(token);
        }
        // SAFETY: the token came from OpenThreadToken and is closed once.
        let _ = unsafe { CloseHandle(token) };
    }
    // SAFETY: always give the thread's own token back after impersonation.
    let _ = unsafe { RevertToSelf() };
    return key;
}

/// What:
///     `client_process_owner` reads the user SID of the process that owns the pipe connection.
/// Why:
///     The client cannot choose its process owner,
///     so hidden identities still get a real user key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clientProcessOwner(handle: HANDLE): string | undefined
/// ```
pub(crate) fn client_process_owner(handle: HANDLE) -> Option<String> {
    let mut process_id: u32 = 0;
    // SAFETY: the pipe handle is connected and the out value receives the process id.
    if unsafe { GetNamedPipeClientProcessId(handle, &raw mut process_id) }.is_err()
        || process_id == 0
    {
        return None;
    }
    // SAFETY: the process id came from the connected pipe and is opened for one query.
    let process: HANDLE =
        match unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process_id) } {
            Ok(process) => process,
            Err(_) => return None,
        };
    let mut token: HANDLE = HANDLE::default();
    // SAFETY: the process handle is valid and the token handle is closed below.
    let opened = unsafe { OpenProcessToken(process, TOKEN_QUERY, &raw mut token) };
    let key: Option<String> = if opened.is_ok() {
        let sid: Option<String> = sid_from_token(token);
        // SAFETY: the token came from OpenProcessToken and is closed once.
        let _ = unsafe { CloseHandle(token) };
        sid
    } else {
        None
    };
    // SAFETY: the process handle came from OpenProcess and is closed once.
    let _ = unsafe { CloseHandle(process) };
    return key;
}

/// What:
///     `client_connection_key` returns the connection limit key for one connected client.
/// Why:
///     Honest clients get their user cap while hidden-identity clients get a small per-user cap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clientConnectionKey(handle: HANDLE): string
/// ```
pub(crate) fn client_connection_key(handle: HANDLE) -> String {
    let thread: Option<String> = client_thread_identity(handle);
    let owner: Option<String> = client_process_owner(handle);
    return crate::connection_keys::connection_key(thread.as_deref(), owner.as_deref());
}
