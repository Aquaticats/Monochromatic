//! What:
//!     The wire format of one service message:
//!     its protocol version,
//!     four-byte length prefix,
//!     size limit and reading and writing over any byte stream.
//! Why:
//!     A client that sends nonsense,
//!     nothing or too much must get a refusal and must never stop the service or another client.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function encodeClientMessage(message: ClientMessage): Uint8Array
//! export function decodeClientMessage(bytes: Uint8Array): ClientMessage
//! export function writeFrame(stream: Writable, body: Uint8Array): void
//! export function readFrame(stream: Readable): Uint8Array
//! ```

/// What:
///     `serde::{ Serialize, de::DeserializeOwned }` turn values into JSON and parse JSON into any message type.
/// Why:
///     Client and server messages share one encoder and decoder that keep the version check in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.stringify` and `JSON.parse` with a schema such as zod.
/// ```
use serde::{
    Serialize,
    de::DeserializeOwned,
};
/// What:
///     `std::fmt::{ Display, Formatter }` write a frame refusal as text for a log line.
/// Why:
///     The service reports why one client was refused without guessing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a class extends Error overrides toString().
/// ```
use std::fmt::{
    Display,
    Formatter,
};
/// What:
///     `std::io::{ Read, Write }` are the byte stream traits the frame helpers read and write through.
/// Why:
///     The same framing works over a named pipe on Windows and an in-memory buffer in Linux tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Readable, Writable } from 'node:stream';
/// ```
use std::io::{
    Read,
    Write,
};

/// What:
///     `crate::types::{ ClientMessage, ServerMessage }` are the two envelopes every frame carries.
/// Why:
///     The frame helpers are typed for the request and reply envelopes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ClientMessage, ServerMessage } from './types.ts';
/// ```
use crate::types::{
    ClientMessage,
    ServerMessage,
};

/// What:
///     `PROTOCOL_VERSION` is the one message version this build reads and writes.
///     `u32` holds a small whole version without a sign.
/// Why:
///     A program and the service from different builds refuse each other's messages before acting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROTOCOL_VERSION = 2;
/// ```
pub const PROTOCOL_VERSION: u32 = 2;

/// What:
///     `MAX_MESSAGE_BYTES` bounds one JSON message body in bytes.
///     `usize` matches buffer lengths and the size checks.
/// Why:
///     Four mebibytes is four times the largest measured reply with 49 folder answers
///     and a thousand stopped entries,
///     so a client cannot make the service allocate without bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_MESSAGE_BYTES = 4 * 1024 * 1024;
/// ```
pub const MAX_MESSAGE_BYTES: usize = 4 * 1024 * 1024;

/// What:
///     `MESSAGE_TIME_LIMIT_SECONDS` bounds how long one client may take to send its message or read its reply.
///     `u64` matches the millisecond conversions used for pipe waits.
/// Why:
///     Ten seconds outlasts the measured local-pipe exchange of a full answers reply by more than a hundred times,
///     while a client that sends nothing or stalls ends without holding the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MESSAGE_TIME_LIMIT_SECONDS = 10;
/// ```
pub const MESSAGE_TIME_LIMIT_SECONDS: u64 = 10;

/// What:
///     `READ_PIPE_NAME` is the local named pipe the read channel serves on.
///     Its sibling `CHANGE_PIPE_NAME` serves the changing channel.
/// Why:
///     Every program reaches the read channel by this one fixed name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READ_PIPE_NAME = '\\\\.\\pipe\\wfwc-read';
/// ```
pub const READ_PIPE_NAME: &str = r"\\.\pipe\wfwc-read";

/// What:
///     `CHANGE_PIPE_NAME` is the local named pipe the changing channel serves on.
/// Why:
///     The changing channel has its own name and its own administrator-only permission list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHANGE_PIPE_NAME = '\\\\.\\pipe\\wfwc-change';
/// ```
pub const CHANGE_PIPE_NAME: &str = r"\\.\pipe\wfwc-change";

