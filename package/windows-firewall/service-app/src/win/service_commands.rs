//! What:
//!     The install,
//!     start,
//!     stop,
//!     remove and status commands of the service binary.
//! Why:
//!     The service control manager commands live in a sibling file under the repository line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function installService(): void
//! export function startService(): void
//! export function stopService(): void
//! export function removeService(): void
//! export function statusService(): void
//! ```

/// What:
///     `std::time::Duration` sets the start and stop status poll interval.
/// Why:
///     The commands poll the SCM state every short interval until it settles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Poll interval duration.
/// ```
use std::time::Duration;

/// What:
///     `windows::Win32::System::Services::{ ... }` are the raw service control manager calls and constants.
/// Why:
///     The commands create,
///     change,
///     query,
///     control and delete the service directly through the SCM API.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 service control manager calls.
/// ```
use windows::Win32::System::Services::{
    ChangeServiceConfig2W,
    ChangeServiceConfigW,
    CloseServiceHandle,
    ControlService,
    CreateServiceW,
    DeleteService,
    QueryServiceStatus,
    SC_ACTION,
    SC_ACTION_RESTART,
    SC_HANDLE,
    SC_MANAGER_ALL_ACCESS,
    SC_MANAGER_CONNECT,
    SERVICE_ALL_ACCESS,
    SERVICE_AUTO_START,
    SERVICE_CHANGE_CONFIG,
    SERVICE_CONFIG_FAILURE_ACTIONS,
    SERVICE_CONFIG_FAILURE_ACTIONS_FLAG,
    SERVICE_CONTROL_STOP,
    SERVICE_ERROR_NORMAL,
    SERVICE_FAILURE_ACTIONS_FLAG,
    SERVICE_FAILURE_ACTIONSW,
    SERVICE_QUERY_STATUS,
    SERVICE_RUNNING,
    SERVICE_START,
    SERVICE_STATUS,
    SERVICE_STOP,
    SERVICE_STOPPED,
    SERVICE_WIN32_OWN_PROCESS,
    StartServiceW,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR, PWSTR }` own and lend UTF-16 strings and pointers.
/// Why:
///     Every SCM call takes wide service names,
///     display names and paths.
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
///     `crate::win::acl::{ check_program_folder_safe, is_elevated }` enforce the folder and administrator rules.
/// Why:
///     Installing checks the program folder and every command needs raised administrator rights.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkProgramFolderSafe, isElevated } from './acl';
/// ```
use crate::win::acl::{
    check_program_folder_safe,
    is_elevated,
    repair_data_folder,
};
/// What:
///     `crate::win::eventlog::{ register_source, unregister_source }` manage the event source on install and remove.
/// Why:
///     Installing registers the source and removing unregisters it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { registerSource, unregisterSource } from './eventlog';
/// ```
use crate::win::eventlog::{
    register_source,
    unregister_source,
};
/// What:
///     `crate::win::service::{ DELETE_SERVICE_RIGHT, DISPLAY_NAME, FAILURE_RESTART_DELAY_MILLIS, SERVICE_NAME, open_manager, open_service, quoted_binary_path, windows_error }`
///     are the shared service names and manager helpers.
/// Why:
///     Every command addresses the same service and formats SCM failures the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from './service';
/// ```
use crate::win::service::{
    DELETE_SERVICE_RIGHT,
    DISPLAY_NAME,
    FAILURE_RESTART_DELAY_MILLIS,
    SERVICE_NAME,
    open_manager,
    open_service,
    quoted_binary_path,
    windows_error,
};

