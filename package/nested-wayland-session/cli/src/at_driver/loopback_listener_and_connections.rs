//! Accepting loopback WebSocket connections and moving frames between TCP and the main thread.
//!
//! The listener thread accepts on `127.0.0.1` and checks each opening handshake before a WebSocket is created:
//! a request carrying an `Origin` header is refused with `403`,
//! and a request whose target is not `/<secret>/session` is refused with `404`.
//! Each accepted connection runs a reader thread that forwards messages to the compositor's
//! event loop and a writer thread that sends responses,
//! events,
//! pongs,
//! and close frames back.

/// The bounded channel between the main thread and one connection's writer thread.
use std::sync::mpsc::{
    SyncSender,
    sync_channel,
};
/// The atomic stop flag and its ordering.
use std::sync::{
    Arc,
    atomic::{
        AtomicBool,
        Ordering,
    },
};
/// The local bind address type and listening socket.
use std::net::{
    Ipv4Addr,
    TcpListener,
    TcpStream,
};
/// The duration and thread builder for connection timeouts and named threads.
use std::time::Duration;
/// Error context and the result channel.
use anyhow::{
    Context,
    Result,
};
/// The lazy error helper avoids a closure for the bind failure.
use crate::lazy_error_text::with_message;

/// Logging macros for connection and listener failures.
use tracing::warn;

/// The calloop channel sender that carries connection events to the main thread.
use smithay::reexports::calloop::channel::Sender as CalloopSender;

/// The HTTP opening handshake helpers.
use super::websocket_http_handshake::{
    HttpRequest,
    read_http_request,
    websocket_accept,
    write_http_refusal,
    write_upgrade_accept,
};
/// The per-connection frame reader and writer loops.
use super::websocket_connection_io::{
    reader_loop,
    writer_loop,
};
/// The constant-time path secret comparison.
use super::random_secret_and_identifiers::constant_time_equal;

/// One message the main thread sends to a connection's writer thread.
///
/// What:
///      `pub enum Outbound { Text(String), Pong(Vec<u8>), Close { code: u16, reason: String } }`.
/// Why:
///      The main thread never touches a client socket directly;
///  it queues response text,
///  pongs,
///  or a close frame for the writer thread.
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
    /// A WebSocket upgrade completed.
    Connected {
        /// Unique number of this connection.
        connection: u64,
        /// Queue to the connection's writer thread.
        outbound: SyncSender<Outbound>,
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

/// How long one connection's HTTP read or frame write may block.
///
/// What:
///      `const CONNECTION_IO_TIMEOUT: Duration = Duration::from_secs(5);`.
/// Why:
///      A stalled local client must not hold a connection thread forever,
///  and the handshake is a few hundred bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONNECTION_IO_TIMEOUT_MS = 5000;
/// ```
const CONNECTION_IO_TIMEOUT: Duration = Duration::from_secs(5);

/// Binds the loopback listener and spawns the accept thread.
///
/// What:
///      `pub fn spawn_listener(listener, secret, events, stop) -> Result<()>`.
///  The listener arrives already bound to `127.0.0.1:port`;
///  this sets it nonblocking and spawns the thread.
/// Why:
///      Binding synchronously lets startup report a busy port before the compositor runs.
///
/// # Errors
///
/// Fails when the listener cannot enter nonblocking mode or the thread cannot spawn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function spawnListener(listener: TcpListener, secret: string, events: ChannelSender, stop: AtomicBoolean): void {
///   listener.setBlocking(false); spawn(acceptLoop, ...);
/// }
/// ```
pub fn spawn_listener(
    listener: TcpListener,
    secret: String,
    events: CalloopSender<AtDriverEvent>,
    stop: Arc<AtomicBool>,
) -> Result<()> {
    listener
        .set_nonblocking(true)
        .context("setting the AT Driver listener nonblocking")?;
    std::thread::Builder::new()
        .name("nws-at-driver".to_string())
        .spawn(move || accept_loop(listener, secret, events, stop))
        .context("spawning the AT Driver listener thread")?;
    return Ok(());
}

/// Runs the listener loop until the session sets the stop flag.
///
/// What:
///      `fn accept_loop(listener, secret, events, stop)`.
/// Why:
///      One background thread accepts every loopback connection and starts its reader and writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function acceptLoop(listener, secret, events, stop) {
///   while (!stop.get()) { try { const client = listener.accept(); spawnConnection(client, ...); } catch { sleep(10); } }
/// }
/// ```
fn accept_loop(
    listener: TcpListener,
    secret: String,
    events: CalloopSender<AtDriverEvent>,
    stop: Arc<AtomicBool>,
) {
    let mut next_connection: u64 = 1;
    while !stop.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, _address)) => {
                let connection = next_connection;
                next_connection = next_connection.wrapping_add(1);
                let connection_secret = secret.clone();
                let connection_events = events.clone();
                let spawn = std::thread::Builder::new()
                    .name(format!("nws-at-driver-{connection}"))
                    .spawn(move || serve_connection(stream, connection_secret, connection, connection_events));
                if let Err(spawn_error) = spawn {
                    warn!("failed to spawn an AT Driver connection thread: {spawn_error}");
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(ACCEPT_RETRY_PAUSE);
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(error) => {
                warn!("AT Driver listener accept failed: {error}; retrying");
                std::thread::sleep(ACCEPT_RETRY_PAUSE);
            }
        }
    }
}

