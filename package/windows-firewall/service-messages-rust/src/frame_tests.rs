//! Controls for the message framing,
//! version,
//! size limit and refusals.

/// Import every name of `frame.rs` under test.
/// What:
///     `super::*` is the parent module,
/// `frame.rs`;
///     a glob import brings its names into this test file,
///     private encoding helpers and constants included.
/// Why:
///     The checks call the module's private encoder and decoder
///     and compare against its `FrameError` variants and limits,
///     none of which are reachable by a shorter import.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as frame from './frame';
/// ```
use super::*;
/// What:
///     `std::io::Cursor` reads a byte list like a stream in tests.
/// Why:
///     The frame reader works over any byte stream and a cursor lets tests feed it bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `Readable.from(buffer)` in Node.
/// ```
use std::io::Cursor;

/// What:
///     `crate::types::{ Reply, Request }` are the request and reply values the tests round-trip.
/// Why:
///     The tests build one request and one reply of realistic shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Reply, Request } from './types.ts';
/// ```
use crate::types::{
    Reply,
    Request,
};

/// What:
///     `client_request_round_trips` encodes a `ReadState` request and decodes it back.
/// Why:
///     The request and its protocol version must survive the wire format unchanged,
///     or the service would read a different request than the caller sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a client request round-trips', () => { ... });
/// ```
#[test]
fn client_request_round_trips() {
    // What: Build one client message carrying the current version and a `ReadState` request.
    // Why: This is the smallest real request to send through the encoder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const message: ClientMessage = { version: PROTOCOL_VERSION, request: { kind: 'read_state' } };
    // ```
    let message: ClientMessage = ClientMessage {
        version: PROTOCOL_VERSION,
        request: Request::ReadState,
    };
    // What: `&message` lends the message to the encoder; `encode_client_message` returns
    // a `Result<Vec<u8>, FrameError>` and `.expect` unwraps the `Ok` bytes or fails the test.
    // `Vec<u8>` is a growable byte array, unlike the borrowed `&[u8]` view.
    // Why: The message must become bytes before the decoder can read it back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const body: Uint8Array = encodeClientMessage(message);
    // ```
    let body: Vec<u8> = encode_client_message(&message).expect("the request encodes");
    // What: `body.as_slice()` borrows the bytes as `&[u8]`; `.expect` unwraps the decoded message.
    // Why: `decode_client_message` takes a slice, not the owned vector.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decoded: ClientMessage = decodeClientMessage(body);
    // ```
    let decoded: ClientMessage =
        decode_client_message(body.as_slice()).expect("the request decodes");
    // What: `assert_eq!` fails the test unless the decoded message equals the original.
    // Why: A round trip that changes the version or request is a wire-format bug.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(decoded).toEqual(message);
    // ```
    assert_eq!(decoded, message);
}

/// What:
///     `server_reply_round_trips` encodes an `Undone` reply and decodes it back.
/// Why:
///     Replies cross the same wire format in the other direction,
///     so a reply must also come out unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a server reply round-trips', () => { ... });
/// ```
#[test]
fn server_reply_round_trips() {
    // What: Build a server message with version and the unit `Undone` reply.
    // Why: `Undone` is the simplest reply to round-trip.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const message: ServerMessage = { version: PROTOCOL_VERSION, reply: { kind: 'undone' } };
    // ```
    let message: ServerMessage = ServerMessage {
        version: PROTOCOL_VERSION,
        reply: Reply::Undone,
    };
    // What: Encode the reply into bytes; a failure fails the test.
    // Why: The decoder can only be tested on bytes the encoder produced.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const body: Uint8Array = encodeServerMessage(message);
    // ```
    let body: Vec<u8> = encode_server_message(&message).expect("the reply encodes");
    // What: Decode the bytes back into a server message.
    // Why: The round trip proves the reply's JSON shape and version check agree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decoded: ServerMessage = decodeServerMessage(body);
    // ```
    let decoded: ServerMessage = decode_server_message(body.as_slice()).expect("the reply decodes");
    // What: Compare the decoded value with the original.
    // Why: Any difference is a lost or changed reply field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(decoded).toEqual(message);
    // ```
    assert_eq!(decoded, message);
}

