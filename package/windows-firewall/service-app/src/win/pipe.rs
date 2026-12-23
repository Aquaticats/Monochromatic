//! What:
//!     The two local named-pipe servers for reading and changing service state.
//! Why:
//!     Each connection is handled on its own thread with a send and reply time limit,
//!     and a client that sends nothing,
//!     nonsense or too much is closed or refused without stopping the service or another client.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function startPipeServer(pipeName: string, sddl: string, channel: ChannelKind, sender: Sender): void
//! ```

/// What:
///     `std::sync::{ Arc, atomic::{ AtomicUsize, Ordering }, mpsc::Sender }` cap workers and share the runtime queue.
/// Why:
///     A flood of silent clients must not consume unbounded service threads.
///
/// What:
///     `std::collections::HashMap` counts active connection places per user.
/// Why:
///     One user's connection places are capped beside the global cap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: new Map().
/// ```
/// What:
///     `std::sync::{ Arc, OnceLock, atomic, mpsc::Sender }` share counters,
///     the stop event and the runtime queue.
/// Why:
///     Listener and worker threads share connection limits,
///     the stop event and send events to the runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared counters and event sender.
/// ```
use std::sync::{
    Arc,
    OnceLock,
    atomic::{
        AtomicBool,
        AtomicUsize,
        Ordering,
    },
    mpsc::Sender,
};
/// What:
///     `std::thread` starts listener and client worker threads.
/// Why:
///     The service runtime stays free to process events while clients connect and wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Worker threads for pipe listeners and clients.
/// ```
use std::thread;
/// What:
///     `std::time::{ Duration, Instant }` bound one client's send and reply waiting.
/// Why:
///     A client gets ten seconds to send its message and read its reply,
///     and the pop-up wait is capped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Date.now() deadlines in milliseconds.
/// ```
use std::time::{
    Duration,
    Instant,
};

/// What:
///     `crate::win::pipe_connection::{ TimedPipe, client_has_raised_rights, create_pipe_instance, refused_message, request_allowed_on_channel, send_reply }`
///     are the connected-pipe operations used by the listener and worker.
/// Why:
///     The server loop stays in this file and the per-connection code lives in its sibling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TimedPipe, clientHasRaisedRights, createPipeInstance, refusedMessage, requestAllowedOnChannel, sendReply } from './pipe_connection';
/// ```
/// What:
///     `crate::win::eventlog::error` writes a plain failure when the first pipe instance is refused.
/// Why:
///     Another program that made the pipe first must be named in the event log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { error } from './eventlog';
/// ```
use crate::win::eventlog;
/// What:
///     `crate::win::pipe_connection::{ TimedPipe, client_has_raised_rights, create_pipe_instance, refused_message, request_allowed_on_channel, send_reply }`
///     are the connected-pipe operations used by the listener and worker.
/// Why:
///     The server loop stays in this file and the per-connection code lives in its sibling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TimedPipe, clientHasRaisedRights, createPipeInstance, refusedMessage, requestAllowedOnChannel, sendReply } from './pipe_connection';
/// ```
use crate::win::pipe_connection::{
    TimedPipe,
    client_has_raised_rights,
    create_pipe_instance,
    refused_message,
    request_allowed_on_channel,
    send_reply,
};
/// What:
///     `crate::win::pipe_io::{ client_user_key, connect_overlapped, drain_before_close }`
///     connect and identify clients under time limits.
/// Why:
///     The listener uses bounded connect and per-user identification.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { clientUserKey, connectOverlapped, drainBeforeClose } from './pipe_io';
/// ```
use crate::win::pipe_io::{
    ConnectOutcome,
    client_user_key,
    connect_overlapped_until,
    drain_before_close,
};
/// What:
///     `wfwc_service_messages::{ ClientMessage, FrameError, MESSAGE_TIME_LIMIT_SECONDS, PROTOCOL_VERSION, Reply, Request, ServerMessage, decode_client_message, read_frame }`
///     are the shared protocol shapes and framing functions.
/// Why:
///     Both pipe channels use the one versioned format from the shared messages crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from 'wfwc-service-messages';
/// ```
use wfwc_service_messages::{
    ClientMessage,
    FrameError,
    MESSAGE_TIME_LIMIT_SECONDS,
    PROTOCOL_VERSION,
    Reply,
    Request,
    ServerMessage,
    decode_client_message,
    read_frame,
};
/// What:
///     `windows::Win32::Foundation::{ CloseHandle, HANDLE }` own and release a native pipe handle.
/// Why:
///     The listener closes an instance on failure and each worker closes its handled connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 handle helpers.
/// ```
use windows::Win32::Foundation::{
    CloseHandle,
    HANDLE,
};
/// What:
///     `windows::Win32::System::Threading::CreateEventW` creates the listener connect wait event.
/// Why:
///     Connect waits overlapped with a time limit.
///
/// In TS you’d write (pseudocode):
/// ```ts
/// // Native Win32 event creation.
/// ```
use windows::Win32::System::Threading::{
    CreateEventW,
    SetEvent,
};
/// What:
///     `STOP_EVENT` stores the manual-reset Win32 event that ends pipe listener waits.
/// Why:
///     Both pipe listeners wait on one event so stop ends them without a time limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared stop event handle.
/// ```
static STOP_EVENT: OnceLock<usize> = OnceLock::new();

