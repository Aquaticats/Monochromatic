//! Accepting loopback WebSocket connections and passing their traffic to the main thread.
//!
//! The listener thread accepts on `127.0.0.1`,
//! and hands every connection to the tungstenite-backed connection thread,
//! which refuses a wrong path with `404`,
//! refuses any `Origin` header with `403`,
//! and then moves complete messages and queued answers through the existing `AtDriverEvent`
//! and `Outbound` boundary.

/// The lazy error helper avoids a closure for the bind failure.
use crate::lazy_error_text::with_message;
/// Error context and the result channel.
use anyhow::{
    Context,
    Result,
};
/// The local bind address type and listening socket.
use std::net::{
    Ipv4Addr,
    TcpListener,
};
/// The bounded channel between the main thread and one connection's writer thread.
use std::sync::mpsc::SyncSender;
/// The atomic stop flag and its ordering.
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

/// The calloop channel sender that carries connection events to the main thread.
use smithay::reexports::calloop::channel::Sender as CalloopSender;

/// The tungstenite-backed connection handshake and message loop.
use super::websocket_connection::serve_connection;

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
///      One background thread accepts every loopback connection,
///  and starts its tungstenite owner thread.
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
                    .spawn(move || {
                        serve_connection(stream, connection_secret, connection, connection_events)
                    });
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
