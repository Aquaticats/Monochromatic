//! Accepting loopback WebSocket connections and passing their traffic to the main thread.
//!
//! The listener thread accepts on `127.0.0.1`,
//! and hands every connection to the tungstenite-backed connection thread,
//! which refuses a wrong path with `404`,
//! refuses any `Origin` header with `403`,
//! refuses an ending session or one whose compositor does not take it with `503`,
//! and then moves complete messages and queued answers through the existing `AtDriverEvent`
//! and `Outbound` boundary.

/// The bound on one handshake and refusal exchange.
use super::CONNECTION_IO_TIMEOUT;
/// The bound-after-first-byte stream wrapper.
use super::tcp_connection_stream::TcpConnectionStream;
/// The tungstenite-backed connection handshake and message loop.
use super::websocket_connection::serve_connection;
/// The refusal guard,
/// refusal builder,
/// raw refusal writer,
/// and bounded WebSocket configuration.
use super::websocket_handshake::{
    guard_request,
    http_refusal,
    websocket_config,
    write_http_refusal,
};
/// The lazy error helper avoids a closure for the bind failure.
use crate::lazy_error_text::with_message;
/// Error context and the result channel.
use anyhow::{
    Context,
    Result,
};
/// The calloop channel sender that carries connection events to the main thread.
use smithay::reexports::calloop::channel::Sender as CalloopSender;
/// The file type used for the reserved descriptor.
use std::fs::File;
/// The error kind used to tell a nonblocking accept from a failure.
use std::io::ErrorKind;
/// The local bind address type,
/// shutdown mode,
/// and loopback socket types.
use std::net::{
    Ipv4Addr,
    Shutdown,
    TcpListener,
    TcpStream,
};
/// The owned file descriptor type held in reserve.
use std::os::fd::OwnedFd;
/// The bounded channel between the main thread and one connection's writer thread.
use std::sync::mpsc::SyncSender;
/// The atomic stop and ending flags and their ordering.
use std::sync::{
    Arc,
    atomic::{
        AtomicBool,
        Ordering,
    },
};
/// The duration for accept retry pauses and thread names.
use std::time::Duration;
/// Logging for listener and connection spawn failures.
use tracing::warn;
/// The handshake request,
/// response,
/// and refusal types.
use tungstenite::handshake::server::{
    ErrorResponse,
    Request as HandshakeRequest,
    Response as HandshakeResponse,
};
/// The HTTP status codes used in refusals.
use tungstenite::http::StatusCode;
/// The handshake entry point and its error type.
use tungstenite::{
    Error,
    HandshakeError,
    accept_hdr_with_config,
};

/// One message the main thread sends to a connection's writer thread.
///
/// What:
///      `pub enum Outbound { Text(String), Pong(Vec<u8>), Close { code: u16, reason: String } }`.
/// Why:
///      The main thread never touches a client socket directly;
///  it queues response text,
///  pongs,
///  or a close frame for the connection thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Outbound =
///   | { kind: "text"; text: string } | { kind: "pong"; payload: Uint8Array }
///   | { kind: "close"; code: number; reason: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outbound {
    /// One JSON text message.
    Text(
        /// The complete JSON text.
        String,
    ),
    /// A pong control frame answering a ping.
    Pong(
        /// The ping payload to echo.
        Vec<u8>,
    ),
    /// A close control frame after which the connection ends.
    Close {
        /// The close status code.
        code: u16,
        /// A short UTF-8 reason,
        /// at most 123 bytes.
        reason: String,
    },
}