/// What:
///     `client_version_mismatch_is_refused` sends a request one version ahead and
///     checks the refusal names both versions.
/// Why:
///     A program and service from different builds must refuse each other before acting,
///     and the message must say which versions they speak.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a client version mismatch is refused', () => { ... });
/// ```
#[test]
fn client_version_mismatch_is_refused() {
    // What: `PROTOCOL_VERSION + 1` is a version one ahead of this build's.
    // Why: The decoder must refuse any version other than its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const message: ClientMessage = { version: PROTOCOL_VERSION + 1, request: { kind: 'read_state' } };
    // ```
    let message: ClientMessage = ClientMessage {
        version: PROTOCOL_VERSION + 1,
        request: Request::ReadState,
    };
    // What: Encode the other-version message; encoding does not check the version yet.
    // Why: The refusal must come from the decoder, which is what the next line calls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const body: Uint8Array = encodeClientMessage(message);
    // ```
    let body: Vec<u8> = encode_client_message(&message).expect("the request encodes");
    // What: `.expect_err` unwraps the `Err` case and fails the test if decoding succeeds.
    // Why: A wrong-version message must not decode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error: FrameError = expectThrows(() => decodeClientMessage(body));
    // ```
    let error: FrameError =
        decode_client_message(body.as_slice()).expect_err("another version is refused");
    // What: Check the whole `VersionMismatch` error value, found and supported versions alike.
    // Why: The caller reads both numbers to tell the person which build to update.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error).toEqual({ kind: 'version_mismatch', found: PROTOCOL_VERSION + 1, supported: PROTOCOL_VERSION });
    // ```
    assert_eq!(
        error,
        FrameError::VersionMismatch {
            found: PROTOCOL_VERSION + 1,
            supported: PROTOCOL_VERSION,
        }
    );
    // What: Check the error's plain-text form mentions the word `version`.
    // Why: A person reads that sentence in a refusal, so it must name the problem.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error.toString()).toContain('version');
    // ```
    assert!(error.to_string().contains("version"));
}

/// What:
///     `server_version_mismatch_is_refused` sends a reply with version 0 and
///     checks the refusal names the found and supported versions.
/// Why:
///     The client must refuse an other-version reply the same way the service refuses a request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a server version mismatch is refused too', () => { ... });
/// ```
#[test]
fn server_version_mismatch_is_refused() {
    // What: Build a reply with version 0 and `NothingToUndo`.
    // Why: Version 0 is never a valid protocol version here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const message: ServerMessage = { version: 0, reply: { kind: 'nothing_to_undo' } };
    // ```
    let message: ServerMessage = ServerMessage {
        version: 0,
        reply: Reply::NothingToUndo,
    };
    // What: Encode the reply into bytes.
    // Why: The decoder is the code under test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const body: Uint8Array = encodeServerMessage(message);
    // ```
    let body: Vec<u8> = encode_server_message(&message).expect("the reply encodes");
    // What: Decode the bytes and require an error.
    // Why: Version 0 must not be accepted from the service either.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error: FrameError = expectThrows(() => decodeServerMessage(body));
    // ```
    let error: FrameError =
        decode_server_message(body.as_slice()).expect_err("another version is refused");
    // What: Compare the error with the `VersionMismatch` value carrying 0 and this build's version.
    // Why: Both numbers let the client report which build the service runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error).toEqual({ kind: 'version_mismatch', found: 0, supported: PROTOCOL_VERSION });
    // ```
    assert_eq!(
        error,
        FrameError::VersionMismatch {
            found: 0,
            supported: PROTOCOL_VERSION,
        }
    );
}

/// What:
///     `broken_json_is_refused` decodes the bytes `{not json` and requires an `InvalidJson` refusal.
/// Why:
///     A malformed message must yield a plain refusal,
///     not a crash or a default value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('broken JSON is refused', () => { ... });
/// ```
#[test]
fn broken_json_is_refused() {
    // What: `b"..."` is a byte string literal, and `.expect_err` requires the decode to fail.
    // Why: The bytes are deliberately not JSON.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error: FrameError = expectThrows(() => decodeClientMessage(Buffer.from('{not json')));
    // ```
    let error: FrameError =
        decode_client_message(b"{not json").expect_err("broken JSON is refused");
    // What: `matches!` checks the error is the `InvalidJson` variant, whatever text it holds.
    // Why: A `TooLarge` or `VersionMismatch` would mean the wrong check ran.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error.kind).toBe('invalid_json');
    // ```
    assert!(matches!(error, FrameError::InvalidJson(_)));
    // What: Check the error's sentence mentions `JSON`.
    // Why: The service logs this text, so it must name what was wrong.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error.toString()).toContain('JSON');
    // ```
    assert!(error.to_string().contains("JSON"));
}

/// What:
///     `empty_body_is_refused` decodes an empty slice and checks the `Empty` refusal and sentence.
/// Why:
///     A client that closes its pipe without writing must be refused before JSON parsing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an empty body is refused', () => { ... });
/// ```
#[test]
fn empty_body_is_refused() {
    // What: Decode `b""`, an empty byte string, and expect an error.
    // Why: The empty-body check must run before the parser.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error: FrameError = expectThrows(() => decodeClientMessage(new Uint8Array()));
    // ```
    let error: FrameError = decode_client_message(b"").expect_err("an empty body is refused");
    // What: Compare the error with the `Empty` variant.
    // Why: The caller distinguishes no message from broken JSON.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error).toEqual({ kind: 'empty' });
    // ```
    assert_eq!(error, FrameError::Empty);
    // What: Compare the sentence exactly with `the message is empty`.
    // Why: `wfwc` shows this text when the service answers nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error.toString()).toBe('the message is empty');
    // ```
    assert_eq!(error.to_string(), "the message is empty");
}

