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
///     `crate::older_installation::{ OlderInstallation, classify_older_installation }` are the pure detection values.
/// Why:
///     This file only supplies the Windows facts to the pure classifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OlderInstallation, classifyOlderInstallation } from '../older_installation';
/// ```
use crate::older_installation::{
    OlderInstallation,
    classify_older_installation,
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
///     `windows::Win32::System::Services::{ OpenServiceW, QueryServiceConfigW, QUERY_SERVICE_CONFIGW, SC_HANDLE, SC_MANAGER_CONNECT, SERVICE_QUERY_CONFIG }`
///     read the configured service binary path.
/// Why:
///     Only the service program path certainly distinguishes the new service from the old one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 service configuration calls.
/// ```
use windows::Win32::System::Services::{
    OpenServiceW,
    QUERY_SERVICE_CONFIGW,
    QueryServiceConfigW,
    SC_HANDLE,
    SC_MANAGER_CONNECT,
    SERVICE_QUERY_CONFIG,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR }` own and lend UTF-16 strings.
/// Why:
///     The service name passes as a wide string.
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
///     `query_service_binary` returns the configured binary path of the wfwc service.
/// Why:
///     Install compares that program with this executable before changing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function queryServiceBinary(): string | null
/// ```
fn query_service_binary() -> Result<Option<String>, String> {
    let manager: SC_HANDLE = open_manager(SC_MANAGER_CONNECT)?;
    let name: HSTRING = HSTRING::from(SERVICE_NAME);
    // SAFETY: the manager handle is valid and the wide name outlives the call.
    let opened = unsafe { OpenServiceW(manager, PCWSTR(name.as_ptr()), SERVICE_QUERY_CONFIG) };
    let service: SC_HANDLE = match opened {
        Ok(service) => service,
        Err(error) if error.code().0 == SERVICE_DOES_NOT_EXIST_HRESULT => {
            // SAFETY: the manager handle opened above is closed once.
            let _ = unsafe { windows::Win32::System::Services::CloseServiceHandle(manager) };
            return Ok(None);
        }
        Err(error) => {
            // SAFETY: the manager handle opened above is closed once.
            let _ = unsafe { windows::Win32::System::Services::CloseServiceHandle(manager) };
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
            let _ = windows::Win32::System::Services::CloseServiceHandle(service);
            let _ = windows::Win32::System::Services::CloseServiceHandle(manager);
        }
        return Err(windows_error("QueryServiceConfigW", error));
    }
    let mut bytes: Vec<u8> = vec![0u8; needed as usize];
    let config: *mut QUERY_SERVICE_CONFIGW = bytes.as_mut_ptr().cast();
    // SAFETY: the buffer holds the requested size and stays alive while its paths are read.
    let queried = unsafe { QueryServiceConfigW(service, Some(config), needed, &raw mut needed) };
    let mut binary: Option<String> = None;
    if queried.is_ok() {
        // SAFETY: the buffer holds QUERY_SERVICE_CONFIGW with a valid path pointer inside it.
        let text = unsafe { (*config).lpBinaryPathName.to_string() };
        if let Ok(path_text) = text {
            binary = Some(path_text);
        }
    }
    // SAFETY: the service and manager handles opened above are closed once each.
    unsafe {
        let _ = windows::Win32::System::Services::CloseServiceHandle(service);
        let _ = windows::Win32::System::Services::CloseServiceHandle(manager);
    }
    if let Err(error) = queried {
        return Err(windows_error("QueryServiceConfigW", &error));
    }
    return Ok(binary);
}

/// What:
///     `detect_older_installation` checks the old watch list and the installed service program.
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
    let service_binary: Option<String> = query_service_binary()?;
    let current: String = current_exe.to_string_lossy().into_owned();
    let watches_text: String = watches_path.to_string_lossy().into_owned();
    return Ok(classify_older_installation(
        watches_exists,
        watches_text.as_str(),
        service_binary.as_deref(),
        current.as_str(),
    ));
}