/// One event the connection threads send to the main thread.
///
/// What:
///      `pub enum AtDriverEvent { Connected { .. }, Closed { .. }, Text { .. }, Binary { .. } }`.
/// Why:
///      Commands run on the compositor thread where the seat and screen reader state live.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AtDriverEvent =
///   | { kind: "connected"; connection: number; outbound: Sender<Outbound> }
///   | { kind: "closed"; connection: number }
///   | { kind: "text"; connection: number; text: string }
///   | { kind: "binary"; connection: number };
/// ```
#[derive(Debug)]
pub enum AtDriverEvent {
    /// A WebSocket upgrade is waiting for the compositor to take the connection.
    Connected {
        /// Unique number of this connection.
        connection: u64,
        /// Queue to the connection's writer thread.
        outbound: SyncSender<Outbound>,
        /// One-shot signal the compositor sends after it records the connection.
        acknowledged: SyncSender<()>,
    },
    /// A connection ended.
    Closed {
        /// Unique number of the ended connection.
        connection: u64,
    },
    /// One complete UTF-8 text message arrived.
    Text {
        /// Unique number of the sending connection.
        connection: u64,
        /// The message text.
        text: String,
    },
    /// One binary message arrived.
    Binary {
        /// Unique number of the sending connection.
        connection: u64,
    },
}

/// How long the listener sleeps between nonblocking accept attempts.
///
/// What:
///      `const ACCEPT_RETRY_PAUSE: Duration = Duration::from_millis(10);`.
/// Why:
///      A nonblocking listener wakes ten times a second instead of spinning.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ACCEPT_RETRY_PAUSE_MS = 10;
/// ```
const ACCEPT_RETRY_PAUSE: Duration = Duration::from_millis(10);

/// Binds the loopback listener and spawns the accept thread.
///
/// What:
///      `pub fn spawn_listener(listener, secret, events, stop, ending) -> Result<()>`.
///  The listener arrives already bound to `127.0.0.1:port`;
///  this sets it nonblocking and spawns the thread.
/// Why:
///      Binding synchronously lets startup report a busy port before the compositor runs,
///  and the shared ending flag lets a quitting session refuse new clients with an HTTP answer.
///
/// # Errors
///
/// Fails when the listener cannot enter nonblocking mode or the thread cannot spawn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawnListener(listener: TcpListener, secret: string, events: ChannelSender, stop: AtomicBoolean, ending: AtomicBoolean): void {
///   listener.setBlocking(false); spawn(acceptLoop, ...);
/// }
/// ```
pub fn spawn_listener(
    listener: TcpListener,
    secret: String,
    events: CalloopSender<AtDriverEvent>,
    stop: Arc<AtomicBool>,
    ending: Arc<AtomicBool>,
) -> Result<()> {
    listener
        .set_nonblocking(true)
        .context("setting the AT Driver listener nonblocking")?;
    std::thread::Builder::new()
        .name("nws-at-driver".to_string())
        .spawn(move || accept_loop(listener, secret, events, stop, ending))
        .context("spawning the AT Driver listener thread")?;
    return Ok(());
}

/// Runs the listener loop until the session drops its endpoint.
///
/// What:
///      `fn accept_loop(listener, secret, events, stop, ending)`.
/// Why:
///      One background thread accepts every loopback connection,
///  starts its tungstenite owner thread,
///  and answers a client it cannot hand to a thread with an HTTP refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function acceptLoop(listener, secret, events, stop, ending) {
///   let reserve = openReserve();
///   while (!stop.get()) {
///     try { const client = listener.accept(); spawnConnectionOrRefuse(client, ...); }
///     catch (error) { if (isNoFileLeft(error)) refuseWhenNoFileIsLeft(...); else sleep(10); }
///   }
/// }
/// ```
fn accept_loop(
    listener: TcpListener,
    secret: String,
    events: CalloopSender<AtDriverEvent>,
    stop: Arc<AtomicBool>,
    ending: Arc<AtomicBool>,
) {
    let mut next_connection: u64 = 1;
    let mut reserve: Option<OwnedFd> = open_reserve();
    while !stop.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, _address)) => {
                if reserve.is_none() {
                    reserve = open_reserve();
                }
                let connection = next_connection;
                next_connection = next_connection.wrapping_add(1);
                let shared_stream = Arc::new(stream);
                let thread_stream = Arc::clone(&shared_stream);
                let connection_secret = secret.clone();
                let connection_events = events.clone();
                let connection_ending = Arc::clone(&ending);
                let spawn = std::thread::Builder::new()
                    .name(format!("nws-at-driver-{connection}"))
                    .spawn(move || {
                        serve_connection(
                            thread_stream,
                            connection_secret,
                            connection,
                            connection_events,
                            connection_ending,
                        )
                    });
                if let Err(spawn_error) = spawn {
                    warn!("failed to spawn an AT Driver connection thread: {spawn_error}");
                    refuse_connection(
                        &shared_stream,
                        &secret,
                        &ending,
                        "the AT Driver endpoint has no further thread for a new client",
                    );
                }
            }
            Err(error) if matches!(error.raw_os_error(), Some(libc::EMFILE | libc::ENFILE)) => {
                refuse_when_no_file_is_left(&listener, &mut reserve, &secret, &ending);
            }
            Err(error) if error.kind() == ErrorKind::WouldBlock => {
                std::thread::sleep(ACCEPT_RETRY_PAUSE);
            }
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) => {
                warn!("AT Driver listener accept failed: {error}; retrying");
                std::thread::sleep(ACCEPT_RETRY_PAUSE);
            }
        }
    }
}

