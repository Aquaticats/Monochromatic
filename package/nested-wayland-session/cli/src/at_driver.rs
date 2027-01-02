//! Serving the W3C AT Driver Editor's Draft over WebSocket from a screen reader session.
//!
//! The endpoint is off unless `--at-driver PORT` names a port,
//! binds `127.0.0.1` only,
//! and requires a random per-session secret in the URL path (`/<secret>/session`).
//! Browser origins are refused by the tungstenite handshake callback.
//! Commands run on the compositor thread,
//! where the nested seat injects keys and the screen reader reads speech,
//! and a broken Orca,
//! registry,
//! or speech helper is always reported as an error.

/// The lazy error wrapper avoids a closure when inserting loop sources.
use crate::lazy_error_text::failed_error;
/// The compositor state that owns the endpoint.
use crate::state::Compositor;
/// Error context and the result channel.
use anyhow::{
    Context,
    Result,
};
/// The calloop loop handle and channel source.
use smithay::reexports::calloop::{
    LoopHandle,
    channel::channel,
    timer::Timer,
};
/// The per-connection outbound queue map.
use std::collections::HashMap;
/// The atomic stop flag shared with the listener thread.
use std::sync::Arc;
/// The shared stop flag's atomic operations.
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};
/// The bounded sender to one connection's writer thread.
use std::sync::mpsc::SyncSender;
/// Structured logging for the endpoint URL.
use tracing::info;

/// Response and event builders.
mod answers_and_events;
/// AT Driver method names,
/// error codes,
/// and command value types.
mod at_driver_commands;
/// The bounded JSON reader over `serde_json`'s value type.
mod bounded_json_parsing;
/// The connection message loop.
mod connection_message_loop;
/// Queuing responses and closing broken connections.
mod driver_connection_answers;
/// Connection event handling and command dispatch.
mod driver_event_dispatch;
/// Interaction module commands.
mod interaction_commands;
/// The loopback listener and per-connection threads.
mod loopback_listener_and_connections;
/// Command validation from incoming JSON.
mod message_validation;
/// The random secret and identifier helpers.
mod random_secret_and_identifiers;
/// Helper health checks for the endpoint.
mod screen_reader_health;
/// Session creation and capability matching.
mod session_new_commands;
/// Settings module commands backed by Orca's D-Bus property.
mod settings_commands;
/// Captured speech polling and event emission.
mod speech_event_poll;
/// The bound-after-first-byte loopback stream wrapper.
mod tcp_connection_stream;
/// WebDriver raw-key mapping and key injection.
mod webdriver_keys_to_key_events;
/// Close frames,
/// error close codes,
/// and the close handshake.
mod websocket_close;
/// The single-owner tungstenite connection loop.
mod websocket_connection;
/// The tungstenite opening handshake with its path and origin refusals.
mod websocket_handshake;

/// The outbound message type queued for a connection writer.
pub use loopback_listener_and_connections::Outbound;
/// The bound on one AT Driver connection handshake and close exchange,
/// re-exported for the built-artifact tests.
pub use websocket_close::CONNECTION_IO_TIMEOUT;

/// The active AT Driver session.
///
/// What:
///      `struct ActiveSession { connection: u64, event_sequence: u64 }`.
///  Holds the connection number that owns the session and the last speech sequence already handled.
/// Why:
///      The draft allows one active session,
///  bound to the WebSocket connection that created it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ActiveSession = { connection: number; eventSequence: number };
/// ```
struct ActiveSession {
    /// The connection number that created and owns this session.
    connection: u64,
    /// The last recorded speech sequence seen by this session.
    event_sequence: u64,
}

/// The running AT Driver endpoint owned by a screen reader session.
///
/// What:
///      `pub struct AtDriver { ... }`.
///  Holds the open connection queues,
///  the one active session,
///  and the stop flag for the listener thread.
/// Why:
///      Dropping it stops accepting new connections when the session ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AtDriver {
///   connections: Map<number, Sender<Outbound>>;
///   activeSession?: ActiveSession;
///   stop: AtomicBoolean;
/// }
/// ```
pub struct AtDriver {
    /// Outbound queues of connections that completed the handshake.
    connections: HashMap<u64, SyncSender<Outbound>>,
    /// The one active session,
    ///  if any.
    active_session: Option<ActiveSession>,
    /// Shared flag the listener thread checks between accepts.
    stop: Arc<AtomicBool>,
}

/// Starting the endpoint on a loopback port.
impl AtDriver {
    /// Binds `127.0.0.1:port`,
    ///  generates the secret and URL,
    ///  and starts the listener plus event-loop sources.
    ///
    /// What:
    ///      `pub fn start(loop_handle: &LoopHandle<Compositor>, port: u16, ending: Arc<AtomicBool>) -> Result<Self>`.
    ///  Registers the connection channel source and the repeating speech poll timer,
    ///  then spawns the accept thread with the session's shared ending flag.
    /// Why:
    ///      Startup must fail if the port is busy or the secret cannot be generated,
    ///  before the session runs,
    ///  and a quitting session must refuse a new AT Driver client with an HTTP answer.
    ///
    /// # Errors
    ///
    /// Fails when binding `127.0.0.1:port`,
    ///  generating the secret,
    ///  registering the loop sources,
    ///  or spawning the listener fails.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function start(loopHandle, port, ending): AtDriver {
    ///   const listener = bind("127.0.0.1", port);
    ///   const secret = randomSecret();
    ///   const url = `ws://127.0.0.1:${port}/${secret}/session`;
    ///   registerChannel(loopHandle, onEvent); registerTimer(loopHandle, onPoll);
    ///   spawnAcceptLoop(listener, secret, ending); console.info(`AT Driver endpoint ready at ${url}`);
    ///   return new AtDriver(listener, url);
    /// }
    /// ```
    pub fn start(
        loop_handle: &LoopHandle<Compositor>,
        port: u16,
        ending: Arc<AtomicBool>,
    ) -> Result<Self> {
        let listener = loopback_listener_and_connections::bind_loopback(port)?;
        let secret = random_secret_and_identifiers::random_secret()
            .context("generating the AT Driver session secret")?;
        let url = format!("ws://127.0.0.1:{port}/{secret}/session");
        let (sender, channel) = channel();
        let inserted = loop_handle.insert_source(channel, driver_event_dispatch::on_event);
        failed_error(inserted, "registering the AT Driver channel source failed")?;
        let timer_inserted = loop_handle.insert_source(
            Timer::from_duration(speech_event_poll::SPEECH_EVENT_POLL_INTERVAL),
            speech_event_poll::on_poll,
        );
        failed_error(timer_inserted, "registering the AT Driver timer failed")?;
        let stop = Arc::new(AtomicBool::new(false));
        loopback_listener_and_connections::spawn_listener(
            listener,
            secret,
            sender,
            Arc::clone(&stop),
            ending,
        )
        .context("starting the AT Driver listener")?;
        info!("serving the W3C AT Driver over WebSocket at {url}");
        return Ok(Self {
            connections: HashMap::new(),
            active_session: None,
            stop,
        });
    }
}

/// Stopping the listener thread when the session ends.
impl Drop for AtDriver {
    /// Raises the stop flag the accept loop checks.
    ///
    /// What:
    ///      `fn drop(&mut self)`.
    /// Why:
    ///      A session that ends should stop accepting new loopback connections promptly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// dispose() { this.stop.set(true); }
    /// ```
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}