/// What:
///     `oversized_body_is_refused` decodes one byte over `MAX_MESSAGE_BYTES` and checks the refusal.
/// Why:
///     A client cannot make the service parse or allocate a body beyond the agreed limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a body over the size limit is refused', () => { ... });
/// ```
#[test]
fn oversized_body_is_refused() {
    // What: `vec![value; count]` builds a byte vector of `MAX_MESSAGE_BYTES + 1` space bytes.
    // Why: The body is one byte over the limit and does not need to be valid JSON.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const huge = new Uint8Array(MAX_MESSAGE_BYTES + 1).fill(0x20);
    // ```
    let huge: Vec<u8> = vec![b' '; MAX_MESSAGE_BYTES + 1];
    // What: Decode the slice and require the `TooLarge` error.
    // Why: The size check must reject the body before parsing JSON.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error: FrameError = expectThrows(() => decodeServerMessage(huge));
    // ```
    let error: FrameError =
        decode_server_message(huge.as_slice()).expect_err("an oversized body is refused");
    // What: Compare the error's found size and limit.
    // Why: The refusal names both numbers so a log line says how far over the body was.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error).toEqual({ kind: 'too_large', found: MAX_MESSAGE_BYTES + 1, limit: MAX_MESSAGE_BYTES });
    // ```
    assert_eq!(
        error,
        FrameError::TooLarge {
            found: MAX_MESSAGE_BYTES + 1,
            limit: MAX_MESSAGE_BYTES,
        }
    );
    // What: Check the error's sentence mentions `limit`.
    // Why: The logged refusal must name the bound it crossed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error.toString()).toContain('limit');
    // ```
    assert!(error.to_string().contains("limit"));
}

/// What:
///     `oversized_value_is_not_encoded` puts an over-limit word in a request and expects encoding to fail.
/// Why:
///     The size bound applies to what this build writes too,
///     so a client cannot send a message the service would refuse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a value over the size limit is not encoded', () => { ... });
/// ```
#[test]
fn oversized_value_is_not_encoded() {
    // What: `"a".repeat(n)` builds a `String` of `n` copies of `a`.
    // Why: The word alone exceeds the message size once JSON-encoded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const longWord: string = 'a'.repeat(MAX_MESSAGE_BYTES + 1);
    // ```
    let long_word: String = "a".repeat(MAX_MESSAGE_BYTES + 1);
    // What: Put the long word into a `ResolveWord` request, with an empty last-shown list.
    // Why: The encoder only checks the whole message's size, so any request carrying it works.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const message: ClientMessage = { version: PROTOCOL_VERSION, request: { kind: 'resolve_word', word: long_word, last_shown: [] } };
    // ```
    let message: ClientMessage = ClientMessage {
        version: PROTOCOL_VERSION,
        request: Request::ResolveWord {
            word: long_word,
            // What: `Vec::new()` is an empty growable list.
            // Why: No earlier line list is relevant to an oversized encoding test.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // last_shown: []
            // ```
            last_shown: Vec::new(),
        },
    };
    // What: Encode the request and require an error.
    // Why: The encoder must refuse to produce a frame beyond the limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error: FrameError = expectThrows(() => encodeClientMessage(message));
    // ```
    let error: FrameError =
        encode_client_message(&message).expect_err("an oversized value is refused");
    // What: `matches!` with `{ .. }` ignores the found and limit fields.
    // Why: Any `TooLarge` error proves the size check ran.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error.kind).toBe('too_large');
    // ```
    assert!(matches!(error, FrameError::TooLarge { .. }));
}

/// What:
///     `frame_round_trips` writes a body with `write_frame` and reads it back with `read_frame`.
/// Why:
///     The four-byte length prefix and the body must come back byte for byte,
///     or the two ends would misread each other's frames.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a body round-trips through the frame helpers', () => { ... });
/// ```
#[test]
fn frame_round_trips() {
    // What: `b"...".to_vec()` turns a byte string literal into an owned `Vec<u8>`.
    // Why: The body needs to be a growable byte vector to be compared later.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const body: Uint8Array = Buffer.from('{"version":1}');
    // ```
    let body: Vec<u8> = b"{\"version\":1}".to_vec();
    // What: `Vec::new()` is an empty growable byte vector to write into.
    // Why: `write_frame` appends the prefix and body to a stream.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let buffer = new Uint8Array();
    // ```
    let mut buffer: Vec<u8> = Vec::new();
    // What: `&mut buffer` lends the vector mutably so the writer can append to it.
    // Why: A `Vec<u8>` is the write side of `Write`, which `write_frame` writes through.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFrame(buffer, body);
    // ```
    write_frame(&mut buffer, body.as_slice()).expect("the frame writes");
    // What: `Cursor::new(buffer)` wraps the vector in a stream reader with a position.
    // Why: `read_frame` reads any `Read` stream, and a cursor reads in-memory bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = Readable.from(buffer);
    // ```
    let mut reader: Cursor<Vec<u8>> = Cursor::new(buffer);
    // What: Read one frame from the cursor and unwrap its bytes.
    // Why: The read side is what the round trip checks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readBack: Uint8Array = readFrame(reader);
    // ```
    let read_back: Vec<u8> = read_frame(&mut reader).expect("the frame reads");
    // What: Compare the read bytes with the written body.
    // Why: The length prefix and body must be transparent to the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(readBack).toEqual(body);
    // ```
    assert_eq!(read_back, body);
}

