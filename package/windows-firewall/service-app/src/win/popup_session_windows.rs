//! What:
//!     Asking Windows which session is at the PC's screen,
//!     whether its screen is locked and whether its user may administer the PC.
//! Why:
//!     The window opens only for the administrator at the screen,
//!     never for a locked screen,
//!     an ordinary user or an inactive remote desktop session.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function chooseSessionFromWindows(): SessionChoice // throws Error
//! ```

/// What:
///     `windows::Win32::Foundation::{ CloseHandle, HANDLE }` close token handles.
/// Why:
///     The user token and its linked token are opened for the administrator check and closed once.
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
///     `windows::Win32::Security::{ AllocateAndInitializeSid, EqualSid, FreeSid, GetTokenInformation, PSID, SECURITY_NT_AUTHORITY, TokenGroups, TokenLinkedToken, TOKEN_GROUPS, TOKEN_LINKED_TOKEN }`
///     read the user's token groups and compare them with the Administrators SID.
/// Why:
///     Membership is read from the token,
///     never guessed from a user name,
///     and the linked token covers an administrator working without raised rights.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 token-group calls.
/// ```
use windows::Win32::Security::{
    AllocateAndInitializeSid,
    EqualSid,
    FreeSid,
    GetTokenInformation,
    PSID,
    SECURITY_NT_AUTHORITY,
    TOKEN_GROUPS,
    TOKEN_LINKED_TOKEN,
    TokenGroups,
    TokenLinkedToken,
};
/// What:
///     `windows::Win32::System::RemoteDesktop::{ WTSActive, WTSEnumerateSessionsW, WTSFreeMemory, WTSQuerySessionInformationW, WTSQueryUserToken, WTSUserName, WTSSessionInfoEx, WTS_SESSION_INFOW, WTSINFOEXW }`
///     list sessions and read their user,
///     lock flag and token.
/// Why:
///     The choice needs what Windows reports about every signed-in session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 session APIs.
/// ```
use windows::Win32::System::RemoteDesktop::{
    WTS_SESSION_INFOW,
    WTSActive,
    WTSEnumerateSessionsW,
    WTSFreeMemory,
    WTSINFOEXW,
    WTSQuerySessionInformationW,
    WTSQueryUserToken,
    WTSSessionInfoEx,
    WTSUserName,
};
/// What:
///     `windows::core::PWSTR` holds Windows-allocated wide text that WTS later frees.
/// Why:
///     Session queries and enumeration return buffers with that ownership.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Wide string pointer returned by native code.
/// ```
use windows::core::PWSTR;

/// What:
///     `crate::popup_session::{ SessionChoice, SessionRow, choose_popup_session }` make the pure choice.
/// Why:
///     This file only asks Windows for the rows the pure choice decides from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SessionChoice, SessionRow, choosePopupSession } from '../popup_session';
/// ```
use crate::popup_session::{
    SessionChoice,
    SessionRow,
    choose_popup_session,
    group_grants_administrator,
};

/// What:
///     `SECURITY_BUILTIN_DOMAIN_RID` is the built-in domain RID in the Administrators SID.
/// Why:
///     The Administrators group SID is S-1-5-32-544,
///     built from this and DOMAIN_ALIAS_RID_ADMINS.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SECURITY_BUILTIN_DOMAIN_RID = 0x20;
/// ```
const SECURITY_BUILTIN_DOMAIN_RID: u32 = 0x20;
/// What:
///     `DOMAIN_ALIAS_RID_ADMINS` is the Administrators group RID in that SID.
/// Why:
///     Together with the built-in domain RID it names the local Administrators group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DOMAIN_ALIAS_RID_ADMINS = 0x220;
/// ```
const DOMAIN_ALIAS_RID_ADMINS: u32 = 0x220;
/// What:
///     `WTS_SESSIONSTATE_LOCK` is the SessionFlags value Windows reports for a locked session.
/// Why:
///     A locked screen must not show a window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WTS_SESSIONSTATE_LOCK = 0;
/// ```
const WTS_SESSIONSTATE_LOCK: i32 = 0;

/// What:
///     `wide_text` reads one null-terminated UTF-16 string that Windows allocated.
/// Why:
///     WTS session names and user names arrive as wide pointers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wideText(pointer: PWSTR): string { /* read until NUL */ }
/// ```
unsafe fn wide_text(pointer: PWSTR) -> String {
    let mut text: Vec<u16> = Vec::new();
    if pointer.0.is_null() {
        return String::new();
    }
    let mut index: isize = 0;
    loop {
        // SAFETY: the caller holds a Windows-allocated null-terminated wide string.
        let unit: u16 = unsafe { *pointer.0.offset(index) };
        if unit == 0 {
            break;
        }
        text.push(unit);
        index += 1;
    }
    return String::from_utf16_lossy(text.as_slice());
}

