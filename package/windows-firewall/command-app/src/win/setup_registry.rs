//! What:
//!     Reading and writing the machine PATH value.
//! Why:
//!     Setup puts the install folder on PATH and keeps every other folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function readMachinePath(): Result<{ value: string; kind: number }, string>
//! export function writeMachinePath(value: string, kind: number): Result<void, string>
//! ```

/// What:
///     `windows::Win32::Foundation::ERROR_SUCCESS` is Win32's zero "the call worked" status code.
/// Why:
///     Each registry call returns a status code instead of throwing,
///     so this value is the one test every call compares against.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ERROR_SUCCESS = 0;
/// ```
use windows::Win32::Foundation::ERROR_SUCCESS;
/// What:
///     `windows::Win32::System::Registry::{ HKEY, HKEY_LOCAL_MACHINE, KEY_READ, KEY_SET_VALUE,
///     REG_VALUE_TYPE, RegCloseKey, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW }`
///     are the registry handle and root key,
///     access masks,
///     value type and the calls to open,
///     query,
///     write and close a key.
/// Why:
///     Machine PATH and the service's failure reason live in the registry,
///     and this file reads and writes them directly with Win32 calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HKEY, HKEY_LOCAL_MACHINE, KEY_READ, KEY_SET_VALUE, REG_VALUE_TYPE, RegCloseKey, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW } from 'win32-registry';
/// ```
use windows::Win32::System::Registry::{
    HKEY,
    HKEY_LOCAL_MACHINE,
    KEY_READ,
    KEY_SET_VALUE,
    REG_VALUE_TYPE,
    RegCloseKey,
    RegOpenKeyExW,
    RegQueryValueExW,
    RegSetValueExW,
};
/// What:
///     `windows::Win32::UI::WindowsAndMessaging::{ HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW,
///     WM_SETTINGCHANGE }` broadcast one settings-change message to every top-level window.
/// Why:
///     After writing machine PATH,
///     new terminals and programs must hear that the environment changed;
///     `SMTO_ABORTIFHUNG` keeps one stuck window from blocking the write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE } from 'win32-messaging';
/// ```
use windows::Win32::UI::WindowsAndMessaging::{
    HWND_BROADCAST,
    SMTO_ABORTIFHUNG,
    SendMessageTimeoutW,
    WM_SETTINGCHANGE,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR }` own a UTF-16 string and lend a pointer to its text.
///     Their siblings are the Rust `String`/`&str`,
///     which Win32 calls do not accept.
/// Why:
///     The registry and broadcast calls take null-terminated UTF-16 names,
///     and `HSTRING` keeps each name alive for the call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node/TS strings are passed to Win32 wrappers that encode them as UTF-16.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `ENV_KEY` is the registry key holding the machine PATH.
/// Why:
///     Reading and writing PATH both open this one key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENV_KEY = 'SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Environment';
/// ```
const ENV_KEY: &str = r"SYSTEM\CurrentControlSet\Control\Session Manager\Environment";
/// What:
///     `PATH_VALUE` is the value name of the machine PATH under the environment key.
/// Why:
///     The registry query and write name this one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PATH_VALUE = 'Path';
/// ```
const PATH_VALUE: &str = "Path";
/// What:
///     `read_machine_path` reads the machine PATH text and its registry type.
/// Why:
///     Setup checks whether the install folder is already on PATH and repairs it when not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readMachinePath(): Result<{ value: string; kind: number }, string>
/// ```
pub fn read_machine_path() -> Result<(String, REG_VALUE_TYPE), String> {
    // What:     `HKEY::default()` is a zeroed handle placeholder that `RegOpenKeyExW` fills in.
    //           `HSTRING::from(ENV_KEY)` converts the Rust `&str` key path into the UTF-16
    //           string the Win32 call expects.
    // Why:      Rust does not let a Win32 call write into an uninitialised value,
    //           and the key name must outlive the call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let key: HKEY = { value: 0n };
    // const keyName = toUtf16(ENV_KEY);
    // ```
    let mut key: HKEY = HKEY::default();
    let key_name: HSTRING = HSTRING::from(ENV_KEY);
    // What:     `unsafe { ... }` marks a block whose calls the compiler cannot check for memory
    //           safety; the comment above it states the promise that makes it sound.
    //           `PCWSTR(key_name.as_ptr())` lends the UTF-16 pointer and `&mut key` lets the call write.
    // Why:      Win32 registry calls are foreign functions with these checks on the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const opened = RegOpenKeyExW(HKEY_LOCAL_MACHINE, keyName, undefined, KEY_READ, key);
    // ```
    let opened = unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(key_name.as_ptr()),
            None,
            KEY_READ,
            &mut key,
        )
    };
    if opened != ERROR_SUCCESS {
        return Err("cannot open the machine PATH setting".to_string());
    }
    let value_name: HSTRING = HSTRING::from(PATH_VALUE);
    let mut kind: REG_VALUE_TYPE = REG_VALUE_TYPE::default();
    let mut size: u32 = 0;
    // SAFETY: The first query asks only for type and size.
    let sized = unsafe {
        RegQueryValueExW(
            key,
            PCWSTR(value_name.as_ptr()),
            None,
            Some(&mut kind),
            None,
            Some(&mut size),
        )
    };
    if sized != ERROR_SUCCESS || size == 0 {
        // SAFETY: The key opened above is closed once.
        unsafe {
            let _ = RegCloseKey(key);
        }
        return Err("cannot read the machine PATH setting".to_string());
    }
    let mut bytes: Vec<u8> = vec![0u8; size as usize];
    // SAFETY: The buffer has the size the first query asked for.
    let read = unsafe {
        RegQueryValueExW(
            key,
            PCWSTR(value_name.as_ptr()),
            None,
            Some(&mut kind),
            Some(bytes.as_mut_ptr()),
            Some(&mut size),
        )
    };
    // SAFETY: The key opened above is closed once.
    unsafe {
        let _ = RegCloseKey(key);
    }
    if read != ERROR_SUCCESS {
        return Err("cannot read the machine PATH setting".to_string());
    }
    // What:     `.as_chunks::<2>()` views the byte buffer as pairs of bytes;
    //           `.0` is the slice of complete pairs.
    //           `.map(|pair| ...)` combines each pair into one little-endian `u16`,
    //           `.take_while(|unit| ...)` stops at the UTF-16 null terminator,
    //           and `.collect()` gathers them into a `Vec<u16>`.
    // Why:      The registry returns UTF-16 text as raw little-endian bytes,
    //           and Windows stores the string length separately only in the byte count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words: number[] = pairsOf(bytes).map(pair => pair[0] | (pair[1] << 8));
    // const text: string = String.fromCharCode(...words.slice(0, words.indexOf(0)));
    // ```
    let words: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| return u16::from_le_bytes(*pair))
        .take_while(|unit| return *unit != 0)
        .collect();
    // `String::from_utf16_lossy` decodes UTF-16 into an owned `String`,
    // replacing an invalid code unit rather than failing.
    let text: String = String::from_utf16_lossy(words.as_slice());
    // `Ok((text, kind))` wraps the owned text and registry type as the success value.
    return Ok((text, kind));
}

