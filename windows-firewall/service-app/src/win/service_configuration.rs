//! What:
//!     Reading the full wfwc service configuration and applying the shared setup fresh install and takeover use.
//! Why:
//!     Display name,
//!     failure actions,
//!     its flag,
//!     dependencies and event source must match between a fresh install and a takeover.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function readServiceConfiguration(): ServiceConfiguration | null
//! export function applyNewServiceConfiguration(service: SC_HANDLE, binaryPath: string, startType: number): void
//! export function configureInstalledNewService(binaryPath: string, startType: number): void
//! export function restoreServiceConfiguration(config: ServiceConfiguration): void
//! ```

/// What:
///     `ServiceConfiguration, new_service_configuration` build and hold the plain service setup.
/// Why:
///     Fresh install and takeover write the shared setup through this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceConfiguration, new_service_configuration } from 'crate::takeover_service_settings';
/// ```
use crate::takeover_service_settings::{
    ServiceConfiguration,
    new_service_configuration,
};
/// What:
///     `register_source` registers the event log source fresh install and takeover both need.
/// Why:
///     Event Viewer needs the source message file to render service events as text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { register_source } from 'crate::win::eventlog';
/// ```
use crate::win::eventlog::register_source;
/// What:
///     `open_manager, open_service, windows_error` open the wfwc service for configuration changes.
/// Why:
///     Fresh install passes its handle while takeover and rollback open the installed service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { open_manager, open_service, windows_error } from 'crate::win::service';
/// ```
use crate::win::service::{
    open_manager,
    open_service,
    windows_error,
};
/// What:
///     `ChangeServiceConfigW, ChangeServiceConfig2W, ...` query and write the service settings through Win32.
/// Why:
///     One shared function writes every field fresh install and takeover must agree on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeServiceConfig2W, ChangeServiceConfigW, CloseServiceHandle, ENUM_SERVICE_TYPE, OpenServiceW, QUERY_SERVICE_CONFIGW, QueryServiceConfig2W, QueryServiceConfigW, SC_ACTION, SC_ACTION_RESTART, SC_ACTION_TYPE, SC_HANDLE, SC_MANAGER_CONNECT, SERVICE_CHANGE_CONFIG, SERVICE_CONFIG_FAILURE_ACTIONS, SERVICE_CONFIG_FAILURE_ACTIONS_FLAG, SERVICE_ERROR, SERVICE_FAILURE_ACTIONSW, SERVICE_FAILURE_ACTIONS_FLAG, SERVICE_NO_CHANGE, SERVICE_QUERY_CONFIG, SERVICE_START_TYPE } from 'windows::Win32::System::Services';
/// ```
use windows::Win32::System::Services::{
    ChangeServiceConfig2W,
    ChangeServiceConfigW,
    CloseServiceHandle,
    ENUM_SERVICE_TYPE,
    SC_ACTION,
    SC_ACTION_TYPE,
    SC_HANDLE,
    SC_MANAGER_CONNECT,
    SERVICE_ALL_ACCESS,
    SERVICE_CONFIG_FAILURE_ACTIONS,
    SERVICE_CONFIG_FAILURE_ACTIONS_FLAG,
    SERVICE_ERROR,
    SERVICE_FAILURE_ACTIONS_FLAG,
    SERVICE_FAILURE_ACTIONSW,
    SERVICE_START_TYPE,
};
/// What:
///     `BOOL` is the Win32 bool value.
/// Why:
///     The failure flag uses Windows' own bool type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BOOL } from 'windows::core';
/// ```
/// What:
///     `HSTRING, PCWSTR, PWSTR` own and lend UTF-16 strings and pointers.
/// Why:
///     Service settings and dependency lists cross the SCM API as wide strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HSTRING, PCWSTR, PWSTR } from 'windows::core';
/// ```
use windows::core::{
    BOOL,
    HSTRING,
    PCWSTR,
    PWSTR,
};

/// What:
///     `multi_string_utf16, read_service_configuration` are re-exported from the read module.
/// Why:
///     Install and takeover keep one import path for the shared configuration helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { multi_string_utf16, read_service_configuration } from './service_configuration_read';
/// ```
pub(crate) use crate::win::service_configuration_read::{
    multi_string_utf16,
    read_service_configuration,
};

