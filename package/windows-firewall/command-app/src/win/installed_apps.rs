//! What:
//!     The entry of wfwc in Installed apps in Windows settings:
//!     writing it with name,
//!     version,
//!     publisher,
//!     size,
//!     icon and uninstall command,
//!     reading whether it is current,
//!     and deleting it on removal.
//! Why:
//!     Windows reads one uninstall registry key to show the program and start `wfwc uninstall`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function writeInstallEntry(folder: string): Result<void, string>
//! export function installEntryIsCurrent(): boolean
//! export function removeInstallEntry(): Result<void, string>
//! ```

/// What:
///     `std::path::Path` borrows the install folder whose files give the size.
/// Why:
///     Estimated size and the icon path both come from the installed program folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::Path;

/// What:
///     `windows::Win32::Foundation::{ ERROR_FILE_NOT_FOUND, ERROR_SUCCESS, ERROR_PATH_NOT_FOUND }`
///     are the registry status values this file treats as absent or successful.
/// Why:
///     A missing uninstall key is not a failure while removing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 error constants.
/// ```
use windows::Win32::Foundation::{
    ERROR_FILE_NOT_FOUND,
    ERROR_PATH_NOT_FOUND,
    ERROR_SUCCESS,
};
/// What:
///     `windows::Win32::System::Registry::{ HKEY, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE, REG_DWORD,
///     REG_OPTION_NON_VOLATILE, REG_SZ, REG_VALUE_TYPE, RegCloseKey, RegCreateKeyExW, RegDeleteTreeW,
///     RegOpenKeyExW, RegQueryValueExW, RegSetValueExW }` are the registry handle and root key,
///     access and value-type constants and the calls that open,
///     create,
///     read,
///     write and delete registry values.
/// Why:
///     Windows Installed apps reads only this one registry location.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 registry calls.
/// ```
use windows::Win32::System::Registry::{
    HKEY,
    HKEY_LOCAL_MACHINE,
    KEY_READ,
    KEY_WRITE,
    REG_DWORD,
    REG_OPTION_NON_VOLATILE,
    REG_SZ,
    REG_VALUE_TYPE,
    RegCloseKey,
    RegCreateKeyExW,
    RegDeleteTreeW,
    RegOpenKeyExW,
    RegQueryValueExW,
    RegSetValueExW,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR }` own and lend UTF-16 strings for registry calls.
/// Why:
///     Every registry call takes wide key and value names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // UTF-16 string helpers for the Win32 boundary.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `UNINSTALL_KEY` is the registry key Windows settings reads for one installed program.
/// Why:
///     Writing and deleting the entry both use this one path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNINSTALL_KEY = 'SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\wfwc';
/// ```
const UNINSTALL_KEY: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\wfwc";
/// What:
///     `DISPLAY_NAME` is the program name shown in Installed apps.
/// Why:
///     A person looking for wfwc sees the same short word the command and README use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DISPLAY_NAME = 'wfwc';
/// ```
const DISPLAY_NAME: &str = "wfwc";
/// What:
///     `PUBLISHER` is the organization name shown beside the program.
/// Why:
///     Windows never shows a blank publisher for an entry this project writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PUBLISHER = 'Aquaticats';
/// ```
const PUBLISHER: &str = "Aquaticats";
/// What:
///     `DISPLAY_VERSION` is the version of this build shown in Installed apps.
/// Why:
///     A newer build set up over an older one writes its own version here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DISPLAY_VERSION = '0.1.0';
/// ```
const DISPLAY_VERSION: &str = env!("CARGO_PKG_VERSION");
/// What:
///     `ICON_FILE_NAME` is the icon file copied beside the installed programs.
/// Why:
///     A cross-built exe carries no icon resource,
///     so Installed apps reads this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ICON_FILE_NAME = 'wfwc.ico';
/// ```
const ICON_FILE_NAME: &str = "wfwc.ico";
/// What:
///     `ICON_BYTES` is the committed multi-size Windows icon embedded into wfwc.
/// Why:
///     Setup can write the icon into its folder even when started from Downloads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import iconBytes from '../assets/wfwc.ico';
/// ```
const ICON_BYTES: &[u8] = include_bytes!("../../assets/wfwc.ico");
/// What:
///     `BYTES_PER_KILOBYTE` converts the installed file sizes to Windows' size unit.
/// Why:
///     The uninstall key stores EstimatedSize in kilobytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BYTES_PER_KILOBYTE = 1024;
/// ```
const BYTES_PER_KILOBYTE: u64 = 1024;

