//! What:
//!     Reading and quoting the installed wfwc service configuration and its failure policy.
//! Why:
//!     Takeover reads every old setting before changing any of them and ordinary planning reads a fallback.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function readServiceConfiguration(): ServiceConfiguration | null
//! export function multiStringUtf16(items: string[]): Uint16Array
//! ```

/// What:
///     `service_config_buffer_words` sizes an aligned version 0 query buffer.
/// Why:
///     Service configuration structures hold pointers and need pointer alignment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { service_config_buffer_words } from 'crate::older_installation';
/// ```
use crate::older_installation::service_config_buffer_words;
/// What:
///     `ServiceActionSetting, ServiceConfiguration, ServiceFailureActionsSetting` hold the plain service setup.
/// Why:
///     Reading builds the same service configuration values the journal stores and rollback restores.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceActionSetting, ServiceConfiguration, ServiceFailureActionsSetting } from 'crate::takeover_service_settings';
/// ```
use crate::takeover_service_settings::{
    ServiceActionSetting,
    ServiceConfiguration,
    ServiceFailureActionsSetting,
};
/// What:
///     `SERVICE_NAME, open_manager, windows_error` open the wfwc service and format SCM errors.
/// Why:
///     Reading the installed service config uses the shared manager helper and name.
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
///     `ChangeServiceConfig2W, ...` query the service settings through Win32.
/// Why:
///     One read path returns every field install and takeover must agree on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CloseServiceHandle, OpenServiceW, QUERY_SERVICE_CONFIGW, QueryServiceConfig2W, QueryServiceConfigW, SC_ACTION, SC_HANDLE, SC_MANAGER_CONNECT, SERVICE_CONFIG_FAILURE_ACTIONS, SERVICE_CONFIG_FAILURE_ACTIONS_FLAG, SERVICE_QUERY_CONFIG } from 'windows::Win32::System::Services';
/// ```
use windows::Win32::System::Services::{
    CloseServiceHandle,
    OpenServiceW,
    QUERY_SERVICE_CONFIGW,
    QueryServiceConfig2W,
    QueryServiceConfigW,
    SC_ACTION,
    SC_HANDLE,
    SC_MANAGER_CONNECT,
    SERVICE_CONFIG_FAILURE_ACTIONS,
    SERVICE_CONFIG_FAILURE_ACTIONS_FLAG,
    SERVICE_FAILURE_ACTIONS_FLAG,
    SERVICE_FAILURE_ACTIONSW,
    SERVICE_QUERY_CONFIG,
};
/// What:
///     `HSTRING, PCWSTR, PWSTR` own and lend UTF-16 strings and pointers.
/// Why:
///     Service names and configuration strings cross the SCM API as wide strings.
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
///     `SERVICE_DOES_NOT_EXIST_HRESULT` is the SCM error when no wfwc service is installed.
/// Why:
///     Reading the service settings returns nothing for a PC without the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_DOES_NOT_EXIST_HRESULT = 0x80070424 | 0;
/// ```
const SERVICE_DOES_NOT_EXIST_HRESULT: i32 = 0x8007_0424u32 as i32;

/// What:
///     `pointer_text` reads one non-null wide pointer Windows filled inside its buffer.
/// Why:
///     Optional service strings can be null and must become empty text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pointerText(pointer: PWSTR): string
/// ```
fn pointer_text(pointer: PWSTR) -> String {
    if pointer.0.is_null() {
        return String::new();
    }
    // SAFETY: Windows filled the pointer inside the live query buffer.
    return unsafe { pointer.to_string() }.unwrap_or_default();
}

/// What:
///     `multi_strings` reads a Windows double-null-terminated wide list inside one buffer.
/// Why:
///     SCM dependencies come as REG_MULTI_SZ values whose pointers must stay inside the buffer.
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
    let mut items: Vec<String> = Vec::new();
    if pointer.0.is_null() {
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
        cursor = cursor.wrapping_add(length.saturating_add(1));
    }
    return items;
}

