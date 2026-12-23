//! What:
//!     Reading the installed wfwc service settings from the registry when an ordinary user cannot open the service.
//! Why:
//!     Dry-run planning needs the older program and dependencies and must work without administrator rights.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function installedServiceConfig(): InstalledServiceConfig | null
//! export function serviceConfiguration(): ServiceConfiguration | null
//! ```

/// What:
///     `ServiceConfiguration, ServiceFailureActionsSetting` hold the plain service settings.
/// Why:
///     Ordinary-user planning fills the service settings from registry values it may read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceConfiguration, ServiceFailureActionsSetting } from 'crate::takeover_service_settings';
/// ```
use crate::takeover_service_settings::{
    ServiceConfiguration,
    ServiceFailureActionsSetting,
};
/// What:
///     `InstalledServiceConfig` holds the service program path and dependency names.
/// Why:
///     Older installation detection reads those two values from the fallback source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { InstalledServiceConfig } from 'crate::win::older_service_check';
/// ```
use crate::win::older_service_check::InstalledServiceConfig;
/// What:
///     `HKEY, HKEY_LOCAL_MACHINE, KEY_READ, REG_DWORD, REG_EXPAND_SZ, REG_MULTI_SZ, REG_SZ, RegCloseKey, RegOpenKeyExW, RegQueryValueExW`
///     read the service key values.
/// Why:
///     Windows lets ordinary users read service keys while the SCM may deny opening the service itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HKEY, HKEY_LOCAL_MACHINE, KEY_READ, REG_DWORD, REG_EXPAND_SZ, REG_MULTI_SZ, REG_SZ, RegCloseKey, RegOpenKeyExW, RegQueryValueExW } from 'windows::Win32::System::Registry';
/// ```
use windows::Win32::System::Registry::{
    HKEY,
    HKEY_LOCAL_MACHINE,
    KEY_READ,
    REG_DWORD,
    REG_EXPAND_SZ,
    REG_MULTI_SZ,
    REG_SZ,
    REG_VALUE_TYPE,
    RegCloseKey,
    RegOpenKeyExW,
    RegQueryValueExW,
};
/// What:
///     `HSTRING, PCWSTR` lend the registry key and value names.
/// Why:
///     Registry calls take wide strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HSTRING, PCWSTR } from 'windows::core';
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `SERVICE_KEY_PATH` is the registry key of the wfwc service.
/// Why:
///     One key holds the program path and dependencies an ordinary user may read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_KEY_PATH = 'SYSTEM\\CurrentControlSet\\Services\\wfwc';
/// ```
const SERVICE_KEY_PATH: &str = r"SYSTEM\CurrentControlSet\Services\wfwc";
/// What:
///     `ERROR_FILE_NOT_FOUND, ERROR_SUCCESS` are registry status values.
/// Why:
///     A missing service key is the normal no-service answer and only success proceeds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ERROR_SUCCESS = 0; const ERROR_FILE_NOT_FOUND = 2;
/// ```
const ERROR_SUCCESS: u32 = 0;
/// What:
///     `ERROR_FILE_NOT_FOUND` is the registry status when the service key is absent.
/// Why:
///     A missing service key means no service is installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ERROR_FILE_NOT_FOUND = 2;
/// ```
const ERROR_FILE_NOT_FOUND: u32 = 2;

/// What:
///     `open_service_key` opens the wfwc service registry key for reading.
/// Why:
///     Every field read starts from one readable key handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openServiceKey(): HKEY | null
/// ```
fn open_service_key() -> Result<Option<HKEY>, String> {
    let path: HSTRING = HSTRING::from(SERVICE_KEY_PATH);
    let mut key: HKEY = HKEY::default();
    // SAFETY: the key path outlives the call and the key is closed by the caller.
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(path.as_ptr()),
            None,
            KEY_READ,
            &mut key,
        )
    };
    if status.0 == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if status.0 != ERROR_SUCCESS {
        return Err(format!(
            "cannot open the wfwc service registry key: Windows error {}",
            status.0
        ));
    }
    return Ok(Some(key));
}

/// What:
///     `read_value_bytes` reads one registry value's raw bytes.
/// Why:
///     One helper reads string,
///     multi-string and DWORD values for the fallback settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readValueBytes(key: HKEY, name: string): { kind: number; bytes: Uint8Array } | null
/// ```
fn read_value_bytes(
    key: HKEY,
    name: &str,
) -> Result<Option<(u32, Vec<u8>)>, String> {
    let wide: HSTRING = HSTRING::from(name);
    let mut raw_kind: REG_VALUE_TYPE = REG_VALUE_TYPE(0);
    let mut size: u32 = 0;
    // SAFETY: the value name outlives the call and null receives the needed size.
    let first = unsafe {
        RegQueryValueExW(
            key,
            PCWSTR(wide.as_ptr()),
            None,
            Some(&raw mut raw_kind),
            None,
            Some(&raw mut size),
        )
    };
    if first.0 == ERROR_FILE_NOT_FOUND {
        return Ok(None);
    }
    if first.0 != ERROR_SUCCESS {
        return Err(format!(
            "cannot size the service value {name}: Windows error {}",
            first.0
        ));
    }
    let kind: u32 = raw_kind.0;
    let mut bytes: Vec<u8> = vec![0u8; size as usize];
    // SAFETY: the buffer has the exact size Windows reported and the name outlives the call.
    let read = unsafe {
        RegQueryValueExW(
            key,
            PCWSTR(wide.as_ptr()),
            None,
            Some(&raw mut raw_kind),
            Some(bytes.as_mut_ptr()),
            Some(&raw mut size),
        )
    };
    if read.0 != ERROR_SUCCESS {
        return Err(format!(
            "cannot read the service value {name}: Windows error {}",
            read.0
        ));
    }
    bytes.truncate(size as usize);
    return Ok(Some((kind, bytes)));
}