/// What:
///     `write_string` writes one REG_SZ value under an open key.
/// Why:
///     Every text value of the uninstall entry goes through one checked call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeString(key: HKEY, name: string, value: string): Result<void, string>
/// ```
fn write_string(
    key: HKEY,
    name: &str,
    value: &str,
) -> Result<(), String> {
    let wide: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
    let mut bytes: Vec<u8> = Vec::new();
    for unit in &wide {
        bytes.extend_from_slice(&unit.to_le_bytes());
    }
    let value_name: HSTRING = HSTRING::from(name);
    // SAFETY: the key is open and both buffers outlive the call.
    let written = unsafe {
        RegSetValueExW(
            key,
            PCWSTR(value_name.as_ptr()),
            None,
            REG_SZ,
            Some(bytes.as_slice()),
        )
    };
    if written != ERROR_SUCCESS {
        return Err(format!("cannot write the uninstall setting {name}"));
    }
    return Ok(());
}

/// What:
///     `write_dword` writes one REG_DWORD value under an open key.
/// Why:
///     Estimated size and the no-modify flags are whole numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeDword(key: HKEY, name: string, value: number): Result<void, string>
/// ```
fn write_dword(
    key: HKEY,
    name: &str,
    value: u32,
) -> Result<(), String> {
    let value_name: HSTRING = HSTRING::from(name);
    let bytes: [u8; 4] = value.to_le_bytes();
    // SAFETY: the key is open and the four-byte buffer outlives the call.
    let written = unsafe {
        RegSetValueExW(
            key,
            PCWSTR(value_name.as_ptr()),
            None,
            REG_DWORD,
            Some(bytes.as_slice()),
        )
    };
    if written != ERROR_SUCCESS {
        return Err(format!("cannot write the uninstall setting {name}"));
    }
    return Ok(());
}

/// What:
///     `read_string` reads one REG_SZ value under an open key.
/// Why:
///     Setup checks whether the stored version and command still match this build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readString(key: HKEY, name: string): string | undefined
/// ```
fn read_string(
    key: HKEY,
    name: &str,
) -> Option<String> {
    let value_name: HSTRING = HSTRING::from(name);
    let mut kind: REG_VALUE_TYPE = REG_VALUE_TYPE::default();
    let mut size: u32 = 0;
    // SAFETY: the first query asks only for type and size.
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
    return Some(String::from_utf16_lossy(words.as_slice()));
}

/// What:
///     `ensure_icon_file` writes the embedded icon into the install folder when it differs.
/// Why:
///     The uninstall entry names a stable icon path that exists after every setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ensureIconFile(folder: string): Result<void, string>
/// ```
fn ensure_icon_file(folder: &Path) -> Result<(), String> {
    let target: std::path::PathBuf = folder.join(ICON_FILE_NAME);
    let already: bool = match std::fs::read(target.as_path()) {
        Ok(bytes) => bytes == ICON_BYTES,
        Err(_) => false,
    };
    if already {
        return Ok(());
    }
    std::fs::write(target.as_path(), ICON_BYTES)
        .map_err(|error| return format!("cannot write the wfwc icon: {error}"))?;
    return Ok(());
}

/// What:
///     `estimated_size_kb` sums the files in the install folder in Windows' kilobyte unit.
/// Why:
///     Installed apps shows the size of the installed programs from this number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function estimatedSizeKb(folder: string): number
/// ```
fn estimated_size_kb(folder: &Path) -> u32 {
    let mut total: u64 = 0;
    let Ok(entries) = std::fs::read_dir(folder) else {
        return 1;
    };
    for entry in entries {
        let Ok(item) = entry else {
            continue;
        };
        let Ok(metadata) = item.metadata() else {
            continue;
        };
        if metadata.is_file() {
            total = total.saturating_add(metadata.len());
        }
    }
    let kilobytes: u64 = total.div_ceil(BYTES_PER_KILOBYTE).max(1);
    return u32::try_from(kilobytes).unwrap_or(u32::MAX);
}

