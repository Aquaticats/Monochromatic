//! What:
//!     Listing the programs Windows' App Paths registry list names.
//! Why:
//!     A person can name a program such as Acrobat that Windows' App Paths knows even when it never ran.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function appPathPrograms(): string[]
//! ```

/// What:
///     `crate::app_path_value::app_path_program` strips quotes and spaces from one App Paths value.
/// Why:
///     Windows stores some App Paths values quoted and some bare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { appPathProgram } from './app_path_value.ts';
/// ```
use crate::app_path_value::app_path_program;
/// What:
///     `crate::com::win32_error` turns a Win32 error number into this crate's error value.
/// Why:
///     Registry calls return Win32 error numbers instead of a result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { win32Error } from './com.ts';
/// ```
use crate::com::win32_error;
/// What:
///     `crate::error::AccessError` is this crate's one error value.
/// Why:
///     A failed registry open or query keeps Windows' own message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error.ts';
/// ```
use crate::error::AccessError;
/// What:
///     `crate::registry_bytes::wide_text_from_bytes` decodes the UTF-16 bytes of a registry string value.
/// Why:
///     App Paths default values are `REG_SZ` UTF-16 byte arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wideTextFromBytes } from './registry_bytes.ts';
/// ```
use crate::registry_bytes::wide_text_from_bytes;
/// What:
///     `crate::version_value::string_from_wide_units` decodes the UTF-16 subkey name Windows returns.
/// Why:
///     `RegEnumKeyExW` fills a wide name buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stringFromWideUnits } from './version_value.ts';
/// ```
use crate::version_value::string_from_wide_units;
/// What:
///     `std::collections::HashSet` removes repeated program paths without ordering them.
/// Why:
///     The same program can appear under more than one App Paths root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `new Set()`.
/// ```
use std::collections::HashSet;
/// What:
///     `windows::Win32::Foundation::{ ERROR_FILE_NOT_FOUND, ERROR_NO_MORE_ITEMS, ERROR_SUCCESS, HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, WIN32_ERROR }`
///     name the registry roots,
///     access results and status values.
/// Why:
///     Registry calls open a root,
///     enumerate names and read a value using these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI registry constants and handle type.
/// ```
use windows::Win32::Foundation::{
    ERROR_FILE_NOT_FOUND,
    ERROR_NO_MORE_ITEMS,
    ERROR_SUCCESS,
    WIN32_ERROR,
};
/// What:
///     `windows::Win32::System::Registry::{ KEY_READ, KEY_WOW64_64KEY, REG_EXPAND_SZ, REG_SAM_FLAGS, REG_SZ, REG_VALUE_TYPE, RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, RegQueryValueExW }`
///     read App Paths keys and their default values.
/// Why:
///     App Paths lives in the registry with one subkey per executable name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI bindings to the Windows registry API.
/// ```
use windows::Win32::System::Registry::{
    HKEY,
    HKEY_CURRENT_USER,
    HKEY_LOCAL_MACHINE,
    KEY_READ,
    KEY_WOW64_64KEY,
    REG_EXPAND_SZ,
    REG_SAM_FLAGS,
    REG_SZ,
    REG_VALUE_TYPE,
    RegCloseKey,
    RegEnumKeyExW,
    RegOpenKeyExW,
    RegQueryValueExW,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR, PWSTR }` own and lend the wide registry strings.
/// Why:
///     Registry calls take UTF-16 key names and write UTF-16 names into buffers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI wide-string types.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
    PWSTR,
};

/// What:
///     `APP_PATHS_SUBKEY` is the registry path under a root that holds App Paths entries.
/// Why:
///     Both the 64-bit machine root and the current user root use this subkey path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const APP_PATHS_SUBKEY = "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\App Paths";
/// ```
const APP_PATHS_SUBKEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\App Paths";
/// What:
///     `APP_PATHS_32_SUBKEY` is the 32-bit machine view of the App Paths subkey.
/// Why:
///     32-bit installers write their App Paths entries under the WOW6432Node view.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const APP_PATHS_32_SUBKEY = "SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\App Paths";
/// ```
const APP_PATHS_32_SUBKEY: &str =
    r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\App Paths";
