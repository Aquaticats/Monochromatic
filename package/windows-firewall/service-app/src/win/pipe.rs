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
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared counters and event sender.
/// ```
use std::sync::{
    Arc,
    atomic::{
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
use crate::win::pipe_connection::{
    TimedPipe,
    client_has_raised_rights,
    create_pipe_instance,
    refused_message,
    request_allowed_on_channel,
    send_reply,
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
///     `windows::Win32::Storage::FileSystem::FlushFileBuffers` drains written reply bytes before close.
/// Why:
///     A client must be able to read its complete reply before the pipe instance closes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 pipe flush call.
/// ```
use windows::Win32::Storage::FileSystem::FlushFileBuffers;
/// What:
///     `windows::Win32::System::Pipes::ConnectNamedPipe` waits for the next client on one pipe instance.
/// Why:
///     Each listener instance serves one connected client and then hands it to a worker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Native Win32 named-pipe connect call.
/// ```
use windows::Win32::System::Pipes::ConnectNamedPipe;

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
pub struct PipeJob {
    /// The channel that received the request.
    pub channel: ChannelKind,
    /// The decoded request value.
    pub request: Request,
    /// The one-shot sender the runtime uses to answer this client.
    pub reply: Sender<Reply>,
}

/// What:
///     `READ_CHANNEL_SDDL` lets the system account,
///     administrators and authenticated local users use the read pipe.
/// Why:
///     The pop-up runs as the signed-in user and may only read state and send requests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READ_CHANNEL_SDDL = "D:(A;;GRGW;;;AU)(A;;GA;;;SY)(A;;GA;;;BA)";
/// ```
const READ_CHANNEL_SDDL: &str = "D:(A;;GRGW;;;AU)(A;;GA;;;SY)(A;;GA;;;BA)";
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
///     `HRESULT_PIPE_CONNECTED` is the success status meaning a client connected before the wait began.
/// Why:
///     ConnectNamedPipe reports that status as an error value and it must be treated as success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HRESULT_PIPE_CONNECTED = 0x80070217;
/// ```
const HRESULT_PIPE_CONNECTED: i32 = 0x8007_0217u32 as i32;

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
    let active: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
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
        loop {
            let handle: HANDLE = match create_pipe_instance(pipe_name, sddl) {
                Ok(handle) => handle,
                Err(_) => {
                    thread::sleep(Duration::from_millis(200));
                    continue;
                }
            };
            // SAFETY: the handle is a fresh pipe instance with no client yet.
            let connected = unsafe { ConnectNamedPipe(handle, None) };
            if let Err(error) = connected
                && error.code().0 != HRESULT_PIPE_CONNECTED
            {
                // SAFETY: the unconnected instance is owned here and is released once.
                unsafe {
                    let _ = CloseHandle(handle);
                }
                continue;
            }
            let count: usize = active.fetch_add(1, Ordering::SeqCst);
            if count >= MAX_ACTIVE_CLIENTS {
                active.fetch_sub(1, Ordering::SeqCst);
                // SAFETY: the connection is refused by closing its fresh handle.
                unsafe {
                    let _ = CloseHandle(handle);
                }
                continue;
            }
            let worker_sender = sender.clone();
            let worker_active = active.clone();
            let moved_handle: SendHandle = SendHandle {
                handle,
            };
            let _worker = thread::spawn(move || {
                let worker_handle: HANDLE = moved_handle.take();
                serve_client(worker_handle, channel, worker_sender);
                // SAFETY: this worker owns the connected pipe handle; flushing lets the client read all bytes before close.
                unsafe {
                    let _ = FlushFileBuffers(worker_handle);
                    let _ = CloseHandle(worker_handle);
                }
                worker_active.fetch_sub(1, Ordering::SeqCst);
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
    let mut pipe = TimedPipe {
        handle,
        deadline: Instant::now() + limit,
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
    let wait_millis: u64 = match &message.request {
        Request::WaitUndecided {
            timeout_millis,
        } => {
            let limit_millis: u64 = MESSAGE_TIME_LIMIT_SECONDS * 1000;
            std::cmp::min(*timeout_millis, limit_millis)
        }
        _ => 0,
    };
    let (reply_sender, reply_receiver) = std::sync::mpsc::channel::<Reply>();
    let job = PipeJob {
        channel,
        request: message.request,
        reply: reply_sender,
    };
    if sender
        .send(crate::win::runtime::RuntimeEvent::Pipe {
            job: Box::new(job),
        })
        .is_err()
    {
        return;
    }
    let reply_wait: Duration = Duration::from_millis(wait_millis + 1000).max(limit);
    let reply: Reply = match reply_receiver.recv_timeout(reply_wait) {
        Ok(reply) => reply,
        Err(_) => Reply::Refused {
            reason: "the service could not answer in time".to_string(),
        },
    };
    pipe.deadline = Instant::now() + limit;
    send_reply(
        &mut pipe,
        ServerMessage {
            version: PROTOCOL_VERSION,
            reply,
        },
    );
}