/// What:
///     `multi_string_utf16` builds a double-null-terminated wide dependency list.
/// Why:
///     ChangeServiceConfigW takes dependencies in that form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function multiStringUtf16(items: string[]): Uint16Array
/// ```
pub(crate) fn multi_string_utf16(items: &[String]) -> Vec<u16> {
    let mut units: Vec<u16> = Vec::new();
    for item in items {
        units.extend(item.encode_utf16());
        units.push(0);
    }
    units.push(0);
    return units;
}

/// What:
///     `read_failure_actions` reads the service failure policy from one open service handle.
/// Why:
///     Takeover keeps the exact old failure actions in its journal for rollback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readFailureActions(service: SC_HANDLE): ServiceFailureActionsSetting
/// ```
fn read_failure_actions(service: SC_HANDLE) -> Result<ServiceFailureActionsSetting, String> {
    let mut needed: u32 = 0;
    // SAFETY: the service handle is valid and null receives the required size.
    let sized = unsafe {
        QueryServiceConfig2W(
            service,
            SERVICE_CONFIG_FAILURE_ACTIONS,
            None,
            &raw mut needed,
        )
    };
    if sized.is_err() && needed == 0 {
        let error = windows::core::Error::from_thread();
        return Err(windows_error(
            "QueryServiceConfig2W(failure actions)",
            &error,
        ));
    }
    let words: usize = service_config_buffer_words(needed);
    let mut buffer: Vec<usize> = vec![0usize; words];
    // SAFETY: the aligned word buffer stays alive through the call and the query.
    let bytes: &mut [u8] = unsafe {
        std::slice::from_raw_parts_mut(
            buffer.as_mut_ptr().cast::<u8>(),
            words.saturating_mul(std::mem::size_of::<usize>()),
        )
    };
    // SAFETY: the service handle is valid and the buffer is at least the requested size.
    let queried = unsafe {
        QueryServiceConfig2W(
            service,
            SERVICE_CONFIG_FAILURE_ACTIONS,
            Some(bytes),
            &raw mut needed,
        )
    };
    if let Err(error) = queried {
        return Err(windows_error(
            "QueryServiceConfig2W(failure actions)",
            &error,
        ));
    }
    let config: *const SERVICE_FAILURE_ACTIONSW = buffer.as_ptr().cast();
    // SAFETY: Windows filled the structure and pointers inside the live buffer.
    let (reset_period, reboot_message, command, count, actions_ptr) = unsafe {
        (
            (*config).dwResetPeriod,
            (*config).lpRebootMsg,
            (*config).lpCommand,
            (*config).cActions,
            (*config).lpsaActions,
        )
    };
    let mut actions: Vec<ServiceActionSetting> = Vec::new();
    if !actions_ptr.is_null() {
        for index in 0..count {
            // SAFETY: the action count and pointer point inside the live query buffer.
            let action: SC_ACTION = unsafe { *actions_ptr.add(index as usize) };
            actions.push(ServiceActionSetting {
                action_type: action.Type.0 as u32,
                delay: action.Delay,
            });
        }
    }
    let reboot_text: String = pointer_text(reboot_message);
    let command_text: String = pointer_text(command);
    return Ok(ServiceFailureActionsSetting {
        reset_period,
        reboot_message: if reboot_text.is_empty() {
            None
        } else {
            Some(reboot_text)
        },
        command: if command_text.is_empty() {
            None
        } else {
            Some(command_text)
        },
        actions,
    });
}

