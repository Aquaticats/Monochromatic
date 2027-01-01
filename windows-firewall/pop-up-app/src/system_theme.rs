//! What:
//!     Reads Windows' per-user light or dark app-theme setting from the registry
//!     of the person whose session shows the window.
//! Why:
//!     The service can start the pop-up as the system account,
//!     so `HKEY_CURRENT_USER` is not the signed-in person's hive;
//!     the session's user SID selects the right hive under `HKEY_USERS`,
//!     and a missing value means light.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function systemDarkMode(): boolean;
//! ```

/// Import the foundation handle and free-memory calls.
/// What:
///     `CloseHandle` releases the session user token,
/// and `LocalFree` frees the string SID that `ConvertSidToStringSidW` allocates.
/// Why:
///     Both values belong to Windows and must be released after the read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CloseHandle, LocalFree } from 'windows-sys/Win32/Foundation';
/// ```
use windows_sys::Win32::Foundation::{
    CloseHandle,
    LocalFree,
};

/// Import the security calls that turn a token into a user SID.
/// What:
///     `GetTokenInformation` with `TokenUser` reads the token's user SID,
/// and `TOKEN_USER` is that buffer's layout.
/// Why:
///     The SID names the person's hive under `HKEY_USERS`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GetTokenInformation, TOKEN_USER, TokenUser } from 'windows-sys/Win32/Security';
/// ```
use windows_sys::Win32::Security::{
    GetTokenInformation,
    TOKEN_USER,
    TokenUser,
};

/// Import the SID-to-string conversion.
/// What:
///     `ConvertSidToStringSidW` writes a SID in the `S-1-5-21-...` form.
/// Why:
///     The registry path below `HKEY_USERS` uses that string form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ConvertSidToStringSidW } from 'windows-sys/Win32/Security/Authorization';
/// ```
use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;

/// Import the registry read call and root keys.
/// What:
///     `RegGetValueW` reads one named value below a root key,
/// and `HKEY_USERS` plus `HKEY_CURRENT_USER` are the two hives this module may read.
/// Why:
///     The app-theme value is a per-user DWORD in the Personalize key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HKEY_CURRENT_USER, HKEY_USERS, RRF_RT_REG_DWORD, RegGetValueW } from 'windows-sys/Win32/System/Registry';
/// ```
use windows_sys::Win32::System::Registry::{
    HKEY,
    HKEY_CURRENT_USER,
    HKEY_USERS,
    RRF_RT_REG_DWORD,
    RegGetValueW,
};

/// Import the session and session-token lookup calls.
/// What:
///     `ProcessIdToSessionId` turns a process number into the Windows session that owns it,
///     and `WTSQueryUserToken` gets that session's user token.
/// Why:
///     `session_user_hive_path` calls both to reach the signed-in person's token,
///     because the service may run the window as the system account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProcessIdToSessionId, WTSQueryUserToken } from 'windows-sys/Win32/System/RemoteDesktop';
/// ```
use windows_sys::Win32::System::RemoteDesktop::{
    ProcessIdToSessionId,
    WTSQueryUserToken,
};

/// Import the current process-number lookup.
/// What:
///     `GetCurrentProcessId` returns the numeric identifier Windows gave this running program.
/// Why:
///     `ProcessIdToSessionId` takes the process number to find the session that owns this window process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GetCurrentProcessId } from 'windows-sys/Win32/System/Threading';
/// ```
use windows_sys::Win32::System::Threading::GetCurrentProcessId;

/// What:
///     `const PERSONALIZE_KEY` names the per-user Personalize registry key.
/// Why:
///     Windows stores the app light or dark choice under this fixed path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const personalizeKey = 'Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize';
/// ```
const PERSONALIZE_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize";

/// What:
///     `const APPS_USE_LIGHT_THEME` names the DWORD that selects light or dark apps.
/// Why:
///     Zero means dark and one means light in Windows' app theme setting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const appsUseLightTheme = 'AppsUseLightTheme';
/// ```
const APPS_USE_LIGHT_THEME: &str = "AppsUseLightTheme";

