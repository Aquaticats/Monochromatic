//! What:
//!     Reading the installed wfwc service program and checking the old watch list.
//! Why:
//!     Install must refuse an older installation before repairing or changing the service.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function detectOlderInstallation(currentExe: string): OlderInstallation | null
//! ```

/// What:
///     `crate::older_installation::{ OlderInstallation, classify_older_installation, service_config_buffer_words }`
///     are the pure detection values and aligned-buffer sizing.
/// Why:
///     This file only supplies the Windows facts to the pure classifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OlderInstallation, classifyOlderInstallation, serviceConfigBufferWords } from '../older_installation';
/// ```
use crate::older_installation::{
    OlderInstallation,
    classify_older_installation,
    service_config_buffer_words,
};
/// What:
///     `crate::win::acl::data_folder` names the shared data folder.
/// Why:
///     The older version stores `watches.json` there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dataFolder } from './acl';
/// ```
use crate::win::acl::data_folder;
/// What:
///     `crate::win::service::{ SERVICE_NAME, open_manager, windows_error }` are the shared SCM helpers.
/// Why:
///     The check opens the same service name and reports SCM failures the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVICE_NAME, openManager, windowsError } from './service';
/// ```
use crate::win::service::{
    SERVICE_NAME,
    open_manager,
    windows_error,
};
/// What:
///     `std::path::Path` borrows the current executable path for comparison.
/// Why:
///     The installed service program is compared with this program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::Path;
/// What:
///     `windows::Win32::System::Services::{ CloseServiceHandle, OpenServiceW, QueryServiceConfigW, QUERY_SERVICE_CONFIGW, SC_HANDLE, SC_MANAGER_CONNECT, SERVICE_QUERY_CONFIG }`
///     read the configured service binary path and dependencies.
/// Why:
///     The program path and the dependencies the new install writes tell an older service apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 service configuration calls.
/// ```
use windows::Win32::System::Services::{
    CloseServiceHandle,
    OpenServiceW,
    QUERY_SERVICE_CONFIGW,
    QueryServiceConfigW,
    SC_HANDLE,
    SC_MANAGER_CONNECT,
    SERVICE_QUERY_CONFIG,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR, PWSTR }` own and lend UTF-16 strings and pointers.
/// Why:
///     The service name passes as a wide string and the dependencies field is a wide pointer.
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
///     `SERVICE_DOES_NOT_EXIST_HRESULT` is the SCM error when no wfwc service exists.
/// Why:
///     A missing service is the normal first install and not a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_DOES_NOT_EXIST_HRESULT = 0x80070424 | 0;
/// ```
const SERVICE_DOES_NOT_EXIST_HRESULT: i32 = 0x8007_0424u32 as i32;
/// What:
///     `ACCESS_DENIED_HRESULT` is the SCM error for an ordinary user denied service configuration.
/// Why:
///     Ordinary-user planning falls back to the readable service registry key.
const ACCESS_DENIED_HRESULT: i32 = 0x8007_0005u32 as i32;

/// What:
///     `InstalledServiceConfig` is the service program path and dependency names read from the SCM.
/// Why:
///     Install refuses an older service and takeover updates the same service configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InstalledServiceConfig = { binary: string; dependencies: string[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct InstalledServiceConfig {
    /// The configured service executable path text.
    pub binary: String,
    /// The service dependency names.
    pub dependencies: Vec<String>,
}

