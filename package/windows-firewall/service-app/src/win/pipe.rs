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
///     `std::sync::{ Arc, mpsc::Sender }` share the runtime queue and connection state.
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
///     `std::sync::{ Arc, OnceLock, mpsc::Sender }` share the stop event and the runtime queue.
/// Why:
///     Listener and worker threads share the stop event and send events to the runtime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared event sender and stop flag.
/// ```
use std::sync::{
    Arc,
    OnceLock,
    mpsc::Sender,
};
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
///     `crate::pipe_instance_order::{ REQUEST_QUEUED, request_is_taken, request_not_taken_refusal, take_request, withdraw_request }`
///     decide whether a queued request was taken or withdrawn.
/// Why:
///     A request the loop never took is withdrawn so it cannot run later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { REQUEST_QUEUED, requestIsTaken, requestNotTakenRefusal, takeRequest, withdrawRequest } from '../pipe_instance_order';
/// ```
use crate::pipe_instance_order::{
    REQUEST_QUEUED,
    STILL_WORKING_QUIET_SECONDS,
    TAKING_REQUEST_LIMIT_SECONDS,
    request_is_taken,
    request_not_taken_refusal,
    withdraw_request,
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
use crate::win::pipe_connection::{
    TimedPipe,
    client_has_raised_rights,
    refused_message,
    request_allowed_on_channel,
    send_reply,
};
/// What:
///     `std::sync::atomic::{ AtomicBool, AtomicU8, AtomicUsize, Ordering }` hold one request's queued,
///     taken or withdrawn state,
///     whether its client left,
///     the raw client handle and the memory ordering.
/// Why:
///     The runtime and its worker decide without a lock who answers for a request,
///     and a change is dropped when its client left before it was applied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared atomic state byte, cancellation flag and raw handle value.
/// ```
use std::sync::atomic::{
    AtomicBool,
    AtomicU8,
    AtomicUsize,
    Ordering,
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
use windows::Win32::Foundation::HANDLE;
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
pub(crate) fn ensure_stop_event() -> HANDLE {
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
///     `crate::win::pipe_listener::start_pipe_server` starts the accept loop.
/// Why:
///     The listener lives in a sibling file under the repository line limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { startPipeServer } from './pipe_listener';
/// ```
pub(crate) use crate::win::pipe_listener::start_pipe_server;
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
/// type PipeJob = { kind: 'pipe'; channel: ChannelKind; request: Request; reply: Sender<JobReply>; taking: AtomicU8; cancelled: AtomicBool; clientHandle: AtomicUsize };
/// ```
pub struct PipeJob {
    /// The channel that received the request.
    pub channel: ChannelKind,
    /// The decoded request value.
    pub request: Request,
    /// The sender the runtime uses for progress and the final reply.
    pub reply: Sender<JobReply>,
    /// Whether the runtime loop took the request or the worker withdrew it.
    pub taking: Arc<AtomicU8>,
    /// Whether the client left before the change began.
    pub cancelled: Arc<AtomicBool>,
    /// The raw connected handle for checking the client is still there.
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
pub(crate) const READ_CHANNEL_SDDL: &str = "D:(A;;0x00120183;;;AU)(A;;GA;;;SY)(A;;GA;;;BA)";
/// What:
///     `CHANGE_CHANNEL_SDDL` lets only the system account and administrators open the changing pipe.
/// Why:
///     The changing channel's DACL and its raised-rights check both guard changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHANGE_CHANNEL_SDDL = "D:(A;;GA;;;SY)(A;;GA;;;BA)";
/// ```
pub(crate) const CHANGE_CHANNEL_SDDL: &str = "D:(A;;GA;;;SY)(A;;GA;;;BA)";
/// What:
///     `MAX_ACTIVE_CLIENTS` caps how many client worker threads one channel holds at once.
/// Why:
///     A client that never reads its reply cannot exhaust service threads or stop other clients.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_ACTIVE_CLIENTS = 32;
/// ```
pub(crate) const MAX_ACTIVE_CLIENTS: usize = 32;
/// What:
///     `MAX_ACTIVE_CLIENTS_PER_USER` caps one user's connection places.
/// Why:
///     One user must not be able to take every place and lock others out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_ACTIVE_CLIENTS_PER_USER = 8;
/// ```
pub(crate) const MAX_ACTIVE_CLIENTS_PER_USER: usize = 8;

/// What:
///     `SendHandle` carries one raw Win32 pipe handle to the worker thread that owns it.
/// Why:
///     A connected pipe handle is used by exactly one worker after the listener hands it over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A single-owner native handle passed to a worker thread.
/// ```
pub(crate) struct SendHandle {
    /// The one connected pipe handle moved to its worker thread.
    pub(crate) handle: HANDLE,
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
    pub(crate) fn take(self) -> HANDLE {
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
///     reads one frame and writes its progress frames,
///     still-working words and final reply.
/// Why:
///     Each connection carries one request;
///     a taken request hears it is still worked on until its real answer arrives,
///     and failures stay inside this worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serveClient(handle: HANDLE, channel: ChannelKind, sender: Sender<RuntimeEvent>): void
/// ```
pub(crate) fn serve_client(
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
    let taking: Arc<AtomicU8> = Arc::new(AtomicU8::new(REQUEST_QUEUED));
    // What: `cancelled` records that the client left before its change began.
    // Why: A change whose client left while its target is still observed changes nothing.
    let cancelled: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    // What: `client_handle` holds the raw connected handle for one more client check before applying.
    // Why: A client can leave between the worker's check and the runtime's apply.
    let client_handle: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(handle.0 as usize));
    let (reply_sender, reply_receiver) = std::sync::mpsc::channel::<JobReply>();
    let job = PipeJob {
        channel,
        request: message.request,
        reply: reply_sender,
        taking: taking.clone(),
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
    let not_taken_by: Instant = Instant::now() + Duration::from_secs(TAKING_REQUEST_LIMIT_SECONDS);
    let still_working_after: Duration = Duration::from_secs(STILL_WORKING_QUIET_SECONDS);
    let mut taken: bool = false;
    let mut quiet_since: Instant = Instant::now();
    loop {
        match reply_receiver.recv_timeout(Duration::from_millis(50)) {
            Ok(JobReply::Progress {
                reply,
            }) => {
                quiet_since = Instant::now();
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
                    // What: Mark the request cancelled before returning on a client that left.
                    // Why: Its observation stops and its ready change is never applied.
                    cancelled.store(true, Ordering::SeqCst);
                    if !taken && !request_is_taken(&taking) {
                        let _ = withdraw_request(&taking);
                    }
                    return;
                }
                let now: Instant = Instant::now();
                if !taken {
                    if request_is_taken(&taking) {
                        taken = true;
                        quiet_since = now;
                    } else if now >= not_taken_by {
                        if withdraw_request(&taking) {
                            pipe.deadline = now + limit;
                            send_reply(&mut pipe, refused_message(request_not_taken_refusal()));
                            return;
                        }
                        taken = true;
                        quiet_since = now;
                    }
                }
                if taken && now.duration_since(quiet_since) >= still_working_after {
                    // What: Send one still-working word and reset its quiet interval.
                    // Why: The client keeps waiting for the real answer however many intervals it takes.
                    pipe.deadline = now + limit;
                    send_reply(
                        &mut pipe,
                        ServerMessage {
                            version: PROTOCOL_VERSION,
                            reply: Reply::StillWorking,
                        },
                    );
                    quiet_since = now;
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
