//! What:
//!     Connecting to a service pipe and checking its owner.
//! Why:
//!     Both service channels share one connect-and-owner-check path,
//!     so an ordinary user cannot answer under the service's pipe name first.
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
///     `windows::Win32::Foundation::{ CloseHandle, HANDLE, HLOCAL, LocalFree }` close a pipe handle
///     and free native memory.
/// Why:
///     A failed owner check closes the handle it opened,
///     and every parsed SID and the descriptor from `GetSecurityInfo` is freed once.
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
///     `windows::Win32::Storage::FileSystem` supplies `CreateFileW`,
///     `FILE_FLAG_OVERLAPPED` and `OPEN_EXISTING`,
///     the `FILE_READ_*` and `FILE_WRITE_*` access rights,
///     `READ_CONTROL`,
///     `SYNCHRONIZE`,
///     `SECURITY_SQOS_PRESENT` and `SECURITY_IDENTIFICATION`.
/// Why:
///     `connect_named_pipe` opens an existing pipe overlapped for timed I/O
///     and asks Windows for an identification-only token,
///     so a false server cannot act as the caller.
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
///     `windows::core::{ HSTRING, PCWSTR }` are the `windows` crate's UTF-16 string types:
///     `HSTRING` owns the UTF-16 buffer,
///     while `PCWSTR` is a borrowed pointer to UTF-16 code units
///     that a Win32 call reads only during that call.
/// Why:
///     This file passes a pipe name and each SID text as wide strings to `CreateFileW`,
///     `WaitNamedPipeW` and `ConvertStringSidToSidW`,
///     which take a `PCWSTR` borrowed from an `HSTRING` that outlives the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A native addon converts a JS string with Buffer.from(text, 'utf16le').
/// const wide = new Uint16Array(Array.from(text, (c) => c.charCodeAt(0)));
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `crate::client::{ CLIENT_TIME_LIMIT_SECONDS, ClientError, TRUSTED_PIPE_SIDS, remaining_millis }`
///     are the time limit,
///     the failure type,
///     the allowed owner SID texts
///     and the conversion from a deadline to remaining milliseconds.
/// Why:
///     Connecting shares the client time limit and failure values,
///     compares the pipe owner against `TRUSTED_PIPE_SIDS`
///     and asks `remaining_millis` how much of the limit is left before a retry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CLIENT_TIME_LIMIT_SECONDS, ClientError, TRUSTED_PIPE_SIDS, remainingMillis } from './client';
/// ```
use crate::client::{
    CLIENT_TIME_LIMIT_SECONDS,
    ClientError,
    TRUSTED_PIPE_SIDS,
    remaining_millis,
};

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
    // What: `Vec::new()` is an empty growable list of `PSID` pointers,
    // the SID values this check compares the owner against.
    // Why: Each parsed SID must be kept so it can be freed after the comparison.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sids: PSID[] = [];
    // ```
    let mut sids: Vec<PSID> = Vec::new();
    // What: `for text in TRUSTED_PIPE_SIDS` loops over the two SID texts,
    // borrowing each as `&str`.
    // Why: The system account and administrators are the two allowed owners.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const text of TRUSTED_PIPE_SIDS) { ... }
    // ```
    for text in TRUSTED_PIPE_SIDS {
        // What: `HSTRING::from(text)` allocates an owned UTF-16 copy of the SID text.
        // Why: `ConvertStringSidToSidW` reads UTF-16, and the buffer must outlive the call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const wide: HSTRING = toUtf16(text);
        // ```
        let wide: HSTRING = HSTRING::from(text);
        // What: `PSID::default()` is a null SID pointer the call fills in.
        // Why: `ConvertStringSidToSidW` writes the parsed SID through `&mut sid`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let sid: PSID = null;
        // ```
        let mut sid: PSID = PSID::default();
        // What: `if let Err(error) = unsafe { ConvertStringSidToSidW(...) }` runs the error
        // block only when parsing fails;
        // `PCWSTR(wide.as_ptr())` borrows the `HSTRING`'s pointer as a `PCWSTR`,
        // and `&mut sid` lends the SID slot for writing.
        // Why: A bad SID text must free the SIDs already parsed before returning.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const parsed = convertStringSidToSidW(widePtr, sid);
        // if (parsed instanceof Error) { ... }
        // ```
        // SAFETY: the text outlives the call and the result is freed by the caller.
        if let Err(error) = unsafe { ConvertStringSidToSidW(PCWSTR(wide.as_ptr()), &mut sid) } {
            // What: `free_sids(sids)` takes ownership of the list and frees every SID in it.
            // Why: A partial list would leak allocations on the failure path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // freeSids(sids);
            // ```
            free_sids(sids);
            // What: `format!("...{text}...{error}")` builds the owned failure sentence.
            // `Err(ClientError::Pipe(...))` wraps it as the pipe failure case.
            // Why: The caller sees which SID text failed and Windows' explanation.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return Err(ClientError.Pipe(`cannot parse the trusted SID ${text}: ${error}`));
            // ```
            return Err(ClientError::Pipe(format!(
                "cannot parse the trusted SID {text}: {error}"
            )));
        }
        // What: `sids.push(sid)` moves the parsed SID into the list.
        // Why: The caller compares the owner against every parsed SID.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sids.push(sid);
        // ```
        sids.push(sid);
    }
    // What: `Ok(sids)` wraps the parsed SID list as success.
    // Why: All allowed SIDs parsed and are ready for comparison.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return sids;
    // ```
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
    // What: `for sid in sids` takes ownership of each `PSID` in turn,
    // so the list cannot be used after it is freed.
    // Why: Every parsed SID must be freed exactly once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const sid of sids) { ... }
    // ```
    for sid in sids {
        // What: `unsafe { LocalFree(Some(HLOCAL(sid.0))) }` wraps the SID pointer
        // in `Some(HLOCAL(...))` for Win32 and frees it; `let _ =` discards the result.
        // Why: The allocation belongs to this call once the comparison ended.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // localFree(sid);
        // ```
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
    // What: `owner` is a `PSID` slot the security lookup fills with the pipe owner;
    // `descriptor` receives the security descriptor owning that SID.
    // Why: Both out values must stay alive until this function finished freeing them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let owner: PSID = null;
    // let descriptor: PSECURITY_DESCRIPTOR = null;
    // ```
    let mut owner: PSID = PSID::default();
    let mut descriptor: PSECURITY_DESCRIPTOR = PSECURITY_DESCRIPTOR::default();
    // What: `GetSecurityInfo(...)` reads the kernel object's owner;
    // `Some(&mut owner)` and `Some(&mut descriptor)` lend the output slots,
    // while the three `None`s omit the other SID and group parts.
    // Why: The owner SID is the only fact the trust check needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = getSecurityInfo(handle, SE_KERNEL_OBJECT, OWNER_SECURITY_INFORMATION, owner, null, null, null, descriptor);
    // ```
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
    // What: `status != windows::Win32::Foundation::ERROR_SUCCESS` checks the returned
    // Windows status code against success.
    // Why: A failed lookup has no owner SID to compare.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (status !== ERROR_SUCCESS) return Err(...);
    // ```
    if status != windows::Win32::Foundation::ERROR_SUCCESS {
        // What: `format!("...{}", status.0)` puts the numeric status into the message;
        // `Err(ClientError::Pipe(...))` wraps it as the pipe failure case.
        // Why: The person sees which Windows error stopped the owner check.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Err(ClientError.Pipe(`cannot read the pipe owner: Windows error ${status.code}`));
        // ```
        return Err(ClientError::Pipe(format!(
            "cannot read the pipe owner: Windows error {}",
            status.0
        )));
    }
    // What: `trusted_sids()?` parses the allowed SIDs and propagates a parse error.
    // Why: The check compares the owner against both allowed SIDs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trusted: PSID[] = trustedSids();
    // ```
    let trusted: Vec<PSID> = trusted_sids()?;
    // What: `allowed` starts false and is set true if any allowed SID equals the owner.
    // Why: The pipe is trusted only when its owner is one of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let allowed = false;
    // ```
    let mut allowed: bool = false;
    // What: `for sid in &trusted` borrows the SID list so it can still be freed after the loop;
    // `*sid` dereferences the borrowed SID pointer.
    // Why: Each parsed SID is compared until one matches.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const sid of trusted) { ... }
    // ```
    for sid in &trusted {
        // What: `EqualSid(owner, *sid)` compares two SIDs and `.is_ok()` tests the Win32 result.
        // Why: A matching SID makes the pipe's owner trusted.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (equalSid(owner, sid)) { allowed = true; }
        // ```
        // SAFETY: both SIDs are valid while the descriptor lives.
        if unsafe { EqualSid(owner, *sid) }.is_ok() {
            // What: Mark the owner as trusted.
            // Why: The check below accepts the pipe only when this is true.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // allowed = true;
            // ```
            allowed = true;
        }
    }
    // What: `free_sids(trusted)` frees every parsed SID after the comparison.
    // Why: None of them is needed once the owner is checked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // freeSids(trusted);
    // ```
    free_sids(trusted);
    // What: `unsafe { LocalFree(Some(HLOCAL(descriptor.0))) }` frees the security descriptor;
    // `let _ =` discards its result.
    // Why: The descriptor holds the owner SID and was allocated by `GetSecurityInfo`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // localFree(descriptor);
    // ```
    // SAFETY: the descriptor came from GetSecurityInfo and is freed once.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(descriptor.0)));
    }
    // What: `if !allowed` runs when no allowed SID matched the pipe owner.
    // Why: A pipe owned by an ordinary account may be a false server.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!allowed) return Err(ClientError.UntrustedOwner(...));
    // ```
    if !allowed {
        // What: `"...".to_string()` allocates an owned `String` from the literal;
        // `Err(ClientError::UntrustedOwner(...))` wraps it as the refusal case.
        // Why: The caller reports which kind of pipe was refused.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Err(ClientError.UntrustedOwner('an account other than the system account or administrators'));
        // ```
        return Err(ClientError::UntrustedOwner(
            "an account other than the system account or administrators".to_string(),
        ));
    }
    // What: `Ok(())` is success with no value.
    // Why: The pipe owner is trusted and the connection may proceed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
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
    // What: `Instant::now() + Duration::from_secs(CLIENT_TIME_LIMIT_SECONDS)` sets the deadline
    // the retry loop must not pass.
    // Why: The client never waits past the protocol time limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = Date.now() + CLIENT_TIME_LIMIT_SECONDS * 1000;
    // ```
    let deadline: Instant = Instant::now() + Duration::from_secs(CLIENT_TIME_LIMIT_SECONDS);
    // What: `HSTRING::from(name)` allocates an owned UTF-16 copy of the pipe name.
    // Why: Every retry passes the same name as a `PCWSTR`, and the buffer must outlive each call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wide: HSTRING = toUtf16(name);
    // ```
    let wide: HSTRING = HSTRING::from(name);
    // What: `loop { ... }` retries until a handle is returned or an error ends it.
    // Why: The service may be creating its next pipe instance when the caller arrives.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { ... }
    // ```
    loop {
        // What: `CreateFileW(...)` opens the named pipe;
        // the `|`-combined access rights ask for read and write data,
        // read and write attributes, `READ_CONTROL` and `SYNCHRONIZE`;
        // `FILE_SHARE_NONE` keeps other handles out,
        // `OPEN_EXISTING` connects to an existing pipe,
        // and `FILE_FLAG_OVERLAPPED | SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION`
        // asks for overlapped I/O with an identification-only token.
        // Why: The pipe must be the existing service pipe and never grant the caller extra rights.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const created = createFileW(widePtr, FILE_READ_DATA | ..., FILE_SHARE_NONE, null, OPEN_EXISTING, FILE_FLAG_OVERLAPPED | SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION, null);
        // ```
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
        // What: `match created` chooses the open or error arm for the `Result`.
        // Why: A failed open may be a busy pipe worth retrying, or a missing service.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (created instanceof Error) { ... } else { ... }
        // ```
        match created {
            // What: `Ok(handle)` is the success variant, holding the opened pipe handle.
            // Why: The owner check runs before this handle is handed to the caller.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // handle is the opened HANDLE
            // ```
            Ok(handle) => {
                // What: `if let Err(error) = check_pipe_owner(handle)` checks the owner and
                // binds the refusal error.
                // Why: A false server pipe must never receive a request.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const ownerError = checkPipeOwner(handle);
                // if (ownerError) { ... }
                // ```
                if let Err(error) = check_pipe_owner(handle) {
                    // What: `unsafe { CloseHandle(handle) }` closes the handle just opened;
                    // `let _ =` discards the close result.
                    // Why: A refused pipe would leak its handle without this close.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // closeHandle(handle);
                    // ```
                    // SAFETY: the handle was just opened and is closed once.
                    unsafe {
                        let _ = CloseHandle(handle);
                    }
                    // What: `Err(error)` returns the owner refusal to the caller.
                    // Why: The caller must refuse the pipe for the same reason.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return Err(ownerError);
                    // ```
                    return Err(error);
                }
                // What: `Ok(handle)` wraps the trusted pipe handle as success.
                // Why: The connection is open and its owner is trusted.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return handle;
                // ```
                return Ok(handle);
            }
            // What: `Err(error)` is the failure variant, holding the Win32 error.
            // Why: A missing service or busy pipe is reported or retried.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // error is the Win32 error
            // ```
            Err(error) => {
                // What: `error.code().0` reads the signed 32-bit HRESULT;
                // `as i32` casts the hex constant to the same type.
                // Why: The two Windows codes below decide whether to retry or report.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const code = error.code;
                // ```
                let code: i32 = error.code().0;
                // What: `0x8007_00e7` is the HRESULT of `ERROR_PIPE_BUSY`;
                // `busy` records whether every instance was taken.
                // Why: A busy pipe can be waited for and retried.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const busy = code === 0x800700e7;
                // ```
                let busy: bool = code == 0x8007_00e7u32 as i32;
                // What: `0x8007_0002` is the HRESULT of `ERROR_FILE_NOT_FOUND`.
                // Why: No pipe of that name means the service is not running.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (code === 0x80070002) return Err(ClientError.NotRunning);
                // ```
                if code == 0x8007_0002u32 as i32 {
                    // What: `Err(ClientError::NotRunning)` reports the missing service.
                    // Why: Commands tell the person the service is not started.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return Err(ClientError.NotRunning);
                    // ```
                    return Err(ClientError::NotRunning);
                }
                // What: `let Some(left) = remaining_millis(deadline) else { ... }`
                // leaves the loop when no time is left;
                // the `else` block reports `Busy` or `NotRunning`.
                // Why: Retrying after the deadline would break the time limit.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const left = remainingMillis(deadline);
                // if (left === undefined) return Err(busy ? ClientError.Busy : ClientError.NotRunning);
                // ```
                let Some(left) = remaining_millis(deadline) else {
                    // What: `busy` selects which failure the caller sees at the deadline.
                    // Why: A pipe that stayed busy reports busy; anything else reports not running.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (busy) return Err(ClientError.Busy);
                    // ```
                    if busy {
                        return Err(ClientError::Busy);
                    }
                    return Err(ClientError::NotRunning);
                };
                // What: `if busy` runs only for a taken pipe;
                // `WaitNamedPipeW(PCWSTR(wide.as_ptr()), left.min(200))` waits for the pipe
                // up to the smaller of the remaining time and 200 milliseconds;
                // `let _ =` discards the wait result and `continue` retries the open.
                // Why: A short bounded wait lets another command finish and free an instance.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (busy) {
                //   await waitNamedPipe(widePtr, Math.min(left, 200));
                //   continue;
                // }
                // ```
                if busy {
                    // SAFETY: the wide name outlives the call; waiting up to the remaining limit.
                    let _ = unsafe { WaitNamedPipeW(PCWSTR(wide.as_ptr()), left.min(200)) };
                    continue;
                }
                // What: `error.message()` copies Windows' text; `Err(ClientError::Pipe(...))`
                // wraps it as the pipe failure case.
                // Why: Any other open failure keeps Windows' explanation.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return Err(ClientError.Pipe(error.message));
                // ```
                return Err(ClientError::Pipe(error.message()));
            }
        }
    }
}
