//! What:
//!     Listing the programs running now and reading one process's image path.
//! Why:
//!     A person can name a running program by its file,
//!     and a port listener is identified by its owning process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runningPrograms(): string[]
//! export function imagePathForPid(pid: number): string | undefined
//! ```

/// What:
///     `crate::com::{ close_handle, windows_error }` close Win32 handles and map Windows errors.
/// Why:
///     The process snapshot and process handles must be closed and errors keep Windows' message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { closeHandle, windowsError } from './com.ts';
/// ```
use crate::com::{
    close_handle,
    windows_error,
};
/// What:
///     `crate::error::AccessError` is this crate's one error value.
/// Why:
///     Creating the process snapshot can fail with Windows' message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error.ts';
/// ```
use crate::error::AccessError;
/// What:
///     `crate::version_value::string_from_wide_units` decodes the UTF-16 image path Windows returns.
/// Why:
///     `QueryFullProcessImageNameW` fills a UTF-16 buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stringFromWideUnits } from './version_value.ts';
/// ```
use crate::version_value::string_from_wide_units;
/// What:
///     `std::collections::HashSet` removes repeated program paths without ordering them.
///     Its sibling `BTreeSet` keeps order,
///     which the sort below already gives.
/// Why:
///     Several processes run the same executable,
///     and the list should name it once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set()`.
/// ```
use std::collections::HashSet;
/// What:
///     `windows::Win32::Foundation::HANDLE` is an owned Win32 handle.
/// Why:
///     The snapshot and process handles are closed when work ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI handle type.
/// ```
use windows::Win32::Foundation::HANDLE;
/// What:
///     `windows::Win32::System::Diagnostics::ToolHelp::{ CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS }`
///     enumerate every process number once.
/// Why:
///     A toolhelp snapshot lists all process numbers in one pass.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to process enumeration.
/// ```
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot,
    PROCESSENTRY32W,
    Process32FirstW,
    Process32NextW,
    TH32CS_SNAPPROCESS,
};
/// What:
///     `windows::Win32::System::Threading::{ OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW }`
///     open one process and read its executable path.
/// Why:
///     The path of a process's executable names which program holds a port or runs now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to process path queries.
/// ```
use windows::Win32::System::Threading::{
    OpenProcess,
    PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW,
};
/// What:
///     `windows::core::PWSTR` lends the wide buffer QueryFullProcessImageNameW fills.
/// Why:
///     The API writes the image path as UTF-16 code units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI wide-string pointer.
/// ```
use windows::core::PWSTR;

/// What:
///     `IMAGE_PATH_BUFFER_UNITS` holds the longest extended Windows path in UTF-16 units plus its zero.
///     `usize` matches slice lengths;
///     its sibling `u32` would need a cast at the buffer boundary.
/// Why:
///     Windows documents extended file paths up to 32767 characters,
///     so a shorter buffer could silently skip a long program path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IMAGE_PATH_BUFFER_UNITS = 32768;
/// ```
const IMAGE_PATH_BUFFER_UNITS: usize = 32768;

/// What:
///     `ProcessSnapshot` closes its toolhelp snapshot handle when dropped.
/// Why:
///     The snapshot handle must be closed on every return path after creation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ProcessSnapshot { close(): void }
/// ```
struct ProcessSnapshot(
    /// The toolhelp snapshot handle this value closes on drop.
    HANDLE,
);

/// The close-on-drop of `ProcessSnapshot`.
impl Drop for ProcessSnapshot {
    /// What:
    ///     `drop` closes the snapshot handle exactly once.
    /// Why:
    ///     A snapshot leaks a kernel handle without this close.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// close(): void { CloseHandle(this.handle); }
    /// ```
    fn drop(&mut self) {
        close_handle(self.0);
    }
}

/// What:
///     `running_programs` lists the distinct full paths of the programs running now,
///     sorted in text order.
/// Why:
///     `wfwc allow` and `wfwc block` can find a program by its file name among running programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runningPrograms(): string[]
/// ```
pub fn running_programs() -> Result<Vec<String>, AccessError> {
    // SAFETY: TH32CS_SNAPPROCESS with process id 0 lists every process.
    let snapshot: HANDLE = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }
        .map_err(|error| return windows_error("CreateToolhelp32Snapshot", &error))?;
    // `ProcessSnapshot` closes the snapshot on every return path from here.
    let _snapshot: ProcessSnapshot = ProcessSnapshot(snapshot);
    // `dwSize` carries the structure size and the other fields start zeroed.
    let mut entry: PROCESSENTRY32W = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    // SAFETY: the entry is initialised with its size for the first process.
    unsafe { Process32FirstW(snapshot, &mut entry) }
        .map_err(|error| return windows_error("Process32FirstW", &error))?;
    // `HashSet::new()` starts an empty set of distinct program paths.
    let mut paths: HashSet<String> = HashSet::new();
    loop {
        if entry.th32ProcessID > 4
            && let Some(path) = image_path_for_pid(entry.th32ProcessID)
        {
            paths.insert(path);
        }
        // SAFETY: the entry is initialised and Process32NextW fills it for the next process.
        let next = unsafe { Process32NextW(snapshot, &mut entry) };
        if next.is_err() {
            break;
        }
    }
    // `Vec::new()` starts an empty owned list of sorted paths.
    let mut sorted: Vec<String> = Vec::new();
    for path in paths {
        sorted.push(path);
    }
    sorted.sort();
    return Ok(sorted);
}

/// What:
///     `image_path_for_pid` reads the full executable path of one process number,
///     or returns `None` when the process cannot be opened or named.
///     `Option<String>` is a path or nothing;
///     its sibling `Result` would make an exited process an error for the caller.
/// Why:
///     A port listener names the program through its owning process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function imagePathForPid(pid: number): string | undefined
/// ```
pub(crate) fn image_path_for_pid(pid: u32) -> Option<String> {
    if pid <= 4 {
        return Some("System".to_string());
    }
    // SAFETY: opens the process for a limited query; failure means it exited or is hidden.
    let handle = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?;
    // `vec![0u16; ...]` is the wide buffer QueryFullProcessImageNameW fills.
    let mut buffer: Vec<u16> = vec![0u16; IMAGE_PATH_BUFFER_UNITS];
    let mut length: u32 = IMAGE_PATH_BUFFER_UNITS as u32;
    // SAFETY: the buffer holds IMAGE_PATH_BUFFER_UNITS units and length receives the used count.
    let named = unsafe {
        QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &mut length,
        )
    };
    close_handle(handle);
    named.ok()?;
    let end: usize = (length as usize).min(buffer.len());
    let path: String = string_from_wide_units(&buffer[..end]);
    if path.is_empty() {
        return None;
    }
    return Some(path);
}

/// What:
///     `mod tests` declares the sidecar test module for this file.
/// Why:
///     It keeps the Windows running-program controls in a separate file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `process_windows_tests.rs` beside `process_windows.rs`.
/// ```
#[cfg(test)]
#[path = "process_windows_tests.rs"]
mod tests;
