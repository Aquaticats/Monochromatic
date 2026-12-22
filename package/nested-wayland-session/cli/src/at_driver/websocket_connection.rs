//! Serving one accepted AT Driver connection through `tungstenite`.
//!
//! One thread owns the `WebSocket<TcpStream>`,
//! checks the outbound queue between short-timeout reads,
//! passes complete messages to the compositor thread,
//! and answers ping,
//! close,
//! and protocol failures with the right close codes.
//! The opening handshake and close helpers live in sibling files.

/// The loopback stream type.
use std::net::TcpStream;
/// The bounded outbound queue receiver and nonblocking receive errors.
use std::sync::mpsc::{
    Receiver,
    SyncSender,
    TryRecvError,
    sync_channel,
};
/// The poll interval type.
use std::time::{
    Duration,
    Instant,
};
/// The calloop channel sender that carries connection events to the main thread.
use smithay::reexports::calloop::channel::Sender as CalloopSender;
/// Logging for connection failures.
use tracing::{
    error,
    warn,
};
/// The handshake entry point and its error type.
use tungstenite::{
    Error,
    HandshakeError,
    Message,
    accept_hdr_with_config,
};
/// The WebSocket owner type.
use tungstenite::protocol::WebSocket;
/// The close code type for close frames queued by the main thread.
use tungstenite::protocol::frame::coding::CloseCode;
/// The connection event and outbound message boundary owned by the listener module.
use super::loopback_listener_and_connections::{
    AtDriverEvent,
    Outbound,
};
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
/// The handshake callback and bounded WebSocket configuration.
use super::websocket_handshake::{
    handshake_callback,
    websocket_config,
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
    websocket: &mut WebSocket<TcpStream>,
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

/// Runs one connection's handshake and message loop on the connection thread.
///
/// What:
///      `pub(super) fn serve_connection(stream, secret, connection, events)`.
/// Why:
///      The handshake callback refuses bad paths and origins,
///  before the main thread hears about a connection,
///  and the loop owns the single `WebSocket<TcpStream>` from upgrade through close.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serveConnection(stream, secret, connection, events) {
///   const websocket = acceptHdrWithConfig(stream, handshake(`/${secret}/session`), config);
///   const [outboundSender, outboundReceiver] = boundedChannel(64);
///   events.send({ kind: "connected", connection, outbound: outboundSender });
///   connectionLoop(websocket, outboundReceiver, events, connection);
///   events.send({ kind: "closed", connection });
/// }
/// ```
pub(super) fn serve_connection(
    stream: TcpStream,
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
    let callback = handshake_callback(&secret);
    let handshake_result = accept_hdr_with_config(stream, callback, Some(websocket_config()));
    let mut websocket = match handshake_result {
        Ok(accepted) => accepted,
        Err(HandshakeError::Failure(Error::Http(refusal))) => {
            // What: tungstenite already wrote the callback's `403` or `404` response before returning this error.
            // Why: Refused probes are normal, so no warning is logged for them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // The refusal response is already sent; just drop the connection.
            // ```
            let _ = refusal;
            return;
        }
        Err(HandshakeError::Failure(handshake_error)) => {
            warn!("AT Driver WebSocket handshake failed: {handshake_error}");
            return;
        }
        Err(HandshakeError::Interrupted(_)) => {
            warn!("AT Driver WebSocket handshake interrupted on a blocking stream");
            return;
        }
    };
    if let Err(error) = websocket
        .get_mut()
        .set_read_timeout(Some(CONNECTION_POLL_INTERVAL))
    {
        warn!("failed to set the AT Driver poll timeout: {error}");
        return;
    }
    let (outbound_sender, outbound_receiver): (SyncSender<Outbound>, Receiver<Outbound>) =
        sync_channel(OUTBOUND_QUEUE_CAPACITY);
    if events
        .send(AtDriverEvent::Connected {
            connection,
            outbound: outbound_sender,
        })
        .is_err()
    {
        return;
    }
    connection_loop(&mut websocket, &outbound_receiver, &events, connection);
    let _ = events.send(AtDriverEvent::Closed {
        connection,
    });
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
    websocket: &mut WebSocket<TcpStream>,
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
                        drive_close_handshake(
                            websocket,
                            Instant::now() + CONNECTION_IO_TIMEOUT,
                        );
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
