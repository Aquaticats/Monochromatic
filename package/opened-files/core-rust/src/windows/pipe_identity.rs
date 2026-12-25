//! The named pipe's address and its permission list for this application and this person's session.
//!
//! The pipe name carries the application id,
//! the Windows session number and the current user's security identifier,
//! so two people on one computer never meet each other's player
//! and two applications never meet each other's pipe.
//! The SDDL permission list grants that one security identifier all access,
//! with inherited permissions removed.

/// Imports the owned handle wrapper and the Win32 code helper.
/// What:
///     `OwnedHandle` closes the token handle on drop;
///     `win32_code` reads a plain Win32 error number from a `windows` error.
/// Why:
///     The token opened while reading the user's SID must close on every path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OwnedHandle, win32Code } from './pipe_io';
/// ```
use super::pipe_io::{
    OwnedHandle,
    win32_code,
};
/// Imports the Win32 handle and memory-freeing calls.
/// What:
///     `HANDLE` is a Win32 kernel handle;
///     `HLOCAL` and `LocalFree` release the SID text Windows allocated.
/// Why:
///     The token handle is owned here and the SID text is freed exactly once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle and memory helpers.
/// ```
use windows::Win32::Foundation::{
    HANDLE,
    HLOCAL,
    LocalFree,
};
/// Imports the security calls that read the current user's SID.
/// What:
///     `GetTokenInformation` copies the token's user entry;
///     `TOKEN_USER` holds the SID pointer;
///     `TokenUser` names the information class;
///     `TOKEN_QUERY` asks to read the token.
/// Why:
///     The current person is identified by the user SID in this process's token.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 token lookup.
/// ```
use windows::Win32::Security::{
    GetTokenInformation,
    TOKEN_QUERY,
    TOKEN_USER,
    TokenUser,
};
/// Imports the SID-to-text conversion call.
/// What:
///     `ConvertSidToStringSidW` turns a binary SID into its `S-1-...` text;
///     `ConvertSidToStringSidW` belongs to the authorization module with the other SDDL helpers.
/// Why:
///     The pipe name and its permission list both name the user by SID text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 SID conversion.
/// ```
use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
/// Imports the session-lookup and process calls.
/// What:
///     `ProcessIdToSessionId` maps this process to its Windows session number;
///     `GetCurrentProcess` and `GetCurrentProcessId` name this process.
/// Why:
///     The pipe name includes the session so a person's other sessions do not share one player.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 process and session lookup.
/// ```
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
/// Imports the token-opening call and current-process calls.
/// What:
///     `OpenProcessToken` opens this process's token for reading;
///     `GetCurrentProcess` is the pseudo handle of this process;
///     `GetCurrentProcessId` is its process number.
/// Why:
///     Reading the user SID starts from this process's token and session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 process and token calls.
/// ```
use windows::Win32::System::Threading::{
    GetCurrentProcess,
    GetCurrentProcessId,
    OpenProcessToken,
};
/// Imports the UTF-16 borrowed pointer type the SID conversion writes into.
/// What:
///     `PWSTR` is a pointer to a NUL-terminated UTF-16 string that a call allocates.
/// Why:
///     `ConvertSidToStringSidW` returns the SID text through a `PWSTR` slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PWSTR = number; // native pointer
/// ```
use windows::core::PWSTR;

/// What:
///     `ERROR_INSUFFICIENT_BUFFER` is the Win32 code the first token-information call returns.
/// Why:
///     That answer carries the buffer size the second call needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ERROR_INSUFFICIENT_BUFFER = 122;
/// ```
const ERROR_INSUFFICIENT_BUFFER: u32 = 122;

/// What:
///     `PipeAddress` holds a pipe's full Win32 name and its SDDL permission list.
/// Why:
///     Both values derive from the same application id and user SID,
///     so the owner creates the pipe and a later start opens it by the same name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PipeAddress = { name: string; sddl: string };
/// ```
pub(crate) struct PipeAddress {
    /// The full `\\.\pipe\...` name of the pipe.
    pub(crate) name: String,
    /// The SDDL text whose DACL allows only this person's SID.
    pub(crate) sddl: String,
}