/// What:
///     `writing_empty_frame_is_refused` writes an empty body and checks the `Empty` error.
/// Why:
///     An empty frame has no length prefix a reader could trust,
///     so the writer refuses it before writing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('writing an empty body is refused', () => { ... });
/// ```
#[test]
fn writing_empty_frame_is_refused() {
    // What: An empty byte vector to write into.
    // Why: `write_frame` only needs a writable target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let buffer = new Uint8Array();
    // ```
    let mut buffer: Vec<u8> = Vec::new();
    // What: Write the empty byte string `b""` and require an error.
    // Why: The writer must refuse an empty frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error: FrameError = expectThrows(() => writeFrame(buffer, new Uint8Array()));
    // ```
    let error: FrameError = write_frame(&mut buffer, b"").expect_err("an empty body is refused");
    // What: Compare the error with the `Empty` variant.
    // Why: The reader relies on `Empty` to tell a closed pipe from bad JSON.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error).toEqual({ kind: 'empty' });
    // ```
    assert_eq!(error, FrameError::Empty);
}

/// What:
///     `writing_oversized_frame_is_refused` writes an over-limit body and checks that
///     the refusal comes before any prefix was written.
/// Why:
///     A reader must never see a length prefix for a body the writer refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('writing an oversized body is refused', () => { ... });
/// ```
#[test]
fn writing_oversized_frame_is_refused() {
    // What: An empty byte vector to write into.
    // Why: The assertion below checks it stays empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let buffer = new Uint8Array();
    // ```
    let mut buffer: Vec<u8> = Vec::new();
    // What: Build one byte over the limit, filled with `x`.
    // Why: `write_frame` must refuse a body this large.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const body = new Uint8Array(MAX_MESSAGE_BYTES + 1).fill(0x78);
    // ```
    let body: Vec<u8> = vec![b'x'; MAX_MESSAGE_BYTES + 1];
    // What: Write the oversized body and require the error.
    // Why: The writer checks the limit before writing the prefix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error: FrameError = expectThrows(() => writeFrame(buffer, body));
    // ```
    let error: FrameError =
        write_frame(&mut buffer, body.as_slice()).expect_err("an oversized body is refused");
    // What: `matches!` checks the error is the `TooLarge` variant.
    // Why: Any other refusal would mean the wrong check fired.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error.kind).toBe('too_large');
    // ```
    assert!(matches!(error, FrameError::TooLarge { .. }));
    // What: `buffer.is_empty()` is a method call checking the vector wrote no bytes.
    // Why: A partial prefix would leave the stream unreadable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(buffer.length).toBe(0);
    // ```
    assert!(buffer.is_empty());
}

/// What:
///     `end_of_stream_reads_empty` reads from an empty cursor and checks the `Empty` error.
/// Why:
///     A client that closes its pipe before sending must be reported as sending nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('end of stream reads as an empty message', () => { ... });
/// ```
#[test]
fn end_of_stream_reads_empty() {
    // What: `Cursor::new(Vec::new())` wraps an empty byte vector as a reader at its end.
    // Why: Reading from it fails as an unexpected end of file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = Readable.from([]);
    // ```
    let mut reader: Cursor<Vec<u8>> = Cursor::new(Vec::new());
    // What: Read one frame and require an error.
    // Why: No length prefix can be read from an empty stream.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error: FrameError = expectThrows(() => readFrame(reader));
    // ```
    let error: FrameError = read_frame(&mut reader).expect_err("no bytes is empty");
    // What: Compare the error with `Empty`.
    // Why: The reader maps end of file to `Empty`, not to an I/O failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error).toEqual({ kind: 'empty' });
    // ```
    assert_eq!(error, FrameError::Empty);
}

/// What:
///     `zero_length_prefix_is_refused` reads a prefix of four zero bytes and checks the `Empty` error.
/// Why:
///     A zero length is treated as an empty message rather than an empty body to parse.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a zero length prefix is refused', () => { ... });
/// ```
#[test]
fn zero_length_prefix_is_refused() {
    // What: `vec![0u8, 0, 0, 0]` is the four zero bytes of a zero length prefix.
    // Why: The reader must refuse a zero length before allocating a body.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = Readable.from([0, 0, 0, 0]);
    // ```
    let mut reader: Cursor<Vec<u8>> = Cursor::new(vec![0u8, 0, 0, 0]);
    // What: Read one frame and require an error.
    // Why: A zero-length frame carries no message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error: FrameError = expectThrows(() => readFrame(reader));
    // ```
    let error: FrameError = read_frame(&mut reader).expect_err("zero length is empty");
    // What: Compare the error with `Empty`.
    // Why: The refusal is the same as a closed pipe, so both report no message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error).toEqual({ kind: 'empty' });
    // ```
    assert_eq!(error, FrameError::Empty);
}