/// Opens one descriptor held in reserve for the file-full state.
///
/// What:
///      `fn open_reserve() -> Option<OwnedFd>`.
/// Why:
///      Closing this descriptor frees one slot so an accept can take a waiting client and refuse it.
///  `OwnedFd` closes it on drop and is the sibling of a bare raw descriptor that would leak.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const openReserve = () => { try { return open('/dev/null'); } catch (error) { warn(error); return undefined; } };
/// ```
fn open_reserve() -> Option<OwnedFd> {
    match File::open("/dev/null") {
        Ok(file) => return Some(file.into()),
        Err(error) => {
            warn!("opening the AT Driver reserved descriptor failed: {error}");
            return None;
        }
    }
}

/// Frees the reserved descriptor to accept one client and tell it no descriptor is left.
///
/// What:
///      `fn refuse_when_no_file_is_left(listener, reserve, secret, ending)`.
///  Closes the reserve,
///  accepts one waiting client,
///  reads its request and writes the HTTP refusal,
///  and keeps that client's descriptor as the next reserve instead of closing and reopening one.
/// Why:
///      At the open-file limit accept fails;
///  keeping the refused stream's slot as the reserve avoids a window where another thread takes
///  the freed slot before the reserve is opened again.
///  Once the reserve is lost,
///  this keeps asking for another one instead of ending the door.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseWhenNoFileIsLeft(listener, reserve, secret, ending) {
///   if (!reserve) reserve = openReserve();
///   if (!reserve) { sleep(10); return; }
///   close(reserve);
///   const client = listener.accept();
///   refuseConnection(client, secret, ending, "no file descriptor left");
///   reserve = keepDescriptor(client);
/// }
/// ```
fn refuse_when_no_file_is_left(
    listener: &TcpListener,
    reserve: &mut Option<OwnedFd>,
    secret: &str,
    ending: &Arc<AtomicBool>,
) {
    if reserve.is_none() {
        *reserve = open_reserve();
    }
    let Some(held) = reserve.take() else {
        warn!("AT Driver has no open file left and no reserved one; asking again after a pause");
        std::thread::sleep(ACCEPT_RETRY_PAUSE);
        return;
    };
    drop(held);
    match listener.accept() {
        Ok((stream, _address)) => {
            let shared_stream = Arc::new(stream);
            refuse_connection(
                &shared_stream,
                secret,
                ending,
                "the AT Driver endpoint has no open file left for another client",
            );
            match Arc::try_unwrap(shared_stream) {
                Ok(stream) => {
                    let _ = stream.shutdown(Shutdown::Both);
                    *reserve = Some(stream.into());
                }
                Err(shared) => {
                    let _ = shared.shutdown(Shutdown::Both);
                    *reserve = open_reserve();
                }
            }
        }
        Err(error) if error.kind() == ErrorKind::WouldBlock => {
            *reserve = open_reserve();
            if reserve.is_none() {
                std::thread::sleep(ACCEPT_RETRY_PAUSE);
            }
        }
        Err(error) => {
            warn!("AT Driver accept failed while no file descriptor was left: {error}");
            *reserve = open_reserve();
            if reserve.is_none() {
                std::thread::sleep(ACCEPT_RETRY_PAUSE);
            }
        }
    }
}