/// What:
///     `address_of` builds the pipe name and permission list for `app_id` and the current session and user.
/// What:
///     `app_id` is the application's id,
///     already sanitized into letters,
///     digits,
///     dots,
///     dashes and underscores.
/// Why:
///     Every start of the same application by the same person in the same session computes the same address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addressOf(appId: string): PipeAddress
/// ```
pub(crate) fn address_of(app_id: &str) -> Result<PipeAddress, String> {
    // What:     `sid` is this person's security identifier in `S-1-...` text.
    // Why:      Both the name and the DACL use it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sid = currentUserSid();
    // ```
    let sid: String = current_user_sid()?;
    // What:     `session` is the Windows session number of this process.
    // Why:      The name separates sessions of the same person.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const session = currentSessionId();
    // ```
    let session: u32 = current_session_id()?;
    // What:     `safe_app` is the application id with characters Windows might treat specially replaced.
    // Why:      The pipe name is read as one component after `\\.\pipe\`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let safeApp = '';
    // for (const c of appId) safeApp += /[A-Za-z0-9._-]/.test(c) ? c : '_';
    // ```
    let mut safe_app: String = String::with_capacity(app_id.len());
    // What:     `for character in app_id.chars()` visits each letter of the application id.
    // Why:      Only printable name-safe ASCII letters stay unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const character of appId) { ... }
    // ```
    for character in app_id.chars() {
        // What:     `if character.is_ascii_alphanumeric() || ...` keeps known-safe characters.
        // Why:      Any other character could confuse the pipe path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (/[A-Za-z0-9._-]/.test(character)) safeApp += character; else safeApp += '_';
        // ```
        if character.is_ascii_alphanumeric()
            || character == '-'
            || character == '_'
            || character == '.'
        {
            // What:     Appends the safe character unchanged.
            // Why:      The application id stays readable in the pipe name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // safeApp += character;
            // ```
            safe_app.push(character);
        } else {
            // What:     Replaces an unsafe character with an underscore.
            // Why:      The name remains one pipe-name component.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // safeApp += '_';
            // ```
            safe_app.push('_');
        }
    }
    // What:     `name` is the full local pipe name with application, session and person.
    // Why:      One player serves exactly this name for this person's session.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = `\\\\.\\pipe\\monochromatic-opened-files-${safeApp}.${session}.${sid}`;
    // ```
    let name: String = format!(
        "\\\\.\\pipe\\monochromatic-opened-files-{safe_app}.{session}.{sid}"
    );
    // What:     `sddl` is a protected DACL with one allow-all entry for this person's SID.
    // Why:      Only this person may connect to or read the pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sddl = `D:P(A;;GA;;;${sid})`;
    // ```
    let sddl: String = format!("D:P(A;;GA;;;{sid})");
    // What:     Returns the address built from both values.
    // Why:      The owner and later starts share it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { name, sddl };
    // ```
    return Ok(PipeAddress {
        name,
        sddl,
    });
}

/// What:
///     `token_user_storage` returns zeroed words sized for `needed` bytes of a token user entry.
/// Why:
///     `Vec<usize>` promises alignment for `TOKEN_USER`;
///     a byte vector does not,
///     and the cast would be undefined.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tokenUserStorage(needed: number): number[] { return new Array(Math.ceil(needed / 8)).fill(0); }
/// ```
pub(crate) fn token_user_storage(needed: u32) -> Vec<usize> {
    // What:     `words` is the number of pointer-wide words covering `needed` bytes.
    // Why:      `usize` matches TOKEN_USER's pointer alignment on Windows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = Math.ceil(needed / 8);
    // ```
    let words: usize = (needed as usize).div_ceil(std::mem::size_of::<usize>());
    // What:     Returns the zeroed word buffer.
    // Why:      `GetTokenInformation` writes the structure into aligned storage.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new Array(words).fill(0);
    // ```
    return vec![0usize; words];
}

