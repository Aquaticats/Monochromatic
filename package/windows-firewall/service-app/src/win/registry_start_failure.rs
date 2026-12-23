//! What:
//!     Recording and reading the service's last failed start in its registry Parameters key.
//! Why:
//!     The data folder may be user-made,
//!     a link or missing,
//!     so the service must never write a start failure there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function recordStartFailure(message: string): void
//! export function readStartFailure(): string | null
//! export function clearStartFailure(): void
//! ```

/// What:
///     `windows::Win32::Foundation::ERROR_SUCCESS` is the registry success status.
/// Why:
///     Every registry call reports success through this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Win32 success status.
/// ```
use windows::Win32::Foundation::ERROR_SUCCESS;
/// What:
///     `windows::Win32::System::Registry::{ ... }` are the raw registry calls and constants.
/// Why:
///     The service parameters key is read and written directly through the registry API.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 registry calls.
/// ```
use windows::Win32::System::Registry::{
    HKEY,
    HKEY_LOCAL_MACHINE,
    KEY_READ,
    KEY_SET_VALUE,
    REG_OPTION_NON_VOLATILE,
    REG_SZ,
    REG_VALUE_TYPE,
    RegCloseKey,
    RegCreateKeyExW,
    RegDeleteValueW,
    RegOpenKeyExW,
    RegQueryValueExW,
    RegSetValueExW,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR }` own and lend UTF-16 strings.
/// Why:
///     Registry subkeys and value names pass as wide strings.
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
///     `SERVICE_PARAMETERS_SUBKEY` is the service's own registry Parameters key.
/// Why:
///     Only the system account and administrators may write it and everyone may read it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_PARAMETERS_SUBKEY = "SYSTEM\\CurrentControlSet\\Services\\wfwc\\Parameters";
/// ```
pub(crate) const SERVICE_PARAMETERS_SUBKEY: &str =
    r"SYSTEM\CurrentControlSet\Services\wfwc\Parameters";
/// What:
///     `START_FAILURE_VALUE_NAME` names the registry value holding the last failed start reason.
/// Why:
///     The service and the commands read the shared constant instead of two copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { LAST_START_FAILURE_VALUE as START_FAILURE_VALUE_NAME } from 'wfwc-service-messages';
/// ```
pub(crate) use wfwc_service_messages::LAST_START_FAILURE_VALUE as START_FAILURE_VALUE_NAME;

/// What:
///     `record_start_failure` writes one plain line naming why the service failed to start.
/// Why:
///     The reason lives in the protected service key instead of a user-writable folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordStartFailure(message: string): void
/// ```
pub fn record_start_failure(message: &str) {
    let _ = record_start_failure_at(SERVICE_PARAMETERS_SUBKEY, START_FAILURE_VALUE_NAME, message);
}

/// What:
///     `record_start_failure_at` writes one start failure string into one registry key.
/// Why:
///     Tests use a disposable key while production uses the service Parameters key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function recordStartFailureAt(subkey: string, valueName: string, message: string): void
/// ```
pub(crate) fn record_start_failure_at(
    subkey: &str,
    value_name: &str,
    message: &str,
) -> Result<(), String> {
    let line: String = message.replace(['\r', '\n'], " ");
    let subkey_wide: HSTRING = HSTRING::from(subkey);
    let mut key: HKEY = HKEY::default();
    // SAFETY: the wide subkey outlives the call and the returned key is closed below.
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(subkey_wide.as_ptr()),
            None,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_SET_VALUE,
            None,
            &raw mut key,
            None,
        )
    };
    if status != ERROR_SUCCESS {
        return Err(format!(
            "cannot open the service registry key: Windows error {}",
            status.0
        ));
    }
    let name_wide: HSTRING = HSTRING::from(value_name);
    let text: Vec<u16> = line.encode_utf16().chain(std::iter::once(0)).collect();
    // SAFETY: the u16 slice's bytes live through the call and are valid REG_SZ data.
    let bytes: &[u8] =
        unsafe { std::slice::from_raw_parts(text.as_ptr().cast::<u8>(), text.len() * 2) };
    // SAFETY: the key is open and the wide name and bytes outlive the call.
    let written =
        unsafe { RegSetValueExW(key, PCWSTR(name_wide.as_ptr()), None, REG_SZ, Some(bytes)) };
    // SAFETY: the key came from RegCreateKeyExW and is closed once.
    let _ = unsafe { RegCloseKey(key) };
    if written != ERROR_SUCCESS {
        return Err(format!(
            "cannot write the start failure value: Windows error {}",
            written.0
        ));
    }
    return Ok(());
}

