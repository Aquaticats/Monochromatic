//! What:
//!     The command line that installs,
//!     starts,
//!     stops,
//!     removes and reports the wfwc service,
//!     and the service-control-manager entry point that runs the runtime as the system account.
//! Why:
//!     One executable manages itself under the service control manager,
//!     restarts on failure,
//!     and refuses to run from a folder ordinary users can write to.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runCommandLine(arguments: string[]): Result
//! export function serviceMain(): void
//! ```

/// What:
///     `std::sync::{ Mutex, mpsc }` share the runtime's stop sender and create event channels.
/// Why:
///     Service stop notifications and console control events arrive on other threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared sender for stop requests.
/// ```
use std::sync::{
    Mutex,
    mpsc,
};
/// What:
///     `std::time::Duration` sets poll intervals and readiness waits.
/// Why:
///     Start and stop wait in short polls for the service state the SCM reports.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // setInterval/setTimeout durations in milliseconds.
/// ```
use std::time::Duration;

/// What:
///     `windows::Win32::Foundation::{ BOOL, ERROR_SUCCESS }` are the Win32 boolean and success value.
/// Why:
///     Console handlers return BOOL and registry checks compare against success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Win32 BOOL and success code.
/// ```
use windows::Win32::Foundation::ERROR_SUCCESS;
/// What:
///     `windows::Win32::System::Console::{ SetConsoleCtrlHandler }` catches Ctrl+C and console closing for `run`.
/// Why:
///     A console run stops cleanly instead of leaving the service loop running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.on('SIGINT', ...)
/// ```
use windows::Win32::System::Console::SetConsoleCtrlHandler;
/// What:
///     `windows::Win32::System::Services::{ ... }` are the raw service control manager calls and constants.
/// Why:
///     The service is built directly on the Windows SCM API with no extra wrapper crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 service control manager calls.
/// ```
use windows::Win32::System::Services::{
    OpenSCManagerW,
    OpenServiceW,
    RegisterServiceCtrlHandlerExW,
    SC_HANDLE,
    SERVICE_ACCEPT_POWEREVENT,
    SERVICE_ACCEPT_PRESHUTDOWN,
    SERVICE_ACCEPT_SHUTDOWN,
    SERVICE_ACCEPT_STOP,
    SERVICE_ACCEPT_TIMECHANGE,
    SERVICE_CONTROL_POWEREVENT,
    SERVICE_CONTROL_PRESHUTDOWN,
    SERVICE_CONTROL_SHUTDOWN,
    SERVICE_CONTROL_STOP,
    SERVICE_CONTROL_TIMECHANGE,
    SERVICE_RUNNING,
    SERVICE_START_PENDING,
    SERVICE_STATUS,
    SERVICE_STATUS_HANDLE,
    SERVICE_STOPPED,
    SERVICE_TABLE_ENTRYW,
    SERVICE_WIN32_OWN_PROCESS,
    SetServiceStatus,
    StartServiceCtrlDispatcherW,
};
/// What:
///     `windows::core::{ HSTRING, PCWSTR, PWSTR }` own and lend UTF-16 strings and pointers.
/// Why:
///     The service name,
///     control registration and dispatcher table use wide strings.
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
///     Installing and console running refuse a user-writable program folder or a non-admin prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkProgramFolderSafe, isElevated } from './acl';
/// ```
use crate::win::acl::is_elevated;
/// What:
///     `crate::win::eventlog::error` reports service failures plainly.
/// Why:
///     The service main logs start and runtime failures to the Windows event log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { error } from './eventlog';
/// ```
use crate::win::eventlog::error;
/// What:
///     `crate::win::runtime::{ RuntimeEvent, run_runtime }` are the service runtime loop and stop event.
/// Why:
///     The SCM handler and console handler both send one stop event to that loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RuntimeEvent, runRuntime } from './runtime';
/// ```
use crate::win::runtime::{
    RuntimeEvent,
    run_runtime,
};