/// What:
///     `ensure_stop_event` creates the shared stop event once and returns its raw handle.
/// Why:
///     Both pipe listeners and the runtime use the same stop event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ensureStopEvent(): HANDLE
/// ```
fn ensure_stop_event() -> HANDLE {
    let raw: usize = *STOP_EVENT.get_or_init(|| {
        let created = unsafe { CreateEventW(None, true, false, None) };
        return match created {
            Ok(handle) => handle.0 as usize,
            Err(_) => 0,
        };
    });
    return HANDLE(raw as *mut std::ffi::c_void);
}

/// What:
///     `signal_stop` sets the shared stop event to end pipe listener waits.
/// Why:
///     The runtime stop event ends the one waiting pipe instance cleanly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signalStop(): void
/// ```
pub(crate) fn signal_stop() {
    let event: HANDLE = ensure_stop_event();
    if event.0.is_null() {
        return;
    }
    // SAFETY: the event was created by ensure_stop_event and stays live.
    let _ = unsafe { SetEvent(event) };
}

/// What:
///     `ChannelKind` names which pipe received a request.
/// Why:
///     Read requests on the changing pipe and changing requests on the read pipe are refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ChannelKind = 'read' | 'change';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ChannelKind {
    /// The pipe for reading state,
    /// stopped list,
    /// answers,
    /// word resolution and waiting.
    Read,
    /// The pipe for storing or changing answers,
    /// rules and recording.
    Change,
}

/// What:
///     `PipeJob` is one decoded client request sent to the runtime loop with a reply sender.
/// Why:
///     Only the runtime thread owns the COM apartment and the service state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PipeJob = { kind: 'pipe'; channel: ChannelKind; request: Request; reply: Sender<Reply> };
/// ```
/// What:
///     `JobReply` is one progress or final reply for a pipe client.
/// Why:
///     A long folder search tells the client progress before the final answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type JobReply = { kind: 'progress'; reply: Reply } | { kind: 'final'; reply: Reply };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum JobReply {
    /// A still-searching progress reply.
    Progress {
        /// The progress reply value carrying the found count.
        reply: Reply,
    },
    /// The one final reply that ends the exchange.
    Final {
        /// The final reply value for the client.
        reply: Reply,
    },
}

/// What:
///     `PipeJob` is one decoded client request sent to the runtime loop with a reply sender.
/// Why:
///     Only the runtime thread owns the COM apartment and the service state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PipeJob = { kind: 'pipe'; channel: ChannelKind; request: Request; reply: Sender<JobReply>; cancelled: AtomicBool };
/// ```
pub struct PipeJob {
    /// The channel that received the request.
    pub channel: ChannelKind,
    /// The decoded request value.
    pub request: Request,
    /// The sender the runtime uses for progress and the final reply.
    pub reply: Sender<JobReply>,
    /// Whether the client left before the change began.
    pub cancelled: Arc<AtomicBool>,
    /// The raw connected handle so the runtime can check the client is still there.
    pub client_handle: Arc<AtomicUsize>,
}