/// What:
///     `decode_text` turns UTF-16 registry bytes into text without trailing nulls.
/// Why:
///     Service paths and display names are stored as UTF-16 strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeText(bytes: Uint8Array): string
/// ```
fn decode_text(bytes: &[u8]) -> String {
    let mut units: Vec<u16> = Vec::new();
    let mut index: usize = 0;
    while index + 1 < bytes.len() {
        units.push(u16::from_le_bytes([bytes[index], bytes[index + 1]]));
        index += 2;
    }
    while units.last() == Some(&0) {
        units.pop();
    }
    return String::from_utf16_lossy(units.as_slice());
}

/// What:
///     `decode_multi` turns REG_MULTI_SZ bytes into the list of strings.
/// Why:
///     The service dependency names are stored as a multi-string value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeMulti(bytes: Uint8Array): string[]
/// ```
fn decode_multi(bytes: &[u8]) -> Vec<String> {
    let mut result: Vec<String> = Vec::new();
    let mut start: usize = 0;
    let mut index: usize = 0;
    while index + 1 < bytes.len() {
        let unit: u16 = u16::from_le_bytes([bytes[index], bytes[index + 1]]);
        if unit == 0 {
            if index > start {
                let part: &[u8] = &bytes[start..index];
                result.push(decode_text(part));
            }
            start = index + 2;
        }
        index += 2;
    }
    return result;
}

/// What:
///     `decode_dword` reads one REG_DWORD value with its default if missing.
/// Why:
///     Service type,
///     start and error control are DWORD values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeDword(bytes: Uint8Array, fallback: number): number
/// ```
fn decode_dword(
    bytes: &[u8],
    fallback: u32,
) -> u32 {
    if bytes.len() < 4 {
        return fallback;
    }
    return u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
}

/// What:
///     `service_configuration` reads the service settings registry fallback for ordinary-user planning.
/// Why:
///     The plan counts need no failure policy,
///     and only takeover running elevated stores the real one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceConfiguration(): ServiceConfiguration | null
/// ```
pub(crate) fn service_configuration() -> Result<Option<ServiceConfiguration>, String> {
    let key: HKEY = match open_service_key()? {
        Some(key) => key,
        None => return Ok(None),
    };
    let binary = match read_value_bytes(key, "ImagePath")? {
        Some((kind, bytes)) if kind == REG_SZ.0 || kind == REG_EXPAND_SZ.0 => {
            decode_text(bytes.as_slice())
        }
        Some(_) => String::new(),
        None => String::new(),
    };
    let display = match read_value_bytes(key, "DisplayName")? {
        Some((kind, bytes)) if kind == REG_SZ.0 || kind == REG_EXPAND_SZ.0 => {
            decode_text(bytes.as_slice())
        }
        Some(_) => String::new(),
        None => String::new(),
    };
    let dependencies: Vec<String> = match read_value_bytes(key, "DependOnService")? {
        Some((kind, bytes)) if kind == REG_MULTI_SZ.0 => decode_multi(bytes.as_slice()),
        Some((kind, bytes)) if kind == REG_SZ.0 || kind == REG_EXPAND_SZ.0 => {
            let one: String = decode_text(bytes.as_slice());
            if one.is_empty() {
                Vec::new()
            } else {
                vec![one]
            }
        }
        _ => Vec::new(),
    };
    let service_type: u32 = match read_value_bytes(key, "Type")? {
        Some((kind, bytes)) if kind == REG_DWORD.0 => decode_dword(bytes.as_slice(), 16),
        _ => 16,
    };
    let start_type: u32 = match read_value_bytes(key, "Start")? {
        Some((kind, bytes)) if kind == REG_DWORD.0 => decode_dword(bytes.as_slice(), 2),
        _ => 2,
    };
    let error_control: u32 = match read_value_bytes(key, "ErrorControl")? {
        Some((kind, bytes)) if kind == REG_DWORD.0 => decode_dword(bytes.as_slice(), 1),
        _ => 1,
    };
    // SAFETY: the key handle opened above is closed once.
    let _ = unsafe { RegCloseKey(key) };
    return Ok(Some(ServiceConfiguration {
        service_type,
        start_type,
        error_control,
        binary_path: binary,
        dependencies,
        display_name: display,
        failure_actions: ServiceFailureActionsSetting {
            reset_period: 0,
            reboot_message: None,
            command: None,
            actions: Vec::new(),
        },
        failure_actions_on_non_crash_failures: false,
    }));
}

/// What:
///     `installed_service_config` reads the older service program and dependencies from the registry.
/// Why:
///     Ordinary-user detection uses the same readable values when opening the service is denied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installedServiceConfig(): InstalledServiceConfig | null
/// ```
pub(crate) fn installed_service_config() -> Result<Option<InstalledServiceConfig>, String> {
    let config: Option<ServiceConfiguration> = service_configuration()?;
    return Ok(match config {
        Some(found) => Some(InstalledServiceConfig {
            binary: found.binary_path,
            dependencies: found.dependencies,
        }),
        None => None,
    });
}