/// What:
///     `fn wide` turns a Rust string into a NUL-terminated UTF-16 array.
/// Why:
///     The Win32 registry and SID calls take UTF-16 wide string pointers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wide(text: string): Uint16Array
/// ```
fn wide(text: &str) -> Vec<u16> {
    // What: Encode the text and append one zero terminator.
    // Why: The Win32 wide-string calls expect a terminating NUL.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...encodeUtf16le(text), 0];
    // ```
    return text.encode_utf16().chain(std::iter::once(0)).collect();
}

/// What:
///     `fn read_dword` reads one named DWORD value below a root registry key.
/// Why:
///     The user-hive and current-user fallback paths share the same read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readDword(root: HKEY, subkey: string, name: string): number | undefined
/// ```
fn read_dword(
    root: HKEY,
    subkey: &str,
    name: &str,
) -> Option<u32> {
    // What: Prepare the key path as a NUL-terminated wide string.
    // Why: `RegGetValueW` takes UTF-16 pointers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const key = wide(subkey);
    // ```
    let key = wide(subkey);
    // What: Prepare the value name as a NUL-terminated wide string.
    // Why: `RegGetValueW` takes UTF-16 pointers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const valueName = wide(name);
    // ```
    let value_name = wide(name);
    // What: Reserve a 32-bit slot for the DWORD value read.
    // Why: `AppsUseLightTheme` is a REG_DWORD.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let value = 0;
    // ```
    let mut value: u32 = 0;
    // What: Record the byte size of the slot for the call.
    // Why: `RegGetValueW` receives the buffer size through a pointer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let size = 4;
    // ```
    let mut size = std::mem::size_of::<u32>() as u32;
    // What: Read the DWORD from the requested registry root.
    // Why: The read is side-effect free and needs only read access.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = RegGetValueW(root, key, valueName, RRF_RT_REG_DWORD, null, &value, &size);
    // ```
    let status = unsafe {
        RegGetValueW(
            root,
            key.as_ptr(),
            value_name.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            std::ptr::addr_of_mut!(value).cast(),
            &mut size,
        )
    };
    // What: Return the value only when Windows reports success.
    // Why: A missing value or read error must not look like dark mode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return status === 0 ? value : undefined;
    // ```
    if status == 0 {
        // What: Hand back the DWORD value.
        // Why: Zero means dark and one means light.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return value;
        // ```
        return Some(value);
    }
    // What: Report no value on any read failure.
    // Why: The missing-value fallback then uses light mode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return undefined;
    // ```
    return None;
}