/// What:
///     `read_start_failure` returns the recorded last failed start reason,
///     or `None`.
/// Why:
///     The start command reports that reason in its plain failure message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readStartFailure(): string | null
/// ```
pub fn read_start_failure() -> Option<String> {
    return read_start_failure_at(SERVICE_PARAMETERS_SUBKEY, START_FAILURE_VALUE_NAME);
}

/// What:
///     `read_start_failure_at` reads one start failure string from one registry key.
/// Why:
///     Tests read a disposable key and production reads the service Parameters key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readStartFailureAt(subkey: string, valueName: string): string | null
/// ```
pub(crate) fn read_start_failure_at(
    subkey: &str,
    value_name: &str,
) -> Option<String> {
    let subkey_wide: HSTRING = HSTRING::from(subkey);
    let mut key: HKEY = HKEY::default();
    // SAFETY: the wide subkey outlives the call and the returned key is closed below.
    let opened = unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(subkey_wide.as_ptr()),
            None,
            KEY_READ,
            &raw mut key,
        )
    };
    if opened != ERROR_SUCCESS {
        return None;
    }
    let name_wide: HSTRING = HSTRING::from(value_name);
    let mut kind: REG_VALUE_TYPE = REG_VALUE_TYPE(0);
    let mut size: u32 = 0;
    // SAFETY: the key is open and the out variables receive the type and size.
    let sized = unsafe {
        RegQueryValueExW(
            key,
            PCWSTR(name_wide.as_ptr()),
            None,
            Some(&raw mut kind),
            None,
            Some(&raw mut size),
        )
    };
    if sized != ERROR_SUCCESS || kind != REG_SZ || size == 0 || size > 65_536 {
        // SAFETY: the key came from RegOpenKeyExW and is closed once.
        let _ = unsafe { RegCloseKey(key) };
        return None;
    }
    let mut bytes: Vec<u8> = vec![0u8; size as usize];
    // SAFETY: the buffer holds size bytes and the wide name outlives the call.
    let read = unsafe {
        RegQueryValueExW(
            key,
            PCWSTR(name_wide.as_ptr()),
            None,
            Some(&raw mut kind),
            Some(bytes.as_mut_ptr()),
            Some(&raw mut size),
        )
    };
    // SAFETY: the key came from RegOpenKeyExW and is closed once.
    let _ = unsafe { RegCloseKey(key) };
    if read != ERROR_SUCCESS || kind != REG_SZ {
        return None;
    }
    let usable: usize = (size as usize / 2) * 2;
    let mut words: Vec<u16> = Vec::new();
    let (pairs, _) = bytes[..usable].as_chunks::<2>();
    for pair in pairs {
        words.push(u16::from_le_bytes(*pair));
    }
    while words.last() == Some(&0) {
        words.pop();
    }
    let text: String = String::from_utf16_lossy(words.as_slice());
    let trimmed: &str = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    return Some(trimmed.to_string());
}

/// What:
///     `clear_start_failure` removes the old failure record once the service runs.
/// Why:
///     A stale reason must not describe a later stopped start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearStartFailure(): void
/// ```
pub fn clear_start_failure() {
    let _ = clear_start_failure_at(SERVICE_PARAMETERS_SUBKEY, START_FAILURE_VALUE_NAME);
}

/// What:
///     `clear_start_failure_at` removes one start failure value from one registry key.
/// Why:
///     Tests clean up a disposable key while production clears the service Parameters value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clearStartFailureAt(subkey: string, valueName: string): void
/// ```
pub(crate) fn clear_start_failure_at(
    subkey: &str,
    value_name: &str,
) -> Result<(), String> {
    let subkey_wide: HSTRING = HSTRING::from(subkey);
    let mut key: HKEY = HKEY::default();
    // SAFETY: the wide subkey outlives the call and the returned key is closed below.
    let opened = unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(subkey_wide.as_ptr()),
            None,
            KEY_SET_VALUE,
            &raw mut key,
        )
    };
    if opened != ERROR_SUCCESS {
        return Ok(());
    }
    let name_wide: HSTRING = HSTRING::from(value_name);
    // SAFETY: the key is open and the wide value name outlives the call.
    let _ = unsafe { RegDeleteValueW(key, PCWSTR(name_wide.as_ptr())) };
    // SAFETY: the key came from RegOpenKeyExW and is closed once.
    let _ = unsafe { RegCloseKey(key) };
    return Ok(());
}
