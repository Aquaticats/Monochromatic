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
    CloseServiceHandle,
    ControlService,
    CreateServiceW,
    DeleteService,
    ENUM_SERVICE_TYPE,
    QueryServiceStatus,
    SC_HANDLE,
    SC_MANAGER_ALL_ACCESS,
    SC_MANAGER_CONNECT,
    SERVICE_ALL_ACCESS,
    SERVICE_CONTROL_STOP,
    SERVICE_ERROR,
    SERVICE_QUERY_STATUS,
    SERVICE_START,
    SERVICE_START_TYPE,
    SERVICE_STATUS,
    SERVICE_STOP,
    SERVICE_STOPPED,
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
};

/// What:
///     `TAKEOVER_JOURNAL_FILE` names the takeover record in the data folder.
/// Why:
///     Install puts an untrusted record aside before creating the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TAKEOVER_JOURNAL_FILE } from 'crate::takeover_files';
/// ```
use crate::takeover_files::TAKEOVER_JOURNAL_FILE;
/// What:
///     `SERVICE_START_AUTO, new_service_configuration` build the shared service setup.
/// Why:
///     Fresh install and takeover write one configuration from the same builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVICE_START_AUTO, new_service_configuration } from 'crate::takeover_service_settings';
/// ```
use crate::takeover_service_settings::{
    SERVICE_START_AUTO,
    new_service_configuration,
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
    data_folder,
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
use crate::win::eventlog::unregister_source;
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
    SERVICE_NAME,
    open_manager,
    open_service,
    quoted_binary_path,
    windows_error,
};
/// What:
///     `apply_new_service_configuration, multi_string_utf16` write the shared setup to the created service.
/// Why:
///     Display name,
///     failure policy,
///     dependencies and event source match takeover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { apply_new_service_configuration, multi_string_utf16 } from './service_configuration';
/// ```
use crate::win::service_configuration::{
    apply_new_service_configuration,
    multi_string_utf16,
};
/// What:
///     `crate::win::service_wait::{ status_service, wait_for_running }` implement start waiting and status.
/// Why:
///     Those commands live in a sibling file under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { statusService, waitForRunning } from './service_wait';
/// ```
use crate::win::service_wait::wait_for_running;
/// What:
///     `put_untrusted_record_aside_if_needed` puts an untrusted record aside during install.
/// Why:
///     Install runs with administrator rights and must not leave a bad record blocking setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { put_untrusted_record_aside_if_needed } from './takeover_record';
/// ```
use crate::win::takeover_record::put_untrusted_record_aside_if_needed;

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
    if let Some(found) = crate::win::older_service_check::detect_older_installation(exe.as_path())?
    {
        return Err(crate::older_installation::describe_older_installation(
            &found,
        ));
    }
    let report = repair_data_folder()?;
    if report.repaired {
        if report.renamed.is_empty() {
            println!("repaired the data folder permissions");
        } else {
            println!(
                "repaired the data folder permissions; old files kept as: {}",
                report.renamed.join(", ")
            );
        }
    }
    let put_aside: Vec<String> = put_untrusted_record_aside_if_needed(
        data_folder().as_path(),
        data_folder().join(TAKEOVER_JOURNAL_FILE).as_path(),
    )?;
    if !put_aside.is_empty() {
        println!(
            "put the untrusted takeover record aside as: {}",
            put_aside.join(", ")
        );
    }
    let quoted: String = quoted_binary_path()?;
    let config = new_service_configuration(quoted.as_str(), SERVICE_START_AUTO);
    let binary: HSTRING = HSTRING::from(quoted.as_str());
    let dependencies: Vec<u16> = multi_string_utf16(config.dependencies.as_slice());
    let name: HSTRING = HSTRING::from(SERVICE_NAME);
    let display: HSTRING = HSTRING::from(config.display_name.as_str());
    let manager: SC_HANDLE = open_manager(SC_MANAGER_ALL_ACCESS)?;
    // SAFETY: the create call uses valid strings and null optional inputs.
    let created = unsafe {
        CreateServiceW(
            manager,
            PCWSTR(name.as_ptr()),
            PCWSTR(display.as_ptr()),
            SERVICE_ALL_ACCESS,
            ENUM_SERVICE_TYPE(config.service_type),
            SERVICE_START_TYPE(config.start_type),
            SERVICE_ERROR(config.error_control),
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
            match open_service(manager, SERVICE_ALL_ACCESS) {
                Ok(existing) => existing,
                Err(open_error) => {
                    // SAFETY: the manager handle opened above is closed once.
                    let _ = unsafe { CloseServiceHandle(manager) };
                    return Err(open_error);
                }
            }
        }
        Err(error) => {
            // SAFETY: the manager handle opened above is closed once.
            let _ = unsafe { CloseServiceHandle(manager) };
            return Err(windows_error("CreateServiceW", &error));
        }
    };
    let applied: Result<(), String> =
        apply_new_service_configuration(service, quoted.as_str(), SERVICE_START_AUTO);
    // SAFETY: the service and manager handles opened above are closed once each.
    unsafe {
        let _ = CloseServiceHandle(service);
        let _ = CloseServiceHandle(manager);
    }
    applied?;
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
    // A plain start command has no progress line to count on, so it passes a sink callback.
    let mut ignore_progress = |_what: &'static str, _count: usize, _of: usize| {};
    let result: Result<(), String> = wait_for_running(service, &mut ignore_progress);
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
///     `stop_service` asks the service to stop and waits until it reports stopped.
/// Why:
///     A command that returns success means the service really stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopService(): void
/// ```
pub(crate) fn stop_service() -> Result<(), String> {
    stop_service_quiet()?;
    println!("stopped service `{SERVICE_NAME}`");
    return Ok(());
}
/// What:
///     `stop_service_quiet` asks the service to stop and waits without writing a line.
/// Why:
///     Takeover progress mode writes only JSON values,
///     so takeover stop stays silent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopServiceQuiet(): void
/// ```
pub(crate) fn stop_service_quiet() -> Result<(), String> {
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
    return result;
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