/// What:
///     `SERVICE_NAME` is the name Windows' service control manager stores.
/// Why:
///     The existing wfwc commands and the service management commands find it by this name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_NAME = "wfwc";
/// ```
pub(crate) const SERVICE_NAME: &str = "wfwc";
/// What:
///     `DISPLAY_NAME` is the friendly name shown in Windows Services.
/// Why:
///     A person looking for the service sees a plain description.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DISPLAY_NAME = "wfwc directory firewall";
/// ```
pub(crate) const DISPLAY_NAME: &str = "wfwc directory firewall";
/// What:
///     `DELETE_SERVICE_RIGHT` is the standard DELETE access right used to remove a service.
/// Why:
///     Removing a service opens it with delete access beside stop and query status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DELETE_SERVICE_RIGHT = 0x00010000;
/// ```
pub(crate) const DELETE_SERVICE_RIGHT: u32 = 0x0001_0000;
/// What:
///     `FAILURE_RESTART_DELAY_MILLIS` delays the automatic restart after an unexpected stop.
/// Why:
///     Windows restarts the service after a crash or failed start without a tight loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FAILURE_RESTART_DELAY_MILLIS = 5000;
/// ```
pub(crate) const FAILURE_RESTART_DELAY_MILLIS: u32 = 5000;

/// What:
///     `STOP_SENDER` holds the runtime event sender while the service or console runs.
/// Why:
///     The service control handler runs on another thread and sends one stop event through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let stopSender: Sender | null = null;
/// ```
static STOP_SENDER: Mutex<Option<mpsc::Sender<RuntimeEvent>>> = Mutex::new(None);

/// What:
///     `crate::win::service_commands::{ install_service, remove_service, start_service, stop_service }`
///     are the administrator command actions.
/// Why:
///     The command line calls these actions through this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { installService } from './service_commands';
/// ```
use crate::win::service_commands::{
    install_service,
    remove_service,
    start_service,
    stop_service,
};
/// What:
///     `crate::win::service_commands::{ install_service, start_service, stop_service, remove_service, status_service }`
///     are the administrator command actions invoked from the command line.
/// Why:
///     The SCM commands live in a sibling file under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { installService, startService, stopService, removeService, statusService } from './service_commands';
/// ```
use crate::win::service_wait::status_service;

/// What:
///     `send_stop_event` sends the runtime its one stop event when a sender is installed.
/// Why:
///     Both service controls and console control events stop the same runtime loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sendStopEvent(): void
/// ```
fn send_stop_event() {
    if let Ok(guard) = STOP_SENDER.lock()
        && let Some(sender) = guard.as_ref()
    {
        let _ = sender.send(RuntimeEvent::Stop);
    }
}

/// What:
///     `send_wake_event` asks the runtime to check timers and answer expiries at once.
/// Why:
///     A power resume or clock change must not leave an ended answer until the next long wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sendWakeEvent(): void
/// ```
fn send_wake_event() {
    if let Ok(guard) = STOP_SENDER.lock()
        && let Some(sender) = guard.as_ref()
    {
        let _ = sender.send(RuntimeEvent::Wake);
    }
}

/// What:
///     `windows_error` formats one Windows API failure as a plain sentence.
/// Why:
///     Command failures name the call and Windows' own message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowsError(operation: string, error: unknown): string
/// ```
pub(crate) fn windows_error(
    operation: &str,
    error: &windows::core::Error,
) -> String {
    return format!("{operation} failed: {error}");
}

/// What:
///     `quoted_binary_path` returns the current executable path in the quoted form the SCM stores.
/// Why:
///     A path with spaces must be quoted so Windows starts the right executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function quotedBinaryPath(): string { return `"${process.execPath}"`; }
/// ```
pub(crate) fn quoted_binary_path() -> Result<String, String> {
    let exe: std::path::PathBuf = std::env::current_exe()
        .map_err(|error| return format!("cannot find the program path: {error}"))?;
    let text: String = exe.to_string_lossy().into_owned();
    return Ok(format!("\"{text}\""));
}