/// What:
///     `query_service_config` returns the configured binary path and dependencies of the wfwc service.
/// Why:
///     Install and takeover compare that program and its dependencies before changing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function queryServiceConfig(): InstalledServiceConfig | null
/// ```
pub(crate) fn query_service_config() -> Result<Option<InstalledServiceConfig>, String> {
    let manager: SC_HANDLE = open_manager(SC_MANAGER_CONNECT)?;
    let name: HSTRING = HSTRING::from(SERVICE_NAME);
    // SAFETY: the manager handle is valid and the wide name outlives the call.
    let opened = unsafe { OpenServiceW(manager, PCWSTR(name.as_ptr()), SERVICE_QUERY_CONFIG) };
    let service: SC_HANDLE = match opened {
        Ok(service) => service,
        Err(error) if error.code().0 == SERVICE_DOES_NOT_EXIST_HRESULT => {
            // SAFETY: the manager handle opened above is closed once.
            let _ = unsafe { CloseServiceHandle(manager) };
            return Ok(None);
        }
        Err(error) if error.code().0 == ACCESS_DENIED_HRESULT => {
            // SAFETY: the manager handle opened above is closed once.
            let _ = unsafe { CloseServiceHandle(manager) };
            return crate::win::service_registry::installed_service_config();
        }
        Err(error) => {
            // SAFETY: the manager handle opened above is closed once.
            let _ = unsafe { CloseServiceHandle(manager) };
            return Err(windows_error("OpenServiceW", &error));
        }
    };
    let mut needed: u32 = 0;
    // SAFETY: the service handle is valid and null receives the needed buffer size.
    let sized = unsafe { QueryServiceConfigW(service, None, 0, &raw mut needed) };
    if let Err(error) = &sized
        && needed == 0
    {
        // SAFETY: the service and manager handles opened above are closed once each.
        unsafe {
            let _ = CloseServiceHandle(service);
            let _ = CloseServiceHandle(manager);
        }
        return Err(windows_error("QueryServiceConfigW", error));
    }
    // `service_config_buffer_words(needed)` sizes a pointer-aligned word buffer, unlike `Vec<u8>`.
    let words: usize = service_config_buffer_words(needed);
    // `vec![0usize; words]` allocates zeroed whole words whose pointer is aligned for pointers.
    let mut buffer: Vec<usize> = vec![0usize; words];
    // `buffer.as_mut_ptr().cast()` points at the aligned storage Windows fills with the structure.
    let config: *mut QUERY_SERVICE_CONFIGW = buffer.as_mut_ptr().cast();
    let start: usize = buffer.as_ptr() as usize;
    let end: usize =
        start.saturating_add(buffer.len().saturating_mul(std::mem::size_of::<usize>()));
    // SAFETY: the buffer holds at least the requested size and stays alive while its strings are read.
    let queried = unsafe { QueryServiceConfigW(service, Some(config), needed, &raw mut needed) };
    let mut result: Option<InstalledServiceConfig> = None;
    if queried.is_ok() {
        // SAFETY: the buffer holds QUERY_SERVICE_CONFIGW with valid pointers inside it.
        let binary_text = unsafe { (*config).lpBinaryPathName.to_string() };
        if let Ok(binary) = binary_text {
            // SAFETY: the dependencies pointer points inside the live buffer.
            let dependencies: Vec<String> =
                unsafe { multi_strings((*config).lpDependencies, start, end) };
            result = Some(InstalledServiceConfig {
                binary,
                dependencies,
            });
        }
    }
    // SAFETY: the service and manager handles opened above are closed once each.
    unsafe {
        let _ = CloseServiceHandle(service);
        let _ = CloseServiceHandle(manager);
    }
    if let Err(error) = queried {
        return Err(windows_error("QueryServiceConfigW", &error));
    }
    return Ok(result);
}

/// What:
///     `multi_strings` reads a Windows double-null-terminated wide string list inside one buffer.
/// Why:
///     SCM dependencies come as a REG_MULTI_SZ list whose pointer must be read without trusting text past the buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function multiStrings(pointer: PWSTR, start: number, end: number): string[]
/// ```
unsafe fn multi_strings(
    pointer: PWSTR,
    start: usize,
    end: usize,
) -> Vec<String> {
    // `Vec::new()` starts the dependency list empty.
    let mut items: Vec<String> = Vec::new();
    if pointer.is_null() {
        return items;
    }
    let mut cursor: *const u16 = pointer.0;
    loop {
        let address: usize = cursor as usize;
        if address < start || address >= end {
            break;
        }
        let max_units: usize = end.saturating_sub(address) / std::mem::size_of::<u16>();
        let mut length: usize = 0;
        // SAFETY: each unit stays below `max_units` inside the live buffer.
        while length < max_units && unsafe { *cursor.add(length) } != 0 {
            length = length.saturating_add(1);
        }
        if length == 0 || length >= max_units {
            break;
        }
        // SAFETY: `length` units and their terminator lie inside the live buffer.
        let units: &[u16] = unsafe { std::slice::from_raw_parts(cursor, length) };
        items.push(String::from_utf16_lossy(units));
        let advance: usize = length.saturating_add(1);
        cursor = cursor.wrapping_add(advance);
    }
    return items;
}

/// What:
///     `detect_older_installation` checks the old watch list,
///     service program and dependencies.
/// Why:
///     Install refuses an older version before repairing the folder or changing the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function detectOlderInstallation(currentExe: string): OlderInstallation | null
/// ```
pub(crate) fn detect_older_installation(
    current_exe: &Path
) -> Result<Option<OlderInstallation>, String> {
    let watches_path: std::path::PathBuf = data_folder().join("watches.json");
    let watches_exists: bool = watches_path.exists();
    let config: Option<InstalledServiceConfig> = query_service_config()?;
    // `match` separates no service from a service carrying its program and dependencies.
    let (service_binary, dependencies): (Option<String>, Vec<String>) = match config {
        Some(found) => (Some(found.binary), found.dependencies),
        None => (None, Vec::new()),
    };
    let current: String = current_exe.to_string_lossy().into_owned();
    let watches_text: String = watches_path.to_string_lossy().into_owned();
    return Ok(classify_older_installation(
        watches_exists,
        watches_text.as_str(),
        service_binary.as_deref(),
        dependencies.as_slice(),
        current.as_str(),
    ));
}

/// What:
///     `mod tests` declares the Windows-only controls for service configuration reads.
/// Why:
///     Alignment and multi-string parsing are proven on Windows while Linux keeps the pure tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `older_service_check_tests.rs` beside `older_service_check.rs`.
/// ```
#[cfg(test)]
#[path = "older_service_check_tests.rs"]
mod tests;