/// What:
///     `FrameError` is every way one message frame or body can be refused.
///     Its sibling is a plain `String`,
///     which would not let a caller tell a version mismatch from broken JSON.
/// Why:
///     The service and its callers report each refusal distinctly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FrameError =
///   | { kind: 'empty' } | { kind: 'too_large'; found: number; limit: number }
///   | { kind: 'invalid_json'; message: string }
///   | { kind: 'version_mismatch'; found: number; supported: number }
///   | { kind: 'io'; message: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FrameError {
    /// No bytes or a zero length prefix arrived.
    Empty,
    /// The announced or actual body is over the size limit.
    TooLarge {
        /// The size found;
        /// `usize` matches the buffer length type.
        found: usize,
        /// The allowed size.
        limit: usize,
    },
    /// The body is not JSON shaped like the message.
    InvalidJson(
        /// The parser's text.
        String,
    ),
    /// The message carries another protocol version.
    VersionMismatch {
        /// The version found.
        found: u32,
        /// The version this build speaks.
        supported: u32,
    },
    /// The byte stream failed.
    Io(
        /// The operating system's text.
        String,
    ),
}

/// What:
///     `impl Display for FrameError` writes one plain sentence for a refusal.
/// Why:
///     The service logs refusals and replies with the same text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// toString(): string
/// ```
impl Display for FrameError {
    /// What:
    ///     `fmt` writes the sentence for one refusal case.
    /// Why:
    ///     Each refusal names what went wrong.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fmt(f: Formatter): Result
    /// ```
    fn fmt(
        &self,
        output: &mut Formatter<'_>,
    ) -> std::fmt::Result {
        match self {
            FrameError::Empty => return write!(output, "the message is empty"),
            FrameError::TooLarge {
                found,
                limit,
            } => {
                return write!(
                    output,
                    "the message is {found} bytes, over the {limit} byte limit"
                );
            }
            FrameError::InvalidJson(message) => {
                return write!(output, "the message is not valid JSON: {message}");
            }
            FrameError::VersionMismatch {
                found,
                supported,
            } => {
                return write!(
                    output,
                    "the message speaks version {found}; this build speaks version {supported}"
                );
            }
            FrameError::Io(message) => {
                return write!(output, "the connection failed: {message}");
            }
        }
    }
}

/// Marks `FrameError` as a standard error so callers can return it through `?`.
impl std::error::Error for FrameError {}

/// What:
///     `encode_client_message` writes one client message as bounded JSON bytes.
/// Why:
///     A client builds its request through this one checked encoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function encodeClientMessage(message: ClientMessage): Uint8Array
/// ```
pub fn encode_client_message(message: &ClientMessage) -> Result<Vec<u8>, FrameError> {
    return encode_body(message);
}

/// What:
///     `decode_client_message` parses one bounded client message body and checks its version.
/// Why:
///     The service refuses a malformed,
///     oversized or other-version request before reading its request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeClientMessage(body: Uint8Array): ClientMessage
/// ```
pub fn decode_client_message(body: &[u8]) -> Result<ClientMessage, FrameError> {
    let message: ClientMessage = decode_body(body)?;
    check_version(message.version)?;
    return Ok(message);
}

/// What:
///     `encode_server_message` writes one server reply as bounded JSON bytes.
/// Why:
///     A reply larger than the limit is refused rather than truncating it silently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function encodeServerMessage(message: ServerMessage): Uint8Array
/// ```
pub fn encode_server_message(message: &ServerMessage) -> Result<Vec<u8>, FrameError> {
    return encode_body(message);
}

/// What:
///     `decode_server_message` parses one bounded server reply and checks its version.
/// Why:
///     A client refuses a malformed or other-version reply with one plain reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeServerMessage(body: Uint8Array): ServerMessage
/// ```
pub fn decode_server_message(body: &[u8]) -> Result<ServerMessage, FrameError> {
    let message: ServerMessage = decode_body(body)?;
    check_version(message.version)?;
    return Ok(message);
}

/// What:
///     `encode_body` checks the size before returning the JSON bytes of any value.
/// Why:
///     Both envelopes share the same bound and serialization.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function encodeBody<T>(value: T): Uint8Array
/// ```
fn encode_body<T: Serialize>(value: &T) -> Result<Vec<u8>, FrameError> {
    let text: String = match serde_json::to_string(value) {
        Ok(text) => text,
        Err(error) => return Err(FrameError::InvalidJson(error.to_string())),
    };
    let bytes: Vec<u8> = text.into_bytes();
    if bytes.len() > MAX_MESSAGE_BYTES {
        return Err(FrameError::TooLarge {
            found: bytes.len(),
            limit: MAX_MESSAGE_BYTES,
        });
    }
    // `Ok(bytes)` wraps the JSON bytes as success, since every limit check passed.
    return Ok(bytes);
}

