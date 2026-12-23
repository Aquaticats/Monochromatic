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
        // What: `match self` picks one arm per refusal variant;
        // each `write!(output, ...)` formats the sentence into `output` and returns its `fmt::Result`.
        // Why: Every refusal needs one plain sentence the service can log and reply with.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (this.kind) {
        //   case 'empty': return 'the message is empty';
        //   ...
        // }
        // ```
        match self {
            // What: `FrameError::Empty` is the no-bytes or zero-length-prefix case.
            // Why: The sentence tells a reader the client sent nothing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // FrameError.Empty => 'the message is empty'
            // ```
            FrameError::Empty => return write!(output, "the message is empty"),
            // What: `FrameError::TooLarge { found, limit }` destructures both sizes.
            // Why: The log line says how large the body was and what limit it crossed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // FrameError.TooLarge(found, limit) => `the message is ${found} bytes, over the ${limit} byte limit`
            // ```
            FrameError::TooLarge {
                found,
                limit,
            } => {
                return write!(
                    output,
                    "the message is {found} bytes, over the {limit} byte limit"
                );
            }
            // What: `FrameError::InvalidJson(message)` carries the parser's text in `message`.
            // Why: The parser's detail is what tells a person what was malformed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // FrameError.InvalidJson(message) => `the message is not valid JSON: ${message}`
            // ```
            FrameError::InvalidJson(message) => {
                return write!(output, "the message is not valid JSON: {message}");
            }
            // What: `VersionMismatch { found, supported }` destructures both versions.
            // Why: The sentence names the sender's version and this build's.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // FrameError.VersionMismatch(found, supported) => `the message speaks version ${found}; this build speaks version ${supported}`
            // ```
            FrameError::VersionMismatch {
                found,
                supported,
            } => {
                return write!(
                    output,
                    "the message speaks version {found}; this build speaks version {supported}"
                );
            }
            // What: `FrameError::Io(message)` carries the operating system's text.
            // Why: A dropped pipe is best explained by Windows' own message.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // FrameError.Io(message) => `the connection failed: ${message}`
            // ```
            FrameError::Io(message) => {
                return write!(output, "the connection failed: {message}");
            }
        }
    }
}