/// What:
///     `write_install_entry` creates or updates the Installed apps entry for the installed folder.
/// Why:
///     Every setup writes current name,
///     version,
///     publisher,
///     size,
///     icon and uninstall command so an upgrade shows the new ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeInstallEntry(folder: string): Result<void, string>
/// ```
pub fn write_install_entry(folder: &Path) -> Result<(), String> {
    ensure_icon_file(folder)?;
    let path: HSTRING = HSTRING::from(UNINSTALL_KEY);
    let mut key: HKEY = HKEY::default();
    // SAFETY: the path outlives the call and the opened key is closed below.
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(path.as_ptr()),
            None,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut key,
            None,
        )
    };
    if status != ERROR_SUCCESS {
        return Err("cannot create the Installed apps entry for wfwc".to_string());
    }
    let quoted_exe: String = format!("\"{}\"", folder.join("wfwc.exe").to_string_lossy());
    let uninstall: String = format!("{quoted_exe} uninstall");
    let icon: String = folder.join(ICON_FILE_NAME).to_string_lossy().into_owned();
    let location: String = folder.to_string_lossy().into_owned();
    let result: Result<(), String> = (|| -> Result<(), String> {
        write_string(key, "DisplayName", DISPLAY_NAME)?;
        write_string(key, "DisplayVersion", DISPLAY_VERSION)?;
        write_string(key, "Publisher", PUBLISHER)?;
        write_string(key, "DisplayIcon", icon.as_str())?;
        write_string(key, "InstallLocation", location.as_str())?;
        write_string(key, "UninstallString", uninstall.as_str())?;
        write_dword(key, "EstimatedSize", estimated_size_kb(folder))?;
        write_dword(key, "NoModify", 1)?;
        write_dword(key, "NoRepair", 1)?;
        return Ok(());
    })();
    // SAFETY: the key opened above is closed once.
    unsafe {
        let _ = RegCloseKey(key);
    }
    return result;
}

/// What:
///     `install_entry_is_current` says whether the Installed apps entry exists for this build and folder.
/// Why:
///     Doctor and setup notice a missing or outdated entry and repair it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installEntryIsCurrent(): boolean
/// ```
pub fn install_entry_is_current() -> bool {
    let path: HSTRING = HSTRING::from(UNINSTALL_KEY);
    let mut key: HKEY = HKEY::default();
    // SAFETY: the path outlives the call and the opened key is closed below.
    let opened = unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(path.as_ptr()),
            None,
            KEY_READ,
            &mut key,
        )
    };
    if opened != ERROR_SUCCESS {
        return false;
    }
    let version: Option<String> = read_string(key, "DisplayVersion");
    let uninstall: Option<String> = read_string(key, "UninstallString");
    let icon: Option<String> = read_string(key, "DisplayIcon");
    let name: Option<String> = read_string(key, "DisplayName");
    let publisher: Option<String> = read_string(key, "Publisher");
    // SAFETY: the key opened above is closed once.
    unsafe {
        let _ = RegCloseKey(key);
    }
    let quoted_exe: String = format!(
        "\"{}\"",
        std::path::Path::new(crate::win::INSTALL_FOLDER)
            .join("wfwc.exe")
            .to_string_lossy()
    );
    let expected_uninstall: String = format!("{quoted_exe} uninstall");
    let expected_icon: String = std::path::Path::new(crate::win::INSTALL_FOLDER)
        .join(ICON_FILE_NAME)
        .to_string_lossy()
        .into_owned();
    return version.as_deref() == Some(DISPLAY_VERSION)
        && uninstall.as_deref() == Some(expected_uninstall.as_str())
        && icon.as_deref() == Some(expected_icon.as_str())
        && name.as_deref() == Some(DISPLAY_NAME)
        && publisher.as_deref() == Some(PUBLISHER);
}

/// What:
///     `install_entry_exists` says whether any wfwc entry is in Installed apps.
/// Why:
///     The inventory tells a PC that never had wfwc apart from one with an old entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installEntryExists(): boolean
/// ```
pub fn install_entry_exists() -> bool {
    let path: HSTRING = HSTRING::from(UNINSTALL_KEY);
    let mut key: HKEY = HKEY::default();
    // SAFETY: the path outlives the call and the opened key is closed below.
    let opened = unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(path.as_ptr()),
            None,
            KEY_READ,
            &mut key,
        )
    };
    if opened != ERROR_SUCCESS {
        return false;
    }
    // SAFETY: the key opened above is closed once.
    unsafe {
        let _ = RegCloseKey(key);
    }
    return true;
}

/// What:
///     `remove_install_entry` deletes the Installed apps entry.
/// Why:
///     Removing wfwc leaves no program in Windows settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeInstallEntry(): Result<void, string>
/// ```
pub fn remove_install_entry() -> Result<(), String> {
    let path: HSTRING = HSTRING::from(UNINSTALL_KEY);
    // SAFETY: the path outlives the call; a missing key is already removed.
    let status = unsafe { RegDeleteTreeW(HKEY_LOCAL_MACHINE, PCWSTR(path.as_ptr())) };
    if status == ERROR_SUCCESS || status == ERROR_FILE_NOT_FOUND || status == ERROR_PATH_NOT_FOUND {
        return Ok(());
    }
    return Err("cannot remove the Installed apps entry for wfwc".to_string());
}
