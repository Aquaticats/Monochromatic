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
///     `crate::com::win32_error` turns a Windows status code (`WIN32_ERROR`) into this crate's error value.
/// Why:
///     `RegOpenKeyExW`,
///     `RegEnumKeyExW` and `RegQueryValueExW` report failure as a status instead of a `Result`,
///     and each call site here names its own operation in the error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { win32Error } from './com.ts';
/// ```
use crate::com::win32_error;
/// What:
///     `crate::error::AccessError` is this crate's one error value,
///     carrying the operation that failed plus the message Windows wrote,
///     and every App Paths helper here returns it on failure.
/// Why:
///     A failed registry open or query keeps Windows' own message,
///     so `wfwc` can show it.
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
///     `windows::Win32::Foundation::{ ERROR_FILE_NOT_FOUND, ERROR_NO_MORE_ITEMS, ERROR_SUCCESS, WIN32_ERROR }`
///     name the registry result code Windows returns and its three cases used here:
///     `WIN32_ERROR` is the newtype over that number,
///     `ERROR_SUCCESS` means the call worked,
///     `ERROR_FILE_NOT_FOUND` means the key or value is absent,
///     and `ERROR_NO_MORE_ITEMS` ends the name loop.
/// Why:
///     This file compares the raw result of each registry call against these statuses,
///     and only its own error mapping turns the other statuses into an error value.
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
///     `windows::Win32::System::Registry::{ HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_64KEY, REG_EXPAND_SZ, REG_SAM_FLAGS, REG_SZ, REG_VALUE_TYPE, RegCloseKey, RegEnumKeyExW, RegOpenKeyExW, RegQueryValueExW }`
///     are the registry roots used here,
///     the read and 64-bit-view access flags,
///     the string value types accepted,
///     and the four registry calls this file wraps.
/// Why:
///     App Paths lives in the registry with one subkey per executable name,
///     so the listing must open three roots,
///     enumerate subkey names,
///     read the default value and close every opened handle.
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
///     `windows::core::{ HSTRING, PCWSTR, PWSTR }` are the wide-string types the registry calls take or fill:
///     `HSTRING` owns a UTF-16 key name,
///     `PCWSTR` lends a null-terminated pointer to one,
///     and `PWSTR` lends a writable pointer where `RegEnumKeyExW` writes the name.
/// Why:
///     Registry calls take UTF-16 key names and write UTF-16 names into buffers,
///     and only these wrappers let safe code pass and keep them.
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
        // What:     `self.0` reads the handle owned by this guard;
        //           `unsafe` calls the raw Win32 close function and `let _closed` discards its status.
        // Why:      Closing the handle is the whole purpose of `Drop`,
        //           and a close status cannot be returned from a destructor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // RegCloseKey(this.key);
        // ```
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
        // What:     `let Some(key) = open_key(...)? else { continue; }` runs the call,
        //           the `?` returns early with `Err` if the call fails,
        //           and the `let ... else` block runs when the key is absent (`None`).
        // Why:      A missing App Paths root is normal on a fresh system,
        //           so only a real registry failure is an error here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const key = openKey(root, subkey, access);
        // if (key === undefined) continue;
        // ```
        let Some(key) = open_key(root, subkey, access)? else {
            continue;
        };
        for name in subkey_names(&key)? {
            // What:     `key.0` reads the handle out of the `RegKey` tuple struct,
            //           `.as_str()` lends the name as a string slice,
            //           and `?` propagates an open failure.
            // Why:      Each subkey name is one App Paths entry to read.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const entry = openKey(key.handle, name, KEY_READ);
            // if (entry === undefined) continue;
            // ```
            let Some(entry) = open_key(key.0, name.as_str(), KEY_READ)? else {
                continue;
            };
            // What:     `default_program(&entry)?` lends the key and propagates a read error,
            //           and `if let Some(program)` runs only when a program text came back.
            // Why:      An entry without a usable default value is skipped,
            //           and `programs.insert` drops a path another root already gave.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const program = defaultProgram(entry);
            // if (program !== undefined) programs.add(program);
            // ```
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
    // What:     `HSTRING::from(subkey)` copies the borrowed text into an owned UTF-16 buffer
    //           that `RegOpenKeyExW` can read without a lifetime from the caller.
    // Why:      The registry call needs a null-terminated wide string alive across the call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wide = Buffer.from(subkey, 'utf16le');
    // ```
    let wide: HSTRING = HSTRING::from(subkey);
    // `HKEY::default()` starts the empty handle `RegOpenKeyExW` fills.
    let mut key: HKEY = HKEY::default();
    // What:     The `unsafe` block calls the raw Win32 function.
    //           `PCWSTR(wide.as_ptr())` wraps the buffer pointer as a wide-string pointer,
    //           `Some(0)` wraps the reserved zero value `RegOpenKeyExW` accepts,
    //           and `&mut key` lends the local handle so the call can write the opened key into it.
    // Why:      This is the one call that turns a subkey path into a handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const status = RegOpenKeyExW(root, widePointer, 0, access, keySlot);
    // ```
    // SAFETY: the wide subkey is null-terminated and `key` receives the opened handle.
    let status: WIN32_ERROR =
        unsafe { RegOpenKeyExW(root, PCWSTR(wide.as_ptr()), Some(0), access, &mut key) };
    // What:     `Ok(None)` is the success value with "no key"; `Err(...)` is the failure value,
    //           and `status.0` unwraps the number inside `WIN32_ERROR`.
    // Why:      A missing key stays `None`; any other status becomes an `AccessError`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (status === ERROR_FILE_NOT_FOUND) return undefined;
    // if (status !== ERROR_SUCCESS) throw win32Error('RegOpenKeyExW(App Paths)', status.code);
    // ```
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if status != ERROR_SUCCESS {
        return Err(win32_error("RegOpenKeyExW(App Paths)", status.0));
    }
    // What:     `Ok(Some(RegKey(key)))` wraps the handle in the close-on-drop guard,
    //           then in `Some` and `Ok`, and hands it back as the function's tail value.
    // Why:      The caller gets a key that closes itself when it goes out of scope.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return new RegKey(key);
    // ```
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
        // What:     `[0u16; MAX_SUBKEY_UNITS]` allocates a fixed-size array of zeroed 16-bit units on the stack,
        //           the buffer `RegEnumKeyExW` writes one UTF-16 name into.
        // Why:      The array's size is known at compile time, so no heap allocation is needed per name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const buffer = new Uint16Array(MAX_SUBKEY_UNITS);
        // ```
        let mut buffer: [u16; MAX_SUBKEY_UNITS] = [0u16; MAX_SUBKEY_UNITS];
        // What:     `MAX_SUBKEY_UNITS as u32` converts the buffer length to the 32-bit count Win32 takes.
        // Why:      The call fills `length` with the units written, which then bounds the name slice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let length = MAX_SUBKEY_UNITS;
        // ```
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
        // What:     `&buffer[..length as usize]` borrows only the units the call wrote,
        //           and `string_from_wide_units` decodes them into an owned `String`.
        // Why:      The rest of the zeroed buffer is not part of the name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // names.push(stringFromWideUnits(buffer.subarray(0, length)));
        // ```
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
    // What:     `REG_VALUE_TYPE(0)` constructs the newtype holding a registry value type;
    //           zero is a placeholder that `RegQueryValueExW` overwrites with the real type.
    // Why:      The first query only asks for the value's type and byte count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let valueType = 0;
    // let size = 0;
    // ```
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
    // What:     `bytes.truncate(size as usize)` shrinks the buffer to the bytes the second query wrote,
    //           dropping any slack left from the first, larger count.
    // Why:      The decoder below must not see trailing zero bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bytes = bytes.subarray(0, size);
    // ```
    bytes.truncate(size as usize);
    // What:     `bytes.as_slice()` lends the bytes read-only
    //           and `?` returns early if the length is not a whole number of UTF-16 units.
    // Why:      App Paths stores this default value as `REG_SZ`, which Windows returns as UTF-16 bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = wideTextFromBytes(bytes);
    // ```
    let text: String = wide_text_from_bytes(bytes.as_slice())?;
    // What:     `text.as_str()` lends the decoded text to the quote stripper,
    //           which returns an owned `String`.
    // Why:      Windows stores some App Paths values quoted and some bare.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = appPathProgram(text);
    // ```
    let program: String = app_path_program(text.as_str());
    if program.is_empty() {
        return Ok(None);
    }
    // What:     `Ok(Some(program))` is the success value carrying "one program",
    //           and the missing `;` makes it the function's return value.
    // Why:      The caller inserts this program path and moves on to the next subkey.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return program;
    // ```
    return Ok(Some(program));
}

/// What:
///     `mod tests` declares `src/app_paths_windows_tests.rs` as this file's test module,
///     wired in only while tests are built through `#[cfg(test)]`.
/// Why:
///     The tests add and delete App Paths keys under the current user's registry,
///     and live in a sidecar file so they never compile into the shipped library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `app_paths_windows_tests.rs` beside `app_paths_windows.rs`.
/// ```
#[cfg(test)]
#[path = "app_paths_windows_tests.rs"]
mod tests;
