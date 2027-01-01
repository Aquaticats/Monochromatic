//! What:
//!     The start and status wait commands of the service binary.
//! Why:
//!     These commands live in a sibling file under the repository line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function waitForRunning(service: SC_HANDLE, progress: ProgressFn): void
//! export function statusService(): void
//! ```

/// What:
///     `crate::takeover_start_wait` decides when a starting service is still waited for and when the limit passed.
/// Why:
///     The same pure decision is tested on Linux while this file only queries Windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVICE_START_WAIT_LIMIT_SECONDS, ServiceStartState, StartWaitOutcome, startWaitOutcome } from '../takeover_start_wait.ts';
/// ```
use crate::takeover_start_wait::{
    SERVICE_START_WAIT_LIMIT_SECONDS,
    ServiceStartState,
    StartWaitOutcome,
    start_wait_outcome,
};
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
///     `windows::Win32::System::Services::{ CloseServiceHandle, QueryServiceStatus, SC_HANDLE, SC_MANAGER_CONNECT, SERVICE_QUERY_STATUS, SERVICE_RUNNING, SERVICE_START_PENDING, SERVICE_STATUS, SERVICE_STOPPED }` are the SCM calls.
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
    SERVICE_START_PENDING,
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
///     stops or the counted limit passes.
/// Why:
///     A service saying starting after a restart is waited for with a counting line,
///     while a stopped service fails at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitForRunning(service: SC_HANDLE, progress: (what: string, count: number, of: number) => void): void
/// ```
pub(crate) fn wait_for_running(
    service: SC_HANDLE,
    progress: &mut dyn FnMut(&'static str, usize, usize),
) -> Result<(), String> {
    // `std::time::Instant::now()` marks the start of this wait.
    let started = std::time::Instant::now();
    // `last_reported` remembers the last whole second sent to the counting line.
    let mut last_reported: u64 = 0;
    loop {
        let mut status: SERVICE_STATUS = SERVICE_STATUS::default();
        // SAFETY: the status buffer is valid and the service handle is open.
        if let Err(error) = unsafe { QueryServiceStatus(service, &mut status) } {
            return Err(windows_error("QueryServiceStatus", &error));
        }
        // `state` maps the Win32 status value to the four states the wait treats apart.
        let state: ServiceStartState = if status.dwCurrentState == SERVICE_RUNNING {
            ServiceStartState::Running
        } else if status.dwCurrentState == SERVICE_STOPPED {
            ServiceStartState::Stopped
        } else if status.dwCurrentState == SERVICE_START_PENDING {
            ServiceStartState::Starting
        } else {
            ServiceStartState::Other
        };
        // `start_wait_outcome` decides success, immediate failure, waiting or timeout from elapsed seconds.
        match start_wait_outcome(
            state,
            started.elapsed().as_secs(),
            SERVICE_START_WAIT_LIMIT_SECONDS,
        ) {
            StartWaitOutcome::Running => return Ok(()),
            StartWaitOutcome::Stopped => {
                let recorded = crate::win::registry_start_failure::read_start_failure();
                return Err(crate::start_failure::describe_stopped_start(
                    recorded.as_deref(),
                ));
            }
            StartWaitOutcome::TimedOut {
                limit_seconds,
            } => {
                return Err(format!(
                    "the service did not report running within {limit_seconds} seconds"
                ));
            }
            StartWaitOutcome::StillStarting {
                elapsed_seconds,
                limit_seconds,
            } => {
                if elapsed_seconds > last_reported {
                    // `last_reported` keeps this second from being sent twice.
                    last_reported = elapsed_seconds;
                    // `progress` sends the counting line with seconds waited and the limit.
                    progress(
                        "service_start_pending",
                        elapsed_seconds as usize,
                        limit_seconds as usize,
                    );
                }
                std::thread::sleep(Duration::from_millis(200));
            }
        }
    }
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
