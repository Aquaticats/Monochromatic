//! Serving one accepted AT Driver connection through `tungstenite`.
//!
//! One thread owns the `WebSocket<TcpConnectionStream>`,
//! checks the outbound queue between short-timeout reads,
//! passes complete messages to the compositor thread,
//! and answers ping,
//! close,
//! and protocol failures with the right close codes.
//! The opening handshake and close helpers live in sibling files.

/// The connection message loop.
use super::connection_message_loop::connection_loop;
/// The connection event and outbound message boundary owned by the listener module.
use super::loopback_listener_and_connections::{
    AtDriverEvent,
    Outbound,
};
/// The bound-after-first-byte stream wrapper.
use super::tcp_connection_stream::TcpConnectionStream;
/// The bound on one connection handshake and refusal exchange.
use super::websocket_close::CONNECTION_IO_TIMEOUT;
/// The handshake guard,
/// refusal builder,
/// raw refusal writer,
/// and bounded WebSocket configuration.
use super::websocket_handshake::{
    guard_request,
    http_refusal,
    websocket_config,
    write_http_refusal,
};
/// The bound the connection waits for the compositor event loop.
use crate::control::EVENT_LOOP_WAIT_BOUND;
/// The calloop channel sender that carries connection events to the main thread.
use smithay::reexports::calloop::channel::Sender as CalloopSender;
/// The loopback stream type.
use std::net::TcpStream;
/// The bounded outbound queue receiver,
/// timeout error,
/// and acknowledgement channel types.
use std::sync::mpsc::{
    Receiver,
    RecvTimeoutError,
    SyncSender,
    sync_channel,
};
/// Shared ownership and the connection's atomic abort flag.
use std::sync::{
    Arc,
    atomic::{
        AtomicBool,
        Ordering,
    },
};
/// The poll interval type.
use std::time::Duration;
/// Logging for handshake failures.
use tracing::warn;
/// The handshake callback trait,
/// request,
/// response,
/// and refusal types.
use tungstenite::handshake::server::{
    Callback,
    ErrorResponse,
    Request as HandshakeRequest,
    Response as HandshakeResponse,
};
/// The HTTP status codes used in refusals.
use tungstenite::http::StatusCode;
/// The handshake entry point,
/// WebSocket owner,
/// and its error type.
use tungstenite::{
    Error,
    HandshakeError,
    WebSocket,
    accept_hdr_with_config,
};

/// How long a connection read waits before checking the outbound queue.
///
/// What:
///      `const CONNECTION_POLL_INTERVAL: Duration = Duration::from_millis(25);`.
/// Why:
///      One thread owns the socket,
///  so a short read timeout lets it deliver queued text and close frames promptly,
///  without a second writer thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONNECTION_POLL_INTERVAL_MS = 25;
/// ```
const CONNECTION_POLL_INTERVAL: Duration = Duration::from_millis(25);

/// Bounded outbound queue capacity per connection.
///
/// What:
///      `const OUTBOUND_QUEUE_CAPACITY: usize = 64;`.
/// Why:
///      Keeps the same bounded queue the endpoint used before,
///  so a stalled client cannot make the compositor thread queue without limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OUTBOUND_QUEUE_CAPACITY = 64;
/// ```
const OUTBOUND_QUEUE_CAPACITY: usize = 64;

/// Tells the compositor a registered connection ended,
///  when the connection thread reaches any exit after its `Connected` event.
///
/// What:
///      `fn tell_closed_if_registered(events, connection, registered)`.
/// Why:
///      A refused or closed handshake after `Connected` must remove its entry from the compositor map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tellClosedIfRegistered = (events, connection, registered) => {
///   if (registered.get()) events.send({ kind: "closed", connection });
/// };
/// ```
fn tell_closed_if_registered(
    events: &CalloopSender<AtDriverEvent>,
    connection: u64,
    registered: &AtomicBool,
) {
    if registered.load(Ordering::Acquire) {
        let _ = events.send(AtDriverEvent::Closed {
            connection,
        });
    }
}

/// What the opening handshake does when a request passes the path and origin guard.
///
/// What:
///      `enum OpeningDecision { Serve { .. }, Refuse { reason } }`.
/// Why:
///      One callback serves a connection for the compositor and another refuses it with `503`
///  while the door is under pressure,
///  so both take the request first and share the same guard and error answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OpeningDecision =
///   | { kind: "serve"; connection: number; events: Sender; outbound: Sender<Outbound>; registered: AtomicBoolean }
///   | { kind: "refuse"; reason: string };
/// ```
enum OpeningDecision {
    /// Hand the connection to the compositor and wait for its acknowledgement.
    Serve {
        /// Unique number of this connection.
        connection: u64,
        /// Queue to the connection's writer thread.
        outbound: SyncSender<Outbound>,
        /// Flag set once the compositor has taken the connection.
        registered: Arc<AtomicBool>,
        /// Channel carrying the connection event to the compositor.
        events: CalloopSender<AtDriverEvent>,
    },
    /// Refuse the connection with `503`.
    Refuse {
        /// The refusal body.
        reason: String,
    },
}