/// What:
///     `session_user_name` reads the user signed in to one session.
/// Why:
///     An active session without a user has nobody to show a window to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sessionUserName(sessionId: number): string
/// ```
fn session_user_name(session_id: u32) -> String {
    let mut buffer: PWSTR = PWSTR::null();
    let mut bytes: u32 = 0;
    // SAFETY: the session id came from Windows enumeration and the buffer is freed below.
    if unsafe {
        WTSQuerySessionInformationW(
            None,
            session_id,
            WTSUserName,
            &raw mut buffer,
            &raw mut bytes,
        )
    }
    .is_err()
    {
        return String::new();
    }
    // SAFETY: Windows returned a wide string in the buffer.
    let text: String = unsafe { wide_text(buffer) };
    // SAFETY: the buffer was allocated by WTSQuerySessionInformationW.
    unsafe { WTSFreeMemory(buffer.0.cast()) };
    return text;
}

/// What:
///     `session_is_locked` reads the session's lock flag from Windows.
/// Why:
///     A locked screen gets no window,
///     and an unreadable flag is treated as locked so nothing appears for the wrong state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sessionIsLocked(sessionId: number): boolean
/// ```
fn session_is_locked(session_id: u32) -> bool {
    let mut buffer: PWSTR = PWSTR::null();
    let mut bytes: u32 = 0;
    // SAFETY: the session id came from Windows enumeration and the buffer is freed below.
    if unsafe {
        WTSQuerySessionInformationW(
            None,
            session_id,
            WTSSessionInfoEx,
            &raw mut buffer,
            &raw mut bytes,
        )
    }
    .is_err()
    {
        return true;
    }
    let mut locked: bool = true;
    if buffer.0.is_null() || (bytes as usize) < std::mem::size_of::<WTSINFOEXW>() {
        // SAFETY: the buffer came from WTS and is freed once below.
        unsafe { WTSFreeMemory(buffer.0.cast()) };
        return true;
    }
    // SAFETY: the buffer holds a WTSINFOEXW as checked by its byte count.
    let info: &WTSINFOEXW = unsafe { &*buffer.0.cast::<WTSINFOEXW>() };
    if info.Level == 1 {
        // SAFETY: level 1 means the union holds WTSInfoExLevel1.
        let level_one = unsafe { info.Data.WTSInfoExLevel1 };
        locked = level_one.SessionFlags == WTS_SESSIONSTATE_LOCK;
    }
    // SAFETY: the buffer came from WTS and is freed once.
    unsafe { WTSFreeMemory(buffer.0.cast()) };
    return locked;
}

/// What:
///     `token_groups_include_administrators` reads one token's group list and checks it.
/// Why:
///     CheckTokenMembership fails for tokens obtained from another session,
///     while the group attributes tell a deny-only group from an enabled one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tokenGroupsIncludeAdministrators(token: HANDLE, admins: PSID): boolean
/// ```
fn token_groups_include_administrators(
    token: HANDLE,
    admins: PSID,
) -> bool {
    let mut needed: u32 = 0;
    // SAFETY: the null buffer asks Windows for the required size only.
    let _ = unsafe { GetTokenInformation(token, TokenGroups, None, 0, &raw mut needed) };
    if needed == 0 {
        return false;
    }
    let words: usize = (needed as usize).div_ceil(std::mem::size_of::<usize>());
    let mut buffer: Vec<usize> = vec![0usize; words.max(1)];
    // SAFETY: the pointer-aligned buffer has the byte size Windows asked for and the token is open.
    if unsafe {
        GetTokenInformation(
            token,
            TokenGroups,
            Some(buffer.as_mut_ptr().cast()),
            needed,
            &raw mut needed,
        )
    }
    .is_err()
    {
        return false;
    }
    // SAFETY: Windows filled the pointer-aligned buffer with a TOKEN_GROUPS header and its entries.
    let groups: &TOKEN_GROUPS = unsafe { &*buffer.as_ptr().cast::<TOKEN_GROUPS>() };
    // SAFETY: the entries live in the same buffer and number GroupCount.
    let entries =
        unsafe { std::slice::from_raw_parts(groups.Groups.as_ptr(), groups.GroupCount as usize) };
    for entry in entries {
        // SAFETY: both SIDs come from Windows allocations that outlive the comparison.
        let matches: bool = unsafe { EqualSid(entry.Sid, admins) }.is_ok();
        if group_grants_administrator(matches, entry.Attributes) {
            return true;
        }
    }
    return false;
}

