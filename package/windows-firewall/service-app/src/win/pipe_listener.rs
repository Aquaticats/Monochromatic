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
///     `crate::pipe_instance_order::{ BUSY_REFUSAL, ConnectionAnswer, answer_connection, create_instance_until_stopped, replace_before_action }`
///     are the listener's pure decisions:
///     the cap refusal,
///     the replacement retry log,
///     and the next-instance-before-action order.
/// Why:
///     Those rules compile and are tested on Linux,
///     while this file supplies the Windows calls around them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BUSY_REFUSAL, ConnectionAnswer, answerConnection, createInstanceUntilStopped, replaceBeforeAction } from '../pipe_instance_order';
/// ```
use crate::pipe_instance_order::{
    BUSY_REFUSAL,
    ConnectionAnswer,
    answer_connection,
    create_instance_until_stopped,
    replace_before_action,
};
/// What:
///     `crate::win::pipe_user_key::client_connection_key` keys honest and hidden clients.
/// Why:
///     Honest users keep their cap while hidden clients get a small per-user cap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { clientConnectionKey } from './pipe_user_key';
/// ```
use crate::win::pipe_user_key::client_connection_key;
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
    pipe_connection::{
        TimedPipe,
        create_pipe_instance,
        refused_message,
        send_reply,
    },
    pipe_io::{
        ConnectOutcome,
        connect_overlapped_until,
        drain_before_close,
    },
};
/// What:
///     `std::sync::{ Arc, atomic::{ AtomicU64, Ordering }, mpsc::Sender }` share limits and send runtime events.
/// Why:
///     Workers and listener share one counter and one event channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared counters and event sender.
/// ```
use std::sync::{
    Arc,
    mpsc::Sender,
};
/// What:
///     `std::thread` starts listener and worker threads.
/// Why:
///     Connections are served off the runtime thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Worker threads for pipes.
/// ```
use std::thread;
/// What:
///     `std::time::{ Duration, Instant }` bound drains and retry waits.
/// Why:
///     Retries and drains must end.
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
///     `wfwc_service_messages::MESSAGE_TIME_LIMIT_SECONDS` bounds one refusal write.
/// Why:
///     A refusal thread's write has the same ten-second delivery limit as every other reply.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { MESSAGE_TIME_LIMIT_SECONDS } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::MESSAGE_TIME_LIMIT_SECONDS;

/// What:
///     `TAKEN_NAME_PAUSE_MILLISECONDS` is the wait before a taken pipe name is tried again.
/// Why:
///     The other program may hold the name for long,
///     so the tries cost next to nothing,
///     and a person who ends it has the door back within a second.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TAKEN_NAME_PAUSE_MILLISECONDS = 1_000;
/// ```
const TAKEN_NAME_PAUSE_MILLISECONDS: u32 = 1_000;