/// What:
///     `run_command_line` parses the command word and runs the matching service action.
/// Why:
///     One binary installs,
///     starts,
///     stops,
///     removes,
///     reports and runs the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCommandLine(arguments: string[]): Result
/// ```
pub fn run_command_line(arguments: &[String]) -> Result<(), Box<dyn std::error::Error>> {
    let action: &str = arguments
        .get(1)
        .map(|word| return word.as_str())
        .unwrap_or("");
    let result: Result<(), String> = match action {
        "" => run_as_service(),
        "install" => install_service(),
        "start" => start_service(),
        "stop" => stop_service(),
        "remove" => remove_service(),
        "status" => status_service(),
        "takeover-plan" => crate::win::takeover_command::takeover_plan_command(arguments),
        "takeover" => crate::win::takeover_command::takeover_apply_command(arguments),
        "takeover-rollback" => crate::win::takeover_command::takeover_rollback_command(arguments),
        "run" | "--console" => run_console(),
        other => Err(format!(
            "unknown command {other:?}; use install, start, stop, remove, status, takeover-plan, takeover, takeover-rollback, or run"
        )),
    };
    return result.map_err(|message| -> Box<dyn std::error::Error> { return message.into() });
}

/// What:
///     `open_manager` opens the local service control manager with the requested access.
/// Why:
///     Every service command starts from one manager handle whose error is reported plainly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openManager(access: number): SC_HANDLE
/// ```
pub(crate) fn open_manager(access: u32) -> Result<SC_HANDLE, String> {
    // SAFETY: null machine and database names mean the local SCM.
    return unsafe { OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), access) }
        .map_err(|error| return windows_error("OpenSCManagerW", &error));
}

/// What:
///     `open_service` opens the wfwc service with the requested access.
/// Why:
///     Start,
///     stop,
///     remove and status all address the one service by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openService(manager: SC_HANDLE, access: number): SC_HANDLE
/// ```
pub(crate) fn open_service(
    manager: SC_HANDLE,
    access: u32,
) -> Result<SC_HANDLE, String> {
    let name: HSTRING = HSTRING::from(SERVICE_NAME);
    // SAFETY: the manager handle is valid and the name outlives the call.
    return unsafe { OpenServiceW(manager, PCWSTR(name.as_ptr()), access) }
        .map_err(|error| return windows_error("OpenServiceW", &error));
}

/// What:
///     `run_as_service` calls the SCM dispatcher with the wfwc service main entry.
/// Why:
///     Windows starts this process with no arguments when the service starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runAsService(): void
/// ```
fn run_as_service() -> Result<(), String> {
    let mut name: Vec<u16> = SERVICE_NAME
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let table: [SERVICE_TABLE_ENTRYW; 2] = [
        SERVICE_TABLE_ENTRYW {
            lpServiceName: PWSTR(name.as_mut_ptr()),
            lpServiceProc: Some(service_main_entry),
        },
        SERVICE_TABLE_ENTRYW::default(),
    ];
    // SAFETY: the table has its null terminator and name buffer lives through the call.
    return unsafe { StartServiceCtrlDispatcherW(table.as_ptr()) }
        .map_err(|error| return windows_error("StartServiceCtrlDispatcherW", &error));
}

/// What:
///     `service_main_entry` is the C callback the SCM dispatcher calls to run the service.
/// Why:
///     The dispatcher needs a plain `extern "system"` function pointer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // SCM callback entry.
/// ```
unsafe extern "system" fn service_main_entry(
    _argc: u32,
    _argv: *mut PWSTR,
) {
    service_main();
}

