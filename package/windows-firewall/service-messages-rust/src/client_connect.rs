//! What:
//!     Connecting to a service pipe and checking its owner.
//! Why:
//!     The connection code lives in a sibling file under the repository line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function connectNamedPipe(name: string): HANDLE
//! export function checkPipeOwner(handle: HANDLE): void
//! ```

/// What:
///     `std::time::{ Duration, Instant }` bound connecting and its retry loop.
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
///     `windows::Win32::Foundation::{ CloseHandle, HANDLE, HLOCAL, LocalFree, ERROR_SUCCESS }` release handles and SIDs.
/// Why:
///     A failed owner check closes its handle and every parsed SID is freed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle and memory helpers.
/// ```
use windows::Win32::Foundation::{
    CloseHandle,
    HANDLE,
    HLOCAL,
    LocalFree,
};
/// What:
///     `windows::Win32::Security::Authorization::{ ConvertStringSidToSidW, GetSecurityInfo, SE_KERNEL_OBJECT }`
///     read the pipe object's owner SID.
/// Why:
///     A false pipe created by an ordinary user is refused before sending anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 owner lookup.
/// ```
use windows::Win32::Security::Authorization::{
    ConvertStringSidToSidW,
    GetSecurityInfo,
    SE_KERNEL_OBJECT,
};
/// What:
///     `windows::Win32::Security::{ EqualSid, OWNER_SECURITY_INFORMATION, PSECURITY_DESCRIPTOR, PSID }`
///     compare the owner SID with the trusted SIDs.
/// Why:
///     Only a pipe owned by the system account or administrators is trusted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 SID comparisons.
/// ```
use windows::Win32::Security::{
    EqualSid,
    OWNER_SECURITY_INFORMATION,
    PSECURITY_DESCRIPTOR,
    PSID,
};
/// What:
///     `windows::Win32::Storage::FileSystem::{ CreateFileW, FILE_FLAG_OVERLAPPED, FILE_SHARE_NONE, GENERIC_READ, GENERIC_WRITE, OPEN_EXISTING, SECURITY_IDENTIFICATION, SECURITY_SQOS_PRESENT }`
///     open the pipe with identification-only security and overlapped I/O.
/// Why:
///     A false server cannot act as the caller and reads and writes keep the time limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 pipe open call.
/// ```
use windows::Win32::Storage::FileSystem::{
    CreateFileW,
    FILE_FLAG_OVERLAPPED,
    FILE_READ_ATTRIBUTES,
    FILE_READ_DATA,
    FILE_WRITE_ATTRIBUTES,
    FILE_WRITE_DATA,
    OPEN_EXISTING,
    READ_CONTROL,
    SECURITY_IDENTIFICATION,
    SECURITY_SQOS_PRESENT,
    SYNCHRONIZE,
};
/// What:
///     `windows::Win32::System::Pipes::WaitNamedPipeW` waits for a busy pipe before retrying.
/// Why:
///     A command that starts while the service is creating instances connects shortly after.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 named-pipe wait call.
/// ```
use windows::Win32::System::Pipes::WaitNamedPipeW;
/// What:
///     `windows::core::{ HSTRING, PCWSTR }` own and lend UTF-16 strings.
/// Why:
///     Pipe names and SID text pass as wide strings.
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
///     `crate::client::{ CLIENT_TIME_LIMIT_SECONDS, ClientError, remaining_millis }` are the time limit and failure type.
/// Why:
///     Connecting shares the client time limit and failure values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CLIENT_TIME_LIMIT_SECONDS, ClientError, remainingMillis } from './client';
/// ```
use crate::client::{
    CLIENT_TIME_LIMIT_SECONDS,
    ClientError,
    TRUSTED_PIPE_SIDS,
    remaining_millis,
};