/// What:
///     `oversized_prefix_is_refused` reads a prefix one over `MAX_MESSAGE_BYTES` and checks the refusal.
/// Why:
///     The reader must refuse the announced length before allocating the body,
///     so a client cannot force a large allocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an oversized prefix is refused before the body is read', () => { ... });
/// ```
#[test]
fn oversized_prefix_is_refused() {
    // What: `as u32` casts the limit-plus-one `usize` to the prefix's 32-bit width.
    // Why: The prefix holds a `u32` length, not a platform-sized index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tooLarge = MAX_MESSAGE_BYTES + 1;
    // ```
    let too_large: u32 = (MAX_MESSAGE_BYTES + 1) as u32;
    // What: `to_be_bytes()` turns the number into its four big-endian bytes,
    // and `.to_vec()` copies them into a cursor to read from.
    // Why: The prefix is big-endian on the wire, matching `write_frame`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = Readable.from(be32(tooLarge));
    // ```
    let mut reader: Cursor<Vec<u8>> = Cursor::new(too_large.to_be_bytes().to_vec());
    // What: Read one frame and require an error.
    // Why: The prefix alone must trigger the size refusal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error: FrameError = expectThrows(() => readFrame(reader));
    // ```
    let error: FrameError = read_frame(&mut reader).expect_err("an oversized prefix is refused");
    // What: Compare the error's found and limit fields.
    // Why: Both numbers let a log line say how far over the announced length was.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error).toEqual({ kind: 'too_large', found: MAX_MESSAGE_BYTES + 1, limit: MAX_MESSAGE_BYTES });
    // ```
    assert_eq!(
        error,
        FrameError::TooLarge {
            found: MAX_MESSAGE_BYTES + 1,
            limit: MAX_MESSAGE_BYTES,
        }
    );
}

/// What:
///     `truncated_body_is_refused` announces ten bytes but supplies five and expects an `Io` refusal.
/// Why:
///     A body cut short must fail the read rather than parse fewer bytes than announced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a body cut short is an I/O refusal', () => { ... });
/// ```
#[test]
fn truncated_body_is_refused() {
    // What: `10u32.to_be_bytes().to_vec()` is the four-byte prefix announcing ten body bytes.
    // Why: The body below is shorter than that announcement.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let bytes = be32(10);
    // ```
    let mut bytes: Vec<u8> = 10u32.to_be_bytes().to_vec();
    // What: `extend_from_slice` appends the byte string `short` to the vector.
    // Why: Five bytes are fewer than the ten announced.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bytes = concat(bytes, Buffer.from('short'));
    // ```
    bytes.extend_from_slice(b"short");
    // What: Wrap the bytes in a cursor reader.
    // Why: `read_frame` reads from a stream.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = Readable.from(bytes);
    // ```
    let mut reader: Cursor<Vec<u8>> = Cursor::new(bytes);
    // What: Read one frame and require an error.
    // Why: The reader hits end of file before the announced body ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error: FrameError = expectThrows(() => readFrame(reader));
    // ```
    let error: FrameError = read_frame(&mut reader).expect_err("a cut body is refused");
    // What: `matches!` checks the error is the `Io` variant.
    // Why: A short read is a stream failure, not bad JSON.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error.kind).toBe('io');
    // ```
    assert!(matches!(error, FrameError::Io(_)));
    // What: Check the error's sentence says the connection failed.
    // Why: That is the text a person sees for a dropped pipe.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error.toString()).toContain('connection failed');
    // ```
    assert!(error.to_string().contains("connection failed"));
}