/// What:
///     `start_pipe_server` starts the accept loop for one channel on its own thread.
/// Why:
///     The runtime loop never blocks on pipe connections,
///     and a listener that gets no thread or no event fails the service start.
///     A name another program holds is waited for instead,
///     because the firewall's protection must not depend on its door.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startPipeServer(pipeName: string, changeChannel: boolean, sender: Sender<RuntimeEvent>): void
/// ```
pub(crate) fn start_pipe_server(
    pipe_name: &'static str,
    change_channel: bool,
    sender: Sender<crate::win::runtime::RuntimeEvent>,
) -> Result<(), String> {
    let limits = Arc::new(crate::connection_limits::ConnectionLimits::new(
        MAX_ACTIVE_CLIENTS,
        MAX_ACTIVE_CLIENTS_PER_USER,
    ));
    // What: the places for clients that are told they are refused, counted like the clients that are served.
    // Why: each refusal is written on a thread of its own, and a program that opens connection after connection
    //     must not make the service start a thread for every one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const refusals = new ConnectionLimits(MAX_ACTIVE_CLIENTS, MAX_ACTIVE_CLIENTS_PER_USER);
    // ```
    let refusals = Arc::new(crate::connection_limits::ConnectionLimits::new(
        MAX_ACTIVE_CLIENTS,
        MAX_ACTIVE_CLIENTS_PER_USER,
    ));
    // What: `sync_channel(1)` makes two channel ends that carry the listener's start result once.
    // Why: The service must hear a refused listener or first instance before it reports itself ready.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [startedSender, startedReceiver] = channel<Result>();
    // ```
    let (started_sender, started_receiver) = std::sync::mpsc::sync_channel::<Result<(), String>>(1);
    // What: `thread::Builder::new().spawn(...)` returns the spawn error instead of panicking.
    // Why: A refused listener must become a reported start failure rather than a service without a door.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const spawned = trySpawn(() => { ... });
    // ```
    let spawned = thread::Builder::new().spawn(move || {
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
            Err(error) => {
                let _ = started_sender.send(Err(format!(
                    "cannot start the listener for pipe {pipe_name}: {error}"
                )));
                return;
            }
        };
        // What: the first instance, tried until it stands or the service ends.
        // Why: another program can hold the name when the service starts.
        //     The firewall goes on protecting meanwhile, never joins that program's pipe (`first_instance`),
        //     and its door comes back as soon as the name is free.
        //     The start is answered after the first try, whatever came of it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let current = await createInstanceUntilStopped(...);
        // ```
        let mut unanswered_start = Some(started_sender);
        let mut current: Option<HANDLE> = create_instance_until_stopped(
            pipe_name,
            || {
                return create_pipe_instance(pipe_name, sddl, true).map_err(|error| {
                    return format!(
                        "{error}; another program may have made a pipe of that name first"
                    );
                });
            },
            || return unsafe { WaitForSingleObject(stop_event, 0) } == WAIT_OBJECT_0,
            || {
                if let Some(answer) = unanswered_start.take() {
                    let _ = answer.send(Ok(()));
                }
                let _ = unsafe { WaitForSingleObject(stop_event, TAKEN_NAME_PAUSE_MILLISECONDS) };
            },
            log_pipe_trouble,
        );
        if let Some(answer) = unanswered_start.take() {
            let _ = answer.send(Ok(()));
        }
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
                                refusals.as_ref(),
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
    if let Err(error) = spawned {
        return Err(format!(
            "cannot start the listener thread for pipe {pipe_name}: {error}"
        ));
    }
    return match started_receiver.recv() {
        Ok(result) => result,
        Err(_) => Err(format!(
            "the listener for pipe {pipe_name} ended before it started"
        )),
    };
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
    return create_instance_until_stopped(
        pipe_name,
        || return create_pipe_instance(pipe_name, sddl, false),
        || return unsafe { WaitForSingleObject(stop_event, 0) } == WAIT_OBJECT_0,
        || thread::sleep(Duration::from_millis(20)),
        log_pipe_trouble,
    );
}

/// What:
///     `log_pipe_trouble` writes the one line of a pipe trouble that begins or ends.
/// Why:
///     A first and a later instance tell the same story in the event log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function logPipeTrouble(action: TroubleAction): void
/// ```
fn log_pipe_trouble(action: crate::trouble::TroubleAction) {
    match action {
        crate::trouble::TroubleAction::Began(text) => eventlog::error(text.as_str()),
        crate::trouble::TroubleAction::Ended(key) => {
            eventlog::notice(&format!("{key} recovered"));
        }
    }
}
/// What:
///     `hand_connected_to_worker` claims a slot and hands one connected pipe to a worker.
/// Why:
///     A refused client hears that the service is busy while accepted ones work on their own thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handConnectedToWorker(handle: HANDLE, channel: ChannelKind, sender: Sender, limits: ConnectionLimits, refusals: ConnectionLimits): void
/// ```
fn hand_connected_to_worker(
    handle: HANDLE,
    channel: ChannelKind,
    sender: Sender<crate::win::runtime::RuntimeEvent>,
    limits: Arc<crate::connection_limits::ConnectionLimits>,
    refusals: &crate::connection_limits::ConnectionLimits,
) {
    let user_key: String = client_connection_key(handle);
    match answer_connection(limits.try_acquire(user_key.as_str())) {
        ConnectionAnswer::Serve(slot) => {
            let moved_handle: SendHandle = SendHandle {
                handle,
            };
            // What: `Builder::spawn` returns whether the worker thread started.
            // Why: A refused worker must leave only its own client refused and keep the listener and pipe name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const spawned = trySpawn(() => serveClient(...));
            // ```
            let spawned = thread::Builder::new().spawn(move || {
                let worker_handle: HANDLE = moved_handle.take();
                serve_client(worker_handle, channel, sender);
                drain_before_close(worker_handle, Instant::now() + Duration::from_secs(1));
                // SAFETY: this worker owns the connected pipe handle and closes it once.
                unsafe {
                    let _ = CloseHandle(worker_handle);
                }
                drop(slot);
            });
            if spawned.is_err() {
                refuse_connection(
                    handle,
                    BUSY_REFUSAL,
                    refusals.try_acquire(user_key.as_str()),
                );
            }
        }
        ConnectionAnswer::Refuse(reason) => {
            refuse_connection(handle, reason, refusals.try_acquire(user_key.as_str()));
        }
    }
}
/// What:
///     `refuse_connection` writes one busy refusal to a client on a thread of its own and then closes it.
/// Why:
///     A client that never reads is not waited for on the listener thread.
///     Without a free place for a refusal the connection is closed without a word,
///     so a program that opens connection after connection gets no thread for each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseConnection(handle: HANDLE, reason: string, place: ConnectionSlot | undefined): void
/// ```
pub(crate) fn refuse_connection(
    handle: HANDLE,
    reason: &'static str,
    place: Option<crate::connection_limits::ConnectionSlot>,
) {
    let Some(held_place) = place else {
        // SAFETY: the refused connection is owned here and closed once.
        unsafe {
            let _ = CloseHandle(handle);
        }
        return;
    };
    let moved_handle: SendHandle = SendHandle {
        handle,
    };
    let spawned = thread::Builder::new().spawn(move || {
        let worker_handle: HANDLE = moved_handle.take();
        // What: `Duration::from_secs(MESSAGE_TIME_LIMIT_SECONDS)` sets the refusal write's one time limit.
        // Why: A client that does not read cannot hold this refusal thread for ever.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const limit = MESSAGE_TIME_LIMIT_SECONDS * 1000;
        // ```
        let limit: Duration = Duration::from_secs(MESSAGE_TIME_LIMIT_SECONDS);
        if let Ok(mut pipe) = TimedPipe::new(worker_handle, Instant::now() + limit) {
            send_reply(&mut pipe, refused_message(reason.to_string()));
        }
        drain_before_close(worker_handle, Instant::now() + Duration::from_secs(1));
        // SAFETY: this refusal thread owns the connected pipe handle and closes it once.
        unsafe {
            let _ = CloseHandle(worker_handle);
        }
        drop(held_place);
    });
    if spawned.is_err() {
        // SAFETY: the refused connection is closed at once when no refusal thread can start.
        unsafe {
            let _ = CloseHandle(handle);
        }
    }
}
