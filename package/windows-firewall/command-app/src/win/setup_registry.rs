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
///     `windows::Win32::Foundation` supplies the names this file uses.
/// Why:
///     This file keeps its decisions in one place and imports what it needs.
use windows::Win32::Foundation::ERROR_SUCCESS;
/// What:
///     `windows::Win32::System::Registry` supplies the names this file uses.
/// Why:
///     This file keeps its decisions in one place and imports what it needs.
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
///     `windows::Win32::UI::WindowsAndMessaging` supplies the names this file uses.
/// Why:
///     This file keeps its decisions in one place and imports what it needs.
use windows::Win32::UI::WindowsAndMessaging::{
    HWND_BROADCAST,
    SMTO_ABORTIFHUNG,
    SendMessageTimeoutW,
    WM_SETTINGCHANGE,
};
/// What:
///     `windows::core` supplies the names this file uses.
/// Why:
///     This file keeps its decisions in one place and imports what it needs.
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
    let mut key: HKEY = HKEY::default();
    let key_name: HSTRING = HSTRING::from(ENV_KEY);
    // SAFETY: The key name outlives the call and the key is closed below.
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
    let words: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| return u16::from_le_bytes(*pair))
        .take_while(|unit| return *unit != 0)
        .collect();
    let text: String = String::from_utf16_lossy(words.as_slice());
    return Ok((text, kind));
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
    let environment: HSTRING = HSTRING::from("Environment");
    let mut result: usize = 0;
    // SAFETY: The message is a synchronous broadcast with one valid pointer.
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
    return Some(text);
}
