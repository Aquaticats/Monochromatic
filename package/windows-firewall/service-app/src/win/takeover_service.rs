//! What:
//!     Reading the old service program folder and state,
//!     stopping and starting it,
//!     and switching its dependency list.
//! Why:
//!     Takeover stops the old service only when the new version is ready,
//!     updates the dependencies install writes,
//!     and restarts the old service on failure.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function serviceProgramFolder(override?: string): string
//! export function serviceIsRunning(): boolean
//! export function configureServiceDependencies(deps: string[]): void
//! ```

/// What:
///     `Path, PathBuf` name file and folder places as borrowed or owned paths.
/// Why:
///     The takeover steps pass every file and folder place as one standard path value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Path, PathBuf } from 'std::path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `ChangeServiceConfigW, CloseServiceHandle, ENUM_SERVICE_TYPE, OpenServiceW, QueryServiceStatus, SC_HANDLE, SC_MANAGER_CONNECT, SERVICE_CHANGE_CONFIG, SERVICE_ERROR, SERVICE_NO_CHANGE, SERVICE_QUERY_STATUS, SERVICE_RUNNING, SERVICE_START, SERVICE_START_TYPE, SERVICE_STATUS, StartServiceW` query and change the wfwc service configuration through Win32.
/// Why:
///     Dependencies are restored or configured by the same service API.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeServiceConfigW, CloseServiceHandle, ENUM_SERVICE_TYPE, OpenServiceW, QueryServiceStatus, SC_HANDLE, SC_MANAGER_CONNECT, SERVICE_CHANGE_CONFIG, SERVICE_ERROR, SERVICE_NO_CHANGE, SERVICE_QUERY_STATUS, SERVICE_RUNNING, SERVICE_START, SERVICE_START_TYPE, SERVICE_STATUS, StartServiceW } from 'windows::Win32::System::Services';
/// ```
use windows::Win32::System::Services::{
    ChangeServiceConfigW,
    CloseServiceHandle,
    ENUM_SERVICE_TYPE,
    OpenServiceW,
    QueryServiceStatus,
    SC_HANDLE,
    SC_MANAGER_CONNECT,
    SERVICE_CHANGE_CONFIG,
    SERVICE_ERROR,
    SERVICE_NO_CHANGE,
    SERVICE_QUERY_STATUS,
    SERVICE_RUNNING,
    SERVICE_START,
    SERVICE_START_TYPE,
    SERVICE_STATUS,
    StartServiceW,
};
/// What:
///     `HSTRING, PCWSTR` provide the wide-string and pointer types the Win32 calls take.
/// Why:
///     SDDL and service names cross the FFI boundary as Windows string values.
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
///     `InstalledServiceConfig, query_service_config` read the installed wfwc service program and dependencies.
/// Why:
///     The service configuration identifies an older version even without a watch list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { InstalledServiceConfig, query_service_config } from 'crate::win::older_service_check';
/// ```
use crate::win::older_service_check::{
    InstalledServiceConfig,
    query_service_config,
};
/// What:
///     `SERVICE_NAME, open_manager, open_service, windows_error` open the wfwc service manager and service handle.
/// Why:
///     Takeover stops,
///     configures and starts the same service through one handle helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVICE_NAME, open_manager, open_service, windows_error } from 'crate::win::service';
/// ```
use crate::win::service::{
    SERVICE_NAME,
    open_manager,
    open_service,
    windows_error,
};
/// What:
///     `stop_service` stop the installed wfwc service.
/// Why:
///     The old service is stopped only after the new programs are staged and the state is written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stop_service } from 'crate::win::service_commands';
/// ```
use crate::win::service_commands::stop_service;
/// What:
///     `wait_for_running` wait until the service reports running.
/// Why:
///     Takeover and rollback verify the restarted service is up before reporting success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wait_for_running } from 'crate::win::service_wait';
/// ```
use crate::win::service_wait::wait_for_running;

