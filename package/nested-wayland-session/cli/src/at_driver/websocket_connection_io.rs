//! Reading and writing WebSocket frames for one accepted AT Driver connection.
//!
//! The reader reassembles text and binary messages and forwards them to the compositor thread;
//! the writer serializes text,
//! pong,
//! and close frames on one socket.

/// The bounded outbound queue receiver and sender for one connection.
use std::sync::mpsc::{
    Receiver,
    SyncSender,
};
/// The TCP stream type and shutdown mode.
use std::net::{
    Shutdown,
    TcpStream,
};
/// Logging for frame write failures.
use tracing::error;
/// The calloop channel sender that carries connection events to the main thread.
use smithay::reexports::calloop::channel::Sender as CalloopSender;

/// The connection event and outbound message types.
use super::loopback_listener_and_connections::{
    AtDriverEvent,
    Outbound,
};
/// The RFC 6455 frame helpers.
use super::websocket_frames::{
    FrameReadError,
    MAXIMUM_MESSAGE_BYTES,
    OPCODE_BINARY,
    OPCODE_CLOSE,
    OPCODE_CONTINUATION,
    OPCODE_PING,
    OPCODE_PONG,
    OPCODE_TEXT,
    close_payload,
    peer_close_code,
    read_client_frame,
    write_server_frame,
};

/// Runs a connection's reader loop and reassembles fragmented data messages.
///
/// What:
///      `fn reader_loop(stream, outbound, events, connection)`.
///  Forwards complete text and binary messages to the main thread,
///  answers pings,
///  and sends protocol close frames on framing errors.
/// Why:
///      `AtDriverEvent` carries whole messages,
///  so fragmentation ends here rather than in the protocol layer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readerLoop(stream, outbound, events, connection) { ... }
/// ```
pub(super) fn reader_loop(
    stream: &mut TcpStream,
    outbound: &SyncSender<Outbound>,
    events: &CalloopSender<AtDriverEvent>,
    connection: u64,
) {
    let mut fragmented_opcode: Option<u8> = None;
    let mut fragmented: Vec<u8> = Vec::new();
    loop {
        let frame = match read_client_frame(stream) {
            Ok(frame) => frame,
            Err(FrameReadError::Closed) => break,
            Err(FrameReadError::TooLarge) => {
                let _ = outbound.send(Outbound::Close {
                    code: 1009,
                    reason: "message too large".to_string(),
                });
                break;
            }
            Err(FrameReadError::Protocol(message)) => {
                let _ = outbound.send(Outbound::Close {
                    code: 1002,
                    reason: message,
                });
                break;
            }
        };
        match frame.opcode {
            OPCODE_PING => {
                if outbound.send(Outbound::Pong(frame.payload)).is_err() {
                    break;
                }
            }
            OPCODE_PONG => {}
            OPCODE_CLOSE => {
                let code = peer_close_code(&frame.payload);
                let _ = outbound.send(Outbound::Close {
                    code,
                    reason: String::new(),
                });
                break;
            }
            OPCODE_TEXT | OPCODE_BINARY => {
                if fragmented_opcode.is_some() {
                    let _ = outbound.send(Outbound::Close {
                        code: 1002,
                        reason: "new data frame during a fragmented message".to_string(),
                    });
                    break;
                }
                if frame.fin {
                    if !deliver_message(frame.opcode, frame.payload, outbound, events, connection) {
                        break;
                    }
                } else {
                    fragmented_opcode = Some(frame.opcode);
                    fragmented = frame.payload;
                }
            }
            OPCODE_CONTINUATION => {
                let Some(opcode) = fragmented_opcode else {
                    let _ = outbound.send(Outbound::Close {
                        code: 1002,
                        reason: "continuation frame without a started message".to_string(),
                    });
                    break;
                };
                if fragmented.len() + frame.payload.len() > MAXIMUM_MESSAGE_BYTES {
                    let _ = outbound.send(Outbound::Close {
                        code: 1009,
                        reason: "message too large".to_string(),
                    });
                    break;
                }
                fragmented.extend_from_slice(&frame.payload);
                if frame.fin {
                    fragmented_opcode = None;
                    let payload = std::mem::take(&mut fragmented);
                    if !deliver_message(opcode, payload, outbound, events, connection) {
                        break;
                    }
                }
            }
            _ => {}
        }
    }
}

/// Delivers one reassembled WebSocket message to the main thread.
///
/// What:
///      `fn deliver_message(opcode, payload, outbound, events, connection) -> bool`.
///  Returns false when the connection should close,
///  after queuing a close frame for invalid UTF-8 text.
/// Why:
///      The draft treats binary messages as an error response and text messages as commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function deliverMessage(opcode, payload, outbound, events, connection): boolean { ... }
/// ```
fn deliver_message(
    opcode: u8,
    payload: Vec<u8>,
    outbound: &SyncSender<Outbound>,
    events: &CalloopSender<AtDriverEvent>,
    connection: u64,
) -> bool {
    if opcode == OPCODE_BINARY {
        return events
            .send(AtDriverEvent::Binary {
                connection,
            })
            .is_ok();
    }
    let Ok(text) = String::from_utf8(payload) else {
        let _ = outbound.send(Outbound::Close {
            code: 1007,
            reason: "text message is not UTF-8".to_string(),
        });
        return false;
    };
    return events
        .send(AtDriverEvent::Text {
            connection,
            text,
        })
        .is_ok();
}

/// Writes queued outbound messages until the connection closes.
///
/// What:
///      `fn writer_loop(stream, receiver)`.
/// Why:
///      Keeping all socket writes on one thread makes response,
///  event,
///  pong,
///  and close frames serialized without locking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writerLoop(stream, receiver) {
///   while (true) { const message = receiver.recv(); if (!message) break; ... }
///   stream.shutdown("both");
/// }
/// ```
pub(super) fn writer_loop(
    mut stream: TcpStream,
    receiver: Receiver<Outbound>,
) {
    loop {
        let message = match receiver.recv() {
            Ok(message) => message,
            Err(_) => break,
        };
        match message {
            Outbound::Text(text) => {
                if let Err(error) = write_server_frame(&mut stream, OPCODE_TEXT, text.as_bytes()) {
                    error!("failed to write an AT Driver text frame: {error}");
                    break;
                }
            }
            Outbound::Pong(payload) => {
                if let Err(error) = write_server_frame(&mut stream, OPCODE_PONG, &payload) {
                    error!("failed to write an AT Driver pong frame: {error}");
                    break;
                }
            }
            Outbound::Close {
                code,
                reason,
            } => {
                let payload = close_payload(code, &reason);
                let _ = write_server_frame(&mut stream, OPCODE_CLOSE, &payload);
                break;
            }
        }
    }
    let _ = stream.shutdown(Shutdown::Both);
}