/// What:
///     `report_status` sends one service status to the SCM.
/// Why:
///     The SCM needs start pending,
///     running and stopped states with a wait hint.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportStatus(handle: SERVICE_STATUS_HANDLE, state: number, exitCode: number, checkpoint: number): void
/// ```
fn report_status(
    handle: SERVICE_STATUS_HANDLE,
    state: windows::Win32::System::Services::SERVICE_STATUS_CURRENT_STATE,
    exit_code: u32,
    checkpoint: u32,
) {
    let controls: u32 = if state == SERVICE_RUNNING {
        SERVICE_ACCEPT_STOP
            | SERVICE_ACCEPT_SHUTDOWN
            | SERVICE_ACCEPT_PRESHUTDOWN
            | SERVICE_ACCEPT_POWEREVENT
            | SERVICE_ACCEPT_TIMECHANGE
    } else {
        0
    };
    let status: SERVICE_STATUS = SERVICE_STATUS {
        dwServiceType: SERVICE_WIN32_OWN_PROCESS,
        dwCurrentState: state,
        dwControlsAccepted: controls,
        dwWin32ExitCode: exit_code,
        dwServiceSpecificExitCode: 0,
        dwCheckPoint: checkpoint,
        dwWaitHint: 30_000,
    };
    // SAFETY: the status handle is valid and the status value outlives the call.
    let _ = unsafe { SetServiceStatus(handle, &raw const status) };
}

/// What:
///     `service_control_handler` handles stop,
///     shutdown and preshutdown controls.
/// Why:
///     Each of those ends the runtime loop cleanly through one stop event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Service control callback.
/// ```
unsafe extern "system" fn service_control_handler(
    control: u32,
    _event_type: u32,
    _event_data: *mut std::ffi::c_void,
    _context: *mut std::ffi::c_void,
) -> u32 {
    if control == SERVICE_CONTROL_STOP
        || control == SERVICE_CONTROL_SHUTDOWN
        || control == SERVICE_CONTROL_PRESHUTDOWN
    {
        send_stop_event();
    }
    if control == SERVICE_CONTROL_POWEREVENT || control == SERVICE_CONTROL_TIMECHANGE {
        send_wake_event();
    }
    return ERROR_SUCCESS.0;
}

/// What:
///     `service_main` registers the control handler,
///     runs the runtime and reports service states.
/// Why:
///     The SCM sees start pending,
///     running and stopped,
///     and restarts after a failed start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serviceMain(): void
/// ```
fn service_main() {
    let name: HSTRING = HSTRING::from(SERVICE_NAME);
    // SAFETY: the name outlives the call and the handler function has the SCM callback shape.
    let status_handle = match unsafe {
        RegisterServiceCtrlHandlerExW(PCWSTR(name.as_ptr()), Some(service_control_handler), None)
    } {
        Ok(handle) if !handle.is_invalid() => handle,
        _ => {
            error("the service could not register its control handler");
            crate::win::registry_start_failure::record_start_failure(
                "the service could not register its control handler",
            );
            return;
        }
    };
    report_status(status_handle, SERVICE_START_PENDING, ERROR_SUCCESS.0, 1);
    let (event_sender, event_receiver) = mpsc::channel::<RuntimeEvent>();
    if let Ok(mut guard) = STOP_SENDER.lock() {
        *guard = Some(event_sender.clone());
    }
    let (ready_sender, ready_receiver) = mpsc::channel::<()>();
    let (done_sender, mut done_receiver) = mpsc::channel::<Result<(), String>>();
    let _thread = std::thread::spawn(move || {
        let result: Result<(), String> =
            run_runtime(event_sender, event_receiver, Some(ready_sender));
        let _ = done_sender.send(result);
    });
    let mut checkpoint: u32 = 1;
    loop {
        match ready_receiver.recv_timeout(Duration::from_secs(1)) {
            Ok(()) => break,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                checkpoint = checkpoint.saturating_add(1);
                report_status(
                    status_handle,
                    SERVICE_START_PENDING,
                    ERROR_SUCCESS.0,
                    checkpoint,
                );
                if let Ok(result) = done_receiver.try_recv() {
                    match result {
                        Err(message) => {
                            error(&message);
                            crate::win::registry_start_failure::record_start_failure(&message);
                        }
                        Ok(()) => {
                            error("the service runtime ended before it was ready");
                            crate::win::registry_start_failure::record_start_failure(
                                "the service runtime ended before it was ready",
                            );
                        }
                    }
                    report_failed_start(status_handle);
                    return;
                }
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                let message: String =
                    crate::win::service_wait::runtime_end_message(&mut done_receiver);
                error(&message);
                crate::win::registry_start_failure::record_start_failure(&message);
                report_failed_start(status_handle);
                return;
            }
        }
    }
    crate::win::registry_start_failure::clear_start_failure();
    report_status(status_handle, SERVICE_RUNNING, ERROR_SUCCESS.0, 0);
    let result: Result<(), String> = done_receiver
        .recv()
        .unwrap_or_else(|_| return Err("the service runtime ended unexpectedly".to_string()));
    if let Err(message) = result {
        error(&message);
        crate::win::registry_start_failure::record_start_failure(&message);
        report_failed_start(status_handle);
    } else {
        report_status(status_handle, SERVICE_STOPPED, ERROR_SUCCESS.0, 0);
    }
}