/// What:
///     `TRUSTED_PIPE_SIDS` are the SIDs allowed to own a service pipe.
/// Why:
///     Only the system account and administrators may run the service pipe server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TRUSTED_PIPE_SIDS = ["S-1-5-18", "S-1-5-32-544"];
/// ```
/// What:
///     `trusted_sids` parses the allowed owner SIDs once per connection check.
/// Why:
///     The owner SID is compared against each allowed SID and then freed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trustedSids(): PSID[]
/// ```
fn trusted_sids() -> Result<Vec<PSID>, ClientError> {
    let mut sids: Vec<PSID> = Vec::new();
    for text in TRUSTED_PIPE_SIDS {
        let wide: HSTRING = HSTRING::from(text);
        let mut sid: PSID = PSID::default();
        // SAFETY: the text outlives the call and the result is freed by the caller.
        if let Err(error) = unsafe { ConvertStringSidToSidW(PCWSTR(wide.as_ptr()), &mut sid) } {
            free_sids(sids);
            return Err(ClientError::Pipe(format!(
                "cannot parse the trusted SID {text}: {error}"
            )));
        }
        sids.push(sid);
    }
    return Ok(sids);
}
/// What:
///     `free_sids` releases every SID parsed by `trusted_sids`.
/// Why:
///     Each parsed SID is an allocation freed exactly once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function freeSids(sids: PSID[]): void
/// ```
fn free_sids(sids: Vec<PSID>) {
    for sid in sids {
        // SAFETY: the SID came from ConvertStringSidToSidW and is freed once.
        unsafe {
            let _ = LocalFree(Some(HLOCAL(sid.0)));
        }
    }
}
/// What:
///     `check_pipe_owner` refuses a pipe whose owner is not the system account or administrators.
/// Why:
///     Any ordinary user could create a pipe of the service's name first;
///     sending to it would hand their request to a false server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkPipeOwner(handle: HANDLE): void
/// ```
pub(crate) fn check_pipe_owner(handle: HANDLE) -> Result<(), ClientError> {
    let mut owner: PSID = PSID::default();
    let mut descriptor: PSECURITY_DESCRIPTOR = PSECURITY_DESCRIPTOR::default();
    // SAFETY: the handle is open and the out values receive the owner and descriptor.
    let status = unsafe {
        GetSecurityInfo(
            handle,
            SE_KERNEL_OBJECT,
            OWNER_SECURITY_INFORMATION,
            Some(&mut owner),
            None,
            None,
            None,
            Some(&mut descriptor),
        )
    };
    if status != windows::Win32::Foundation::ERROR_SUCCESS {
        return Err(ClientError::Pipe(format!(
            "cannot read the pipe owner: Windows error {}",
            status.0
        )));
    }
    let trusted: Vec<PSID> = trusted_sids()?;
    let mut allowed: bool = false;
    for sid in &trusted {
        // SAFETY: both SIDs are valid while the descriptor lives.
        if unsafe { EqualSid(owner, *sid) }.is_ok() {
            allowed = true;
        }
    }
    free_sids(trusted);
    // SAFETY: the descriptor came from GetSecurityInfo and is freed once.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(descriptor.0)));
    }
    if !allowed {
        return Err(ClientError::UntrustedOwner(
            "an account other than the system account or administrators".to_string(),
        ));
    }
    return Ok(());
}
/// What:
///     `connect_named_pipe` connects to one service pipe inside the time limit and checks its owner.
/// Why:
///     Both channels share the same retry,
///     timeout,
///     security and owner check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectNamedPipe(name: string): HANDLE
/// ```
pub(crate) fn connect_named_pipe(name: &str) -> Result<HANDLE, ClientError> {
    let deadline: Instant = Instant::now() + Duration::from_secs(CLIENT_TIME_LIMIT_SECONDS);
    let wide: HSTRING = HSTRING::from(name);
    loop {
        // SAFETY: the wide name outlives the call and the handle is checked and owned below.
        let created = unsafe {
            CreateFileW(
                PCWSTR(wide.as_ptr()),
                FILE_READ_DATA.0
                    | FILE_WRITE_DATA.0
                    | FILE_READ_ATTRIBUTES.0
                    | FILE_WRITE_ATTRIBUTES.0
                    | READ_CONTROL.0
                    | SYNCHRONIZE.0,
                windows::Win32::Storage::FileSystem::FILE_SHARE_NONE,
                None,
                OPEN_EXISTING,
                FILE_FLAG_OVERLAPPED | SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION,
                None,
            )
        };
        match created {
            Ok(handle) => {
                if let Err(error) = check_pipe_owner(handle) {
                    // SAFETY: the handle was just opened and is closed once.
                    unsafe {
                        let _ = CloseHandle(handle);
                    }
                    return Err(error);
                }
                return Ok(handle);
            }
            Err(error) => {
                let code: i32 = error.code().0;
                let busy: bool = code == 0x8007_00e7u32 as i32;
                if code == 0x8007_0002u32 as i32 {
                    return Err(ClientError::NotRunning);
                }
                let Some(left) = remaining_millis(deadline) else {
                    if busy {
                        return Err(ClientError::Busy);
                    }
                    return Err(ClientError::NotRunning);
                };
                if busy {
                    // SAFETY: the wide name outlives the call; waiting up to the remaining limit.
                    let _ = unsafe { WaitNamedPipeW(PCWSTR(wide.as_ptr()), left.min(200)) };
                    continue;
                }
                return Err(ClientError::Pipe(error.message()));
            }
        }
    }
}
