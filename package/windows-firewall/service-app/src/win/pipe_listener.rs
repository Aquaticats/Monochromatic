//! What:
//!     The pipe listener that keeps one waiting instance and hands connected clients to workers.
//! Why:
//!     This loop lives in a sibling file under the repository line limit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function startPipeServer(pipeName: string, changeChannel: boolean, sender: Sender): void
//! ```

/// What:
///     `crate::pipe_instance_order::replace_before_action` creates the next instance before acting on the current.
/// Why:
///     The pipe name never goes without a waiting instance.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { replaceBeforeAction } from '../pipe_instance_order';
/// ```
use crate::pipe_instance_order::replace_before_action;
/// What:
///     `crate::win::{ eventlog, pipe, pipe_connection, pipe_io }` are the listener pieces.
/// Why:
///     The listener creates instances,
///     connects them,
///     checks client rights and starts workers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { eventlog, pipe } from '.';
/// ```
use crate::win::{
    eventlog,
    pipe::{
        CHANGE_CHANNEL_SDDL,
        ChannelKind,
        MAX_ACTIVE_CLIENTS,
        MAX_ACTIVE_CLIENTS_PER_USER,
        READ_CHANNEL_SDDL,
        SendHandle,
        ensure_stop_event,
        serve_client,
    },
    pipe_connection::create_pipe_instance,
    pipe_io::{
        ConnectOutcome,
        client_user_key,
        connect_overlapped_until,
        drain_before_close,
    },
};
/// What:
///     `std::sync::Arc` shares connection limits between listener and workers.
/// Why:
///     The listener claims a slot for each accepted client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared connection limits.
/// ```
use std::sync::Arc;
/// What:
///     `std::sync::mpsc::Sender` sends runtime events from worker threads.
/// Why:
///     Workers hand decoded requests to the runtime loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Channel sender for runtime events.
/// ```
use std::sync::mpsc::Sender;
/// What:
///     `std::thread` starts listener and worker threads.
/// Why:
///     Clients are served on their own threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Worker threads for pipes.
/// ```
use std::thread;
/// What:
///     `std::time::{ Duration, Instant }` bound drains and retry waits.
/// Why:
///     The listener retries creation and workers drain with a bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Wall-clock durations.
/// ```
use std::time::{
    Duration,
    Instant,
};
/// What:
///     `wfwc_service_messages::MESSAGE_TIME_LIMIT_SECONDS` is the protocol time limit.
/// Why:
///     Worker drains are bounded by the protocol limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MESSAGE_TIME_LIMIT_SECONDS } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::MESSAGE_TIME_LIMIT_SECONDS;
/// What:
///     `windows::Win32::Foundation::{ CloseHandle, HANDLE, WAIT_OBJECT_0 }` own pipe handles and test the stop event.
/// Why:
///     Creating replacements and handing over handles needs these calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle helpers.
/// ```
use windows::Win32::Foundation::{
    CloseHandle,
    HANDLE,
    WAIT_OBJECT_0,
};
/// What:
///     `windows::Win32::System::Threading::{ CreateEventW, WaitForSingleObject }` create and check filter events.
/// Why:
///     The listener waits on connect and stop events.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 event calls.
/// ```
use windows::Win32::System::Threading::{
    CreateEventW,
    WaitForSingleObject,
};