/// What:
///     `apply_service_configuration` writes every field of one service configuration to an open service.
/// Why:
///     Fresh install and takeover both call this one function so their settings cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyServiceConfiguration(service: SC_HANDLE, config: ServiceConfiguration, registerEventSource: boolean): void
/// ```
pub(crate) fn apply_service_configuration(
    service: SC_HANDLE,
    config: &ServiceConfiguration,
    register_event_source: bool,
) -> Result<(), String> {
    let binary: HSTRING = HSTRING::from(config.binary_path.as_str());
    let display: HSTRING = HSTRING::from(config.display_name.as_str());
    let dependencies: Vec<u16> = multi_string_utf16(config.dependencies.as_slice());
    // SAFETY: all pointers are null where no change is wanted and wide strings live through the call.
    let changed = unsafe {
        ChangeServiceConfigW(
            service,
            ENUM_SERVICE_TYPE(config.service_type),
            SERVICE_START_TYPE(config.start_type),
            SERVICE_ERROR(config.error_control),
            PCWSTR(binary.as_ptr()),
            PCWSTR::null(),
            None,
            PCWSTR(dependencies.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            PCWSTR(display.as_ptr()),
        )
    };
    if let Err(error) = changed {
        return Err(windows_error("ChangeServiceConfigW", &error));
    }
    let mut reboot_wide: Vec<u16> = Vec::new();
    let mut command_wide: Vec<u16> = Vec::new();
    let reboot_pointer: PWSTR = match &config.failure_actions.reboot_message {
        Some(text) => {
            reboot_wide.extend(text.encode_utf16());
            reboot_wide.push(0);
            PWSTR(reboot_wide.as_mut_ptr())
        }
        None => PWSTR::null(),
    };
    let command_pointer: PWSTR = match &config.failure_actions.command {
        Some(text) => {
            command_wide.extend(text.encode_utf16());
            command_wide.push(0);
            PWSTR(command_wide.as_mut_ptr())
        }
        None => PWSTR::null(),
    };
    let mut actions: Vec<SC_ACTION> = Vec::new();
    for action in &config.failure_actions.actions {
        actions.push(SC_ACTION {
            Type: SC_ACTION_TYPE(action.action_type as i32),
            Delay: action.delay,
        });
    }
    let mut empty_action: SC_ACTION = SC_ACTION {
        Type: SC_ACTION_TYPE(0),
        Delay: 0,
    };
    let actions_pointer: *mut SC_ACTION = if actions.is_empty() {
        &raw mut empty_action
    } else {
        actions.as_mut_ptr()
    };
    let failure: SERVICE_FAILURE_ACTIONSW = SERVICE_FAILURE_ACTIONSW {
        dwResetPeriod: config.failure_actions.reset_period,
        lpRebootMsg: reboot_pointer,
        lpCommand: command_pointer,
        cActions: actions.len() as u32,
        lpsaActions: actions_pointer,
    };
    let flag: SERVICE_FAILURE_ACTIONS_FLAG = SERVICE_FAILURE_ACTIONS_FLAG {
        fFailureActionsOnNonCrashFailures: BOOL(if config.failure_actions_on_non_crash_failures {
            1
        } else {
            0
        }),
    };
    // SAFETY: both structures and their buffers live through their calls.
    unsafe {
        if let Err(error) = ChangeServiceConfig2W(
            service,
            SERVICE_CONFIG_FAILURE_ACTIONS,
            Some((&raw const failure).cast()),
        ) {
            return Err(windows_error(
                "ChangeServiceConfig2W(failure actions)",
                &error,
            ));
        }
        if let Err(error) = ChangeServiceConfig2W(
            service,
            SERVICE_CONFIG_FAILURE_ACTIONS_FLAG,
            Some((&raw const flag).cast()),
        ) {
            return Err(windows_error("ChangeServiceConfig2W(failure flag)", &error));
        }
    }
    if register_event_source {
        register_source();
    }
    return Ok(());
}

/// What:
///     `apply_new_service_configuration` writes the shared new setup to one open service handle.
/// Why:
///     Fresh install and takeover call this same function with their chosen start type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyNewServiceConfiguration(service: SC_HANDLE, binaryPath: string, startType: number): void
/// ```
pub(crate) fn apply_new_service_configuration(
    service: SC_HANDLE,
    binary_path: &str,
    start_type: u32,
) -> Result<(), String> {
    let config: ServiceConfiguration = new_service_configuration(binary_path, start_type);
    return apply_service_configuration(service, &config, true);
}

/// What:
///     `open_service_for_configuration` opens the installed wfwc service with change rights.
/// Why:
///     Takeover and rollback change the installed service configuration through one helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openServiceForConfiguration(): SC_HANDLE
/// ```
fn open_service_for_configuration() -> Result<(SC_HANDLE, SC_HANDLE), String> {
    let manager: SC_HANDLE = open_manager(SC_MANAGER_CONNECT)?;
    let service: SC_HANDLE = match open_service(manager, SERVICE_ALL_ACCESS) {
        Ok(service) => service,
        Err(error) => {
            // SAFETY: the manager handle opened above is closed once.
            let _ = unsafe { CloseServiceHandle(manager) };
            return Err(error);
        }
    };
    return Ok((manager, service));
}

/// What:
///     `configure_installed_new_service` writes the shared new setup to the installed service.
/// Why:
///     Takeover uses the same function fresh install uses while choosing demand or automatic start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function configureInstalledNewService(binaryPath: string, startType: number): void
/// ```
pub(crate) fn configure_installed_new_service(
    binary_path: &str,
    start_type: u32,
) -> Result<(), String> {
    let (manager, service) = open_service_for_configuration()?;
    let result: Result<(), String> =
        apply_new_service_configuration(service, binary_path, start_type);
    // SAFETY: the service and manager handles opened above are closed once each.
    unsafe {
        let _ = CloseServiceHandle(service);
        let _ = CloseServiceHandle(manager);
    }
    return result;
}

/// What:
///     `restore_service_configuration` writes the old settings back after a rollback.
/// Why:
///     Going back restores display name,
///     start type,
///     failure policy,
///     its flag,
///     dependencies and binary path exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restoreServiceConfiguration(config: ServiceConfiguration): void
/// ```
pub(crate) fn restore_service_configuration(config: &ServiceConfiguration) -> Result<(), String> {
    let (manager, service) = open_service_for_configuration()?;
    let result: Result<(), String> = apply_service_configuration(service, config, false);
    // SAFETY: the service and manager handles opened above are closed once each.
    unsafe {
        let _ = CloseServiceHandle(service);
        let _ = CloseServiceHandle(manager);
    }
    return result;
}