/// What:
///     `other_rule_round_trips` encodes a `DeleteOtherRule` request holding a full `OtherRule`
///     and decodes it back.
/// Why:
///     A rule made by Windows or another program carries many string properties;
///     the whole record must survive so a delete check compares what the person actually saw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an unsupported other-rule shape round-trips', () => { ... });
/// ```
#[test]
fn other_rule_round_trips() {
    // What: Build one Windows-style firewall rule with every property filled or empty.
    // Why: The delete request compares all properties, so each must serialize.
    // `.to_string()` allocates an owned `String` from a string literal;
    // `String::new()` is an empty owned string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule: OtherRule = { name: 'Java', description: '', ..., secure_flags: 0 };
    // ```
    let rule: crate::types::OtherRule = crate::types::OtherRule {
        // What: The rule's display name, owned by this value.
        // Why: It is one of the properties the person saw.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // name: 'Java'
        // ```
        name: "Java".to_string(),
        // What: An empty description string.
        // Why: This rule has no description.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // description: ''
        // ```
        description: String::new(),
        // The rule group name.
        grouping: "Windows".to_string(),
        // This rule is local, not set by whoever manages this PC.
        managed: false,
        // The program path in a Windows raw string, so backslashes are literal.
        application_name: r"C:\Java\bin\java.exe".to_string(),
        // No service restriction.
        service_name: String::new(),
        // IP protocol 6 is TCP.
        protocol: 6,
        // No local port restriction.
        local_ports: String::new(),
        // The remote port the rule covers.
        remote_ports: "25565".to_string(),
        // Any local address.
        local_addresses: "*".to_string(),
        // Any remote address.
        remote_addresses: "*".to_string(),
        // No ICMP types or codes.
        icmp_types_and_codes: String::new(),
        // Any interface type.
        interface_types: "All".to_string(),
        // An empty list of named interfaces.
        interfaces: Vec::new(),
        // The rule applies to incoming traffic.
        direction: wfwc_rule_core::Direction::Incoming,
        // The rule allows traffic.
        action: wfwc_rule_core::Action::Allow,
        // All network profiles.
        networks: wfwc_rule_core::Networks::ALL,
        // The rule is enforced.
        enabled: true,
        // No edge traversal.
        edge_traversal: false,
        // The default edge traversal option value.
        edge_traversal_options: 0,
        // No Store package restriction.
        package_id: String::new(),
        // No owning account recorded.
        user_owner: String::new(),
        // No authorised users.
        user_authorized: String::new(),
        // No authorised remote users.
        remote_users_authorized: String::new(),
        // No authorised remote machines.
        remote_machines_authorized: String::new(),
        // No connection security required.
        secure_flags: 0,
    };
    // What: Wrap the rule in a delete request; `Box::new(rule)` moves the rule
    // onto the heap, which the request variant's field type requires.
    // Why: `OtherRule` is large, so the request stores it indirectly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const message: ClientMessage = {
    //   version: PROTOCOL_VERSION,
    //   request: { kind: 'delete_other_rule', seen: rule },
    // };
    // ```
    let message: ClientMessage = ClientMessage {
        version: PROTOCOL_VERSION,
        request: Request::DeleteOtherRule {
            // What: `Box::new(rule)` allocates the rule on the heap and hands ownership to the request.
            // Why: The `seen` field is a `Box<OtherRule>`, keeping the enum small.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // seen: rule
            // ```
            seen: Box::new(rule),
        },
    };
    // What: Encode the request into bytes; a failure fails the test.
    // Why: The decoder needs a frame the encoder produced.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const body = encodeClientMessage(message);
    // ```
    let body: Vec<u8> = encode_client_message(&message).expect("the request encodes");
    // What: Decode the bytes back into a client message.
    // Why: Every rule property must survive the JSON round trip.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decoded: ClientMessage = decodeClientMessage(body);
    // ```
    let decoded: ClientMessage =
        decode_client_message(body.as_slice()).expect("the request decodes");
    // What: Compare the decoded value with the original.
    // Why: A lost property would make the delete check fail against the real rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(decoded).toEqual(message);
    // ```
    assert_eq!(decoded, message);
}

/// What:
///     `takeover_kept_reply_round_trips` encodes a `TakeoverKept` reply with one kept rule and one kept folder
///     and decodes it back.
/// Why:
///     The kept report reaches `wfwc rules` over the read pipe,
///     so its rule and folder views and reason kinds must survive the frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the left-alone reply and its reason kinds round-trip', () => { ... });
/// ```
#[test]
fn takeover_kept_reply_round_trips() {
    // What: Build a kept view with one rule and one folder, each carrying a reason kind.
    // Why: Both list sections and both reason variants must serialize.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const view: TakeoverKeptView = {
    //   rules: [{ name: 'wfwc bbbb old.exe', program: 'C:\\Tools\\old.exe', reason: 'service_tied', rule: null }],
    //   folders: [{ id: 'aaaaaaaaaaaa', root: 'C:\\Old\\Folder', reason: 'folder_exceptions' }],
    // };
    // ```
    let view: crate::types::TakeoverKeptView = crate::types::TakeoverKeptView {
        rules: vec![crate::types::KeptRuleView {
            // What: The rule's display name.
            // Why: It is how the command lists the rule.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // name: 'wfwc bbbb old.exe'
            // ```
            name: "wfwc bbbb old.exe".to_string(),
            // The program path the rule names.
            program: r"C:\Tools\old.exe".to_string(),
            // Why the take-over left the rule alone.
            reason: wfwc_rule_core::left_alone::LeftAloneReason::ServiceTied,
            // What: `None` is the absent case of `Option`, here no stored rule snapshot.
            // Why: A report from before the snapshot field has no rule to show.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // rule: null
            // ```
            rule: None,
        }],
        folders: vec![crate::types::KeptFolderView {
            // The older folder rule's id.
            id: "aaaaaaaaaaaa".to_string(),
            // The folder path the older rule watched.
            root: r"C:\Old\Folder".to_string(),
            // Why the take-over left the folder alone.
            reason: wfwc_rule_core::left_alone::LeftAloneReason::FolderExceptions,
        }],
    };
    // What: Put the view in a `ServerMessage`; `.clone()` duplicates the view
    // so the original stays available for the comparison below.
    // Why: The view is owned by the message and also checked at the end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const message: ServerMessage = { version: PROTOCOL_VERSION, reply: { kind: 'takeover_kept', list: structuredClone(view) } };
    // ```
    let message: ServerMessage = ServerMessage {
        version: PROTOCOL_VERSION,
        reply: Reply::TakeoverKept {
            // What: `.clone()` makes an independent copy of the view.
            // Why: The assertion at the end compares the original `view` with the decoded copy.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // list: structuredClone(view)
            // ```
            list: view.clone(),
        },
    };
    // What: Encode the reply into bytes.
    // Why: The decoder reads bytes, not the struct.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const body = encodeServerMessage(message);
    // ```
    let body: Vec<u8> = encode_server_message(&message).expect("the reply encodes");
    // What: Decode the bytes back into a server message.
    // Why: The round trip checks every field of the kept view.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decoded: ServerMessage = decodeServerMessage(body);
    // ```
    let decoded: ServerMessage = decode_server_message(body.as_slice()).expect("the reply decodes");
    // What: Compare the decoded reply with the original.
    // Why: The reason kinds and both lists must come out unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(decoded).toEqual(message);
    // ```
    assert_eq!(decoded, message);
}

