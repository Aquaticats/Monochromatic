//! Accepting loopback WebSocket connections and passing their traffic to the main thread.
//!
//! The listener thread accepts on `127.0.0.1`,
//! and hands every connection to the tungstenite-backed connection thread,
//! which refuses a wrong path with `404`,
//! refuses any `Origin` header with `403`,
//! refuses an ending session or one whose compositor does not take it with `503`,
//! and then moves complete messages and queued answers through the existing `AtDriverEvent`
//! and `Outbound` boundary.

/// The tungstenite-backed connection handshake,
/// refusal,
/// and message loop.
use super::websocket_connection::{
    refuse_connection,
    serve_connection,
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
/// The error kind used to tell a nonblocking accept from a failure.
use std::io::ErrorKind;
/// The local bind address type,
/// shutdown mode,
/// and loopback listener type.
use std::net::{
    Ipv4Addr,
    Shutdown,
    TcpListener,
};
/// The raw descriptor accessor used to ask whether a client waits.
use std::os::fd::AsRawFd;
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

/// What:
///  One open file kept in reserve for a full descriptor table.
/// Why:
///  The listener gives the reserved place up only for a waiting client
///  and keeps the refused client's number as the next reserve.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OpenFileInReserve } from '@monochromatic-dev/open-file-kept-in-reserve/ts';
/// ```
use monochromatic_open_file_kept_in_reserve::{
    OpenFileInReserve,
    no_open_file_is_left,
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
    let mut reserve: Option<OpenFileInReserve> = OpenFileInReserve::open().ok();
    while !stop.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, _address)) => {
                if reserve.is_none() {
                    reserve = OpenFileInReserve::open().ok();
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
            Err(error) if no_open_file_is_left(&error) => {
                refuse_when_no_file_is_left(&listener, reserve.as_ref(), &secret, &ending);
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

/// Says whether a client already waits in the listener's queue.
///
/// What:
///      `fn a_client_is_waiting(listener: &TcpListener) -> bool`.
///  Polls the listening descriptor with no wait and answers whether it is readable.
/// Why:
///      Linux answers `accept` with `EMFILE` before it looks whether a client waits,
///  so the door asks first and keeps its reserve when nobody is there.
fn a_client_is_waiting(listener: &TcpListener) -> bool {
    let mut watched = libc::pollfd {
        fd: listener.as_raw_fd(),
        events: libc::POLLIN,
        revents: 0,
    };
    // SAFETY: `poll` reads the one local `pollfd` and writes only into its `revents`.
    let polled = unsafe { libc::poll(&raw mut watched, 1, 0) };
    return polled > 0 && watched.revents & libc::POLLIN != 0;
}

/// Takes the AT Driver reserve back while one place is free and logs a failure.
///
/// What:
///      `fn take_the_reserve_back(reserve: &OpenFileInReserve) -> bool`.
///  Duplicates the standing file into the held place and logs when no place is free.
/// Why:
///      A refuse pass that found nobody waiting restores its reserve at once.
fn take_the_reserve_back(reserve: &OpenFileInReserve) -> bool {
    return match reserve.take_back() {
        Ok(true) => true,
        Ok(false) => {
            warn!("the AT Driver reserve could not be taken back: no file descriptor is free");
            false
        }
        Err(error) => {
            warn!("the AT Driver reserve could not be taken back: {error}");
            false
        }
    };
}

/// Frees the reserved descriptor to accept one client and tell it no descriptor is left.
///
/// What:
///      `fn refuse_when_no_file_is_left(listener, reserve, secret, ending)`.
///  Gives one waiting client the reserved place,
///  reads its request and writes the HTTP refusal,
///  and keeps that client's descriptor as the next reserve.
/// Why:
///      At the open-file limit accept fails;
///  keeping the refused stream's slot as the reserve avoids a window where another thread takes
///  the freed slot before the reserve is opened again.
///  A pass that finds nobody waiting keeps the reserve and pauses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseWhenNoFileIsLeft(listener, reserve, secret, ending) {
///   if (!reserve.isHeld()) reserve.takeBack();
///   if (!clientWaits(listener)) { sleep(10); return; }
///   reserve.giveUp();
///   const client = listener.accept();
///   refuseConnection(client, secret, ending, "no file descriptor left");
///   reserve.keepNumberOf(client);
/// }
/// ```
fn refuse_when_no_file_is_left(
    listener: &TcpListener,
    reserve: Option<&OpenFileInReserve>,
    secret: &str,
    ending: &Arc<AtomicBool>,
) {
    let Some(kept_file) = reserve else {
        warn!("AT Driver has no open file left and no reserved one; asking again after a pause");
        std::thread::sleep(ACCEPT_RETRY_PAUSE);
        return;
    };
    if !kept_file.is_held() && !take_the_reserve_back(kept_file) {
        std::thread::sleep(ACCEPT_RETRY_PAUSE);
        return;
    }
    if !a_client_is_waiting(listener) {
        std::thread::sleep(ACCEPT_RETRY_PAUSE);
        return;
    }
    kept_file.give_up();
    match listener.accept() {
        Ok((accepted_stream, _address)) => {
            let shared_stream = Arc::new(accepted_stream);
            refuse_connection(
                &shared_stream,
                secret,
                ending,
                "the AT Driver endpoint has no open file left for another client",
            );
            match Arc::try_unwrap(shared_stream) {
                Ok(stream) => {
                    let _ = stream.shutdown(Shutdown::Both);
                    if let Err(error) = kept_file.keep_number_of(stream) {
                        warn!(
                            "keeping a reserve descriptor after an AT Driver refusal failed: {error}"
                        );
                    }
                }
                Err(shared) => {
                    let _ = shared.shutdown(Shutdown::Both);
                }
            }
        }
        Err(error) if error.kind() == ErrorKind::WouldBlock => {}
        Err(error) => {
            warn!("AT Driver accept failed while no file descriptor was left: {error}");
        }
    }
    if !kept_file.is_held() && !take_the_reserve_back(kept_file) {
        std::thread::sleep(ACCEPT_RETRY_PAUSE);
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