/// What:
///     `impl std::error::Error for FrameError` marks this enum as a standard error;
///     the empty body takes every trait default because `Display` above is the only required method.
/// Why:
///     Callers return `FrameError` through `?` and box it in their own error types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every class that extends Error is a standard error.
/// class FrameError extends Error {}
/// ```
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
    // What: `encode_body(message)` serializes the borrowed client message into JSON bytes
    // and returns its `Result` unchanged.
    // Why: Both envelopes share the one size check and JSON encoder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return encodeBody(message);
    // ```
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
    // What: `decode_body(body)?` parses the borrowed bytes into a client message;
    // `?` returns a frame error early.
    // Why: The caller gets one error for an empty,
    // oversized or malformed body.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const message: ClientMessage = decodeBody(body);
    // ```
    let message: ClientMessage = decode_body(body)?;
    // What: `check_version(message.version)?` checks the protocol version and propagates refusal.
    // Why: A message from another build must be refused before its request is used.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // checkVersion(message.version);
    // ```
    check_version(message.version)?;
    // What: `Ok(message)` wraps the checked message as success.
    // Why: The request is ready for the service to handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return message;
    // ```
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
    // What: `encode_body(message)` serializes the borrowed server reply into JSON bytes.
    // Why: The server side uses the same encoder and size bound as the client side.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return encodeBody(message);
    // ```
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
    // What: `decode_body(body)?` parses the reply bytes and propagates a frame error.
    // Why: A malformed or oversized reply is refused with one plain reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const message: ServerMessage = decodeBody(body);
    // ```
    let message: ServerMessage = decode_body(body)?;
    // What: Check the reply's protocol version and propagate a mismatch.
    // Why: A client from another build must refuse a reply it cannot understand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // checkVersion(message.version);
    // ```
    check_version(message.version)?;
    // What: `Ok(message)` wraps the checked reply as success.
    // Why: The caller can now match on its value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return message;
    // ```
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
    // What: `match serde_json::to_string(value)` serializes any `Serialize` value into JSON text;
    // `Ok(text)` keeps the string and `Err(error)` turns the serializer error into
    // `FrameError::InvalidJson(error.to_string())` with an early return.
    // Why: Both message envelopes share this one serializer and error shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text: string;
    // try { text = JSON.stringify(value); } catch (error) { return Err({ kind: 'invalid_json', message: String(error) }); }
    // ```
    let text: String = match serde_json::to_string(value) {
        Ok(text) => text,
        Err(error) => return Err(FrameError::InvalidJson(error.to_string())),
    };
    // What: `text.into_bytes()` consumes the owned `String` and gives its UTF-8 bytes as `Vec<u8>`.
    // Why: The frame length is counted and sent in bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = Buffer.from(text, 'utf8');
    // ```
    let bytes: Vec<u8> = text.into_bytes();
    // What: Check the byte length against the shared limit.
    // Why: A reply larger than the limit must be refused, not truncated.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (bytes.length > MAX_MESSAGE_BYTES) return Err({ kind: 'too_large', found: bytes.length, limit: MAX_MESSAGE_BYTES });
    // ```
    if bytes.len() > MAX_MESSAGE_BYTES {
        // What: `Err(FrameError::TooLarge { ... })` reports both the found and allowed sizes.
        // Why: The log line says how far over the limit the message was.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Err({ kind: 'too_large', found: bytes.length, limit: MAX_MESSAGE_BYTES });
        // ```
        return Err(FrameError::TooLarge {
            found: bytes.len(),
            limit: MAX_MESSAGE_BYTES,
        });
    }
    // What: `Ok(bytes)` wraps the JSON bytes as success, since every limit check passed.
    // Why: The caller writes these bytes after a length prefix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return bytes;
    // ```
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
    // What: `bytes.is_empty()` checks the borrowed byte slice for zero length.
    // Why: An empty body carries no message to parse.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (bytes.length === 0) return Err({ kind: 'empty' });
    // ```
    if bytes.is_empty() {
        // What: `Err(FrameError::Empty)` reports the empty body.
        // Why: The caller can tell an empty message from broken JSON.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Err({ kind: 'empty' });
        // ```
        return Err(FrameError::Empty);
    }
    // What: Check the body's byte length against the shared limit before parsing.
    // Why: The service must not parse or allocate an unbounded body.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (bytes.length > MAX_MESSAGE_BYTES) return Err({ kind: 'too_large', found: bytes.length, limit: MAX_MESSAGE_BYTES });
    // ```
    if bytes.len() > MAX_MESSAGE_BYTES {
        // What: Report both the found and allowed sizes in the refusal.
        // Why: The refusal names the limit it crossed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Err({ kind: 'too_large', found: bytes.length, limit: MAX_MESSAGE_BYTES });
        // ```
        return Err(FrameError::TooLarge {
            found: bytes.len(),
            limit: MAX_MESSAGE_BYTES,
        });
    }
    // What: `serde_json::from_slice(bytes)` parses the byte slice into the target type;
    // `Ok(value)` becomes success and `Err(error)` becomes `InvalidJson` with its text.
    // Why: Both envelopes share one parser and one error shape.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return JSON.parse(Buffer.from(bytes).toString('utf8')); }
    // catch (error) { return Err({ kind: 'invalid_json', message: String(error) }); }
    // ```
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
    // What: `found != PROTOCOL_VERSION` compares the message's version with this build's.
    // Why: A message from another build must be refused before its body is used.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (found !== PROTOCOL_VERSION) { ... }
    // ```
    if found != PROTOCOL_VERSION {
        // What: `Err(FrameError::VersionMismatch { found, supported })` names both versions.
        // Why: The sender can check which build it speaks to.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Err({ kind: 'version_mismatch', found, supported: PROTOCOL_VERSION });
        // ```
        return Err(FrameError::VersionMismatch {
            found,
            supported: PROTOCOL_VERSION,
        });
    }
    // What: `Ok(())` is success with no value when the versions match.
    // Why: The caller may now use the decoded message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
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
    // What: `body.is_empty()` checks the borrowed body slice for zero length.
    // Why: An empty body has no length a reader could use.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (body.length === 0) return Err({ kind: 'empty' });
    // ```
    if body.is_empty() {
        // What: `Err(FrameError::Empty)` reports the empty body.
        // Why: The writer refuses it before writing a prefix.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Err({ kind: 'empty' });
        // ```
        return Err(FrameError::Empty);
    }
    // What: Check the body's length against the shared limit.
    // Why: The size bound applies to both writing and reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (body.length > MAX_MESSAGE_BYTES) return Err({ kind: 'too_large', found: body.length, limit: MAX_MESSAGE_BYTES });
    // ```
    if body.len() > MAX_MESSAGE_BYTES {
        // What: Report both the found and allowed sizes in the refusal.
        // Why: The refusal names the limit it crossed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Err({ kind: 'too_large', found: body.length, limit: MAX_MESSAGE_BYTES });
        // ```
        return Err(FrameError::TooLarge {
            found: body.len(),
            limit: MAX_MESSAGE_BYTES,
        });
    }
    // What: `body.len() as u32` casts the byte length to the four-byte prefix width,
    // and `length.to_be_bytes()` turns it into a big-endian byte array.
    // Why: The reader decodes the prefix as a big-endian number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const length = body.length;
    // const prefix = new Uint8Array([(length >>> 24) & 255, (length >>> 16) & 255, (length >>> 8) & 255, length & 255]);
    // ```
    let length: u32 = body.len() as u32;
    let prefix: [u8; 4] = length.to_be_bytes();
    // What: `stream.write_all(&prefix)` writes every prefix byte;
    // `&prefix` borrows the array and `if let Err(error)` binds a failure.
    // Why: The reader needs the length before the body.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { stream.writeAll(prefix); } catch (error) { return Err({ kind: 'io', message: String(error) }); }
    // ```
    if let Err(error) = stream.write_all(&prefix) {
        // What: `error.to_string()` copies the error text; `Err(FrameError::Io(...))` wraps it.
        // Why: A died pipe keeps Windows' explanation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Err({ kind: 'io', message: String(error) });
        // ```
        return Err(FrameError::Io(error.to_string()));
    }
    // What: Write all body bytes after the prefix.
    // Why: The reader reads exactly the body length the prefix announced.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { stream.writeAll(body); } catch (error) { return Err({ kind: 'io', message: String(error) }); }
    // ```
    if let Err(error) = stream.write_all(body) {
        // What: Wrap a body write failure as an I/O frame error.
        // Why: The caller still gets the same failure shape.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Err({ kind: 'io', message: String(error) });
        // ```
        return Err(FrameError::Io(error.to_string()));
    }
    // What: `stream.flush()` pushes any buffered bytes out.
    // Why: The reader must see the whole frame before its time limit ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { stream.flush(); } catch (error) { return Err({ kind: 'io', message: String(error) }); }
    // ```
    if let Err(error) = stream.flush() {
        // What: Wrap a flush failure as an I/O frame error.
        // Why: A buffered frame that never arrives is a connection failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Err({ kind: 'io', message: String(error) });
        // ```
        return Err(FrameError::Io(error.to_string()));
    }
    // What: `Ok(())` is success with no value after the whole frame was written.
    // Why: The caller can proceed once the prefix and body both reached the stream.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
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
    // What: `[0u8; 4]` is a four-byte stack array for the length prefix.
    // Why: The prefix is always four bytes and needs no heap allocation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const header = new Uint8Array(4);
    // ```
    let mut header: [u8; 4] = [0u8; 4];
    // What: `stream.read_exact(&mut header)` reads all four bytes or fails;
    // `&mut header` lends the array to read into.
    // Why: A stream that ends here sent no message at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { stream.readExact(header); } catch (error) { ... }
    // ```
    if let Err(error) = stream.read_exact(&mut header) {
        // What: `error.kind() == UnexpectedEof` checks for a stream that ended before a byte arrived.
        // Why: End of file means the client sent nothing, not a broken pipe.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (error.code === 'eof') return Err({ kind: 'empty' });
        // ```
        if error.kind() == std::io::ErrorKind::UnexpectedEof {
            // What: `Err(FrameError::Empty)` reports the missing message.
            // Why: The caller sees the same refusal as a zero-length frame.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return Err({ kind: 'empty' });
            // ```
            return Err(FrameError::Empty);
        }
        // What: Wrap any other read failure as an I/O error with its text.
        // Why: The caller sees Windows' explanation for a dropped pipe.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Err({ kind: 'io', message: String(error) });
        // ```
        return Err(FrameError::Io(error.to_string()));
    }
    // What: `u32::from_be_bytes(header)` reads the prefix as a big-endian number;
    // `as usize` widens it to the body index width.
    // Why: The writer writes the length big-endian.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const length = (header[0] << 24) | (header[1] << 16) | (header[2] << 8) | header[3];
    // ```
    let length: usize = u32::from_be_bytes(header) as usize;
    // What: A zero length is refused as an empty message.
    // Why: No message can be zero bytes long.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (length === 0) return Err({ kind: 'empty' });
    // ```
    if length == 0 {
        // What: `Err(FrameError::Empty)` reports the zero-length frame.
        // Why: The caller sees no message rather than an empty body to parse.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Err({ kind: 'empty' });
        // ```
        return Err(FrameError::Empty);
    }
    // What: Check the announced length against the shared limit before allocating.
    // Why: A client cannot make the service allocate an unbounded body.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (length > MAX_MESSAGE_BYTES) return Err({ kind: 'too_large', found: length, limit: MAX_MESSAGE_BYTES });
    // ```
    if length > MAX_MESSAGE_BYTES {
        // What: Report both the found and allowed sizes in the refusal.
        // Why: The refusal names the limit it crossed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Err({ kind: 'too_large', found: length, limit: MAX_MESSAGE_BYTES });
        // ```
        return Err(FrameError::TooLarge {
            found: length,
            limit: MAX_MESSAGE_BYTES,
        });
    }
    // What: `vec![0u8; length]` allocates `length` zero bytes as the body buffer.
    // Why: The reader fills exactly the body the prefix announced.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const body = new Uint8Array(length);
    // ```
    let mut body: Vec<u8> = vec![0u8; length];
    // What: Read exactly `length` body bytes into the vector.
    // Why: A cut-short body must fail rather than parse partial bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { stream.readExact(body); } catch (error) { return Err({ kind: 'io', message: String(error) }); }
    // ```
    if let Err(error) = stream.read_exact(&mut body) {
        // What: Wrap the body read failure as an I/O frame error.
        // Why: The caller sees the connection failed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Err({ kind: 'io', message: String(error) });
        // ```
        return Err(FrameError::Io(error.to_string()));
    }
    // What: `Ok(body)` wraps the frame body bytes as success.
    // Why: `decode_client_message` or `decode_server_message` parses these bytes into a message next.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return body;
    // ```
    return Ok(body);
}

/// What:
///     `mod tests` declares the sidecar test module `frame_tests.rs`,
///     which covers message round trips,
///     version refusals,
///     JSON refusals and the size and length limits.
/// Why:
///     The wire format and its limits must be pinned by tests without shipping them in the library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `frame_tests.rs` beside `frame.rs`.
/// ```
#[cfg(test)]
#[path = "frame_tests.rs"]
mod tests;