/// What:
///     `SERVICE_DOES_NOT_EXIST_HRESULT` is the SCM error when the wfwc service is absent.
/// Why:
///     Probing a missing service means it is not running,
///     not an error.
const SERVICE_DOES_NOT_EXIST_HRESULT: i32 = 0x8007_0424u32 as i32;
/// What:
///     `SERVICE_ALREADY_RUNNING_HRESULT` is the SCM error when StartServiceW sees a running service.
/// Why:
///     A resumed takeover treats an already running new service as success.
const SERVICE_ALREADY_RUNNING_HRESULT: i32 = 0x8007_0420u32 as i32;

/// What:
///     `parse_service_program` takes the executable path from an SCM binary path string.
/// Why:
///     The configured path may be quoted and carry arguments,
///     while the folder and file path are what takeover replaces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseServiceProgram(binary: string): string
/// ```
fn parse_service_program(binary: &str) -> String {
    let trimmed: &str = binary.trim();
    if let Some(rest) = trimmed.strip_prefix('"') {
        return rest.split('"').next().unwrap_or("").to_string();
    }
    return trimmed.split_whitespace().next().unwrap_or("").to_string();
}

/// What:
///     `configured_service` returns the installed service config,
///     when the service exists.
/// Why:
///     Takeover reads the old binary path and dependencies before changing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configuredService(): InstalledServiceConfig | null
/// ```
pub(crate) fn configured_service() -> Result<Option<InstalledServiceConfig>, String> {
    return query_service_config();
}

/// What:
///     `program_folder_for` returns the folder holding the installed programs.
/// Why:
///     Override lets a person name it;
///     otherwise the service registration names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programFolderFor(override: string | null): string
/// ```
pub(crate) fn program_folder_for(override_folder: Option<&Path>) -> Result<PathBuf, String> {
    if let Some(folder) = override_folder {
        return Ok(folder.to_path_buf());
    }
    if let Some(config) = configured_service()? {
        let program: String = parse_service_program(config.binary.as_str());
        if !program.trim().is_empty() {
            let path: PathBuf = PathBuf::from(program.as_str());
            if let Some(parent) = path.parent() {
                return Ok(parent.to_path_buf());
            }
        }
    }
    let base: PathBuf = std::env::var_os("ProgramFiles")
        .map(PathBuf::from)
        .unwrap_or_else(|| return PathBuf::from(r"C:\Program Files"));
    return Ok(base.join("wfwc"));
}

/// What:
///     `service_is_running` asks the SCM whether the wfwc service is running.
/// Why:
///     Takeover records whether it may restart the old service after a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceIsRunning(): boolean
/// ```
pub(crate) fn service_is_running() -> Result<bool, String> {
    let manager: SC_HANDLE = open_manager(SC_MANAGER_CONNECT)?;
    let name: HSTRING = HSTRING::from(SERVICE_NAME);
    // SAFETY: the manager handle is valid and the name outlives the call.
    let opened = unsafe { OpenServiceW(manager, PCWSTR(name.as_ptr()), SERVICE_QUERY_STATUS) };
    let service: SC_HANDLE = match opened {
        Ok(service) => service,
        Err(error) if error.code().0 == SERVICE_DOES_NOT_EXIST_HRESULT => {
            // SAFETY: the manager handle opened above is closed once.
            let _ = unsafe { CloseServiceHandle(manager) };
            return Ok(false);
        }
        Err(error) => {
            // SAFETY: the manager handle opened above is closed once.
            let _ = unsafe { CloseServiceHandle(manager) };
            return Err(windows_error("OpenServiceW", &error));
        }
    };
    let mut status: SERVICE_STATUS = SERVICE_STATUS::default();
    // SAFETY: the service handle is open and the status buffer is valid.
    let queried = unsafe { QueryServiceStatus(service, &mut status) };
    // SAFETY: both handles opened above are closed once each.
    unsafe {
        let _ = CloseServiceHandle(service);
        let _ = CloseServiceHandle(manager);
    }
    queried.map_err(|error| return windows_error("QueryServiceStatus", &error))?;
    return Ok(status.dwCurrentState == SERVICE_RUNNING);
}