/// The tungstenite opening callback.
///
/// Guards the request,
/// then serves or refuses it.
///
/// What:
///      `struct Opening { expected_path: String, ending: Arc<AtomicBool>, decision: OpeningDecision }`.
/// Why:
///      `tungstenite` calls `on_request` once with the complete request,
///  so the refusal is written after the request is taken and the origin and secret path are checked first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Opening implements Callback {
///   onRequest(request, response) { guardRequest(request, this.expectedPath); ... }
/// }
/// ```
struct Opening {
    /// The only path the endpoint answers.
    expected_path: String,
    /// Shared flag the session raises when it is ending.
    ending: Arc<AtomicBool>,
    /// Whether to serve or refuse the connection.
    decision: OpeningDecision,
}

/// Answers the opening request by serving or refusing the connection.
impl Callback for Opening {
    /// Guards the request and answers it by serving or refusing.
    fn on_request(
        self,
        request: &HandshakeRequest,
        response: HandshakeResponse,
    ) -> std::result::Result<HandshakeResponse, ErrorResponse> {
        if let Err(refusal) = guard_request(request, &self.expected_path) {
            return Err(refusal);
        }
        if self.ending.load(Ordering::Relaxed) {
            return Err(http_refusal(
                StatusCode::SERVICE_UNAVAILABLE,
                "the AT Driver session is ending",
            ));
        }
        match self.decision {
            OpeningDecision::Refuse {
                reason,
            } => {
                return Err(http_refusal(StatusCode::SERVICE_UNAVAILABLE, &reason));
            }
            OpeningDecision::Serve {
                connection,
                outbound,
                registered,
                events,
            } => {
                let (acknowledged_sender, acknowledged_receiver) = sync_channel::<()>(1);
                if events
                    .send(AtDriverEvent::Connected {
                        connection,
                        outbound,
                        acknowledged: acknowledged_sender,
                    })
                    .is_err()
                {
                    return Err(http_refusal(
                        StatusCode::SERVICE_UNAVAILABLE,
                        "the AT Driver compositor is shutting down",
                    ));
                }
                registered.store(true, Ordering::Release);
                match acknowledged_receiver.recv_timeout(EVENT_LOOP_WAIT_BOUND) {
                    Ok(()) => return Ok(response),
                    Err(RecvTimeoutError::Timeout) => {
                        return Err(http_refusal(
                            StatusCode::SERVICE_UNAVAILABLE,
                            &format!(
                                "the AT Driver compositor did not take the connection within {EVENT_LOOP_WAIT_BOUND:?}"
                            ),
                        ));
                    }
                    Err(RecvTimeoutError::Disconnected) => {
                        return Err(http_refusal(
                            StatusCode::SERVICE_UNAVAILABLE,
                            "the AT Driver compositor dropped the connection before taking it",
                        ));
                    }
                }
            }
        }
    }
}