/// Whether a `Connection` header names the WebSocket upgrade token.
///
/// What:
///      `fn header_has_token(request: &HttpRequest, name: &str, token: &str) -> bool`.
/// Why:
///      RFC 6455 allows `Connection: keep-alive, Upgrade`,
///  so the token must be matched in a comma-separated list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const headerHasToken = (request, name, token) =>
///   (request.header(name) ?? "").split(",").some(part => part.trim().toLowerCase() === token.toLowerCase());
/// ```
fn header_has_token(
    request: &HttpRequest,
    name: &str,
    token: &str,
) -> bool {
    let Some(value) = request.header(name) else {
        return false;
    };
    for part in value.split(',') {
        if part.trim().eq_ignore_ascii_case(token) {
            return true;
        }
    }
    return false;
}

/// Validates the opening handshake against the secret and origin policy,
///  returning the upgrade accept value or the refusal to send.
///
/// What:
///      `fn validate_handshake(request, secret) -> Result<String, (&'static str, &'static str)>`.
///  Refuses any request with an `Origin` header with `403`,
///  and any request whose target is not `/<secret>/session` with `404`.
/// Why:
///      The accepted decision requires a secret in the URL and refuses browser origins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function validateHandshake(request, secret): string | { status, body } { ... }
/// ```
fn validate_handshake(
    request: &HttpRequest,
    secret: &str,
) -> std::result::Result<String, (&'static str, &'static str)> {
    if request.header("origin").is_some() {
        return Err(("403 Forbidden", "browser origins are refused"));
    }
    if request.method != "GET" {
        return Err(("405 Method Not Allowed", "only GET is allowed"));
    }
    let expected_target = format!("/{secret}/session");
    if !constant_time_equal(&request.target, &expected_target) {
        return Err(("404 Not Found", "not found"));
    }
    let Some(upgrade) = request.header("upgrade") else {
        return Err(("400 Bad Request", "missing Upgrade: websocket"));
    };
    if !upgrade.eq_ignore_ascii_case("websocket") {
        return Err(("400 Bad Request", "Upgrade is not websocket"));
    }
    if !header_has_token(request, "connection", "upgrade") {
        return Err(("400 Bad Request", "Connection does not name Upgrade"));
    }
    let Some(version) = request.header("sec-websocket-version") else {
        return Err(("400 Bad Request", "missing Sec-WebSocket-Version"));
    };
    if version != "13" {
        return Err(("400 Bad Request", "Sec-WebSocket-Version must be 13"));
    }
    let Some(key) = request.header("sec-websocket-key") else {
        return Err(("400 Bad Request", "missing Sec-WebSocket-Key"));
    };
    if key.is_empty() {
        return Err(("400 Bad Request", "empty Sec-WebSocket-Key"));
    }
    return Ok(websocket_accept(key));
}

/// Serves one accepted TCP connection from handshake through WebSocket close.
///
/// What:
///      `fn serve_connection(stream, secret, connection, events)`.
/// Why:
///      The handshake refusal happens before the main thread hears about a connection,
///  so refused probes never create a session or a writer thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serveConnection(stream, secret, connection, events) {
///   const request = readHttpRequest(stream);
///   const accept = validateHandshake(request, secret);
///   if (accept.error) { writeHttpRefusal(stream, accept.status, accept.body); return; }
///   writeUpgradeAccept(stream, accept); spawnWriter(stream, outboundRx); events.send(...); readerLoop(stream);
/// }
/// ```
fn serve_connection(
    mut stream: TcpStream,
    secret: String,
    connection: u64,
    events: CalloopSender<AtDriverEvent>,
) {
    if let Err(error) = stream.set_read_timeout(Some(CONNECTION_IO_TIMEOUT)) {
        warn!("failed to bound the AT Driver handshake read: {error}");
        return;
    }
    if let Err(error) = stream.set_write_timeout(Some(CONNECTION_IO_TIMEOUT)) {
        warn!("failed to bound the AT Driver handshake write: {error}");
        return;
    }
    let request = match read_http_request(&mut stream) {
        Ok(parsed) => parsed,
        Err(message) => {
            let _ = write_http_refusal(&mut stream, "400 Bad Request", &message);
            return;
        }
    };
    let accept = match validate_handshake(&request, &secret) {
        Ok(value) => value,
        Err((status, body)) => {
            let _ = write_http_refusal(&mut stream, status, body);
            return;
        }
    };
    if let Err(error) = write_upgrade_accept(&mut stream, &accept) {
        warn!("failed to write the AT Driver WebSocket upgrade: {error}");
        return;
    }
    if let Err(error) = stream.set_read_timeout(None) {
        warn!("failed to clear the AT Driver read timeout: {error}");
        return;
    }
    let write_stream = match stream.try_clone() {
        Ok(cloned) => cloned,
        Err(error) => {
            warn!("failed to clone the AT Driver connection stream: {error}");
            return;
        }
    };
    let (outbound_sender, outbound_receiver) = sync_channel::<Outbound>(64);
    let writer_spawn = std::thread::Builder::new()
        .name(format!("nws-at-driver-{connection}-write"))
        .spawn(move || writer_loop(write_stream, outbound_receiver));
    if let Err(error) = writer_spawn {
        warn!("failed to spawn the AT Driver writer thread: {error}");
        return;
    }
    if events
        .send(AtDriverEvent::Connected {
            connection,
            outbound: outbound_sender.clone(),
        })
        .is_err()
    {
        return;
    }
    reader_loop(
        &mut stream,
        &outbound_sender,
        &events,
        connection,
    );
    let _ = events.send(AtDriverEvent::Closed {
        connection,
    });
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