/// What:
///     `waiting_program_reply_round_trips_with_only_allowed_fields` encodes a waiting-program reply
///     and checks its JSON text names only the allowed fields.
/// Why:
///     `wfwc open` and `wfwc rules` may show these fields to a person,
///     and process numbers,
///     users or addresses must never cross the pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the waiting-program reply carries only allowed fields', () => { ... });
/// ```
#[test]
fn waiting_program_reply_round_trips_with_only_allowed_fields() {
    // What: Build one waiting program on port 135 with a path and two service names.
    // Why: The reply serializes this view into the JSON text checked below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const view: WaitingProgramView = {
    //   port: 135,
    //   program: 'C:\\Windows\\System32\\svchost.exe',
    //   services: ['RPC Endpoint Mapper', 'Remote Procedure Call (RPC)'],
    // };
    // ```
    let view: crate::types::WaitingProgramView = crate::types::WaitingProgramView {
        // What: The local port the program listens on.
        // Why: The caller asked about this port.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // port: 135
        // ```
        port: 135,
        // What: `Some(...)` is the present case of `Option`, wrapping the program path.
        // Why: Windows named the program for this listener.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // program: 'C:\\Windows\\System32\\svchost.exe'
        // ```
        program: Some(wfwc_rule_core::WindowsPath::new(
            r"C:\Windows\System32\svchost.exe",
        )),
        // What: Two owned service-name strings in a list.
        // Why: The system account can read services an ordinary person cannot.
        services: vec![
            "RPC Endpoint Mapper".to_string(),
            "Remote Procedure Call (RPC)".to_string(),
        ],
    };
    // What: Put the view in a waiting-program reply.
    // Why: The JSON field names come from this reply type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const message: ServerMessage = { version: PROTOCOL_VERSION, reply: { kind: 'waiting_program', listeners: [view] } };
    // ```
    let message: ServerMessage = ServerMessage {
        version: PROTOCOL_VERSION,
        reply: Reply::WaitingProgram {
            listeners: vec![view],
        },
    };
    // What: Encode the reply into bytes.
    // Why: The next line turns the bytes back into text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const body = encodeServerMessage(message);
    // ```
    let body: Vec<u8> = encode_server_message(&message).expect("the reply encodes");
    // What: `body.clone()` copies the bytes; `String::from_utf8` turns them into a `String`
    // and `.expect` fails the test if they are not valid UTF-8.
    // Why: Searching the text for field names is easier than walking the bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text: string = Buffer.from(body).toString('utf8');
    // ```
    let text: String = String::from_utf8(body.clone()).expect("JSON is text");
    // What: `for ... in [...]` loops over the three allowed field names and checks each appears.
    // Why: Each allowed field must reach the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const allowed of ['port', 'program', 'services']) expect(text).toContain(allowed);
    // ```
    for allowed in ["port", "program", "services"] {
        // What: `assert!` with a message runs the test's check and prints the message on failure.
        // Why: A missing field must say which one in the test output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(text.includes(allowed), `reply carries ${allowed}: ${text}`).toBe(true);
        // ```
        assert!(text.contains(allowed), "reply carries {allowed}: {text}");
    }
    // What: Loop over the forbidden field names and check none appears.
    // Why: A process number or user in the JSON would leak information the pop-up must not send.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const forbidden of ['pid', 'process_id', 'user', 'address', 'computer']) expect(text).not.toContain(forbidden);
    // ```
    for forbidden in ["pid", "process_id", "user", "address", "computer"] {
        // What: `!text.contains(...)` negates the contains check.
        // Why: The forbidden field must be absent from the JSON text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(!text.includes(forbidden), `reply leaves out ${forbidden}: ${text}`).toBe(true);
        // ```
        assert!(
            !text.contains(forbidden),
            "reply leaves out {forbidden}: {text}"
        );
    }
    // What: Decode the reply bytes back into a server message.
    // Why: The check above only proves the field names; this proves the value round-trips.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decoded: ServerMessage = decodeServerMessage(body);
    // ```
    let decoded: ServerMessage = decode_server_message(body.as_slice()).expect("the reply decodes");
    // What: Compare the decoded reply with the original.
    // Why: The listener, its services and its path must all come back unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(decoded).toEqual(message);
    // ```
    assert_eq!(decoded, message);
}

