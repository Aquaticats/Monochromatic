//! What:
//!     Reading the old service program folder and state,
//!     stopping and starting it.
//! Why:
//!     Takeover stops the old service only when the new version is ready,
//!     starts the new one only after its settings and files are ready,
//!     and restarts the old service on failure.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function serviceProgramFolder(override?: string): string
//! export function serviceIsRunning(): boolean
//! ```

/// What:
///     `Path` is the standard library's borrowed file-system path and `PathBuf` is its owned sibling,
///     as `&str` and `String` are for text.
/// Why:
///     `program_folder_for` takes an optional borrowed `&Path` override and returns an owned `PathBuf`,
///     which it also builds from the registered service program path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string path is enough in Node.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `OpenServiceW`,
///     `QueryServiceStatus`,
///     `StartServiceW` and `CloseServiceHandle` are the Win32
///     service-control calls;
///     `SC_HANDLE` is a manager or service handle,
///     `SERVICE_STATUS` is the status record,
///     `SC_MANAGER_CONNECT`,
///     `SERVICE_QUERY_STATUS` and
///     `SERVICE_START` are the access rights they take,
///     and `SERVICE_RUNNING` is the running state.
/// Why:
///     `service_is_running` and the two start helpers open the manager and the wfwc service,
///     query or start it,
///     and close both handles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { load } from 'koffi'; // bind advapi32.dll's OpenServiceW and friends
/// // or spawn `sc.exe query wfwc`.
/// ```
use windows::Win32::System::Services::{
    CloseServiceHandle,
    OpenServiceW,
    QueryServiceStatus,
    SC_HANDLE,
    SC_MANAGER_CONNECT,
    SERVICE_QUERY_STATUS,
    SERVICE_RUNNING,
    SERVICE_START,
    SERVICE_STATUS,
    StartServiceW,
};
/// What:
///     `HSTRING` owns a UTF-16 Windows string and `PCWSTR` is a pointer to a null-terminated UTF-16 string;
///     its sibling `PWSTR` is a writable pointer.
/// Why:
///     The service name is widened into an `HSTRING` and passed as a `PCWSTR` to `OpenServiceW`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `Buffer.from(name + '\0', 'utf16le')` passed to the FFI binding.
/// ```
use windows::core::{
    HSTRING,
    PCWSTR,
};

/// What:
///     `ServiceConfiguration` holds the installed wfwc service settings:
///     service and start type,
///     binary path,
///     dependencies,
///     display name and failure policy.
/// Why:
///     `configured_service` returns the installed old settings as this record so `TakeoverReady`
///     keeps them and rollback restores every setting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceConfiguration } from './takeover_service_settings.ts';
/// ```
use crate::takeover_service_settings::ServiceConfiguration;
/// What:
///     `is_elevated` tells whether this process runs with administrator rights.
/// Why:
///     `configured_service` only falls back to the readable registry configuration
///     when the process is not elevated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isElevated } from './acl.ts';
/// ```
use crate::win::acl::is_elevated;
/// What:
///     `SERVICE_NAME` is the wfwc service's registered name,
///     `open_manager` and `open_service` open the service manager and a service with access rights,
///     and `windows_error` formats a Win32 error with the call name.
/// Why:
///     `service_is_running`,
///     `stop_old_service` and the start helpers reach the service
///     through these one helpers and report every failed SCM call through `windows_error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVICE_NAME, openManager, openService, windowsError } from './service.ts';
/// ```
use crate::win::service::{
    SERVICE_NAME,
    open_manager,
    open_service,
    windows_error,
};
/// What:
///     `stop_service_quiet` stops the installed wfwc service and waits for it to end,
///     without writing any output.
/// Why:
///     `stop_old_service` calls it to stop the running service during takeover and rollback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stopServiceQuiet } from './service_commands.ts';
/// ```
use crate::win::service_commands::stop_service_quiet;
/// What:
///     `read_service_configuration` queries the installed wfwc service's configuration through the SCM API.
/// Why:
///     `configured_service` returns its result when elevated,
///     and reads the registry instead when an ordinary user cannot open the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readServiceConfiguration } from './service_configuration.ts';
/// ```
use crate::win::service_configuration::read_service_configuration;
/// What:
///     `wait_for_running` polls the opened service handle until its status reports running
///     or the wait times out.
/// Why:
///     `start_service_strict` and `start_service_quiet` call it after `StartServiceW`
///     so a started service is known to be up before returning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { waitForRunning } from './service_wait.ts';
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
pub(crate) fn parse_service_program(binary: &str) -> String {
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
pub(crate) fn configured_service() -> Result<Option<ServiceConfiguration>, String> {
    let result = read_service_configuration();
    if let Err(error) = result {
        if is_elevated() {
            return Err(error);
        }
        return crate::win::service_registry::service_configuration();
    }
    return result;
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
        let program: String = parse_service_program(config.binary_path.as_str());
        if !program.trim().is_empty() {
            let path: PathBuf = PathBuf::from(program.as_str());
            if let Some(parent) = path.parent() {
                return Ok(parent.to_path_buf());
            }
        }
    }
    return Ok(crate::win::acl::program_files_folder().join("wfwc"));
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
    return stop_service_quiet();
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
pub(crate) fn start_service_quiet(
    progress: &mut dyn FnMut(&'static str, usize, usize)
) -> Result<(), String> {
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
    let result: Result<(), String> = wait_for_running(service, progress);
    // SAFETY: both handles opened above are closed once each.
    unsafe {
        let _ = CloseServiceHandle(service);
        let _ = CloseServiceHandle(manager);
    }
    return result;
}

/// What:
///     `start_service_strict` starts the installed service and fails if it was already running.
/// Why:
///     The end of takeover must start a fresh process and never accept a service someone else started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startServiceStrict(): void
/// ```
pub(crate) fn start_service_strict(
    progress: &mut dyn FnMut(&'static str, usize, usize)
) -> Result<(), String> {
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
    if let Err(error) = started {
        // SAFETY: both handles opened above are closed once each.
        unsafe {
            let _ = CloseServiceHandle(service);
            let _ = CloseServiceHandle(manager);
        }
        return Err(windows_error("StartServiceW", &error));
    }
    let result: Result<(), String> = wait_for_running(service, progress);
    // SAFETY: both handles opened above are closed once each.
    unsafe {
        let _ = CloseServiceHandle(service);
        let _ = CloseServiceHandle(manager);
    }
    return result;
}
