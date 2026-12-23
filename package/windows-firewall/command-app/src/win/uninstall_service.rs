//! What:
//!     Stopping and deleting the wfwc service and deleting its event log source key.
//! Why:
//!     The service must be gone before its rules are deleted so it can never put them back,
//!     and removal works even when half of it is already missing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function stopAndDeleteService(): Result<void, string>
//! export function removeEventSource(): Result<void, string>
//! export function serviceExists(): boolean
//! ```

/// What:
///     `std::time::Duration` sets the short wait between service status checks.
/// Why:
///     Removal waits for the service to stop before deleting it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Durations are milliseconds from Date.now() or setTimeout.
/// ```
use std::time::Duration;

/// What:
///     `windows::Win32::Foundation::{ ERROR_SERVICE_DOES_NOT_EXIST, ERROR_SERVICE_MARKED_FOR_DELETE, ERROR_SUCCESS }`
///     name the service results that count as already gone.
/// Why:
///     Running removal again after a kill must finish without failing on what is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 service error constants.
/// ```
use windows::Win32::Foundation::{
    ERROR_SERVICE_DOES_NOT_EXIST,
    ERROR_SERVICE_MARKED_FOR_DELETE,
    ERROR_SUCCESS,
};
/// What:
///     `windows::Win32::System::Registry::{ HKEY_LOCAL_MACHINE, RegDeleteTreeW }` delete the event source key.
/// Why:
///     The event source registry key setup registered must go with the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 registry calls.
/// ```
use windows::Win32::System::Registry::{
    HKEY_LOCAL_MACHINE,
    RegDeleteTreeW,
};
/// What:
///     `windows::Win32::System::Services::{ CloseServiceHandle, ControlService, DeleteService, OpenSCManagerW,
///     OpenServiceW, SC_HANDLE, SC_MANAGER_CONNECT, SERVICE_CONTROL_STOP, SERVICE_QUERY_STATUS,
///     SERVICE_STATUS, SERVICE_STOP, SERVICE_STOPPED }` stop and delete the service through the SCM.
/// Why:
///     Stopping first and deleting the service entry before touching rules is the crash-safe order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 service control manager calls.
/// ```
use windows::Win32::System::Services::{
    CloseServiceHandle,
    ControlService,
    DeleteService,
    OpenSCManagerW,
    OpenServiceW,
    SC_HANDLE,
    SC_MANAGER_CONNECT,
    SERVICE_CONTROL_STOP,
    SERVICE_QUERY_STATUS,
    SERVICE_STATUS,
    SERVICE_STOP,
    SERVICE_STOPPED,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR }` own and lend UTF-16 strings for the SCM and registry calls.
/// Why:
///     Service and key names cross into Windows as wide strings.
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
///     `SERVICE_NAME` is the service control manager name of the wfwc service.
/// Why:
///     Removal addresses the same service setup installed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_NAME = 'wfwc';
/// ```
const SERVICE_NAME: &str = "wfwc";
/// What:
///     `EVENT_SOURCE_KEY` is the event log source key setup registered.
/// Why:
///     Removal deletes exactly that key.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EVENT_SOURCE_KEY = 'SYSTEM\\CurrentControlSet\\Services\\EventLog\\Application\\wfwc';
/// ```
const EVENT_SOURCE_KEY: &str = r"SYSTEM\CurrentControlSet\Services\EventLog\Application\wfwc";
/// What:
///     `SERVICE_REGISTRY_KEY` is the service's own key under Services.
/// Why:
///     After DeleteService the key can linger until handles close;
///     removal deletes it too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_REGISTRY_KEY = 'SYSTEM\\CurrentControlSet\\Services\\wfwc';
/// ```
const SERVICE_REGISTRY_KEY: &str = r"SYSTEM\CurrentControlSet\Services\wfwc";
/// What:
///     `DELETE_SERVICE_RIGHT` is the DELETE access right the SCM expects for DeleteService.
/// Why:
///     Opening the service for delete needs this bit beside stop and query.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DELETE_SERVICE_RIGHT = 0x00010000;
/// ```
const DELETE_SERVICE_RIGHT: u32 = 0x0001_0000;
/// What:
///     `STOP_WAIT_STEPS` and `STOP_WAIT_MILLIS` bound how long removal waits for the service to stop.
/// Why:
///     A stuck stop reports failure so the next run can retry rather than deleting files under a live service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STOP_WAIT_STEPS = 100;
/// const STOP_WAIT_MILLIS = 200;
/// ```
const STOP_WAIT_STEPS: usize = 100;
/// What:
///     `STOP_WAIT_MILLIS` is the wait between status checks while stopping the service.
/// Why:
///     Short waits notice a stopped service quickly without busy spinning.
const STOP_WAIT_MILLIS: u64 = 200;