/// What:
///     `unnamed_waiting_program_round_trips` round-trips both a waiting-program request
///     and a reply whose listener has no program path.
/// Why:
///     Windows does not always name the process that owns a port;
///     the reply must carry that unnamed listener as a `None` program rather than dropping it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an unnamed waiting program round-trips', () => { ... });
/// ```
#[test]
fn unnamed_waiting_program_round_trips() {
    // What: Build a waiting-program request for port 18080 over TCP.
    // Why: The request path through the encoder must round-trip too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request: ClientMessage = { version: PROTOCOL_VERSION, request: { kind: 'read_waiting_program', port: 18080, protocol: 'tcp' } };
    // ```
    let request: ClientMessage = ClientMessage {
        version: PROTOCOL_VERSION,
        request: Request::ReadWaitingProgram {
            port: 18080,
            protocol: wfwc_rule_core::PortProtocol::Tcp,
        },
    };
    // What: Encode the request into bytes.
    // Why: The decoder's result is compared with the request below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const body = encodeClientMessage(request);
    // ```
    let body: Vec<u8> = encode_client_message(&request).expect("the request encodes");
    // What: Decode the bytes back into a client message.
    // Why: A changed port or protocol would send the wrong query.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decoded: ClientMessage = decodeClientMessage(body);
    // ```
    let decoded: ClientMessage =
        decode_client_message(body.as_slice()).expect("the request decodes");
    // What: Compare the decoded request with the original.
    // Why: Both the port and the protocol must survive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(decoded).toEqual(request);
    // ```
    assert_eq!(decoded, request);
    // What: Build a waiting-program reply whose listener has `program: None`.
    // Why: That is the unnamed-listener shape Windows can report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reply: ServerMessage = { version: PROTOCOL_VERSION, reply: { kind: 'waiting_program', listeners: [{ port: 18080, program: null, services: [] }] } };
    // ```
    let reply: ServerMessage = ServerMessage {
        version: PROTOCOL_VERSION,
        reply: Reply::WaitingProgram {
            listeners: vec![crate::types::WaitingProgramView {
                port: 18080,
                // What: `None` is the absent case of `Option`, here no program path.
                // Why: Windows did not name the listener's process.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // program: null
                // ```
                program: None,
                // No services are named either.
                services: Vec::new(),
            }],
        },
    };
    // What: Encode the reply into bytes.
    // Why: The reply's JSON shape is under test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const replyBody = encodeServerMessage(reply);
    // ```
    let reply_body: Vec<u8> = encode_server_message(&reply).expect("the reply encodes");
    // What: Decode the reply bytes back into a server message.
    // Why: The absent program must come back as `None`, not an empty path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const decodedReply: ServerMessage = decodeServerMessage(replyBody);
    // ```
    let decoded_reply: ServerMessage =
        decode_server_message(reply_body.as_slice()).expect("the reply decodes");
    // What: Compare the decoded reply with the original.
    // Why: The port, absent program and empty service list must all match.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(decodedReply).toEqual(reply);
    // ```
    assert_eq!(decoded_reply, reply);
}

/// What:
///     `unknown_request_kind_is_refused` decodes a message whose request kind is `nonsense`
///     and checks the `InvalidJson` refusal.
/// Why:
///     A request kind from a newer build or a broken sender must be refused as bad JSON,
///     not panic the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('an unknown request kind is refused', () => { ... });
/// ```
#[test]
fn unknown_request_kind_is_refused() {
    // What: `let body: &[u8] = b"..."` borrows the byte string literal as a byte slice.
    // Why: `decode_client_message` takes a slice of JSON bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const body: Uint8Array = Buffer.from('{"version":1,"request":{"kind":"nonsense"}}');
    // ```
    let body: &[u8] = b"{\"version\":1,\"request\":{\"kind\":\"nonsense\"}}";
    // What: Decode the body and require an error.
    // Why: `nonsense` is not one of the request variants.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const error: FrameError = expectThrows(() => decodeClientMessage(body));
    // ```
    let error: FrameError =
        decode_client_message(body).expect_err("an unknown request kind is refused");
    // What: `matches!` checks the error is `InvalidJson`.
    // Why: The refusal comes from serde's enum parsing, not a version or size check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(error.kind).toBe('invalid_json');
    // ```
    assert!(matches!(error, FrameError::InvalidJson(_)));
}
