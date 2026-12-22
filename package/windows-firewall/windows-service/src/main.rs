//! The wfwc Windows Service.
//!
//! Two ways to run:
//!
//! * under the SCM,
//!   which is how it is installed (`wfwc service install`);
//! * with `--console`,
//!   which runs the same supervisor loop in a terminal with
//!   logging to stdout.
//!   Debugging a service purely through a log file is
//!   needlessly painful,
//!   and this costs one branch.

mod eventlog;
mod logging;
mod pipe;
mod runtime;
mod watcher;

use std::ffi::OsString;
use std::sync::Mutex;
use std::sync::mpsc::{
    Sender,
    channel,
};
use std::time::Duration;

use tracing::{
    error,
    info,
};
use windows_service::service::{
    ServiceControl,
    ServiceControlAccept,
    ServiceExitCode,
    ServiceState,
    ServiceStatus,
    ServiceType,
};
use windows_service::service_control_handler::{
    self,
    ServiceControlHandlerResult,
};
use windows_service::{
    define_windows_service,
    service_dispatcher,
};

use runtime::Wake;

/// Must match the name used by `wfwc service install`.
pub const SERVICE_NAME: &str = "wfwc";

/// Services that run in their own process report `OWN_PROCESS`.
/// Reporting the wrong type makes the SCM's accounting wrong in ways that surface much later.
const SERVICE_TYPE: ServiceType = ServiceType::OWN_PROCESS;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::args().any(|a| return a == "--console") {
        let _guard = logging::init(true);
        info!("running in console mode (not under the SCM); Ctrl+C to stop");

        let (tx, rx) = channel();
        install_ctrlc(tx.clone());
        // The sender is passed through so the runtime can hand clones to the
        // filesystem watcher it creates and re-creates as the watch list changes.
        runtime::run(rx, tx, || info!("ready"));
        return Ok(());
    }

    // Hands this thread to the SCM, which calls `service_main` on a thread of its
    // choosing. Returns only once the service has stopped.
    service_dispatcher::start(SERVICE_NAME, ffi_service_main)?;
    return Ok(());
}

// Generates the `extern "system"` entry point the SCM expects and forwards to
// `service_main`. Written as a macro because the signature is fixed by the OS.
define_windows_service!(ffi_service_main, service_main);

fn service_main(_args: Vec<OsString>) {
    let _guard = logging::init(false);

    if let Err(e) = run_service() {
        // The SCM gives no channel for a message, only a code, so the log file is
        // the only place this can be explained.
        error!("service failed: {e}");
    }
}

fn run_service() -> windows_service::Result<()> {
    let (tx, rx) = channel();
    let handler_tx: Sender<Wake> = tx.clone();

    // The control handler runs on an SCM thread, NOT the worker thread. It must
    // return promptly and must not touch COM — all it does is signal.
    let status_handle = service_control_handler::register(SERVICE_NAME, move |control| {
        match control {
            // Required of every service, even as a no-op. Omitting it makes the
            // SCM consider the service unresponsive.
            ServiceControl::Interrogate => return ServiceControlHandlerResult::NoError,

            // Preshutdown as well as Shutdown: preshutdown grants a longer
            // window during OS shutdown, which matters because a sweep in
            // progress may be midway through applying a plan.
            ServiceControl::Stop | ServiceControl::Shutdown | ServiceControl::Preshutdown => {
                let _ = handler_tx.send(Wake::Stop);
                return ServiceControlHandlerResult::NoError;
            }

            _ => return ServiceControlHandlerResult::NotImplemented,
        }
    })?;

    // StartPending with a checkpoint, because the first sweep happens before we
    // report Running and can take a while on a large watch set — the SCM's
    // default timeout would otherwise kill a service that is working correctly.
    let mut checkpoint = 0;
    let report_pending = |step: &mut u32| -> windows_service::Result<()> {
        *step += 1;
        return status_handle.set_service_status(ServiceStatus {
            service_type: SERVICE_TYPE,
            current_state: ServiceState::StartPending,
            controls_accepted: ServiceControlAccept::empty(),
            exit_code: ServiceExitCode::Win32(0),
            checkpoint: *step,
            wait_hint: Duration::from_secs(30),
            process_id: None,
        });
    };
    report_pending(&mut checkpoint)?;

    let running = ServiceStatus {
        service_type: SERVICE_TYPE,
        current_state: ServiceState::Running,
        controls_accepted: ServiceControlAccept::STOP
            | ServiceControlAccept::SHUTDOWN
            | ServiceControlAccept::PRESHUTDOWN,
        exit_code: ServiceExitCode::Win32(0),
        // The SCM requires checkpoint and wait_hint to be zero in a non-pending
        // state; a stale value here makes the service look permanently starting.
        checkpoint: 0,
        wait_hint: Duration::default(),
        process_id: None,
    };

    let ready_handle = status_handle;
    runtime::run(rx, tx, move || {
        let _ = ready_handle.set_service_status(running.clone());
    });

    status_handle.set_service_status(ServiceStatus {
        service_type: SERVICE_TYPE,
        current_state: ServiceState::Stopped,
        controls_accepted: ServiceControlAccept::empty(),
        exit_code: ServiceExitCode::Win32(0),
        checkpoint: 0,
        wait_hint: Duration::default(),
        process_id: None,
    })?;

    return Ok(());
}

/// Where the console handler sends its stop signal.
///
/// A `static` rather than a captured closure because the OS calls the handler
/// through a bare `extern "system"` function pointer,
/// which can carry no
/// context.
/// `Sender` is `Send` but not `Sync`,
/// so the `Mutex` is what makes it
/// legal to reach from the handler thread — not defensive locking.
static STOP_TX: Mutex<Option<Sender<Wake>>> = Mutex::new(None);

/// Route Ctrl+C in `--console` mode to the same stop path the SCM uses,
/// so console mode exercises the real shutdown sequence rather than a shortcut.
fn install_ctrlc(tx: Sender<Wake>) {
    if let Ok(mut slot) = STOP_TX.lock() {
        *slot = Some(tx);
    }
    // SAFETY: `console_handler` is a valid function pointer of the required
    // signature with 'static lifetime. TRUE adds it to the handler list.
    unsafe {
        SetConsoleCtrlHandler(Some(console_handler), 1);
    }
}

unsafe extern "system" fn console_handler(_ctrl_type: u32) -> i32 {
    if let Ok(slot) = STOP_TX.lock()
        && let Some(tx) = slot.as_ref()
    {
        let _ = tx.send(Wake::Stop);
    }
    // TRUE: handled, so the default "terminate the process now" behaviour is
    // suppressed and the loop gets to shut down cleanly.
    return 1;
}

// `SetConsoleCtrlHandler`, declared directly rather than pulling `windows-sys`
// into this binary for one call. Note the second parameter: TRUE adds the
// handler, FALSE removes it — a one-argument declaration would corrupt the stack.
unsafe extern "system" {
    fn SetConsoleCtrlHandler(
        handler: Option<unsafe extern "system" fn(u32) -> i32>,
        add: i32,
    ) -> i32;
}