/// What:
///     `stop_old_service` stops the wfwc service and waits for the stopped state.
/// Why:
///     Replacing the old binary and removing old rules must happen after it stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopService(): void
/// ```
pub(crate) fn stop_old_service() -> Result<(), String> {
    return stop_service();
}

/// What:
///     `start_service_quiet` starts the installed service and waits until it runs.
/// Why:
///     Resumed attempts and rollback prove the service runs without claiming early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startServiceQuiet(): void
/// ```
pub(crate) fn start_service_quiet() -> Result<(), String> {
    let manager: SC_HANDLE = open_manager(SC_MANAGER_CONNECT)?;
    let service: SC_HANDLE = match open_service(manager, SERVICE_START | SERVICE_QUERY_STATUS) {
        Ok(service) => service,
        Err(error) => {
            // SAFETY: the manager handle opened above is closed once.
            let _ = unsafe { CloseServiceHandle(manager) };
            return Err(error);
        }
    };
    // SAFETY: the service handle is valid and no start arguments are passed.
    let started = unsafe { StartServiceW(service, None) };
    if let Err(error) = started
        && error.code().0 != SERVICE_ALREADY_RUNNING_HRESULT
    {
        // SAFETY: both handles opened above are closed once each.
        unsafe {
            let _ = CloseServiceHandle(service);
            let _ = CloseServiceHandle(manager);
        }
        return Err(windows_error("StartServiceW", &error));
    }
    let result: Result<(), String> = wait_for_running(service);
    // SAFETY: both handles opened above are closed once each.
    unsafe {
        let _ = CloseServiceHandle(service);
        let _ = CloseServiceHandle(manager);
    }
    return result;
}

/// What:
///     `multi_string_utf16` builds a Windows double-null-terminated dependency list.
/// Why:
///     ChangeServiceConfigW takes dependencies in that form,
///     and an empty list needs two terminators so it clears dependencies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function multiStringUtf16(items: string[]): Uint16Array
/// ```
fn multi_string_utf16(items: &[String]) -> Vec<u16> {
    let mut units: Vec<u16> = Vec::new();
    for item in items {
        units.extend(item.encode_utf16());
        units.push(0);
    }
    units.push(0);
    return units;
}

/// What:
///     `configure_service_dependencies` sets the service's dependency list to these names.
/// Why:
///     The new install writes BFE and EventLog dependencies;
///     rollback restores the old list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configureServiceDependencies(deps: string[]): void
/// ```
pub(crate) fn configure_service_dependencies(deps: &[String]) -> Result<(), String> {
    let manager: SC_HANDLE = open_manager(SC_MANAGER_CONNECT)?;
    let service: SC_HANDLE = match open_service(manager, SERVICE_CHANGE_CONFIG) {
        Ok(service) => service,
        Err(error) => {
            // SAFETY: the manager handle opened above is closed once.
            let _ = unsafe { CloseServiceHandle(manager) };
            return Err(error);
        }
    };
    let units: Vec<u16> = multi_string_utf16(deps);
    // SAFETY: all pointers are null where no change is wanted and the units live through the call.
    let changed = unsafe {
        ChangeServiceConfigW(
            service,
            ENUM_SERVICE_TYPE(SERVICE_NO_CHANGE),
            SERVICE_START_TYPE(SERVICE_NO_CHANGE),
            SERVICE_ERROR(SERVICE_NO_CHANGE),
            PCWSTR::null(),
            PCWSTR::null(),
            None,
            PCWSTR(units.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            PCWSTR::null(),
        )
    };
    // SAFETY: both handles opened above are closed once each.
    unsafe {
        let _ = CloseServiceHandle(service);
        let _ = CloseServiceHandle(manager);
    }
    if let Err(error) = changed {
        return Err(windows_error("ChangeServiceConfigW(dependencies)", &error));
    }
    return Ok(());
}