/// What:
///     `READ_CHANNEL_SDDL` lets the system account,
///     administrators and authenticated local users use the read pipe.
/// Why:
///     The pop-up runs as the signed-in user and may only read state and send requests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READ_CHANNEL_SDDL = "D:(A;;0x00120183;;;AU)(A;;GA;;;SY)(A;;GA;;;BA)";
/// ```
const READ_CHANNEL_SDDL: &str = "D:(A;;0x00120183;;;AU)(A;;GA;;;SY)(A;;GA;;;BA)";
/// What:
///     `CHANGE_CHANNEL_SDDL` lets only the system account and administrators open the changing pipe.
/// Why:
///     The changing channel's DACL and its raised-rights check both guard changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHANGE_CHANNEL_SDDL = "D:(A;;GA;;;SY)(A;;GA;;;BA)";
/// ```
const CHANGE_CHANNEL_SDDL: &str = "D:(A;;GA;;;SY)(A;;GA;;;BA)";
/// What:
///     `MAX_ACTIVE_CLIENTS` caps how many client worker threads one channel holds at once.
/// Why:
///     A client that never reads its reply cannot exhaust service threads or stop other clients.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_ACTIVE_CLIENTS = 32;
/// ```
const MAX_ACTIVE_CLIENTS: usize = 32;
/// What:
///     `MAX_ACTIVE_CLIENTS_PER_USER` caps one user's connection places.
/// Why:
///     One user must not be able to take every place and lock others out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_ACTIVE_CLIENTS_PER_USER = 8;
/// ```
const MAX_ACTIVE_CLIENTS_PER_USER: usize = 8;
/// What:
///     `start_pipe_server` starts the accept loop for one channel on its own thread.
/// Why:
///     The runtime loop never blocks on pipe connections.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startPipeServer(pipeName: string, sddl: string, channel: ChannelKind, sender: Sender<RuntimeEvent>): void
/// ```
pub fn start_pipe_server(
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
        let mut first: bool = true;
        loop {
            let handle: HANDLE = match create_pipe_instance(pipe_name, sddl, first) {
                Ok(handle) => handle,
                Err(error) => {
                    if first {
                        eventlog::error(&format!(
                            "refusing to serve pipe {pipe_name}: {error}; another program made a pipe of that name first"
                        ));
                        return;
                    }
                    thread::sleep(Duration::from_millis(20));
                    continue;
                }
            };
            first = false;
            let outcome = connect_overlapped_until(handle, connect_event, stop_event);
            match outcome {
                Ok(ConnectOutcome::Stopped) => {
                    // SAFETY: the unconnected instance is owned here and released once.
                    unsafe {
                        let _ = CloseHandle(handle);
                        let _ = CloseHandle(connect_event);
                    }
                    return;
                }
                Ok(ConnectOutcome::Connected) => {}
                Err(_) => {
                    // SAFETY: the unconnected instance is owned here and released once.
                    unsafe {
                        let _ = CloseHandle(handle);
                    }
                    continue;
                }
            }
            let user_key: String =
                client_user_key(handle).unwrap_or_else(|| return "unknown".to_string());
            let Some(slot) = limits.try_acquire(user_key.as_str()) else {
                // SAFETY: the refused connection is closed at once.
                unsafe {
                    let _ = CloseHandle(handle);
                }
                continue;
            };
            let worker_sender = sender.clone();
            let moved_handle: SendHandle = SendHandle {
                handle,
            };
            let _worker = thread::spawn(move || {
                let worker_handle: HANDLE = moved_handle.take();
                serve_client(worker_handle, channel, worker_sender);
                // SAFETY: this worker owns the connected pipe handle; drain briefly then close once.
                drain_before_close(worker_handle, Instant::now() + Duration::from_secs(1));
                // SAFETY: this worker owns the connected pipe handle and closes it once.
                unsafe {
                    let _ = CloseHandle(worker_handle);
                }
                drop(slot);
            });
        }
    });
}

/// What:
///     `SendHandle` carries one raw Win32 pipe handle to the worker thread that owns it.
/// Why:
///     A connected pipe handle is used by exactly one worker after the listener hands it over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A single-owner native handle passed to a worker thread.
/// ```
struct SendHandle {
    /// The one connected pipe handle moved to its worker thread.
    handle: HANDLE,
}

/// What:
///     `SendHandle::take` moves the owned raw handle out after the struct crossed the thread boundary.
/// Why:
///     Moving the whole wrapper into the closure avoids capturing the raw handle field itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function take(handle: SendHandle): HANDLE
/// ```
impl SendHandle {
    /// What:
    ///     `take` returns the wrapper's one owned pipe handle.
    /// Why:
    ///     The worker uses the handle and closes it once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function take(): HANDLE
    /// ```
    fn take(self) -> HANDLE {
        return self.handle;
    }
}

