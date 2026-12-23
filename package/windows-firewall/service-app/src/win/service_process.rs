//! What:
//!     Reading the image path of the process the wfwc service currently runs.
//! Why:
//!     The end of takeover checks that the running process is the newly installed service program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runningServiceProgram(): string | null
//! ```

/// What:
///     `PathBuf` holds the running service process image path.
/// Why:
///     The path is compared with the new service binary path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PathBuf } from 'std::path';
/// ```
use std::path::PathBuf;

/// What:
///     `CloseHandle, HANDLE` close the opened service process handle.
/// Why:
///     The process handle is released after its image path is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CloseHandle, HANDLE } from 'windows::Win32::Foundation';
/// ```
use windows::Win32::Foundation::{
    CloseHandle,
    HANDLE,
};
/// What:
///     `CloseServiceHandle, OpenServiceW, QueryServiceStatusEx, SC_HANDLE, SC_MANAGER_CONNECT, SC_STATUS_PROCESS_INFO, SERVICE_QUERY_STATUS, SERVICE_STATUS_PROCESS` read the running service process id.
/// Why:
///     The service status gives the process id that runs the service image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CloseServiceHandle, OpenServiceW, QueryServiceStatusEx, SC_HANDLE, SC_MANAGER_CONNECT, SC_STATUS_PROCESS_INFO, SERVICE_QUERY_STATUS, SERVICE_STATUS_PROCESS } from 'windows::Win32::System::Services';
/// ```
use windows::Win32::System::Services::{
    CloseServiceHandle,
    OpenServiceW,
    QueryServiceStatusEx,
    SC_HANDLE,
    SC_MANAGER_CONNECT,
    SC_STATUS_PROCESS_INFO,
    SERVICE_QUERY_STATUS,
    SERVICE_STATUS_PROCESS,
};
/// What:
///     `OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW` read one process image path.
/// Why:
///     The service process id gives the actual executable Windows started for the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW } from 'windows::Win32::System::Threading';
/// ```
use windows::Win32::System::Threading::{
    OpenProcess,
    PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW,
};
/// What:
///     `HSTRING, PCWSTR, PWSTR` lend the service name and process path buffers.
/// Why:
///     The SCM and process calls take wide strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HSTRING, PCWSTR, PWSTR } from 'windows::core';
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
    PWSTR,
};
/// What:
///     `SERVICE_NAME, open_manager, windows_error` open the wfwc service and format SCM errors.
/// Why:
///     One service name and manager helper serve every command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVICE_NAME, open_manager, windows_error } from 'crate::win::service';
/// ```
use crate::win::service::{
    SERVICE_NAME,
    open_manager,
    windows_error,
};

/// What:
///     `running_service_program` returns the image path of the running wfwc service process.
/// Why:
///     The final check proves the new service process runs instead of an old program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runningServiceProgram(): string | null
/// ```
pub(crate) fn running_service_program() -> Result<Option<PathBuf>, String> {
    let manager: SC_HANDLE = open_manager(SC_MANAGER_CONNECT)?;
    let name: HSTRING = HSTRING::from(SERVICE_NAME);
    // SAFETY: the manager handle is valid and the wide name outlives the call.
    let opened = unsafe { OpenServiceW(manager, PCWSTR(name.as_ptr()), SERVICE_QUERY_STATUS) };
    let service: SC_HANDLE = match opened {
        Ok(service) => service,
        Err(error) => {
            // SAFETY: the manager handle opened above is closed once.
            let _ = unsafe { CloseServiceHandle(manager) };
            return Err(windows_error("OpenServiceW", &error));
        }
    };
    let mut status: SERVICE_STATUS_PROCESS = SERVICE_STATUS_PROCESS::default();
    let mut needed: u32 = 0;
    // SAFETY: the status value is aligned and lives through the call.
    let bytes: &mut [u8] = unsafe {
        std::slice::from_raw_parts_mut(
            (&raw mut status).cast::<u8>(),
            std::mem::size_of::<SERVICE_STATUS_PROCESS>(),
        )
    };
    // SAFETY: the service handle is valid and the buffer has the status size.
    let queried = unsafe {
        QueryServiceStatusEx(
            service,
            SC_STATUS_PROCESS_INFO,
            Some(bytes),
            &raw mut needed,
        )
    };
    // SAFETY: the service and manager handles opened above are closed once each.
    unsafe {
        let _ = CloseServiceHandle(service);
        let _ = CloseServiceHandle(manager);
    }
    if let Err(error) = queried {
        return Err(windows_error("QueryServiceStatusEx", &error));
    }
    if status.dwProcessId == 0 {
        return Ok(None);
    }
    // SAFETY: the process id came from the service status and the handle is closed below.
    let process: HANDLE =
        match unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, status.dwProcessId) } {
            Ok(handle) => handle,
            Err(error) => return Err(windows_error("OpenProcess", &error)),
        };
    let mut buffer: Vec<u16> = vec![0u16; 32_768];
    let mut size: u32 = buffer.len() as u32;
    // SAFETY: the process handle is valid and the buffer lives through the call.
    let read = unsafe {
        QueryFullProcessImageNameW(
            process,
            PROCESS_NAME_WIN32,
            PWSTR(buffer.as_mut_ptr()),
            &raw mut size,
        )
    };
    // SAFETY: the process handle opened above is closed once.
    let _ = unsafe { CloseHandle(process) };
    if let Err(error) = read {
        return Err(windows_error("QueryFullProcessImageNameW", &error));
    }
    let text: String = String::from_utf16_lossy(&buffer[..size as usize]);
    return Ok(Some(PathBuf::from(text)));
}
