//! What:
//!     Starting the runtime:
//!     permission checks,
//!     state load,
//!     pipes and the refusal watch.
//! Why:
//!     Startup lives in a sibling file under the repository line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runRuntime(eventSender: Sender, eventReceiver: Receiver, ready: Sender | null): void
//! ```

/// What:
///     `std::sync::mpsc::{ Receiver, Sender }` are the runtime event queue ends.
/// Why:
///     Startup takes the event receiver and passes senders to pipes and the watcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Channel receiver and sender for runtime events.
/// ```
use std::sync::mpsc::{
    Receiver,
    Sender,
};
/// What:
///     `std::time::Duration` waits between startup retries and refusal watch polls.
/// Why:
///     Early Windows services get time to come up.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // setTimeout durations in milliseconds.
/// ```
use std::time::Duration;

/// What:
///     `crate::core::ServiceCore` and `crate::data::ServiceData` are the loaded decision state.
/// Why:
///     Startup builds the core from the loaded state file.
///
/// What:
///     `crate::core::ServiceCore` is the decision state startup builds.
/// Why:
///     Startup wraps the loaded state in a core.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceCore } from '../core';
/// ```
use crate::core::ServiceCore;
/// What:
///     `crate::data::ServiceData` is the persisted state loaded at startup.
/// Why:
///     Startup loads the versioned state record or starts empty.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceData } from '../data';
/// ```
use crate::data::ServiceData;
/// What:
///     `crate::state_store::read_service_state` loads the one versioned state file.
/// Why:
///     Startup reads the state file when it exists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readServiceState } from '../state_store';
/// ```
use crate::state_store::read_service_state;
/// What:
///     `crate::win::{ acl, eventlog, pipe, runtime, runtime_files }` are the startup pieces.
/// Why:
///     Startup checks permissions,
///     loads state and starts the servers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { acl, eventlog, pipe } from '.';
/// ```
use crate::win::{
    acl,
    eventlog,
    pipe,
    runtime::{
        Runtime,
        RuntimeEvent,
    },
    runtime_files,
};
/// What:
///     `wfwc_windows_access::{ boot_id, now_unix_seconds, refused_connections_recorded }`
///     read the Windows start number,
///     clock and recording state.
/// Why:
///     Startup seeds the core with these values and retries until the services answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { bootId, nowUnixSeconds, refusedConnectionsRecorded } from 'wfwc-windows-access';
/// ```
use wfwc_windows_access::{
    RefusedConnectionWatch,
    boot_id,
    now_unix_seconds,
    refused_connections_recorded,
};

/// What:
///     `run_runtime` checks the data folder and program folder,
///     loads state,
///     reconciles and runs the loop.
/// Why:
///     Every service start or console run goes through the same checks and event loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runRuntime(eventSender: Sender, eventReceiver: Receiver, ready: Sender | null): void
/// ```
pub fn run_runtime(
    event_sender: Sender<RuntimeEvent>,
    event_receiver: Receiver<RuntimeEvent>,
    ready: Option<Sender<()>>,
) -> Result<(), String> {
    acl::ensure_data_folder()?;
    acl::check_data_folder()?;
    let exe: std::path::PathBuf = std::env::current_exe()
        .map_err(|error| return format!("cannot find the program path: {error}"))?;
    acl::check_program_folder_safe(exe.as_path())?;
    let state_path: std::path::PathBuf = acl::state_file_path();
    acl::check_state_file(state_path.as_path())?;
    let data: ServiceData = if state_path.exists() {
        read_service_state(state_path.as_path())
            .map_err(|error| return format!("cannot read {}: {error}", state_path.display()))?
    } else {
        ServiceData::new()
    };
    let _now: i64 = retry_start_value("read the clock", || return now_unix_seconds())?;
    let current_boot: u32 = retry_start_value("read the Windows BootId", || return boot_id())?;
    let recording: bool = retry_start_value("read the recording state", || {
        return refused_connections_recorded();
    })?;
    let mut core: ServiceCore = ServiceCore::new(data);
    core.takeover_kept = crate::win::takeover_report_reader::load_takeover_kept();
    core.set_recording(recording);
    let day: String = runtime_files::now_local_day();
    core.reset_day_if_needed(&day);
    let mut runtime: Runtime = Runtime {
        core,
        state_path,
        sender: event_sender.clone(),
        boot_id: current_boot,
        watcher: None,
        last_reconcile_unix: 0,
        last_save_unix: 0,
        dirty: true,
        scan_in_progress: false,
        refusal_seed: crate::startup_seed_state::SeedState::NotYet,
        refusal_watch_started_unix: now_unix_seconds().unwrap_or(0),
        troubles: crate::trouble::Troubles::default(),
        active_popup: None,
        permission_launcher: None,
        pending_popup_start: None,
        pending_popup_answer: None,
        checked_unknown_origins: Vec::new(),
    };
    runtime.ensure_watcher();
    pipe::start_pipe_server(
        wfwc_service_messages::READ_PIPE_NAME,
        false,
        event_sender.clone(),
    );
    pipe::start_pipe_server(
        wfwc_service_messages::CHANGE_PIPE_NAME,
        true,
        event_sender.clone(),
    );
    start_refusal_reader(event_sender);
    if let Some(sender) = ready {
        let _ = sender.send(());
    }
    runtime.run_loop(event_receiver);
    return Ok(());
}
/// What:
///     `retry_start_value` retries a Windows value early in a Windows start before giving up.
/// Why:
///     The firewall service and event log may not be ready at the first moment of a boot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function retryStartValue<T>(label: string, read: () => T): T
/// ```
fn retry_start_value<T>(
    label: &str,
    read: impl Fn() -> Result<T, wfwc_windows_access::AccessError>,
) -> Result<T, String> {
    let mut last_error: String = String::new();
    for attempt in 0..60 {
        match read() {
            Ok(value) => return Ok(value),
            Err(error) => {
                last_error = error.to_string();
                if attempt == 0 {
                    eventlog::error(&format!("cannot {label} yet: {last_error}; retrying"));
                }
                std::thread::sleep(Duration::from_secs(1));
            }
        }
    }
    return Err(format!("cannot {label}: {last_error}"));
}
/// What:
///     `start_refusal_reader` runs the Security event 5157 subscription on its own thread and sends batches.
/// Why:
///     The runtime loop stays free while the watch waits for new refused connections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startRefusalReader(sender: Sender): void
/// ```
fn start_refusal_reader(sender: Sender<RuntimeEvent>) {
    let _thread = std::thread::spawn(move || {
        let mut reported: bool = false;
        loop {
            let watch: RefusedConnectionWatch = match RefusedConnectionWatch::start() {
                Ok(watch) => watch,
                Err(error) => {
                    if !reported {
                        reported = true;
                        if sender
                            .send(RuntimeEvent::RefusalWatchFailed {
                                message: format!(
                                    "cannot watch the Security log for refused connections: {error}"
                                ),
                            })
                            .is_err()
                        {
                            return;
                        }
                    }
                    std::thread::sleep(Duration::from_secs(5));
                    continue;
                }
            };
            reported = false;
            loop {
                match watch.next_refused_connections(Duration::from_millis(500)) {
                    Ok(list) => {
                        if !list.is_empty()
                            && sender
                                .send(RuntimeEvent::Refusals {
                                    connections: list,
                                })
                                .is_err()
                        {
                            return;
                        }
                    }
                    Err(error) => {
                        let _ = sender.send(RuntimeEvent::RefusalWatchFailed {
                            message: format!("the Security log watch failed: {error}"),
                        });
                        break;
                    }
                }
            }
        }
    });
}
