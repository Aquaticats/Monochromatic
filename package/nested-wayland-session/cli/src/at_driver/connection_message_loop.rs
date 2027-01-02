//! Reading and writing one AT Driver WebSocket connection until it closes.
//!
//! The loop drains queued outbound messages,
//! passes complete text and binary messages to the compositor thread,
//! and closes a begun message or protocol failure within `CONNECTION_IO_TIMEOUT`.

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
/// The calloop channel sender that carries connection events to the main thread.
use smithay::reexports::calloop::channel::Sender as CalloopSender;
/// The bounded outbound queue receiver and nonblocking receive errors.
use std::sync::mpsc::{
    Receiver,
    TryRecvError,
};
/// The clock type for a begun message's deadline.
use std::time::Instant;
/// Logging for connection failures.
use tracing::{
    error,
    warn,
};
/// The WebSocket owner type.
use tungstenite::protocol::WebSocket;
/// The close code type for close frames queued by the main thread.
use tungstenite::protocol::frame::coding::CloseCode;
/// The WebSocket message type and read error type.
use tungstenite::{
    Error,
    Message,
};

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

/// Reads messages and drains the outbound queue for one connection until it closes.
///
/// What:
///      `pub(super) fn connection_loop(websocket, receiver, events, connection)`.
/// Why:
///      One thread owns the socket,
///  so it alternates between checking queued writes and reading with the short poll timeout,
///  forwarding text and binary messages to the compositor thread,
///  and closes a message whose first byte arrived but which did not finish within the bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectionLoop(websocket, receiver, events, connection) {
///   let partialDeadline = undefined;
///   for (;;) {
///     while ((message = receiver.tryRecv())) handleOutbound(websocket, message);
///     const result = websocket.read();
///     if (result.kind === "text") { partialDeadline = undefined; events.send({ kind: "text", connection, text: result.text }); }
///     ...
///     if (wouldBlock(result)) {
///       if (websocket.takeReceivedBytes() > 0 && !partialDeadline) partialDeadline = Date.now() + CONNECTION_IO_TIMEOUT;
///       if (partialDeadline && Date.now() >= partialDeadline) { closeAndFinish(websocket, 1002, "incomplete"); return; }
///     }
///   }
/// }
/// ```
pub(super) fn connection_loop(
    websocket: &mut WebSocket<TcpConnectionStream>,
    receiver: &Receiver<Outbound>,
    events: &CalloopSender<AtDriverEvent>,
    connection: u64,
) {
    let mut partial_message_deadline: Option<Instant> = None;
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
                let _ = websocket.get_mut().take_received_bytes();
                partial_message_deadline = None;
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
                let _ = websocket.get_mut().take_received_bytes();
                partial_message_deadline = None;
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
                let _ = websocket.get_mut().take_received_bytes();
                partial_message_deadline = None;
                if let Err(flush_error) = websocket.flush() {
                    if !matches!(flush_error, Error::ConnectionClosed | Error::AlreadyClosed) {
                        error!("failed to flush an AT Driver pong: {flush_error}");
                    }
                    return;
                }
            }
            Ok(Message::Pong(_payload)) => {
                let _ = websocket.get_mut().take_received_bytes();
                partial_message_deadline = None;
            }
            Ok(Message::Close(_close)) => {
                let _ = websocket.get_mut().take_received_bytes();
                partial_message_deadline = None;
                drive_close_handshake(websocket, Instant::now() + CONNECTION_IO_TIMEOUT);
                return;
            }
            Ok(Message::Frame(_frame)) => {
                let _ = websocket.get_mut().take_received_bytes();
                partial_message_deadline = None;
            }
            Err(Error::Io(io_error)) if is_poll_timeout(&io_error) => {
                let received = websocket.get_mut().take_received_bytes();
                if received != 0 && partial_message_deadline.is_none() {
                    partial_message_deadline = Some(Instant::now() + CONNECTION_IO_TIMEOUT);
                }
                if let Some(deadline) = partial_message_deadline {
                    if Instant::now() >= deadline {
                        close_and_finish(
                            websocket,
                            CloseCode::Protocol,
                            &format!(
                                "the AT Driver message was not complete within {CONNECTION_IO_TIMEOUT:?}"
                            ),
                        );
                        return;
                    }
                }
            }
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