/// What:
///     `unsafe impl Send for SendHandle` lets a connected pipe handle move to its one worker thread.
/// Why:
///     Ownership transfers once from the listener thread and only the worker uses the handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native handle ownership transfer.
/// ```
unsafe impl Send for SendHandle {}

/// What:
///     `serve_client` checks elevation on the changing pipe,
///     reads one frame and writes one reply.
/// Why:
///     Each connection carries one request and one reply and failures stay inside this worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serveClient(handle: HANDLE, channel: ChannelKind, sender: Sender<RuntimeEvent>): void
/// ```
fn serve_client(
    handle: HANDLE,
    channel: ChannelKind,
    sender: Sender<crate::win::runtime::RuntimeEvent>,
) {
    let limit: Duration = Duration::from_secs(MESSAGE_TIME_LIMIT_SECONDS);
    let mut pipe: TimedPipe = match TimedPipe::new(handle, Instant::now() + limit) {
        Ok(pipe) => pipe,
        Err(_) => return,
    };
    let body: Vec<u8> = match read_frame(&mut pipe) {
        Ok(body) => body,
        Err(error) => {
            if !matches!(error, FrameError::Empty) {
                pipe.deadline = Instant::now() + limit;
                send_reply(&mut pipe, refused_message(error.to_string()));
            }
            return;
        }
    };
    let message: ClientMessage = match decode_client_message(body.as_slice()) {
        Ok(message) => message,
        Err(error) => {
            pipe.deadline = Instant::now() + limit;
            send_reply(&mut pipe, refused_message(error.to_string()));
            return;
        }
    };
    if channel == ChannelKind::Change && !client_has_raised_rights(handle) {
        pipe.deadline = Instant::now() + limit;
        send_reply(
            &mut pipe,
            refused_message("the changing channel needs raised administrator rights".to_string()),
        );
        return;
    }
    if !request_allowed_on_channel(&message.request, channel) {
        pipe.deadline = Instant::now() + limit;
        send_reply(
            &mut pipe,
            refused_message("this request is not allowed on this pipe".to_string()),
        );
        return;
    }
    let cancelled: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let client_handle: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(handle.0 as usize));
    let (reply_sender, reply_receiver) = std::sync::mpsc::channel::<JobReply>();
    let job = PipeJob {
        channel,
        request: message.request,
        reply: reply_sender,
        cancelled: cancelled.clone(),
        client_handle,
    };
    if sender
        .send(crate::win::runtime::RuntimeEvent::Pipe {
            job: Box::new(job),
        })
        .is_err()
    {
        return;
    }
    loop {
        match reply_receiver.recv_timeout(Duration::from_millis(50)) {
            Ok(JobReply::Progress {
                reply,
            }) => {
                pipe.deadline = Instant::now() + limit;
                send_reply(
                    &mut pipe,
                    ServerMessage {
                        version: PROTOCOL_VERSION,
                        reply,
                    },
                );
            }
            Ok(JobReply::Final {
                reply,
            }) => {
                pipe.deadline = Instant::now() + limit;
                send_reply(
                    &mut pipe,
                    ServerMessage {
                        version: PROTOCOL_VERSION,
                        reply,
                    },
                );
                return;
            }
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => return,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                if !client_still_connected(handle) {
                    cancelled.store(true, Ordering::SeqCst);
                    return;
                }
            }
        }
    }
}

/// What:
///     `client_still_connected` checks whether the client end of the pipe is still open.
/// Why:
///     A client that left before the change begins must leave nothing changed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function clientStillConnected(handle: HANDLE): boolean
/// ```
fn client_still_connected(handle: HANDLE) -> bool {
    let mut available: u32 = 0;
    // SAFETY: the handle is connected and the out parameter receives the byte count.
    let peek = unsafe {
        windows::Win32::System::Pipes::PeekNamedPipe(
            handle,
            None,
            0,
            None,
            Some(&mut available),
            None,
        )
    };
    return peek.is_ok();
}

/// What:
///     `mod tests` declares the sidecar Windows pipe tests.
/// Why:
///     The first-instance and silent-client limits are checked on a real Windows.
///
/// In TS you’d write (pseudocode):
/// ```ts
/// // `pipe_tests.rs` beside `pipe.rs`.
/// ```
#[cfg(all(test, windows))]
#[path = "pipe_tests.rs"]
mod tests;