/// What:
///     `decode_body` checks the size and parses any message value from JSON bytes.
/// Why:
///     Both envelopes share the same bound and parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeBody<T>(bytes: Uint8Array): T
/// ```
fn decode_body<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, FrameError> {
    if bytes.is_empty() {
        return Err(FrameError::Empty);
    }
    if bytes.len() > MAX_MESSAGE_BYTES {
        return Err(FrameError::TooLarge {
            found: bytes.len(),
            limit: MAX_MESSAGE_BYTES,
        });
    }
    return match serde_json::from_slice(bytes) {
        Ok(value) => Ok(value),
        Err(error) => Err(FrameError::InvalidJson(error.to_string())),
    };
}

/// What:
///     `check_version` refuses a message whose version is not this build's.
/// Why:
///     Both message directions keep the same version check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkVersion(found: number): void
/// ```
fn check_version(found: u32) -> Result<(), FrameError> {
    if found != PROTOCOL_VERSION {
        return Err(FrameError::VersionMismatch {
            found,
            supported: PROTOCOL_VERSION,
        });
    }
    // `Ok(())` is success with no value when the versions match.
    return Ok(());
}

/// What:
///     `write_frame` prefixes a message body with its four-byte big-endian length and writes it.
/// Why:
///     The reader knows exactly how many bytes to read for one message and never waits for a terminator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeFrame(stream: Writable, body: Uint8Array): void
/// ```
pub fn write_frame<W: Write>(
    stream: &mut W,
    body: &[u8],
) -> Result<(), FrameError> {
    if body.is_empty() {
        return Err(FrameError::Empty);
    }
    if body.len() > MAX_MESSAGE_BYTES {
        return Err(FrameError::TooLarge {
            found: body.len(),
            limit: MAX_MESSAGE_BYTES,
        });
    }
    let length: u32 = body.len() as u32;
    let prefix: [u8; 4] = length.to_be_bytes();
    if let Err(error) = stream.write_all(&prefix) {
        return Err(FrameError::Io(error.to_string()));
    }
    if let Err(error) = stream.write_all(body) {
        return Err(FrameError::Io(error.to_string()));
    }
    if let Err(error) = stream.flush() {
        return Err(FrameError::Io(error.to_string()));
    }
    // `Ok(())` is success after every byte of prefix and body reached the stream.
    return Ok(());
}

/// What:
///     `read_frame` reads one four-byte length prefix and then exactly that many body bytes,
///     refusing an empty or oversized length before allocating a body.
/// Why:
///     A client that sends nothing or too much ends with a refusal instead of growing memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readFrame(stream: Readable): Uint8Array
/// ```
pub fn read_frame<R: Read>(stream: &mut R) -> Result<Vec<u8>, FrameError> {
    let mut header: [u8; 4] = [0u8; 4];
    if let Err(error) = stream.read_exact(&mut header) {
        if error.kind() == std::io::ErrorKind::UnexpectedEof {
            return Err(FrameError::Empty);
        }
        return Err(FrameError::Io(error.to_string()));
    }
    let length: usize = u32::from_be_bytes(header) as usize;
    if length == 0 {
        return Err(FrameError::Empty);
    }
    if length > MAX_MESSAGE_BYTES {
        return Err(FrameError::TooLarge {
            found: length,
            limit: MAX_MESSAGE_BYTES,
        });
    }
    let mut body: Vec<u8> = vec![0u8; length];
    if let Err(error) = stream.read_exact(&mut body) {
        return Err(FrameError::Io(error.to_string()));
    }
    return Ok(body);
}

/// What:
///     `mod tests` declares the sidecar test module for this file.
/// Why:
///     It keeps the frame controls in a separate file and out of the shipped library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `frame_tests.rs` beside `frame.rs`.
/// ```
#[cfg(test)]
#[path = "frame_tests.rs"]
mod tests;