/// What:
///     `report_failed_start` tells the SCM the service stopped on a specific failure.
/// Why:
///     The exit code says a specific failure happened while the data folder keeps its reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportFailedStart(handle: SERVICE_STATUS_HANDLE): void
/// ```
fn report_failed_start(handle: SERVICE_STATUS_HANDLE) {
    let status: SERVICE_STATUS = SERVICE_STATUS {
        dwServiceType: SERVICE_WIN32_OWN_PROCESS,
        dwCurrentState: SERVICE_STOPPED,
        dwControlsAccepted: 0,
        dwWin32ExitCode: windows::Win32::Foundation::ERROR_SERVICE_SPECIFIC_ERROR.0,
        dwServiceSpecificExitCode: 1,
        dwCheckPoint: 0,
        dwWaitHint: 0,
    };
    // SAFETY: the status handle is valid and the status value outlives the call.
    let _ = unsafe { SetServiceStatus(handle, &raw const status) };
}

/// What:
///     `console_control_handler` forwards Ctrl+C and console close events to the runtime stop event.
/// Why:
///     A console run ends cleanly like a service stop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Console control callback.
/// ```
unsafe extern "system" fn console_control_handler(ctrl_type: u32) -> windows::core::BOOL {
    if ctrl_type == 0 || ctrl_type == 1 || ctrl_type == 2 || ctrl_type == 5 {
        send_stop_event();
        return windows::core::BOOL(1);
    }
    return windows::core::BOOL(0);
}

/// What:
///     `run_console` runs the runtime in this administrator console until Ctrl+C.
/// Why:
///     It shows errors directly and lets Windows VM tests watch the same service behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runConsole(): void
/// ```
fn run_console() -> Result<(), String> {
    if !is_elevated() {
        return Err(
            "running the service in a console needs an administrator command prompt".to_string(),
        );
    }
    let (event_sender, event_receiver) = mpsc::channel::<RuntimeEvent>();
    if let Ok(mut guard) = STOP_SENDER.lock() {
        *guard = Some(event_sender.clone());
    }
    // SAFETY: the handler function has the console callback shape and is removed below.
    let _ = unsafe { SetConsoleCtrlHandler(Some(console_control_handler), true) };
    let result: Result<(), String> = run_runtime(event_sender, event_receiver, None);
    // SAFETY: removing the handler registered above is harmless when it is already gone.
    let _ = unsafe { SetConsoleCtrlHandler(Some(console_control_handler), false) };
    if let Ok(mut guard) = STOP_SENDER.lock() {
        *guard = None;
    }
    return result;
}
