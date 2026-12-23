//! What:
//!     The tokens and clean environment block used to start a program for the person at the PC:
//!     the system account moved into that person's session,
//!     that person's own token,
//!     and the two process-creation privileges a service needs.
//! Why:
//!     The window runs as the system account on the person's desktop,
//!     and raised rights for the permission command come from that person's own token.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function systemTokenForSession(sessionId: number): HANDLE
//! function userPrimaryToken(sessionId: number): HANDLE
//! function cleanEnvironmentBlock(): Uint16Array
//! ```

/// What:
///     `windows::Win32::Foundation::{ CloseHandle, HANDLE }` close token handles and hold Win32 handles.
/// Why:
///     Every token opened or duplicated here is closed exactly once.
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
///     `windows::Win32::Security::{ AdjustTokenPrivileges, DuplicateTokenEx, LookupPrivilegeValueW, LUID_AND_ATTRIBUTES, SE_PRIVILEGE_ENABLED, SecurityImpersonation, SetTokenInformation, TOKEN_ADJUST_PRIVILEGES, TOKEN_ALL_ACCESS, TOKEN_PRIVILEGES, TOKEN_QUERY, TokenPrimary, TokenSessionId }`
///     are the token calls that move the system token into a session and enable creation privileges.
/// Why:
///     CreateProcessAsUser needs a primary token for the right session and two enabled privileges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 token calls.
/// ```
use windows::Win32::Security::{
    AdjustTokenPrivileges,
    DuplicateTokenEx,
    LUID_AND_ATTRIBUTES,
    LookupPrivilegeValueW,
    SE_PRIVILEGE_ENABLED,
    SecurityImpersonation,
    SetTokenInformation,
    TOKEN_ADJUST_PRIVILEGES,
    TOKEN_ALL_ACCESS,
    TOKEN_PRIVILEGES,
    TOKEN_QUERY,
    TokenPrimary,
    TokenSessionId,
};
/// What:
///     `windows::Win32::System::RemoteDesktop::WTSQueryUserToken` reads the token of the signed-in user.
/// Why:
///     The permission command must start in that person's session as that person to ask Windows for raised rights.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 WTS user-token call.
/// ```
use windows::Win32::System::RemoteDesktop::WTSQueryUserToken;
/// What:
///     `windows::Win32::System::SystemInformation::GetWindowsDirectoryW` reads the Windows folder path.
/// Why:
///     The clean environment block is built from the Windows folder,
///     never from any user's variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 Windows-directory call.
/// ```
use windows::Win32::System::SystemInformation::GetWindowsDirectoryW;
/// What:
///     `windows::Win32::System::Threading::{ GetCurrentProcess, OpenProcessToken }` open this service's own system token.
/// Why:
///     The pop-up runs as the system account in the person's session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 process-token calls.
/// ```
use windows::Win32::System::Threading::{
    GetCurrentProcess,
    OpenProcessToken,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR }` own and lend UTF-16 text for privilege lookup.
/// Why:
///     LookupPrivilegeValueW takes wide privilege names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // UTF-16 string helpers for Win32 calls.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `SYSTEM_TOKEN_ACCESS` asks for every right `DuplicateTokenEx` and `SetTokenInformation` need.
/// Why:
///     The duplicated system token is made primary and moved to another session before use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SYSTEM_TOKEN_ACCESS = TOKEN_ALL_ACCESS;
/// ```
const SYSTEM_TOKEN_ACCESS: windows::Win32::Security::TOKEN_ACCESS_MASK = TOKEN_ALL_ACCESS;

/// What:
///     `enable_creation_privileges` enables the two privileges `CreateProcessAsUserW` needs.
/// Why:
///     A service starting a process under another token needs them enabled or Windows refuses with error 1314.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function enableCreationPrivileges(): void
/// ```
fn enable_creation_privileges() -> Result<(), String> {
    let mut token: HANDLE = HANDLE::default();
    // SAFETY: the current process handle is valid and the token handle is closed below.
    unsafe {
        OpenProcessToken(
            GetCurrentProcess(),
            TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
            &raw mut token,
        )
    }
    .map_err(|error| return format!("cannot open the service token: {error}"))?;
    let names: [&str; 2] = ["SeAssignPrimaryTokenPrivilege", "SeIncreaseQuotaPrivilege"];
    let mut first_error: Option<String> = None;
    for name_text in names {
        let name: HSTRING = HSTRING::from(name_text);
        let mut luid: windows::Win32::Foundation::LUID = Default::default();
        // SAFETY: the privilege name outlives the look-up and the LUID buffer is valid.
        let looked =
            unsafe { LookupPrivilegeValueW(PCWSTR::null(), PCWSTR(name.as_ptr()), &raw mut luid) };
        if let Err(error) = looked {
            if first_error.is_none() {
                first_error = Some(format!("cannot look up {name_text}: {error}"));
            }
            continue;
        }
        let privileges: TOKEN_PRIVILEGES = TOKEN_PRIVILEGES {
            PrivilegeCount: 1,
            Privileges: [LUID_AND_ATTRIBUTES {
                Luid: luid,
                Attributes: SE_PRIVILEGE_ENABLED,
            }],
        };
        // SAFETY: the privileges value lives through the call and the token is open.
        let adjusted = unsafe {
            AdjustTokenPrivileges(token, false, Some(&raw const privileges), 0, None, None)
        };
        if let Err(error) = adjusted
            && first_error.is_none()
        {
            first_error = Some(format!("cannot enable {name_text}: {error}"));
        }
    }
    // SAFETY: the token handle came from OpenProcessToken and is closed once.
    let _ = unsafe { CloseHandle(token) };
    return match first_error {
        Some(message) => Err(message),
        None => Ok(()),
    };
}

