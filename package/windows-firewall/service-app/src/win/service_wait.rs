//! What:
//!     The start and status wait commands of the service binary.
//! Why:
//!     These commands live in a sibling file under the repository line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function waitForRunning(service: SC_HANDLE): void
//! export function statusService(): void
//! ```

/// What:
///     `crate::win::service::{ SERVICE_NAME, open_manager, open_service, windows_error }` are the shared service helpers.
/// Why:
///     Both commands address the one service and format SCM failures the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVICE_NAME, openManager, openService, windowsError } from './service';
/// ```
use crate::win::service::{
    SERVICE_NAME,
    open_manager,
    open_service,
    windows_error,
};
/// What:
///     `std::time::Duration` sets the status poll interval.
/// Why:
///     The commands poll the SCM state every short interval.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Poll interval duration.
/// ```
use std::time::Duration;
/// What:
///     `windows::Win32::System::Services::{ CloseServiceHandle, QueryServiceStatus, SC_HANDLE, SC_MANAGER_CONNECT, SERVICE_QUERY_STATUS, SERVICE_RUNNING, SERVICE_STOPPED, SERVICE_STATUS }` are the SCM calls.
/// Why:
///     These commands poll the service state until it settles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 service status calls.
/// ```
use windows::Win32::System::Services::{
    CloseServiceHandle,
    QueryServiceStatus,
    SC_HANDLE,
    SC_MANAGER_CONNECT,
    SERVICE_QUERY_STATUS,
    SERVICE_RUNNING,
    SERVICE_STATUS,
    SERVICE_STOPPED,
};

/// What:
///     `status_service` prints whether the service is running,
///     stopped or starting.
/// Why:
///     A person or test can check the service state with the same binary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function statusService(): void
/// ```
pub(crate) fn status_service() -> Result<(), String> {
    let manager: SC_HANDLE = open_manager(SC_MANAGER_CONNECT)?;
    let service: SC_HANDLE = match open_service(manager, SERVICE_QUERY_STATUS) {
        Ok(service) => service,
        Err(error) => {
            // SAFETY: the manager handle opened above is closed once.
            let _ = unsafe { CloseServiceHandle(manager) };
            return Err(error);
        }
    };
    let mut status: SERVICE_STATUS = SERVICE_STATUS::default();
    // SAFETY: the status buffer is valid and the service handle is open.
    let queried = unsafe { QueryServiceStatus(service, &mut status) };
    // SAFETY: the handles opened above are closed once each.
    unsafe {
        let _ = CloseServiceHandle(service);
        let _ = CloseServiceHandle(manager);
    }
    queried.map_err(|error| return windows_error("QueryServiceStatus", &error))?;
    if status.dwCurrentState == SERVICE_RUNNING {
        println!("service `{SERVICE_NAME}` is running");
    } else if status.dwCurrentState == SERVICE_STOPPED {
        println!("service `{SERVICE_NAME}` is stopped");
    } else {
        println!("service `{SERVICE_NAME}` is changing state");
    }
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
            let recorded = crate::win::registry_start_failure::read_start_failure();
            return Err(crate::start_failure::describe_stopped_start(
                recorded.as_deref(),
            ));
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    return Err("the service did not report running within 20 seconds".to_string());
}

/// What:
///     `runtime_end_message` waits briefly for the runtime result after its ready sender dropped.
/// Why:
///     A runtime that fails before ready must report its own failure reason,
///     not a generic ended message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runtimeEndMessage(doneReceiver: Receiver<Result<void, string>>): string
/// ```
pub(crate) fn runtime_end_message(
    done_receiver: &mut std::sync::mpsc::Receiver<Result<(), String>>
) -> String {
    let ended: &str = "the service runtime ended before it was ready";
    return match done_receiver.try_recv() {
        Ok(Err(message)) => message,
        Ok(Ok(())) => ended.to_string(),
        Err(std::sync::mpsc::TryRecvError::Disconnected) => ended.to_string(),
        Err(std::sync::mpsc::TryRecvError::Empty) => {
            match done_receiver.recv_timeout(Duration::from_secs(1)) {
                Ok(Err(message)) => message,
                _ => ended.to_string(),
            }
        }
    };
}
