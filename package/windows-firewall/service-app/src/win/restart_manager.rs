//! What:
//!     Asking Windows' restart manager which programs hold one file open.
//! Why:
//!     A failure that names the program holding wfwc.exe tells the person exactly what to close.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function programsHoldingFile(path: string): string[]
//! ```

/// What:
///     `Path` is the standard library's borrowed file-system path.
/// Why:
///     The restart manager registers the exact full path of the file that could not be replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string path is enough in Node.
/// ```
use std::path::Path;
/// What:
///     `windows::Win32::System::RestartManager::{ CCH_RM_SESSION_KEY, RM_PROCESS_INFO, RmEndSession, RmGetList, RmRegisterResources, RmStartSession }` are the restart manager calls and record.
/// Why:
///     Those calls list the programs holding one file without guessing from process names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 restart manager calls.
/// ```
use windows::Win32::System::RestartManager::{
    CCH_RM_SESSION_KEY,
    RM_PROCESS_INFO,
    RmEndSession,
    RmGetList,
    RmRegisterResources,
    RmStartSession,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR, PWSTR }` own and lend the UTF-16 strings and pointer the calls take.
/// Why:
///     The file path is widened and the session key buffer is passed as a writable pointer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // UTF-16 string helpers for the Win32 boundary.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
    PWSTR,
};

/// What:
///     `ERROR_SUCCESS_STATUS` and `ERROR_MORE_DATA_STATUS` are the two Win32 status numbers these calls return.
/// Why:
///     The first `RmGetList` call reports `ERROR_MORE_DATA` with the count,
///     and a zero status means success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ERROR_SUCCESS_STATUS = 0;
/// const ERROR_MORE_DATA_STATUS = 234;
/// ```
const ERROR_SUCCESS_STATUS: u32 = 0;
/// The status value asking for a buffer of the reported size.
const ERROR_MORE_DATA_STATUS: u32 = 234;

/// What:
///     `wide_name` takes the first null-terminated UTF-16 name from one restart-manager fixed buffer.
/// Why:
///     `RM_PROCESS_INFO` stores its application or service name in a fixed array without a length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wideName(buffer: Uint16Array): string {
///   return new TextDecoder('utf-16le').decode(buffer).split('\0')[0];
/// }
/// ```
fn wide_name(buffer: &[u16]) -> String {
    // `units` collects the code units before the first zero.
    let mut units: Vec<u16> = Vec::new();
    for unit in buffer {
        if *unit == 0 {
            break;
        }
        units.push(*unit);
    }
    // `String::from_utf16_lossy` turns the code units into text without failing on odd values.
    return String::from_utf16_lossy(units.as_slice());
}

/// What:
///     `programs_holding_file` returns the names Windows' restart manager gives for the programs holding one file.
/// Why:
///     The file-in-use reason names the program when Windows can say it cheaply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programsHoldingFile(path: string): string[] {
///   // Start a session, register the file, read the affected apps, end the session.
///   // Return [] on any failure.
/// }
/// ```
pub(crate) fn programs_holding_file(path: &Path) -> Vec<String> {
    // `session` receives the restart manager session handle.
    let mut session: u32 = 0;
    // `key` holds the 33-code-unit session key the call writes.
    let mut key: [u16; CCH_RM_SESSION_KEY as usize + 1] = [0; CCH_RM_SESSION_KEY as usize + 1];
    // SAFETY: the key buffer is valid for the fixed length the call expects.
    let started = unsafe { RmStartSession(&mut session, Some(0), PWSTR(key.as_mut_ptr())) };
    if started.0 != ERROR_SUCCESS_STATUS {
        // `Vec::new()` reports no names when the restart manager cannot start.
        return Vec::new();
    }
    // `wide_path` keeps the UTF-16 file path alive through registration.
    let wide_path: HSTRING = HSTRING::from(path.as_os_str());
    // `files` is the one file name slice registration expects.
    let files: [PCWSTR; 1] = [PCWSTR(wide_path.as_ptr())];
    // SAFETY: the session handle is open and the path slice outlives the call.
    let registered = unsafe { RmRegisterResources(session, Some(files.as_slice()), None, None) };
    if registered.0 != ERROR_SUCCESS_STATUS {
        // SAFETY: the session handle opened above is ended once.
        let _ = unsafe { RmEndSession(session) };
        // `Vec::new()` reports no names when registration fails.
        return Vec::new();
    }
    // `needed` receives how many process records the call needs.
    let mut needed: u32 = 0;
    // `count` receives how many records the call filled.
    let mut count: u32 = 0;
    // `reasons` receives the reboot reason flags.
    let mut reasons: u32 = 0;
    // SAFETY: null records asks only for the needed count.
    let first = unsafe { RmGetList(session, &mut needed, &mut count, None, &mut reasons) };
    if first.0 != ERROR_MORE_DATA_STATUS && first.0 != ERROR_SUCCESS_STATUS {
        // SAFETY: the session handle opened above is ended once.
        let _ = unsafe { RmEndSession(session) };
        // No records could be read.
        return Vec::new();
    }
    // `records` holds the requested process records.
    let mut records: Vec<RM_PROCESS_INFO> = Vec::new();
    if needed > 0 {
        records.resize_with(needed as usize, RM_PROCESS_INFO::default);
        // `listed` starts with the allocated record count because `RmGetList` takes the buffer size as input.
        let mut listed: u32 = needed;
        let mut listed_reasons: u32 = 0;
        // SAFETY: the session handle is open and the record buffer holds `needed` entries.
        let second = unsafe {
            RmGetList(
                session,
                &mut needed,
                &mut listed,
                Some(records.as_mut_ptr()),
                &mut listed_reasons,
            )
        };
        if second.0 != ERROR_SUCCESS_STATUS {
            // SAFETY: the session handle opened above is ended once.
            let _ = unsafe { RmEndSession(session) };
            // No complete record list was filled.
            return Vec::new();
        }
        // `count` is the number of records filled when the second call succeeded.
        count = listed;
    }
    // SAFETY: the session handle opened above is ended once after the records are read.
    let _ = unsafe { RmEndSession(session) };
    // `names` collects one distinct program or service name per record.
    let mut names: Vec<String> = Vec::new();
    for index in 0..count.min(records.len() as u32) as usize {
        let Some(record) = records.get(index) else {
            continue;
        };
        // `name` reads the application name and falls back to the service short name.
        let mut name: String = wide_name(record.strAppName.as_slice());
        if name.is_empty() {
            name = wide_name(record.strServiceShortName.as_slice());
        }
        if name.is_empty() || names.contains(&name) {
            continue;
        }
        names.push(name);
    }
    return names;
}