/// What:
///     `tell_windows_the_path_changed` tells every open window that the settings for programs changed.
///     The desktop reads them again and gives them to every terminal it opens from then on.
/// Why:
///     "The word wfwc works in every new terminal" is only so when the desktop knows.
///     An older wfwc may have put its folder there without telling it,
///     for example from a script that nobody was signed in for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tellWindowsThePathChanged(): void
/// ```
pub fn tell_windows_the_path_changed() {
    let environment: HSTRING = HSTRING::from("Environment");
    // `usize` is the unsigned integer type sized for memory (its siblings are `u32` and `u64`);
    // the broadcast call writes its result there.
    let mut result: usize = 0;
    // What:     `let _ = ...` discards the call's return value on purpose;
    //           it is the broadcast message's result, which this call ignores.
    // Why:      The PATH write already succeeded, and a window that does not answer
    //           must not fail the whole setup step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, 0, environment, SMTO_ABORTIFHUNG, 5000, result);
    // ```
    let _ = unsafe {
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            windows::Win32::Foundation::WPARAM(0),
            windows::Win32::Foundation::LPARAM(environment.as_ptr() as isize),
            SMTO_ABORTIFHUNG,
            5_000,
            Some(&mut result),
        )
    };
}

/// What:
///     `write_machine_path` writes the machine PATH text back and tells Windows it changed.
/// Why:
///     Setup adds the install folder to PATH without dropping any other folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeMachinePath(value: string, kind: number): Result<void, string>
/// ```
pub fn write_machine_path(
    value: &str,
    kind: REG_VALUE_TYPE,
) -> Result<(), String> {
    let mut key: HKEY = HKEY::default();
    let key_name: HSTRING = HSTRING::from(ENV_KEY);
    // SAFETY: The key name outlives the call and the key is closed below.
    let opened = unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(key_name.as_ptr()),
            None,
            KEY_SET_VALUE,
            &mut key,
        )
    };
    if opened != ERROR_SUCCESS {
        return Err("cannot open the machine PATH setting for writing".to_string());
    }
    let value_name: HSTRING = HSTRING::from(PATH_VALUE);
    // What:     `.encode_utf16().collect()` turns the Rust `&str` into a `Vec<u16>` of UTF-16
    //           code units; `wide.push(0)` appends the null terminator.
    //           `bytes` is a `Vec<u8>` (a growable byte list) that receives each unit's two
    //           little-endian bytes with `.extend_from_slice(&unit.to_le_bytes())`.
    // Why:      `RegSetValueExW` writes the value as raw bytes in the encoding `kind` names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wide: number[] = [...encodeUtf16(value), 0];
    // const bytes: number[] = [];
    // for (const unit of wide) bytes.push(...leBytes(unit));
    // ```
    let mut wide: Vec<u16> = value.encode_utf16().collect();
    wide.push(0);
    let mut bytes: Vec<u8> = Vec::new();
    for unit in &wide {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    // SAFETY: The key is open and the value bytes outlive the call.
    let written = unsafe {
        RegSetValueExW(
            key,
            PCWSTR(value_name.as_ptr()),
            None,
            kind,
            Some(bytes.as_slice()),
        )
    };
    // SAFETY: The key opened above is closed once.
    unsafe {
        let _ = RegCloseKey(key);
    }
    if written != ERROR_SUCCESS {
        return Err("cannot write the machine PATH setting".to_string());
    }
    tell_windows_the_path_changed();
    return Ok(());
}
/// What:
///     `read_start_failure_reason` reads the service's last failed-start reason from the registry.
/// Why:
///     The service keeps the reason its start failed under its Parameters key,
///     and setup shows that reason and what to do next.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readStartFailureReason(): string | undefined
/// ```
pub fn read_start_failure_reason() -> Option<String> {
    let key_path: HSTRING = HSTRING::from("SYSTEM\\CurrentControlSet\\Services\\wfwc\\Parameters");
    let mut key: HKEY = HKEY::default();
    // SAFETY: the key path outlives the call and the key is closed below.
    let opened = unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(key_path.as_ptr()),
            None,
            KEY_READ,
            &mut key,
        )
    };
    if opened != ERROR_SUCCESS {
        return None;
    }
    let value_name: HSTRING = HSTRING::from(wfwc_service_messages::LAST_START_FAILURE_VALUE);
    // `u32` is an unsigned 32-bit count, the width Win32 registry calls use for byte sizes.
    let mut kind: REG_VALUE_TYPE = REG_VALUE_TYPE::default();
    let mut size: u32 = 0;
    // SAFETY: first query asks only for type and size.
    let sized = unsafe {
        RegQueryValueExW(
            key,
            PCWSTR(value_name.as_ptr()),
            None,
            Some(&mut kind),
            None,
            Some(&mut size),
        )
    };
    if sized != ERROR_SUCCESS || size == 0 {
        // SAFETY: the key opened above is closed once.
        unsafe {
            let _ = RegCloseKey(key);
        }
        return None;
    }
    let mut bytes: Vec<u8> = vec![0u8; size as usize];
    // SAFETY: the buffer has the size the first query asked for.
    let read = unsafe {
        RegQueryValueExW(
            key,
            PCWSTR(value_name.as_ptr()),
            None,
            Some(&mut kind),
            Some(bytes.as_mut_ptr()),
            Some(&mut size),
        )
    };
    // SAFETY: the key opened above is closed once.
    unsafe {
        let _ = RegCloseKey(key);
    }
    if read != ERROR_SUCCESS {
        return None;
    }
    let words: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| return u16::from_le_bytes(*pair))
        .take_while(|unit| return *unit != 0)
        .collect();
    let text: String = String::from_utf16_lossy(words.as_slice());
    // `Some(text)` wraps the reason text as the present value of `Option<String>`;
    // `None` above meant the service had no failure reason to report.
    return Some(text);
}