/// Reads one waiting client's request and writes an HTTP refusal on the accepting thread.
///
/// What:
///      `fn refuse_connection(stream, secret, ending, reason)`.
///  Bounds the whole handshake,
///  guards the path and origin,
///  refuses an ending session,
///  and otherwise answers `503` with `reason`.
/// Why:
///      No further thread can take this connection,
///  and the request still lies unread on the socket until it is read here,
///  so the HTTP refusal reaches the client instead of being lost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseConnection(stream, secret, ending, reason) {
///   const callback = (request, response) => {
///     guardRequest(request, `/${secret}/session`);
///     if (ending.get()) throw httpRefusal(503, "the session is ending");
///     throw httpRefusal(503, reason);
///   };
///   acceptHdrWithConfig(stream, callback, config);
/// }
/// ```
fn refuse_connection(
    stream: &Arc<TcpStream>,
    secret: &str,
    ending: &Arc<AtomicBool>,
    reason: &str,
) {
    if let Err(error) = stream.set_read_timeout(Some(CONNECTION_IO_TIMEOUT)) {
        warn!("failed to bound the AT Driver refusal read: {error}");
    }
    if let Err(error) = stream.set_write_timeout(Some(CONNECTION_IO_TIMEOUT)) {
        warn!("failed to bound the AT Driver refusal write: {error}");
    }
    let expected_path = format!("/{secret}/session");
    let ending = Arc::clone(ending);
    let reason = reason.to_string();
    let wrapped = TcpConnectionStream::already_bounded(Arc::clone(stream));
    match accept_hdr_with_config(
        wrapped,
        move |request: &HandshakeRequest,
              _response: HandshakeResponse|
              -> std::result::Result<HandshakeResponse, ErrorResponse> {
            if let Err(refusal) = guard_request(request, &expected_path) {
                return Err(refusal);
            }
            if ending.load(Ordering::Relaxed) {
                return Err(http_refusal(
                    StatusCode::SERVICE_UNAVAILABLE,
                    "the AT Driver session is ending",
                ));
            }
            return Err(http_refusal(StatusCode::SERVICE_UNAVAILABLE, &reason));
        },
        Some(websocket_config()),
    ) {
        Ok(_accepted) => {}
        Err(HandshakeError::Failure(Error::Http(_refusal))) => {}
        Err(HandshakeError::Failure(error)) => {
            warn!("AT Driver refusal handshake failed: {error}");
            if !matches!(error, Error::Io(_)) {
                let mut writer: &TcpStream = stream.as_ref();
                write_http_refusal(
                    &mut writer,
                    StatusCode::BAD_REQUEST,
                    "the AT Driver WebSocket opening request was not valid",
                );
            }
        }
        Err(HandshakeError::Interrupted(mut middle)) => {
            let mut writer = middle.get_mut().get_mut();
            write_http_refusal(
                &mut writer,
                StatusCode::REQUEST_TIMEOUT,
                &format!(
                    "the AT Driver WebSocket opening request was not complete within {CONNECTION_IO_TIMEOUT:?}"
                ),
            );
        }
    }
}

/// Binds the AT Driver listener on `127.0.0.1:port`.
///
/// What:
///      `pub fn bind_loopback(port: u16) -> Result<TcpListener>`.
/// Why:
///      Binding synchronously lets startup report the exact address on failure.
///
/// # Errors
///
/// Fails with the address in the message when the port cannot be bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bindLoopback = (port: number) => net.createServer().listen(port, "127.0.0.1");
/// ```
pub fn bind_loopback(port: u16) -> Result<TcpListener> {
    return with_message(
        TcpListener::bind((Ipv4Addr::LOCALHOST, port)),
        format_args!("binding the AT Driver listener on 127.0.0.1:{port}"),
    );
}