/// Runs the opening handshake and returns the WebSocket when one was opened.
///
/// What:
///      `fn opening_handshake(stream, secret, ending, decision, already_bounded) -> Option<WebSocket<TcpConnectionStream>>`.
///  Writes a `408` on an incomplete opening request,
///  a `400` on a malformed one,
///  and lets tungstenite write the callback's refusal.
/// Why:
///      Serving and refusing share the read bound,
///  guard,
///  ending check,
///  and error answers,
///  so only the callback's answer differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openingHandshake(stream, secret, ending, decision, alreadyBounded) {
///   const result = acceptHdrWithConfig(stream, new Opening(`/${secret}/session`, ending, decision), config);
///   return result.ok ? result.websocket : undefined;
/// }
/// ```
fn opening_handshake(
    stream: &Arc<TcpStream>,
    secret: &str,
    ending: &Arc<AtomicBool>,
    decision: OpeningDecision,
    already_bounded: bool,
) -> Option<WebSocket<TcpConnectionStream>> {
    if let Err(error) = stream.set_write_timeout(Some(CONNECTION_IO_TIMEOUT)) {
        warn!("failed to bound the AT Driver handshake write: {error}");
        return None;
    }
    if already_bounded {
        if let Err(error) = stream.set_read_timeout(Some(CONNECTION_IO_TIMEOUT)) {
            warn!("failed to bound the AT Driver refusal read: {error}");
        }
    }
    let expected_path = format!("/{secret}/session");
    let callback = Opening {
        expected_path,
        ending: Arc::clone(ending),
        decision,
    };
    let wrapped = if already_bounded {
        TcpConnectionStream::already_bounded(Arc::clone(stream))
    } else {
        TcpConnectionStream::new(Arc::clone(stream))
    };
    match accept_hdr_with_config(wrapped, callback, Some(websocket_config())) {
        Ok(websocket) => return Some(websocket),
        Err(HandshakeError::Failure(Error::Http(_refusal))) => return None,
        Err(HandshakeError::Failure(handshake_error)) => {
            warn!("AT Driver WebSocket handshake failed: {handshake_error}");
            if !matches!(handshake_error, Error::Io(_)) {
                let mut writer: &TcpStream = stream.as_ref();
                write_http_refusal(
                    &mut writer,
                    StatusCode::BAD_REQUEST,
                    "the AT Driver WebSocket opening request was not valid",
                );
            }
            return None;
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
            return None;
        }
    }
}

/// Reads one waiting client's request and writes an HTTP refusal on the accepting thread.
///
/// What:
///      `pub(super) fn refuse_connection(stream, secret, ending, reason)`.
///  Bounds the whole handshake,
///  guards the path and origin,
///  refuses an ending session,
///  and otherwise answers `503` with `reason`.
/// Why:
///      No further thread or file descriptor can take this connection,
///  and the request still lies unread on the socket until it is read here,
///  so the HTTP refusal reaches the client instead of being lost.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseConnection(stream, secret, ending, reason) {
///   openingHandshake(stream, secret, ending, { kind: "refuse", reason }, true);
/// }
/// ```
pub(super) fn refuse_connection(
    stream: &Arc<TcpStream>,
    secret: &str,
    ending: &Arc<AtomicBool>,
    reason: &str,
) {
    let _ = opening_handshake(
        stream,
        secret,
        ending,
        OpeningDecision::Refuse {
            reason: reason.to_string(),
        },
        true,
    );
}

/// Runs one connection's handshake and message loop on the connection thread.
///
/// What:
///      `pub(super) fn serve_connection(stream, secret, connection, events, ending)`.
/// Why:
///      The handshake callback refuses bad paths,
///  origins,
///  an ending session,
///  and a compositor that does not take the connection within `EVENT_LOOP_WAIT_BOUND`,
///  and the loop owns the single `WebSocket<TcpConnectionStream>` from upgrade through close.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serveConnection(stream, secret, connection, events, ending) {
///   const websocket = openingHandshake(stream, secret, ending, { kind: "serve", connection, events, outbound, registered }, false);
///   if (!websocket) { tellClosedIfRegistered(events, connection, registered); return; }
///   connectionLoop(websocket, outboundReceiver, events, connection);
///   tellClosedIfRegistered(events, connection, registered);
/// }
/// ```
pub(super) fn serve_connection(
    stream: Arc<TcpStream>,
    secret: String,
    connection: u64,
    events: CalloopSender<AtDriverEvent>,
    ending: Arc<AtomicBool>,
) {
    let (outbound_sender, outbound_receiver): (SyncSender<Outbound>, Receiver<Outbound>) =
        sync_channel(OUTBOUND_QUEUE_CAPACITY);
    let registered = Arc::new(AtomicBool::new(false));
    let opened = opening_handshake(
        &stream,
        &secret,
        &ending,
        OpeningDecision::Serve {
            connection,
            outbound: outbound_sender,
            registered: Arc::clone(&registered),
            events: events.clone(),
        },
        false,
    );
    let Some(mut websocket) = opened else {
        tell_closed_if_registered(&events, connection, &registered);
        return;
    };
    if let Err(error) = websocket
        .get_mut()
        .set_read_timeout(Some(CONNECTION_POLL_INTERVAL))
    {
        warn!("failed to set the AT Driver poll timeout: {error}");
        tell_closed_if_registered(&events, connection, &registered);
        return;
    }
    let _ = websocket.get_mut().take_received_bytes();
    connection_loop(&mut websocket, &outbound_receiver, &events, connection);
    tell_closed_if_registered(&events, connection, &registered);
}

/// Unit tests for the tungstenite-backed connection.
#[cfg(test)]
#[path = "websocket_connection_tests.rs"]
mod tests;