/// What:
///     `current_user_sid` reads this process token's user SID and converts it to `S-1-...` text.
/// Why:
///     The person's SID names the pipe's one allowed account.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function currentUserSid(): string
/// ```
fn current_user_sid() -> Result<String, String> {
    // What:     `token_slot` receives the opened token handle; it starts as the null default handle.
    // Why:      `OpenProcessToken` writes the real handle into it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let tokenSlot: HANDLE = null;
    // ```
    let mut token_slot: HANDLE = HANDLE::default();
    // What:     Opens this process's token for reading.
    // Why:      The token carries the user SID.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // openProcessToken(getCurrentProcess(), TOKEN_QUERY, tokenSlot);
    // ```
    // SAFETY: the pseudo process handle is always valid for this process and the out slot is writable.
    unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token_slot) }
        .map_err(|error| return format!("cannot open this process's token: {error}"))?;
    // What:     `token` takes ownership of the opened token handle.
    // Why:      It is closed when this function returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const token = new OwnedHandle(tokenSlot);
    // ```
    let token: OwnedHandle = OwnedHandle::new(token_slot);
    // What:     `needed` receives the byte size of the token's user entry.
    // Why:      The first query is told how much buffer the second needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let needed = 0;
    // ```
    let mut needed: u32 = 0;
    // What:     Queries the token user entry with no buffer to learn its size.
    // Why:      The entry's length is not fixed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const probe = getTokenInformation(token, TokenUser, null, 0, needed);
    // ```
    // SAFETY: a zero-length query with a valid token and output length slot.
    let probe = unsafe {
        GetTokenInformation(token.raw(), TokenUser, None, 0, &mut needed)
    };
    // What:     `match probe` expects the insufficient-buffer error and rejects any other failure.
    // Why:      The expected error is how Windows reports the required size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (probe instanceof Error && win32Code(probe) !== ERROR_INSUFFICIENT_BUFFER) throw probe;
    // ```
    match probe {
        Ok(()) => {}
        Err(error) => {
            // What:     Compares the error's Win32 code with `ERROR_INSUFFICIENT_BUFFER`.
            // Why:      Any other failure means the token cannot be read.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (win32Code(error) !== ERROR_INSUFFICIENT_BUFFER) return failure(error);
            // ```
            if win32_code(&error) != ERROR_INSUFFICIENT_BUFFER {
                // What:     Returns the token-query failure with Windows' words.
                // Why:      The caller logs it and starts alone.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return `cannot read the size of the token user entry: ${error}`;
                // ```
                return Err(format!(
                    "cannot read the size of the token user entry: {error}"
                ));
            }
        }
    }
    // What:     `if needed == 0` refuses an impossible empty entry.
    // Why:      A `TOKEN_USER` record cannot be zero bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (needed === 0) return 'the token user entry has no size';
    // ```
    if needed == 0 {
        // What:     Returns the missing-size message.
        // Why:      The caller cannot continue without an entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'the token user entry has no size';
        // ```
        return Err("the token user entry has no size".to_string());
    }
    // What:     `buffer` is the byte buffer sized for the token user entry.
    // Why:      `GetTokenInformation` writes the entry into it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const buffer = new Uint8Array(needed);
    // ```
    let mut buffer: Vec<usize> = token_user_storage(needed);
    // What:     Reads the token's user entry into `buffer`.
    // Why:      The SID pointer lives inside this buffer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // getTokenInformation(token, TokenUser, buffer, needed, needed);
    // ```
    // SAFETY: the buffer has the size Windows just reported.
    unsafe {
        GetTokenInformation(
            token.raw(),
            TokenUser,
            Some(buffer.as_mut_ptr().cast()),
            needed,
            &mut needed,
        )
    }
    .map_err(|error| return format!("cannot read this process's user entry: {error}"))?;
    // What:     `entry` views the buffer as the `TOKEN_USER` record.
    // Why:      Its `User.Sid` field is the security identifier to convert.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entry = new DataView(buffer);
    // const sid = entry.sid;
    // ```
    // SAFETY: the buffer holds the aligned TOKEN_USER record Windows wrote.
    let entry: &TOKEN_USER = unsafe { &*(buffer.as_ptr() as *const TOKEN_USER) };
    // What:     `sid_text` receives the allocated UTF-16 SID text pointer.
    // Why:      `ConvertSidToStringSidW` writes its allocation into this slot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let sidText: PWSTR = null;
    // ```
    let mut sid_text: PWSTR = PWSTR::null();
    // What:     Converts the binary SID to `S-1-...` text.
    // Why:      The pipe name and SDDL use the text form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // convertSidToStringSidW(entry.user.sid, sidText);
    // ```
    // SAFETY: the SID came from the token buffer and the out slot is writable.
    unsafe { ConvertSidToStringSidW(entry.User.Sid, &mut sid_text) }
        .map_err(|error| return format!("cannot print this person's SID: {error}"))?;
    // What:     `converted` copies the SID text into an owned Rust string.
    // Why:      The allocation is freed below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const converted = sidText.toString();
    // ```
    // SAFETY: the pointer is the NUL-terminated string Windows just allocated.
    let converted = unsafe { sid_text.to_string() };
    // What:     Frees the SID text Windows allocated.
    // Why:      The text has been copied and the allocation must not leak.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // localFree(sidText);
    // ```
    // SAFETY: the pointer came from ConvertSidToStringSidW and is freed once.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(sid_text.0.cast())));
    }
    // What:     Returns the owned SID text or the UTF-16 failure.
    // Why:      The caller builds the pipe name and DACL from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return converted;
    // ```
    return converted
        .map_err(|error| return format!("this person's SID text is not valid UTF-16: {error}"));
}

/// What:
///     `current_session_id` asks Windows which session number this process runs in.
/// Why:
///     The pipe name carries the session so a person's sessions do not share one player.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function currentSessionId(): number
/// ```
fn current_session_id() -> Result<u32, String> {
    // What:     `session` receives this process's session number.
    // Why:      `ProcessIdToSessionId` writes the number here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let session = 0;
    // ```
    let mut session: u32 = 0;
    // What:     Maps the current process id to its Windows session number.
    // Why:      The session is part of the pipe name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // processIdToSessionId(getCurrentProcessId(), session);
    // ```
    // SAFETY: the out slot is writable and the process id is this process's own.
    unsafe { ProcessIdToSessionId(GetCurrentProcessId(), &mut session) }
        .map_err(|error| return format!("cannot read this process's session: {error}"))?;
    // What:     Returns the session number.
    // Why:      The caller writes it into the pipe name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return session;
    // ```
    return Ok(session);
}
