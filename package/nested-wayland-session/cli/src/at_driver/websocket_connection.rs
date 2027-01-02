//! Serving one accepted AT Driver connection through `tungstenite`.
//!
//! One thread owns the `WebSocket<TcpConnectionStream>`,
//! checks the outbound queue between short-timeout reads,
//! passes complete messages to the compositor thread,
//! and answers ping,
//! close,
//! and protocol failures with the right close codes.
//! The opening handshake and close helpers live in sibling files.

/// The connection event and outbound message boundary owned by the listener module.
use super::loopback_listener_and_connections::{
    AtDriverEvent,
    Outbound,
};
/// The bound-after-first-byte stream wrapper.
use super::tcp_connection_stream::TcpConnectionStream;
/// The close-frame,
/// error-mapping,
/// and close-handshake helpers.
use super::websocket_close::{
    CONNECTION_IO_TIMEOUT,
    close_and_finish,
    close_for_read_error,
    drive_close_handshake,
    is_poll_timeout,
    send_close,
};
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
/// nonblocking receive errors,
/// and acknowledgement channel types.
use std::sync::mpsc::{
    Receiver,
    RecvTimeoutError,
    SyncSender,
    TryRecvError,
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
use std::time::{
    Duration,
    Instant,
};
/// Logging for connection failures.
use tracing::{
    error,
    warn,
};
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
/// The WebSocket owner type.
use tungstenite::protocol::WebSocket;
/// The close code type for close frames queued by the main thread.
use tungstenite::protocol::frame::coding::CloseCode;
/// The handshake entry point and its error type.
use tungstenite::{
    Error,
    HandshakeError,
    Message,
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

/// What applying one queued outbound message did to the connection.
///
/// What:
///      `enum OutboundAction { KeepOpen, CloseHandshake, Disconnect }`.
///  Named choices instead of a status code,
///  so a TS reader sees a string union.
/// Why:
///      The single-owner connection loop must know whether writing succeeded,
///  started a close handshake,
///  or lost the socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OutboundAction = "keepOpen" | "closeHandshake" | "disconnect";
/// ```
enum OutboundAction {
    /// The message was written and the connection stays open.
    KeepOpen,
    /// A close frame was sent and the handshake must finish.
    CloseHandshake,
    /// The socket or peer is gone.
    Disconnect,
}

/// Writes one queued outbound message to the owned WebSocket.
///
/// What:
///      `fn apply_outbound(websocket, message) -> OutboundAction`.
/// Why:
///      The compositor thread queues text,
///  pongs,
///  and closes through `Outbound`,
///  and all writes must happen on the one owner thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const applyOutbound = (websocket, message) => {
///   if (message.kind === "text") { websocket.sendText(message.text); return "keepOpen"; }
///   if (message.kind === "pong") { websocket.sendPong(message.payload); return "keepOpen"; }
///   websocket.close(message.code, message.reason); return "closeHandshake";
/// };
/// ```
fn apply_outbound(
    websocket: &mut WebSocket<TcpConnectionStream>,
    message: Outbound,
) -> OutboundAction {
    match message {
        Outbound::Text(text) => {
            if let Err(send_error) = websocket.send(Message::Text(text.into())) {
                error!("failed to write an AT Driver text frame: {send_error}");
                return OutboundAction::Disconnect;
            }
            return OutboundAction::KeepOpen;
        }
        Outbound::Pong(payload) => {
            if let Err(send_error) = websocket.send(Message::Pong(payload.into())) {
                error!("failed to write an AT Driver pong frame: {send_error}");
                return OutboundAction::Disconnect;
            }
            return OutboundAction::KeepOpen;
        }
        Outbound::Close {
            code,
            reason,
        } => {
            send_close(websocket, CloseCode::from(code), &reason);
            return OutboundAction::CloseHandshake;
        }
    }
}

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
///   const callback = (request, response) => {
///     guardRequest(request, `/${secret}/session`);
///     if (ending.get()) throw httpRefusal(503, "the session is ending");
///     const [ackSender, ackReceiver] = channel(1);
///     events.send({ kind: "connected", connection, outbound: outboundSender, acknowledged: ackSender });
///     ackReceiver.recvTimeout(EVENT_LOOP_WAIT_BOUND);
///     return response;
///   };
///   const websocket = acceptHdrWithConfig(stream, callback, config);
///   connectionLoop(websocket, outboundReceiver, events, connection);
///   events.send({ kind: "closed", connection });
/// }
/// ```
pub(super) fn serve_connection(
    stream: Arc<TcpStream>,
    secret: String,
    connection: u64,
    events: CalloopSender<AtDriverEvent>,
    ending: Arc<AtomicBool>,
) {
    if let Err(error) = stream.set_write_timeout(Some(CONNECTION_IO_TIMEOUT)) {
        warn!("failed to bound the AT Driver handshake write: {error}");
        return;
    }
    let (outbound_sender, outbound_receiver): (SyncSender<Outbound>, Receiver<Outbound>) =
        sync_channel(OUTBOUND_QUEUE_CAPACITY);
    let registered = Arc::new(AtomicBool::new(false));
    let expected_path = format!("/{secret}/session");
    let callback_events = events.clone();
    let callback_registered = Arc::clone(&registered);
    let callback_ending = Arc::clone(&ending);
    let callback = move |request: &HandshakeRequest, response: HandshakeResponse| {
        if let Err(refusal) = guard_request(request, &expected_path) {
            return Err(refusal);
        }
        if callback_ending.load(Ordering::Relaxed) {
            return Err(http_refusal(
                StatusCode::SERVICE_UNAVAILABLE,
                "the AT Driver session is ending",
            ));
        }
        let (acknowledged_sender, acknowledged_receiver) = sync_channel::<()>(1);
        if callback_events
            .send(AtDriverEvent::Connected {
                connection,
                outbound: outbound_sender,
                acknowledged: acknowledged_sender,
            })
            .is_err()
        {
            return Err(http_refusal(
                StatusCode::SERVICE_UNAVAILABLE,
                "the AT Driver compositor is shutting down",
            ));
        }
        callback_registered.store(true, Ordering::Release);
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
    };
    let wrapped = TcpConnectionStream::new(Arc::clone(&stream));
    let handshake_result = accept_hdr_with_config(wrapped, callback, Some(websocket_config()));
    let mut websocket = match handshake_result {
        Ok(accepted) => accepted,
        Err(HandshakeError::Failure(Error::Http(refusal))) => {
            // What: tungstenite already wrote the callback's refusal response before returning this error.
            // Why: Refused probes are normal, so no warning is logged for them.
            let _ = refusal;
            tell_closed_if_registered(&events, connection, &registered);
            return;
        }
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
            tell_closed_if_registered(&events, connection, &registered);
            return;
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
            tell_closed_if_registered(&events, connection, &registered);
            return;
        }
    };
    if let Err(error) = websocket
        .get_mut()
        .set_read_timeout(Some(CONNECTION_POLL_INTERVAL))
    {
        warn!("failed to set the AT Driver poll timeout: {error}");
        tell_closed_if_registered(&events, connection, &registered);
        return;
    }
    connection_loop(&mut websocket, &outbound_receiver, &events, connection);
    tell_closed_if_registered(&events, connection, &registered);
}

/// Reads messages and drains the outbound queue for one connection until it closes.
///
/// What:
///      `fn connection_loop(websocket, receiver, events, connection)`.
/// Why:
///      One thread owns the socket,
///  so it alternates between checking queued writes and reading with the short poll timeout,
///  forwarding text and binary messages to the compositor thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectionLoop(websocket, receiver, events, connection) {
///   for (;;) {
///     while ((message = receiver.tryRecv())) handleOutbound(websocket, message);
///     const result = websocket.read();
///     if (wouldBlock(result)) continue;
///     if (result.kind === "text") events.send({ kind: "text", connection, text: result.text });
///     ...
///   }
/// }
/// ```
fn connection_loop(
    websocket: &mut WebSocket<TcpConnectionStream>,
    receiver: &Receiver<Outbound>,
    events: &CalloopSender<AtDriverEvent>,
    connection: u64,
) {
    loop {
        loop {
            match receiver.try_recv() {
                Ok(message) => match apply_outbound(websocket, message) {
                    OutboundAction::KeepOpen => {}
                    OutboundAction::CloseHandshake => {
                        drive_close_handshake(websocket, Instant::now() + CONNECTION_IO_TIMEOUT);
                        return;
                    }
                    OutboundAction::Disconnect => return,
                },
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return,
            }
        }
        match websocket.read() {
            Ok(Message::Text(text)) => {
                if events
                    .send(AtDriverEvent::Text {
                        connection,
                        text: text.to_string(),
                    })
                    .is_err()
                {
                    return;
                }
            }
            Ok(Message::Binary(_payload)) => {
                if events
                    .send(AtDriverEvent::Binary {
                        connection,
                    })
                    .is_err()
                {
                    return;
                }
            }
            Ok(Message::Ping(_payload)) => {
                if let Err(flush_error) = websocket.flush() {
                    if !matches!(flush_error, Error::ConnectionClosed | Error::AlreadyClosed) {
                        error!("failed to flush an AT Driver pong: {flush_error}");
                    }
                    return;
                }
            }
            Ok(Message::Pong(_payload)) => {}
            Ok(Message::Close(_close)) => {
                drive_close_handshake(websocket, Instant::now() + CONNECTION_IO_TIMEOUT);
                return;
            }
            Ok(Message::Frame(_frame)) => {}
            Err(Error::Io(io_error)) if is_poll_timeout(&io_error) => {}
            Err(Error::Io(_io_error)) => return,
            Err(Error::ConnectionClosed | Error::AlreadyClosed) => return,
            Err(read_error) => {
                match close_for_read_error(&read_error) {
                    Some((code, reason)) => close_and_finish(websocket, code, reason),
                    None => {
                        warn!("AT Driver WebSocket read failed: {read_error}");
                    }
                }
                return;
            }
        }
    }
}

/// Unit tests for the tungstenite-backed connection.
#[cfg(test)]
#[path = "websocket_connection_tests.rs"]
mod tests;