/// What:
///     `install_service` creates or updates the service,
///     its failure restart and event source.
/// Why:
///     An administrator installs the system-account service from a folder ordinary users cannot write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installService(): void
/// ```
pub(crate) fn install_service() -> Result<(), String> {
    if !is_elevated() {
        return Err("installing the service needs an administrator command prompt".to_string());
    }
    let exe: std::path::PathBuf = std::env::current_exe()
        .map_err(|error| return format!("cannot find the program path: {error}"))?;
    check_program_folder_safe(exe.as_path())?;
    if repair_data_folder()? {
        println!("repaired the data folder permissions and dropped its old state");
    }
    let binary: HSTRING = HSTRING::from(quoted_binary_path()?);
    let dependencies: Vec<u16> = "BFE\0EventLog\0\0".encode_utf16().collect();
    let name: HSTRING = HSTRING::from(SERVICE_NAME);
    let display: HSTRING = HSTRING::from(DISPLAY_NAME);
    let manager: SC_HANDLE = open_manager(SC_MANAGER_ALL_ACCESS)?;
    // SAFETY: the create call uses valid strings and null optional inputs.
    let created = unsafe {
        CreateServiceW(
            manager,
            PCWSTR(name.as_ptr()),
            PCWSTR(display.as_ptr()),
            SERVICE_ALL_ACCESS,
            SERVICE_WIN32_OWN_PROCESS,
            SERVICE_AUTO_START,
            SERVICE_ERROR_NORMAL,
            PCWSTR(binary.as_ptr()),
            PCWSTR::null(),
            None,
            PCWSTR(dependencies.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
        )
    };
    let service: SC_HANDLE = match created {
        Ok(service) => service,
        Err(error) if error.code().0 == 0x8007_0431u32 as i32 => {
            let existing: SC_HANDLE =
                open_service(manager, SERVICE_CHANGE_CONFIG | SERVICE_QUERY_STATUS)?;
            // SAFETY: the service handle is valid and all string inputs outlive the call.
            let changed = unsafe {
                ChangeServiceConfigW(
                    existing,
                    SERVICE_WIN32_OWN_PROCESS,
                    SERVICE_AUTO_START,
                    SERVICE_ERROR_NORMAL,
                    PCWSTR(binary.as_ptr()),
                    PCWSTR::null(),
                    None,
                    PCWSTR(dependencies.as_ptr()),
                    PCWSTR::null(),
                    PCWSTR::null(),
                    PCWSTR(display.as_ptr()),
                )
            };
            if let Err(change_error) = changed {
                // SAFETY: the handle opened above is closed once.
                let _ = unsafe { CloseServiceHandle(existing) };
                // SAFETY: the manager handle opened above is closed once.
                let _ = unsafe { CloseServiceHandle(manager) };
                return Err(windows_error("ChangeServiceConfigW", &change_error));
            }
            existing
        }
        Err(error) => {
            // SAFETY: the manager handle opened above is closed once.
            let _ = unsafe { CloseServiceHandle(manager) };
            return Err(windows_error("CreateServiceW", &error));
        }
    };
    let mut actions: [SC_ACTION; 1] = [SC_ACTION {
        Type: SC_ACTION_RESTART,
        Delay: FAILURE_RESTART_DELAY_MILLIS,
    }];
    let failure: SERVICE_FAILURE_ACTIONSW = SERVICE_FAILURE_ACTIONSW {
        dwResetPeriod: 86_400,
        lpRebootMsg: PWSTR::null(),
        lpCommand: PWSTR::null(),
        cActions: actions.len() as u32,
        lpsaActions: actions.as_mut_ptr(),
    };
    let flag: SERVICE_FAILURE_ACTIONS_FLAG = SERVICE_FAILURE_ACTIONS_FLAG {
        fFailureActionsOnNonCrashFailures: windows::core::BOOL(1),
    };
    // SAFETY: both config structures live through their calls and the service handle is valid.
    unsafe {
        let set_actions = ChangeServiceConfig2W(
            service,
            SERVICE_CONFIG_FAILURE_ACTIONS,
            Some((&raw const failure).cast()),
        );
        if let Err(error) = set_actions {
            let _ = CloseServiceHandle(service);
            let _ = CloseServiceHandle(manager);
            return Err(windows_error(
                "ChangeServiceConfig2W(failure actions)",
                &error,
            ));
        }
        let set_flag = ChangeServiceConfig2W(
            service,
            SERVICE_CONFIG_FAILURE_ACTIONS_FLAG,
            Some((&raw const flag).cast()),
        );
        if let Err(error) = set_flag {
            let _ = CloseServiceHandle(service);
            let _ = CloseServiceHandle(manager);
            return Err(windows_error("ChangeServiceConfig2W(failure flag)", &error));
        }
        let _ = CloseServiceHandle(service);
        let _ = CloseServiceHandle(manager);
    }
    register_source();
    println!("installed service `{SERVICE_NAME}`");
    return Ok(());
}
/// What:
///     `start_service` starts the service and waits until the SCM reports it running.
/// Why:
///     A command that returns success means the service actually runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startService(): void
/// ```
pub(crate) fn start_service() -> Result<(), String> {
    if !is_elevated() {
        return Err("starting the service needs an administrator command prompt".to_string());
    }
    let manager: SC_HANDLE = open_manager(SC_MANAGER_CONNECT)?;
    let service: SC_HANDLE = match open_service(manager, SERVICE_START | SERVICE_QUERY_STATUS) {
        Ok(service) => service,
        Err(error) => {
            // SAFETY: the manager handle opened above is closed once.
            let _ = unsafe { CloseServiceHandle(manager) };
            return Err(error);
        }
    };
    // SAFETY: the service handle is valid; no start arguments are passed.
    let started = unsafe { StartServiceW(service, None) };
    if let Err(error) = started
        && error.code().0 != 0x8007_0420u32 as i32
    {
        // SAFETY: the handles opened above are closed once each.
        unsafe {
            let _ = CloseServiceHandle(service);
            let _ = CloseServiceHandle(manager);
        }
        return Err(windows_error("StartServiceW", &error));
    }
    let result: Result<(), String> = wait_for_running(service);
    // SAFETY: the handles opened above are closed once each.
    unsafe {
        let _ = CloseServiceHandle(service);
        let _ = CloseServiceHandle(manager);
    }
    result?;
    println!("started service `{SERVICE_NAME}`");
    return Ok(());
}
/// What:
///     `wait_for_running` polls the service status until it runs,
///     stops or the wait expires.
/// Why:
///     A start that failed in the service shows up here instead of claiming success early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForRunning(service: SC_HANDLE): void
/// ```
pub(crate) fn wait_for_running(service: SC_HANDLE) -> Result<(), String> {
    for _ in 0..100 {
        let mut status: SERVICE_STATUS = SERVICE_STATUS::default();
        // SAFETY: the status buffer is valid and the service handle is open.
        if let Err(error) = unsafe { QueryServiceStatus(service, &mut status) } {
            return Err(windows_error("QueryServiceStatus", &error));
        }
        if status.dwCurrentState == SERVICE_RUNNING {
            return Ok(());
        }
        if status.dwCurrentState == SERVICE_STOPPED {
            return Err(
                "the service stopped before it finished starting; see Event Viewer".to_string(),
            );
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    return Err("the service did not report running within 20 seconds".to_string());
}
/// What:
///     `stop_service` asks the service to stop and waits until it reports stopped.
/// Why:
///     A command that returns success means the service really stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopService(): void
/// ```
pub(crate) fn stop_service() -> Result<(), String> {
    if !is_elevated() {
        return Err("stopping the service needs an administrator command prompt".to_string());
    }
    let manager: SC_HANDLE = open_manager(SC_MANAGER_CONNECT)?;
    let service: SC_HANDLE = match open_service(manager, SERVICE_STOP | SERVICE_QUERY_STATUS) {
        Ok(service) => service,
        Err(error) => {
            // SAFETY: the manager handle opened above is closed once.
            let _ = unsafe { CloseServiceHandle(manager) };
            return Err(error);
        }
    };
    let mut status: SERVICE_STATUS = SERVICE_STATUS::default();
    // SAFETY: the status buffer is valid and the service handle is open.
    if let Err(error) = unsafe { ControlService(service, SERVICE_CONTROL_STOP, &mut status) }
        && error.code().0 != 0x8007_0426u32 as i32
    {
        // SAFETY: the handles opened above are closed once each.
        unsafe {
            let _ = CloseServiceHandle(service);
            let _ = CloseServiceHandle(manager);
        }
        return Err(windows_error("ControlService(stop)", &error));
    }
    let mut result: Result<(), String> =
        Err("the service did not report stopped within 20 seconds".to_string());
    for _ in 0..100 {
        let mut current: SERVICE_STATUS = SERVICE_STATUS::default();
        // SAFETY: the status buffer is valid and the service handle is open.
        if let Err(error) = unsafe { QueryServiceStatus(service, &mut current) } {
            result = Err(windows_error("QueryServiceStatus", &error));
            break;
        }
        if current.dwCurrentState == SERVICE_STOPPED {
            result = Ok(());
            break;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    // SAFETY: the handles opened above are closed once each.
    unsafe {
        let _ = CloseServiceHandle(service);
        let _ = CloseServiceHandle(manager);
    }
    result?;
    println!("stopped service `{SERVICE_NAME}`");
    return Ok(());
}
/// What:
///     `remove_service` stops the service if needed,
///     deletes it and unregisters the event source.
/// Why:
///     Removing leaves neither a service entry nor its event source behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeService(): void
/// ```
pub(crate) fn remove_service() -> Result<(), String> {
    if !is_elevated() {
        return Err("removing the service needs an administrator command prompt".to_string());
    }
    let manager: SC_HANDLE = open_manager(SC_MANAGER_CONNECT)?;
    let service: SC_HANDLE = match open_service(
        manager,
        SERVICE_STOP | SERVICE_QUERY_STATUS | DELETE_SERVICE_RIGHT,
    ) {
        Ok(service) => service,
        Err(error) => {
            // SAFETY: the manager handle opened above is closed once.
            let _ = unsafe { CloseServiceHandle(manager) };
            return Err(error);
        }
    };
    let mut status: SERVICE_STATUS = SERVICE_STATUS::default();
    // SAFETY: the status buffer is valid; a not-running error is harmless here.
    let _ = unsafe { ControlService(service, SERVICE_CONTROL_STOP, &mut status) };
    for _ in 0..100 {
        let mut current: SERVICE_STATUS = SERVICE_STATUS::default();
        // SAFETY: the status buffer is valid and the service handle is open.
        if unsafe { QueryServiceStatus(service, &mut current) }.is_err() {
            break;
        }
        if current.dwCurrentState == SERVICE_STOPPED {
            break;
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    // SAFETY: the service handle is open with delete access.
    let deleted = unsafe { DeleteService(service) };
    // SAFETY: the handles opened above are closed once each.
    unsafe {
        let _ = CloseServiceHandle(service);
        let _ = CloseServiceHandle(manager);
    }
    if let Err(error) = deleted {
        return Err(windows_error("DeleteService", &error));
    }
    unregister_source();
    println!("removed service `{SERVICE_NAME}`");
    return Ok(());
}
