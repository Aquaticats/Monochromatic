//! What:
//!     Reading the number Windows gives each start,
//!     the registry value `BootId`.
//! Why:
//!     An answer until restart stores this number and ends when the PC starts with another one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function bootId(): number
//! ```

/// What:
///     `crate::com::win32_error` turns a Win32 error number into this crate's error value.
/// Why:
///     The registry call returns a Win32 error number on failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { win32Error } from './com.ts';
/// ```
use crate::com::win32_error;
/// What:
///     `crate::error::AccessError` is this crate's one error value.
/// Why:
///     A missing or damaged BootId value returns an error with Windows' message or the reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AccessError } from './error.ts';
/// ```
use crate::error::AccessError;
/// What:
///     `crate::registry_bytes::dword_from_bytes` turns the four little-endian value bytes into a number.
/// Why:
///     BootId is a `REG_DWORD` stored as four bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dwordFromBytes } from './registry_bytes.ts';
/// ```
use crate::registry_bytes::dword_from_bytes;
/// What:
///     `windows::Win32::Foundation::{ ERROR_SUCCESS, HKEY_LOCAL_MACHINE }` name the registry root and success.
/// Why:
///     BootId lives under the machine's system control set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI registry constants.
/// ```
use windows::Win32::Foundation::ERROR_SUCCESS;
/// What:
///     `windows::Win32::System::Registry::{ RRF_RT_REG_DWORD, REG_DWORD, REG_VALUE_TYPE, RegGetValueW }`
///     read one DWORD registry value.
/// Why:
///     `RegGetValueW` opens the key,
///     checks the value type and reads the value in one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI binding to RegGetValueW.
/// ```
use windows::Win32::System::Registry::{
    HKEY_LOCAL_MACHINE,
    REG_DWORD,
    REG_VALUE_TYPE,
    RRF_RT_REG_DWORD,
    RegGetValueW,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR }` own and lend the wide registry path and value name.
/// Why:
///     Registry calls take UTF-16 strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native FFI wide-string types.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `BOOT_ID_SUBKEY` is the registry key that holds the BootId value.
/// Why:
///     Windows increments this value on each successful start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BOOT_ID_SUBKEY = "SYSTEM\\CurrentControlSet\\Control\\Session Manager\\Memory Management\\PrefetchParameters";
/// ```
const BOOT_ID_SUBKEY: &str =
    r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management\PrefetchParameters";
/// What:
///     `BOOT_ID_VALUE_NAME` is the name of the registry value inside `BOOT_ID_SUBKEY`.
/// Why:
///     The value carries the start number the rule core compares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BOOT_ID_VALUE_NAME = "BootId";
/// ```
const BOOT_ID_VALUE_NAME: &str = "BootId";

/// What:
///     `boot_id` reads Windows' current start number from the registry,
///     growing by one on each restart and not moving with clock corrections.
/// Why:
///     An answer until restart stores this number and a later check compares it for equality.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bootId(): number
/// ```
pub fn boot_id() -> Result<u32, AccessError> {
    let subkey: HSTRING = HSTRING::from(BOOT_ID_SUBKEY);
    let value_name: HSTRING = HSTRING::from(BOOT_ID_VALUE_NAME);
    // `REG_VALUE_TYPE(0)` starts the type RegGetValueW reports.
    let mut value_type: REG_VALUE_TYPE = REG_VALUE_TYPE(0);
    // `[0u8; 4]` receives the DWORD bytes the registry stores little-endian.
    let mut bytes: [u8; 4] = [0u8; 4];
    let mut size: u32 = bytes.len() as u32;
    // SAFETY: both wide strings are null-terminated, the buffer holds size bytes and lives through the call.
    let status = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(subkey.as_ptr()),
            PCWSTR(value_name.as_ptr()),
            RRF_RT_REG_DWORD,
            Some(&mut value_type),
            Some(bytes.as_mut_ptr().cast()),
            Some(&mut size),
        )
    };
    if status != ERROR_SUCCESS {
        return Err(win32_error("RegGetValueW(BootId)", status.0));
    }
    if value_type != REG_DWORD {
        return Err(AccessError::new(
            "reading BootId",
            format!("expected a DWORD, Windows reported type {}", value_type.0),
        ));
    }
    // `dword_from_bytes` also refuses a size other than four bytes.
    let value: u32 = dword_from_bytes(&bytes[..size as usize])?;
    return Ok(value);
}

/// What:
///     `mod tests` declares `src/boot_id_windows_tests.rs` as this file's sidecar test module,
///     wired in only while tests are built through `#[cfg(test)]`.
/// Why:
///     Its one control reads the BootId value twice on a real Windows machine and checks the same non-zero boot number comes back,
///     which needs the Windows registry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `boot_id_windows_tests.rs` beside `boot_id_windows.rs`.
/// ```
#[cfg(test)]
#[path = "boot_id_windows_tests.rs"]
mod tests;