/// What:
///     `has_service` says whether the wfwc service entry exists.
/// Why:
///     The inventory says whether anything remains to remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasService(): boolean
/// ```
pub fn has_service() -> bool {
    // SAFETY: A null machine name means the local service control manager.
    let Ok(manager) =
        (unsafe { OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT) })
    else {
        return false;
    };
    let name: HSTRING = HSTRING::from(SERVICE_NAME);
    // SAFETY: the manager handle is valid and the name outlives the call.
    let opened = unsafe { OpenServiceW(manager, PCWSTR(name.as_ptr()), SERVICE_QUERY_STATUS) };
    let present: bool = opened.is_ok();
    if let Ok(service) = opened {
        // SAFETY: the service handle opened above is closed once.
        unsafe {
            let _ = CloseServiceHandle(service);
        }
    }
    // SAFETY: the manager handle opened above is closed once.
    unsafe {
        let _ = CloseServiceHandle(manager);
    }
    return present;
}

/// What:
///     `stop_and_delete_service` stops the service,
///     waits until it is stopped and deletes it.
/// Why:
///     The service must not run or restart on boot while removal deletes its rules and files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopAndDeleteService(): Result<void, string>
/// ```
pub fn stop_and_delete_service() -> Result<(), String> {
    // SAFETY: A null machine name means the local service control manager.
    let manager: SC_HANDLE =
        match unsafe { OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT) } {
            Ok(value) => value,
            Err(error) => return Err(format!("cannot open the service manager: {error}")),
        };
    let name: HSTRING = HSTRING::from(SERVICE_NAME);
    // SAFETY: the manager handle is valid and the name outlives the call.
    let opened = unsafe {
        OpenServiceW(
            manager,
            PCWSTR(name.as_ptr()),
            SERVICE_STOP | SERVICE_QUERY_STATUS | DELETE_SERVICE_RIGHT,
        )
    };
    let service: SC_HANDLE = match opened {
        Ok(value) => value,
        Err(error)
            if error.code().0 == (ERROR_SERVICE_DOES_NOT_EXIST.0 as i32)
                || error.code().0 == (ERROR_SERVICE_MARKED_FOR_DELETE.0 as i32) =>
        {
            // SAFETY: the manager handle opened above is closed once.
            unsafe {
                let _ = CloseServiceHandle(manager);
            }
            return Ok(());
        }
        Err(error) => {
            // SAFETY: the manager handle opened above is closed once.
            unsafe {
                let _ = CloseServiceHandle(manager);
            }
            return Err(format!("cannot open the wfwc service: {error}"));
        }
    };
    let mut status: SERVICE_STATUS = SERVICE_STATUS::default();
    // SAFETY: the status buffer is valid and the service handle is open.
    let _ = unsafe { ControlService(service, SERVICE_CONTROL_STOP, &mut status) };
    let mut stopped: bool = false;
    for _ in 0..STOP_WAIT_STEPS {
        let mut current: SERVICE_STATUS = SERVICE_STATUS::default();
        // SAFETY: the status buffer is valid and the service handle is open.
        if unsafe { windows::Win32::System::Services::QueryServiceStatus(service, &mut current) }
            .is_err()
        {
            stopped = true;
            break;
        }
        if current.dwCurrentState == SERVICE_STOPPED {
            stopped = true;
            break;
        }
        std::thread::sleep(Duration::from_millis(STOP_WAIT_MILLIS));
    }
    if !stopped {
        // SAFETY: handles opened above are closed once each.
        unsafe {
            let _ = CloseServiceHandle(service);
            let _ = CloseServiceHandle(manager);
        }
        return Err(
            "the background service did not stop within 20 seconds. Run wfwc uninstall again; if it still fails, restart the PC."
                .to_string(),
        );
    }
    // SAFETY: the service handle is open with delete access.
    let deleted = unsafe { DeleteService(service) };
    // SAFETY: handles opened above are closed once each.
    unsafe {
        let _ = CloseServiceHandle(service);
        let _ = CloseServiceHandle(manager);
    }
    if let Err(error) = deleted
        && error.code().0 != (ERROR_SERVICE_DOES_NOT_EXIST.0 as i32)
        && error.code().0 != (ERROR_SERVICE_MARKED_FOR_DELETE.0 as i32)
    {
        return Err(format!("cannot delete the wfwc service: {error}"));
    }
    // Give the SCM a moment to release the key before deleting what is left of it.
    std::thread::sleep(Duration::from_millis(STOP_WAIT_MILLIS));
    delete_registry_tree(SERVICE_REGISTRY_KEY, "the wfwc service registry key")?;
    return Ok(());
}