/// What:
///     `start_pipe_server` starts the accept loop for one channel on its own thread.
/// Why:
///     The runtime loop never blocks on pipe connections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startPipeServer(pipeName: string, sddl: string, channel: ChannelKind, sender: Sender<RuntimeEvent>): void
/// ```
pub(crate) fn start_pipe_server(
    pipe_name: &'static str,
    change_channel: bool,
    sender: Sender<crate::win::runtime::RuntimeEvent>,
) {
    let limits = Arc::new(crate::connection_limits::ConnectionLimits::new(
        MAX_ACTIVE_CLIENTS,
        MAX_ACTIVE_CLIENTS_PER_USER,
    ));
    let _spawned = thread::spawn(move || {
        let channel: ChannelKind = if change_channel {
            ChannelKind::Change
        } else {
            ChannelKind::Read
        };
        let sddl: &str = if change_channel {
            CHANGE_CHANNEL_SDDL
        } else {
            READ_CHANNEL_SDDL
        };
        let stop_event: HANDLE = ensure_stop_event();
        // SAFETY: creates one auto-reset event for listener connects.
        let connect_event: HANDLE = match unsafe { CreateEventW(None, false, false, None) } {
            Ok(event) => event,
            Err(_) => return,
        };
        let mut current: Option<HANDLE> = match create_pipe_instance(pipe_name, sddl, true) {
            Ok(handle) => Some(handle),
            Err(error) => {
                eventlog::error(&format!(
                    "refusing to serve pipe {pipe_name}: {error}; another program made a pipe of that name first"
                ));
                // SAFETY: the connect event is owned here and closed once.
                unsafe {
                    let _ = CloseHandle(connect_event);
                }
                return;
            }
        };
        loop {
            let Some(handle) = current.take() else {
                break;
            };
            match connect_overlapped_until(handle, connect_event, stop_event) {
                Ok(ConnectOutcome::Stopped) => {
                    // SAFETY: the unconnected instance and connect event are owned here.
                    unsafe {
                        let _ = CloseHandle(handle);
                        let _ = CloseHandle(connect_event);
                    }
                    return;
                }
                Ok(ConnectOutcome::Connected) => {
                    let next = replace_before_action(
                        handle,
                        || return create_replacement(pipe_name, sddl, stop_event),
                        |connected| {
                            hand_connected_to_worker(
                                connected,
                                channel,
                                sender.clone(),
                                limits.clone(),
                            );
                        },
                    );
                    current = next;
                }
                Err(_) => {
                    let next = replace_before_action(
                        handle,
                        || return create_replacement(pipe_name, sddl, stop_event),
                        |failed| {
                            // SAFETY: the unconnected instance is owned here and released once.
                            unsafe {
                                let _ = CloseHandle(failed);
                            }
                        },
                    );
                    current = next;
                }
            }
        }
        // SAFETY: the connect event is owned by this listener and closed once.
        unsafe {
            let _ = CloseHandle(connect_event);
        }
    });
}
/// What:
///     `create_replacement` creates the next pipe instance while the current one stays open.
/// Why:
///     The pipe name never loses its waiting instance between clients.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function createReplacement(pipeName: string, sddl: string, stopEvent: HANDLE): HANDLE | null
/// ```
fn create_replacement(
    pipe_name: &str,
    sddl: &str,
    stop_event: HANDLE,
) -> Option<HANDLE> {
    loop {
        // SAFETY: stop_event is the live stop event.
        if unsafe { WaitForSingleObject(stop_event, 0) } == WAIT_OBJECT_0 {
            return None;
        }
        match create_pipe_instance(pipe_name, sddl, false) {
            Ok(handle) => return Some(handle),
            Err(_) => thread::sleep(Duration::from_millis(20)),
        }
    }
}
/// What:
///     `hand_connected_to_worker` claims a slot and hands one connected pipe to a worker.
/// Why:
///     Refused connections close at once while accepted ones work on their own thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handConnectedToWorker(handle: HANDLE, channel: ChannelKind, sender: Sender, limits: Arc<ConnectionLimits>): void
/// ```
fn hand_connected_to_worker(
    handle: HANDLE,
    channel: ChannelKind,
    sender: Sender<crate::win::runtime::RuntimeEvent>,
    limits: Arc<crate::connection_limits::ConnectionLimits>,
) {
    let user_key: String = client_user_key(handle).unwrap_or_else(|| return "unknown".to_string());
    let Some(slot) = limits.try_acquire(user_key.as_str()) else {
        // SAFETY: the refused connection is closed at once.
        unsafe {
            let _ = CloseHandle(handle);
        }
        return;
    };
    let moved_handle: SendHandle = SendHandle {
        handle,
    };
    let _worker = thread::spawn(move || {
        let worker_handle: HANDLE = moved_handle.take();
        serve_client(worker_handle, channel, sender);
        drain_before_close(worker_handle, Instant::now() + Duration::from_secs(1));
        // SAFETY: this worker owns the connected pipe handle and closes it once.
        unsafe {
            let _ = CloseHandle(worker_handle);
        }
        drop(slot);
    });
}