/// What:
///     `MAX_SUBKEY_UNITS` is the UTF-16 buffer length for one registry subkey name.
///     `usize` matches slice lengths;
///     its sibling `u32` would need a cast at the slice boundary.
/// Why:
///     Windows registry key names are at most 255 characters,
///     so this buffer always fits one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_SUBKEY_UNITS = 256;
/// ```
const MAX_SUBKEY_UNITS: usize = 256;

/// What:
///     `RegKey` closes one open registry key when dropped.
/// Why:
///     Every return path after opening a key must close it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RegKey { close(): void }
/// ```
struct RegKey(
    /// The open registry key handle this value closes on drop.
    HKEY,
);

/// The close-on-drop of `RegKey`.
impl Drop for RegKey {
    /// What:
    ///     `drop` closes the open registry key exactly once.
    /// Why:
    ///     Registry handles leak without this close.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// close(): void { RegCloseKey(this.key); }
    /// ```
    fn drop(&mut self) {
        // SAFETY: the key was opened by this crate and is closed exactly once here.
        let _closed: WIN32_ERROR = unsafe { RegCloseKey(self.0) };
    }
}

/// What:
///     `app_path_programs` reads every App Paths program path from the machine and current-user roots,
///     including the 32-bit machine view.
/// Why:
///     `wfwc allow acrobat` and `wfwc block acrobat` find a program Windows' App Paths lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appPathPrograms(): string[]
/// ```
pub fn app_path_programs() -> Result<Vec<String>, AccessError> {
    // `REG_SAM_FLAGS` is combined at runtime because the registry access flags form a bit set.
    let machine_flags: REG_SAM_FLAGS = KEY_READ | KEY_WOW64_64KEY;
    // The three roots App Paths entries live under, each with its access flags.
    let roots: [(HKEY, &str, REG_SAM_FLAGS); 3] = [
        (HKEY_LOCAL_MACHINE, APP_PATHS_SUBKEY, machine_flags),
        (HKEY_LOCAL_MACHINE, APP_PATHS_32_SUBKEY, KEY_READ),
        (HKEY_CURRENT_USER, APP_PATHS_SUBKEY, KEY_READ),
    ];
    // `HashSet::new()` starts an empty set of distinct program paths.
    let mut programs: HashSet<String> = HashSet::new();
    for (root, subkey, access) in roots {
        let Some(key) = open_key(root, subkey, access)? else {
            continue;
        };
        for name in subkey_names(&key)? {
            let Some(entry) = open_key(key.0, name.as_str(), KEY_READ)? else {
                continue;
            };
            if let Some(program) = default_program(&entry)? {
                programs.insert(program);
            }
        }
    }
    // `Vec::new()` starts an empty owned list of sorted program paths.
    let mut sorted: Vec<String> = Vec::new();
    for program in programs {
        sorted.push(program);
    }
    sorted.sort();
    return Ok(sorted);
}

/// What:
///     `open_key` opens one registry key under a root,
///     returning `None` when that key does not exist.
///     `Option<RegKey>` is an open key or nothing;
///     its sibling `RegKey` would make a missing optional key an error.
/// Why:
///     The 32-bit view and current-user App Paths root may be absent on a fresh system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openKey(root: HKEY, subkey: string, access: number): RegKey | undefined
/// ```
fn open_key(
    root: HKEY,
    subkey: &str,
    access: REG_SAM_FLAGS,
) -> Result<Option<RegKey>, AccessError> {
    let wide: HSTRING = HSTRING::from(subkey);
    // `HKEY::default()` starts the empty handle `RegOpenKeyExW` fills.
    let mut key: HKEY = HKEY::default();
    // SAFETY: the wide subkey is null-terminated and `key` receives the opened handle.
    let status: WIN32_ERROR =
        unsafe { RegOpenKeyExW(root, PCWSTR(wide.as_ptr()), Some(0), access, &mut key) };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if status != ERROR_SUCCESS {
        return Err(win32_error("RegOpenKeyExW(App Paths)", status.0));
    }
    return Ok(Some(RegKey(key)));
}

