//! What:
//!     Sending one framed message over the wfwc service's read or changing named pipe.
//! Why:
//!     Looking reads the read channel without a permission window,
//!     and every confirmed change goes to the changing channel as data.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function sendRead(request: Request): ReadAnswer<Reply>
//! export function sendChange(request: Request): ChangeAnswer
//! ```

/// What:
///     `std::fs::OpenOptions` opens the local named pipe as a byte stream.
/// Why:
///     A named pipe on Windows opens like a file and the framing carries the message length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::OpenOptions;

/// What:
///     `crate::environment::{ ChangeAnswer, ReadAnswer }` are the command-side answer kinds.
/// Why:
///     The pipe client maps replies to the commands' plain answer values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChangeAnswer, ReadAnswer } from '../environment.ts';
/// ```
use crate::environment::{
    ChangeAnswer,
    ReadAnswer,
};
/// What:
///     `wfwc_service_messages::{ CHANGE_PIPE_NAME, ClientMessage, PROTOCOL_VERSION, READ_PIPE_NAME, Reply, Request, ServerMessage, decode_server_message, encode_client_message, read_frame, write_frame }`
///     are the shared frame format and message values.
/// Why:
///     The client and service exchange the same versioned frames.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ... } from 'wfwc_service_messages';
/// ```
use wfwc_service_messages::{
    CHANGE_PIPE_NAME,
    ClientMessage,
    PROTOCOL_VERSION,
    READ_PIPE_NAME,
    Reply,
    Request,
    ServerMessage,
    decode_server_message,
    encode_client_message,
    read_frame,
    write_frame,
};

/// What:
///     `raw_reply` sends one request to one pipe and returns the service's reply or a failure text.
/// Why:
///     Both channels share one framing and one error mapping.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rawReply(pipeName: string, request: Request): Reply | string
/// ```
fn raw_reply(
    pipe_name: &str,
    request: &Request,
) -> Result<Reply, String> {
    let file_result = OpenOptions::new().read(true).write(true).open(pipe_name);
    // `match` returns the connected pipe or a plain not-running error.
    let mut file = match file_result {
        Ok(value) => value,
        Err(error) => {
            if error.kind() == std::io::ErrorKind::NotFound {
                return Err("the service is not running".to_string());
            }
            return Err(format!("cannot reach the service: {error}"));
        }
    };
    let message: ClientMessage = ClientMessage {
        version: PROTOCOL_VERSION,
        request: request.clone(),
    };
    let body: Vec<u8> =
        encode_client_message(&message).map_err(|error| return error.to_string())?;
    write_frame(&mut file, body.as_slice()).map_err(|error| return error.to_string())?;
    let reply_bytes: Vec<u8> = read_frame(&mut file).map_err(|error| return error.to_string())?;
    let reply: ServerMessage =
        decode_server_message(reply_bytes.as_slice()).map_err(|error| return error.to_string())?;
    return Ok(reply.reply);
}

/// What:
///     `send_read` sends one read request on the read channel.
/// Why:
///     Looking needs no permission window and reads only from the read pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sendRead(request: Request): ReadAnswer<Reply>
/// ```
pub fn send_read(request: &Request) -> ReadAnswer<Reply> {
    let reply_result: Result<Reply, String> = raw_reply(READ_PIPE_NAME, request);
    // `match` maps transport failure to no answer and a service refusal to a refusal.
    match reply_result {
        Ok(reply) => {
            // `match` maps a refusal reply to the refused kind and returns other replies.
            match reply {
                Reply::Refused {
                    reason,
                } => return ReadAnswer::Refused(reason),
                other => return ReadAnswer::Value(other),
            }
        }
        Err(_) => return ReadAnswer::NoAnswer,
    }
}

/// What:
///     `change_answer_from_reply` maps one service reply to the command-side change answer.
/// Why:
///     Every changing command shows one screen for each mapped answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changeAnswerFromReply(reply: Reply): ChangeAnswer
/// ```
pub fn change_answer_from_reply(reply: Reply) -> ChangeAnswer {
    // `match` maps every reply variant to its change answer kind.
    match reply {
        Reply::Changed {
            undo_remaining_seconds,
        } => {
            return ChangeAnswer::Changed {
                undo_remaining_seconds,
            };
        }
        Reply::NotAsSeen {
            detail,
        } => {
            return ChangeAnswer::NotAsSeen {
                detail,
            };
        }
        Reply::Refused {
            reason,
        } => {
            return ChangeAnswer::Refused {
                reason,
            };
        }
        Reply::Undone => return ChangeAnswer::Undone,
        Reply::NothingToUndo => return ChangeAnswer::NothingToUndo,
        Reply::UndoTooLate => return ChangeAnswer::UndoTooLate,
        Reply::ServiceState {
            ..
        } => {
            return ChangeAnswer::Changed {
                undo_remaining_seconds: 0,
            };
        }
        _ => {
            return ChangeAnswer::Refused {
                reason: "the service sent an answer this command does not expect".to_string(),
            };
        }
    }
}

/// What:
///     `send_change` sends one changing request on the changing channel.
/// Why:
///     Confirmed changes reach the service only through the administrator-only channel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sendChange(request: Request): ChangeAnswer
/// ```
pub fn send_change(request: &Request) -> ChangeAnswer {
    let reply_result: Result<Reply, String> = raw_reply(CHANGE_PIPE_NAME, request);
    // `match` maps a missing service or a refused change to its change answer.
    match reply_result {
        Ok(reply) => return change_answer_from_reply(reply),
        Err(message) => {
            if message.contains("not running") {
                return ChangeAnswer::NoAnswer;
            }
            return ChangeAnswer::NoAnswer;
        }
    }
}