/// What:
///     `read_failure_flag` reads whether non-crash failures trigger the failure policy.
/// Why:
///     Takeover stores the old flag so rollback restores it exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readFailureFlag(service: SC_HANDLE): boolean
/// ```
fn read_failure_flag(service: SC_HANDLE) -> Result<bool, String> {
    let mut flag: SERVICE_FAILURE_ACTIONS_FLAG = SERVICE_FAILURE_ACTIONS_FLAG::default();
    let mut needed: u32 = 0;
    // SAFETY: the flag is properly aligned and lives through the call.
    let bytes: &mut [u8] = unsafe {
        std::slice::from_raw_parts_mut(
            (&raw mut flag).cast::<u8>(),
            std::mem::size_of::<SERVICE_FAILURE_ACTIONS_FLAG>(),
        )
    };
    // SAFETY: the service handle is valid and the buffer has the flag size.
    let queried = unsafe {
        QueryServiceConfig2W(
            service,
            SERVICE_CONFIG_FAILURE_ACTIONS_FLAG,
            Some(bytes),
            &raw mut needed,
        )
    };
    if let Err(error) = queried {
        return Err(windows_error("QueryServiceConfig2W(failure flag)", &error));
    }
    return Ok(flag.fFailureActionsOnNonCrashFailures.as_bool());
}

/// What:
///     `read_open_service_configuration` reads every setting from one open service handle.
/// Why:
///     The public read opens and closes the service once around this helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readOpenServiceConfiguration(service: SC_HANDLE): ServiceConfiguration
/// ```
fn read_open_service_configuration(service: SC_HANDLE) -> Result<ServiceConfiguration, String> {
    let mut needed: u32 = 0;
    // SAFETY: the service handle is valid and null receives the required size.
    let sized = unsafe { QueryServiceConfigW(service, None, 0, &raw mut needed) };
    if let Err(error) = &sized
        && needed == 0
    {
        return Err(windows_error("QueryServiceConfigW", error));
    }
    let words: usize = service_config_buffer_words(needed);
    let mut buffer: Vec<usize> = vec![0usize; words];
    let config: *mut QUERY_SERVICE_CONFIGW = buffer.as_mut_ptr().cast();
    let start: usize = buffer.as_ptr() as usize;
    let end: usize =
        start.saturating_add(buffer.len().saturating_mul(std::mem::size_of::<usize>()));
    // SAFETY: the aligned buffer holds at least the requested size.
    let queried = unsafe { QueryServiceConfigW(service, Some(config), needed, &raw mut needed) };
    if let Err(error) = queried {
        return Err(windows_error("QueryServiceConfigW", &error));
    }
    // SAFETY: Windows filled every pointer inside the live aligned buffer.
    let (service_type, start_type, error_control, binary_path, dependencies_ptr, display_name) = unsafe {
        (
            (*config).dwServiceType.0,
            (*config).dwStartType.0,
            (*config).dwErrorControl.0,
            pointer_text((*config).lpBinaryPathName),
            (*config).lpDependencies,
            pointer_text((*config).lpDisplayName),
        )
    };
    // SAFETY: the dependency pointer lies inside the live buffer.
    let dependencies: Vec<String> = unsafe { multi_strings(dependencies_ptr, start, end) };
    let failure_actions: ServiceFailureActionsSetting = read_failure_actions(service)?;
    let failure_flag: bool = read_failure_flag(service)?;
    return Ok(ServiceConfiguration {
        service_type,
        start_type,
        error_control,
        binary_path,
        dependencies,
        display_name,
        failure_actions,
        failure_actions_on_non_crash_failures: failure_flag,
    });
}

/// What:
///     `read_service_configuration` reads the full installed service settings,
///     or returns nothing when no wfwc service exists.
/// Why:
///     Takeover reads every old setting before changing any of them and keeps it for rollback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readServiceConfiguration(): ServiceConfiguration | null
/// ```
pub(crate) fn read_service_configuration() -> Result<Option<ServiceConfiguration>, String> {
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
        Err(error) => {
            // SAFETY: the manager handle opened above is closed once.
            let _ = unsafe { CloseServiceHandle(manager) };
            return Err(windows_error("OpenServiceW", &error));
        }
    };
    let result: Result<ServiceConfiguration, String> = read_open_service_configuration(service);
    // SAFETY: the service and manager handles opened above are closed once each.
    unsafe {
        let _ = CloseServiceHandle(service);
        let _ = CloseServiceHandle(manager);
    }
    return result.map(Some);
}