/// What:
///     `system_token_for_session` returns a primary system token placed in `session_id`.
/// Why:
///     `CreateProcessAsUserW` uses it to start the window as the system account on that person's desktop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function systemTokenForSession(sessionId: number): HANDLE
/// ```
pub(crate) fn system_token_for_session(session_id: u32) -> Result<HANDLE, String> {
    enable_creation_privileges()?;
    let mut current: HANDLE = HANDLE::default();
    // SAFETY: the current process handle is valid and the token handle is closed below.
    unsafe { OpenProcessToken(GetCurrentProcess(), SYSTEM_TOKEN_ACCESS, &raw mut current) }
        .map_err(|error| return format!("cannot open the system token: {error}"))?;
    let mut primary: HANDLE = HANDLE::default();
    // SAFETY: the token is open and the new handle is closed by the caller or on failure below.
    let duplicated = unsafe {
        DuplicateTokenEx(
            current,
            SYSTEM_TOKEN_ACCESS,
            None,
            SecurityImpersonation,
            TokenPrimary,
            &raw mut primary,
        )
    };
    // SAFETY: the opened token is closed once after duplication.
    let _ = unsafe { CloseHandle(current) };
    duplicated.map_err(|error| return format!("cannot duplicate the system token: {error}"))?;
    // SAFETY: the session id outlives the call and the primary token is valid.
    let set = unsafe {
        SetTokenInformation(
            primary,
            TokenSessionId,
            (&raw const session_id).cast(),
            std::mem::size_of::<u32>() as u32,
        )
    };
    if let Err(error) = set {
        // SAFETY: the duplicated token is closed once after the failed move.
        let _ = unsafe { CloseHandle(primary) };
        return Err(format!(
            "cannot move the system token to the session: {error}"
        ));
    }
    return Ok(primary);
}

/// What:
///     `user_primary_token` returns a primary token of the person signed in to `session_id`.
/// Why:
///     The permission command asks Windows for raised rights as that person in that person's session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function userPrimaryToken(sessionId: number): HANDLE
/// ```
pub(crate) fn user_primary_token(session_id: u32) -> Result<HANDLE, String> {
    enable_creation_privileges()?;
    let mut user: HANDLE = HANDLE::default();
    // SAFETY: the session was chosen from Windows session enumeration and the handle is closed below.
    unsafe { WTSQueryUserToken(session_id, &raw mut user) }
        .map_err(|error| return format!("cannot read the session user token: {error}"))?;
    let mut primary: HANDLE = HANDLE::default();
    // SAFETY: the user token is open and the new handle is closed by the caller.
    let duplicated = unsafe {
        DuplicateTokenEx(
            user,
            SYSTEM_TOKEN_ACCESS,
            None,
            SecurityImpersonation,
            TokenPrimary,
            &raw mut primary,
        )
    };
    // SAFETY: the queried token is closed once after duplication.
    let _ = unsafe { CloseHandle(user) };
    duplicated.map_err(|error| return format!("cannot duplicate the user token: {error}"))?;
    return Ok(primary);
}

/// What:
///     `clean_environment_block` builds a sorted UTF-16 environment block from system paths only.
/// Why:
///     Nothing in the started window comes from a folder or variable another user controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cleanEnvironmentBlock(): Uint16Array
/// ```
pub(crate) fn clean_environment_block() -> Result<Vec<u16>, String> {
    let mut buffer: [u16; 520] = [0u16; 520];
    // SAFETY: the buffer and its length are passed together and Windows writes within it.
    let length: u32 = unsafe { GetWindowsDirectoryW(Some(&mut buffer)) };
    if length == 0 || length as usize >= buffer.len() {
        return Err("cannot read the Windows folder path".to_string());
    }
    // `String::from_utf16_lossy` turns Windows' UTF-16 text into Rust text.
    let windows_dir: String = String::from_utf16_lossy(&buffer[..length as usize]);
    let system_root: String = windows_dir.trim_end_matches('\\').to_string();
    let system_drive: String = match system_root.get(..2) {
        Some(prefix) => prefix.to_string(),
        None => return Err("the Windows folder path has no drive".to_string()),
    };
    let mut entries: Vec<String> = vec![
        format!("PATH={system_root}\\System32"),
        format!("SystemDrive={system_drive}"),
        format!("SystemRoot={system_root}"),
        format!("windir={system_root}"),
    ];
    entries.sort_unstable();
    let mut block: Vec<u16> = Vec::new();
    for entry in entries {
        block.extend(entry.encode_utf16());
        block.push(0);
    }
    block.push(0);
    return Ok(block);
}

/// What:
///     `wide_null` encodes one text as null-terminated UTF-16 for Win32 calls.
/// Why:
///     Every path and desktop name handed to `CreateProcessAsUserW` needs this form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wideNull(text: string): Uint16Array { return encodeUtf16(text + '\0'); }
/// ```
pub(crate) fn wide_null(text: &str) -> Vec<u16> {
    return text.encode_utf16().chain(std::iter::once(0)).collect();
}