/// What:
///     `fn session_user_hive_path() -> Option<String>` builds the `HKEY_USERS`
///     subkey path for the user signed in to this process's session.
/// Why:
///     The service can run the pop-up as the system account,
///     and the person's theme lives in that person's SID hive,
///     not in the system account's HKCU.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sessionUserHivePath(): string | undefined
/// ```
fn session_user_hive_path() -> Option<String> {
    // What: Reserve the session-number output variable.
    // Why: `ProcessIdToSessionId` writes this process's session there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let sessionId = 0;
    // ```
    let mut session_id: u32 = 0;
    // What: Find the Windows session that owns this window process.
    // Why: The person in front of the screen is signed in to that session.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!ProcessIdToSessionId(GetCurrentProcessId(), &sessionId)) return undefined;
    // ```
    let mapped = unsafe { ProcessIdToSessionId(GetCurrentProcessId(), &mut session_id) };
    // What: Stop when the session number cannot be read.
    // Why: Without a session there is no person hive to try.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!mapped) return undefined;
    // ```
    if mapped == 0 {
        // What: Return `None` when the process session could not be read.
        // Why: Without a session number the caller falls back to the current user's hive.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What: Reserve the token handle output variable.
    // Why: `WTSQueryUserToken` writes the session user's token there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let token = null;
    // ```
    let mut token = std::ptr::null_mut();
    // What: Ask Windows for the session user's token.
    // Why: The token's user SID names the hive to read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!WTSQueryUserToken(sessionId, &token)) return undefined;
    // ```
    let queried = unsafe { WTSQueryUserToken(session_id, &mut token) };
    // What: Stop when the token cannot be queried.
    // Why: A non-system caller lacks the privilege and uses its own HKCU instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!queried) return undefined;
    // ```
    if queried == 0 {
        // What: Return `None` when the session user's token could not be queried.
        // Why: A caller without that privilege falls back to the current user's hive.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What: Reserve the required token-information byte count.
    // Why: The first `GetTokenInformation` call reports the buffer size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let needed = 0;
    // ```
    let mut needed: u32 = 0;
    // What: Ask how many bytes the `TOKEN_USER` buffer needs.
    // Why: A null buffer makes Windows return only the required length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // GetTokenInformation(token, TokenUser, null, 0, &needed);
    // ```
    let _ = unsafe { GetTokenInformation(token, TokenUser, std::ptr::null_mut(), 0, &mut needed) };
    // What: Reserve a byte buffer for the token user structure.
    // Why: The SID lives inside this variable-length buffer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const buffer = new Uint8Array(needed);
    // ```
    let mut buffer: Vec<u8> = Vec::new();
    // What: Grow the buffer to the required byte count.
    // Why: A zero-length or oversized request cannot hold the token user.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (needed > 0) buffer.length = needed;
    // ```
    if needed > 0 {
        // What: Allocate the exact byte count Windows reported.
        // Why: The subsequent call writes the structure into it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // buffer = new Uint8Array(needed);
        // ```
        buffer.resize(needed as usize, 0);
    }
    // What: Read the token user structure into the buffer.
    // Why: The structure holds the SID pointer needed for the hive name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const filled = GetTokenInformation(token, TokenUser, buffer, needed, &needed);
    // ```
    let filled = unsafe {
        GetTokenInformation(
            token,
            TokenUser,
            buffer.as_mut_ptr().cast(),
            needed,
            &mut needed,
        )
    };
    // What: Stop and close the token when the user structure cannot be read.
    // Why: The token must be released on every path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!filled) { CloseHandle(token); return undefined; }
    // ```
    if filled == 0 {
        // What: Close the session user token handle.
        // Why: The handle is no longer needed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // CloseHandle(token);
        // ```
        unsafe {
            CloseHandle(token);
        }
        // What: Return `None` when the token's user structure could not be read.
        // Why: Without the user SID the caller falls back to the current user's hive.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What: Read the `TOKEN_USER` structure from the start of the buffer.
    // Why: The first field is the SID and attributes pair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const user = new TOKEN_USER(buffer);
    // ```
    let user = unsafe { (buffer.as_ptr().cast::<TOKEN_USER>()).read_unaligned() };
    // What: Reserve a pointer for the allocated string SID.
    // Why: `ConvertSidToStringSidW` writes the wide string pointer there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let sidText = null;
    // ```
    let mut sid_text: *mut u16 = std::ptr::null_mut();
    // What: Convert the token's binary SID into its string form.
    // Why: The registry path below `HKEY_USERS` uses the string SID.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const converted = ConvertSidToStringSidW(user.User.Sid, &sidText);
    // ```
    let converted = unsafe { ConvertSidToStringSidW(user.User.Sid, &mut sid_text) };
    // What: Close the token handle now that the SID is read.
    // Why: The token is no longer needed after the conversion starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // CloseHandle(token);
    // ```
    unsafe {
        CloseHandle(token);
    }
    // What: Stop when the SID string could not be produced.
    // Why: No valid path exists without the string SID.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!converted || sidText === null) return undefined;
    // ```
    if converted == 0 || sid_text.is_null() {
        // What: Return `None` when the SID could not be turned into text.
        // Why: Without the string SID the caller falls back to the current user's hive.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What: Read the NUL-terminated string SID into a Rust string.
    // Why: The path is built by joining the SID with the Personalize key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sid = readWideString(sidText);
    // ```
    let sid = unsafe { read_wide_string(sid_text) };
    // What: Free the string SID allocated by Windows.
    // Why: `ConvertSidToStringSidW` expects its result to be freed with `LocalFree`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // LocalFree(sidText);
    // ```
    unsafe {
        LocalFree(sid_text.cast());
    }
    // What: Join the SID and Personalize key into one `HKEY_USERS` subkey path.
    // Why: `RegGetValueW` takes the relative path below the root key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${sid}\\${personalizeKey}`;
    // ```
    return Some(format!("{sid}\\{PERSONALIZE_KEY}"));
}

/// What:
///     `fn read_wide_string` copies a Windows UTF-16 string pointer into a Rust string.
/// Why:
///     `ConvertSidToStringSidW` returns a wide string pointer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readWideString(pointer: number): string
/// ```
unsafe fn read_wide_string(pointer: *const u16) -> String {
    // What: Walk the UTF-16 units until the terminator.
    // Why: The pointer carries no separate length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const units = [];
    // ```
    let mut units: Vec<u16> = Vec::new();
    // What: Advance through each UTF-16 unit from the pointer.
    // Why: The string terminates at the first zero unit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; ; i++) { const unit = readU16(pointer + i * 2); if (unit === 0) break; units.push(unit); }
    // ```
    let mut index = 0usize;
    // What: Loop until a zero unit ends the string.
    // Why: Windows wide strings are NUL-terminated.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (true) { ... }
    // ```
    loop {
        // What: Read one UTF-16 unit at the current index.
        // Why: Each iteration copies one code unit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unit = unsafe { *pointer.add(index) };
        // ```
        let unit = unsafe { *pointer.add(index) };
        // What: Stop at the terminator unit.
        // Why: The zero unit is not part of the string.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (unit === 0) break;
        // ```
        if unit == 0 {
            // What: Leave the loop at the terminator.
            // Why: Encoding the collected units follows.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // break;
            // ```
            break;
        }
        // What: Store the code unit.
        // Why: All units are decoded together at the end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // units.push(unit);
        // ```
        units.push(unit);
        // What: Move to the next code unit.
        // Why: The loop reads the string in order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // index++;
        // ```
        index += 1;
    }
    // What: Decode the collected UTF-16 units into a Rust string.
    // Why: The registry path builder uses Rust string formatting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return decodeUtf16le(units);
    // ```
    return String::from_utf16_lossy(&units);
}

/// What:
///     `fn system_dark_mode() -> bool` reports whether the session user's Windows app theme is dark.
/// Why:
///     The markup picks dark colors when this returns true;
///     a missing value or any read failure uses the light default.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function systemDarkMode(): boolean
/// ```
pub(crate) fn system_dark_mode() -> bool {
    // What: Try the signed-in person's hive through the process session.
    // Why: A service-started window runs as the system account, whose HKCU is not
    //      the person's setting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hivePath = sessionUserHivePath();
    // ```
    let hive_path = session_user_hive_path();
    // What: Read the app-theme value from the person's hive when its path exists.
    // Why: That hive holds the setting for the person looking at the screen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (hivePath) { const value = readDword(HKEY_USERS, hivePath, appsUseLightTheme); if (value !== undefined) return value === 0; }
    // ```
    if let Some(path) = hive_path {
        // What: Read the DWORD below `HKEY_USERS` for the session user's SID.
        // Why: This is the authoritative per-person setting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = readDword(HKEY_USERS, path, appsUseLightTheme);
        // ```
        if let Some(value) = read_dword(HKEY_USERS, &path, APPS_USE_LIGHT_THEME) {
            // What: Return dark when the value is zero.
            // Why: Zero turns light apps off, which is dark mode.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return value === 0;
            // ```
            return value == 0;
        }
    }
    // What: Fall back to the current user's hive for a user-started window.
    // Why: A window started as the person already has that person's HKCU loaded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ownValue = readDword(HKEY_CURRENT_USER, personalizeKey, appsUseLightTheme);
    // ```
    let own_value = read_dword(HKEY_CURRENT_USER, PERSONALIZE_KEY, APPS_USE_LIGHT_THEME);
    // What: Return the own-hive setting or the light default.
    // Why: A missing value means light mode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ownValue === 0;
    // ```
    return own_value == Some(0);
}