/// What:
///     `subkey_names` lists the names of the immediate subkeys of one open key.
/// Why:
///     Each App Paths subkey is one executable name with a default program value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function subkeyNames(key: RegKey): string[]
/// ```
fn subkey_names(key: &RegKey) -> Result<Vec<String>, AccessError> {
    // `Vec::new()` starts an empty owned list of subkey names.
    let mut names: Vec<String> = Vec::new();
    let mut index: u32 = 0;
    loop {
        // `[0u16; MAX_SUBKEY_UNITS]` is the wide name buffer RegEnumKeyExW fills.
        let mut buffer: [u16; MAX_SUBKEY_UNITS] = [0u16; MAX_SUBKEY_UNITS];
        let mut length: u32 = MAX_SUBKEY_UNITS as u32;
        // SAFETY: the buffer has MAX_SUBKEY_UNITS units and `length` receives the name length.
        let status: WIN32_ERROR = unsafe {
            RegEnumKeyExW(
                key.0,
                index,
                Some(PWSTR(buffer.as_mut_ptr())),
                &mut length,
                None,
                None,
                None,
                None,
            )
        };
        if status == ERROR_NO_MORE_ITEMS {
            break;
        }
        if status != ERROR_SUCCESS {
            return Err(win32_error("RegEnumKeyExW(App Paths)", status.0));
        }
        let name: String = string_from_wide_units(&buffer[..length as usize]);
        names.push(name);
        index += 1;
    }
    return Ok(names);
}

/// What:
///     `default_program` reads the default value of one App Paths subkey as a program path,
///     returning `None` when the value is missing,
///     empty or not a string.
/// Why:
///     The default value names the executable file in the usual quoted or unquoted form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function defaultProgram(key: RegKey): string | undefined
/// ```
fn default_program(key: &RegKey) -> Result<Option<String>, AccessError> {
    // `REG_VALUE_TYPE(0)` starts the value type RegQueryValueExW reports.
    let mut value_type: REG_VALUE_TYPE = REG_VALUE_TYPE(0);
    let mut size: u32 = 0;
    // SAFETY: a null buffer asks only for the value's byte count and type.
    let status: WIN32_ERROR = unsafe {
        RegQueryValueExW(
            key.0,
            PCWSTR::null(),
            None,
            Some(&mut value_type),
            None,
            Some(&mut size),
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if status != ERROR_SUCCESS {
        return Err(win32_error("RegQueryValueExW(App Paths)", status.0));
    }
    if value_type != REG_SZ && value_type != REG_EXPAND_SZ {
        return Ok(None);
    }
    // `vec![0u8; ...]` allocates the byte buffer the second query fills.
    let mut bytes: Vec<u8> = vec![0u8; size as usize];
    // SAFETY: the buffer holds `size` bytes and `size` receives the bytes actually written.
    let query_status: WIN32_ERROR = unsafe {
        RegQueryValueExW(
            key.0,
            PCWSTR::null(),
            None,
            Some(&mut value_type),
            Some(bytes.as_mut_ptr()),
            Some(&mut size),
        )
    };
    if query_status != ERROR_SUCCESS {
        return Err(win32_error("RegQueryValueExW(App Paths)", query_status.0));
    }
    bytes.truncate(size as usize);
    let text: String = wide_text_from_bytes(bytes.as_slice())?;
    let program: String = app_path_program(text.as_str());
    if program.is_empty() {
        return Ok(None);
    }
    return Ok(Some(program));
}

/// What:
///     `mod tests` declares the sidecar test module for this file.
/// Why:
///     It keeps the Windows App Paths controls in a separate file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `app_paths_windows_tests.rs` beside `app_paths_windows.rs`.
/// ```
#[cfg(test)]
#[path = "app_paths_windows_tests.rs"]
mod tests;