/// What:
///     `token_is_administrator` asks Windows whether one token is in the Administrators group.
/// Why:
///     The check is Windows' own group list,
///     also for a filtered token whose linked token holds the group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tokenIsAdministrator(token: HANDLE): boolean
/// ```
fn token_is_administrator(token: HANDLE) -> bool {
    let mut admins: PSID = PSID::default();
    // SAFETY: the authority is a static value and the SID is freed once below.
    let allocated = unsafe {
        AllocateAndInitializeSid(
            &SECURITY_NT_AUTHORITY,
            2,
            SECURITY_BUILTIN_DOMAIN_RID,
            DOMAIN_ALIAS_RID_ADMINS,
            0,
            0,
            0,
            0,
            0,
            0,
            &raw mut admins,
        )
    };
    if allocated.is_err() {
        return false;
    }
    let mut admin: bool = token_groups_include_administrators(token, admins);
    if !admin {
        let mut linked: TOKEN_LINKED_TOKEN = TOKEN_LINKED_TOKEN::default();
        let mut returned: u32 = 0;
        // SAFETY: the token is open and the linked-token buffer is valid.
        let read = unsafe {
            GetTokenInformation(
                token,
                TokenLinkedToken,
                Some((&raw mut linked).cast()),
                std::mem::size_of::<TOKEN_LINKED_TOKEN>() as u32,
                &raw mut returned,
            )
        };
        if read.is_ok() && !linked.LinkedToken.0.is_null() {
            admin = token_groups_include_administrators(linked.LinkedToken, admins);
            // SAFETY: the linked token came from GetTokenInformation and is closed once.
            let _ = unsafe { CloseHandle(linked.LinkedToken) };
        }
    }
    // SAFETY: the SID came from AllocateAndInitializeSid and is freed once.
    unsafe { FreeSid(admins) };
    return admin;
}

/// What:
///     `session_is_administrator` asks Windows whether the person signed in to one session is an administrator.
/// Why:
///     An administrator working without raised rights still may answer a pop-up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sessionIsAdministrator(sessionId: number): boolean
/// ```
fn session_is_administrator(session_id: u32) -> bool {
    let mut token: HANDLE = HANDLE::default();
    // SAFETY: the session id came from Windows enumeration and the token is closed below.
    if unsafe { WTSQueryUserToken(session_id, &raw mut token) }.is_err() {
        return false;
    }
    let admin: bool = token_is_administrator(token);
    // SAFETY: the token came from WTSQueryUserToken and is closed once.
    let _ = unsafe { CloseHandle(token) };
    return admin;
}

/// What:
///     `choose_session_from_windows` reads every Windows session into rows and makes the pure choice.
/// Why:
///     The runtime asks one function before starting a window and while one stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chooseSessionFromWindows(): SessionChoice // throws Error
/// ```
pub(crate) fn choose_session_from_windows() -> Result<SessionChoice, String> {
    let mut pointer: *mut WTS_SESSION_INFOW = std::ptr::null_mut();
    let mut count: u32 = 0;
    // SAFETY: the out pointer and count are valid and the allocation is freed below.
    unsafe { WTSEnumerateSessionsW(None, 0, 1, &raw mut pointer, &raw mut count) }
        .map_err(|error| return format!("cannot list Windows sessions: {error}"))?;
    let mut rows: Vec<SessionRow> = Vec::new();
    for index in 0..count {
        // SAFETY: index is below the count Windows returned and pointer is the array start.
        let info: WTS_SESSION_INFOW = unsafe { *pointer.offset(index as isize) };
        let station: String = unsafe { wide_text(info.pWinStationName) };
        let active: bool = info.State == WTSActive;
        let has_user: bool = active && !session_user_name(info.SessionId).is_empty();
        rows.push(SessionRow {
            id: info.SessionId,
            active,
            locked: active && session_is_locked(info.SessionId),
            console: station.eq_ignore_ascii_case("Console"),
            has_user,
            is_admin: active && has_user && session_is_administrator(info.SessionId),
        });
    }
    if !pointer.is_null() {
        // SAFETY: the allocation came from WTSEnumerateSessionsW and is freed once.
        unsafe { WTSFreeMemory(pointer.cast()) };
    }
    return Ok(choose_popup_session(rows.as_slice()));
}