/// What:
///     `delete_registry_tree` deletes one registry key and treats absent as done.
/// Why:
///     Event source,
///     service key and uninstall key are all removed with the same tolerant rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deleteRegistryTree(path: string, label: string): Result<void, string>
/// ```
pub(crate) fn delete_registry_tree(
    path: &str,
    label: &str,
) -> Result<(), String> {
    let wide: HSTRING = HSTRING::from(path);
    // SAFETY: the path outlives the call and failures report nothing deleted.
    let status = unsafe { RegDeleteTreeW(HKEY_LOCAL_MACHINE, PCWSTR(wide.as_ptr())) };
    if status == ERROR_SUCCESS
        || status == windows::Win32::Foundation::ERROR_FILE_NOT_FOUND
        || status == windows::Win32::Foundation::ERROR_PATH_NOT_FOUND
    {
        return Ok(());
    }
    return Err(format!("cannot delete {label}"));
}

/// What:
///     `remove_event_source` deletes the event log source key setup registered.
/// Why:
///     No source registration stays behind after the service is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeEventSource(): Result<void, string>
/// ```
pub fn remove_event_source() -> Result<(), String> {
    return delete_registry_tree(EVENT_SOURCE_KEY, "the wfwc event log source");
}

/// What:
///     `event_source_exists` says whether the event log source key is still there.
/// Why:
///     The inventory needs to know whether any setup item remains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function eventSourceExists(): boolean
/// ```
pub fn event_source_exists() -> bool {
    let wide: HSTRING = HSTRING::from(EVENT_SOURCE_KEY);
    let mut key: windows::Win32::System::Registry::HKEY =
        windows::Win32::System::Registry::HKEY::default();
    // SAFETY: the path outlives the call and the key is closed when opened.
    let opened = unsafe {
        windows::Win32::System::Registry::RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            PCWSTR(wide.as_ptr()),
            None,
            windows::Win32::System::Registry::KEY_READ,
            &mut key,
        )
    };
    if opened == ERROR_SUCCESS {
        // SAFETY: the key opened above is closed once.
        unsafe {
            let _ = windows::Win32::System::Registry::RegCloseKey(key);
        }
        return true;
    }
    return false;
}
