//! What:
//!  The build a client asks a server for and the one-line answer a server gives:
//!  a protocol number and an identity,
//!  compared by the server against its own build.
//! Why:
//!  A server of another build gives way to the client's build,
//!  so the first message of every connection says which build the client is.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // A build is the first message and its answer: 'same build' | 'another build'.
//! ```

/// The standard library's input and output.
/// What:
///     `io` is the module whose `Result` carries a read or write failure.
/// Why:
///     Writing and reading a build message can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
/// Read and write traits.
/// What:
///     `Read` and `Write` are the standard library's interfaces for anything bytes come from or go to.
/// Why:
///     The message reader and writer take anything that reads or writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Readable, Writable } from 'node:stream';
/// ```
use std::io::{
    Read,
    Write,
};

/// Read one bounded message.
/// What:
///     `read_message` reads the length-prefixed fields of the connection library.
/// Why:
///     A build arrives in the same bounded format as every later message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readMessage } from 'connection-between-a-client-and-its-server/messages';
/// ```
use connection_between_a_client_and_its_server::messages::read_message;
/// Write one bounded message.
/// What:
///     `write_message` writes length-prefixed fields in the connection library's format.
/// Why:
///     The build and its answer travel in that format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeMessage } from 'connection-between-a-client-and-its-server/messages';
/// ```
use connection_between_a_client_and_its_server::messages::write_message;

/// What:
///     The one-field answer that the server has the client's build.
/// Why:
///     A client returns its connection only after this answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_ANSWER_SAME = new TextEncoder().encode('same build');
/// ```
pub(crate) const BUILD_ANSWER_SAME: &[u8] = b"same build";
/// What:
///     The one-field answer that the server has another build and is giving way.
/// Why:
///     A client drops this connection and waits for the next server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_ANSWER_ANOTHER = new TextEncoder().encode('another build');
/// ```
pub(crate) const BUILD_ANSWER_ANOTHER: &[u8] = b"another build";

/// What:
///     The build a server presents:
///     a protocol number and an identity.
///     `u32` is a 32-bit unsigned number (siblings `u64`,
///     `i32` and `usize`);
///     `Vec<u8>` owns a growable list of bytes (sibling `&[u8]`).
/// Why:
///     The protocol number changes when messages change shape,
///     and the identity names the build of the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Build = { protocol: number; identity: Uint8Array };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Build {
    /// What:
    ///     The protocol number both sides must share;
    ///     `u32` fixes its width on every machine.
    /// Why:
    ///     A message layout changed between builds must not be read as the old one.
    pub protocol: u32,
    /// What:
    ///     The program's identity bytes for this build;
    ///     `Vec<u8>` owns them because the caller's build outlives this message.
    /// Why:
    ///     A server compares it with its own to know whether to give way.
    pub identity: Vec<u8>,
}

/// What:
///     Sends `build` as the first message on a connection.
/// Why:
///     The server reads the client's build before any other message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sendBuild(writer: Writable, build: Build): void {
///   writeMessage(writer, [u32le(build.protocol), build.identity]);
/// }
/// ```
pub(crate) fn send_build(
    writer: &mut impl Write,
    build: &Build,
) -> io::Result<()> {
    // What: `to_le_bytes` puts the number in four bytes, smallest first; `&` lends each field to one call.
    // Why:  both sides must agree on the byte order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = new Uint8Array(new Uint32Array([build.protocol]).buffer);
    // ```
    let number: [u8; 4] = build.protocol.to_le_bytes();
    // What: `write_message` takes a list of borrowed byte fields; `&number` and `build.identity.as_slice()` lend them.
    // Why:  the connection library writes the whole message with one call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeMessage(writer, [number, build.identity]);
    // ```
    return write_message(writer, &[&number, build.identity.as_slice()]);
}

/// What:
///     Reads a build that a client sent as the first message,
///     or nothing when the connection ended before one arrived.
/// Why:
///     A server learns the client's build before it answers or handles work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readBuild(reader: Readable): Build | undefined;
/// ```
pub(crate) fn read_build(reader: &mut impl Read) -> io::Result<Option<Build>> {
    // What: `read_message` answers `None` when the connection closed between messages, or `Some(fields)`.
    // Why:  a closed connection before a build is normal and not a failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fields = readMessage(reader); if (fields === undefined) return undefined;
    // ```
    let Some(fields) = read_message(reader)? else {
        return Ok(None);
    };
    // What: `fields.as_slice()` views the list; the pattern takes exactly two fields.
    // Why:  anything else is not a build message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (fields.length !== 2) throw new Error('the build message was not understood');
    // ```
    match fields.as_slice() {
        [number, identity] if number.len() == 4 => {
            // What: `try_into` copies the four bytes into an array; `from_le_bytes` reads the number.
            // Why:  the protocol number takes exactly four bytes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const protocol = new DataView(number.buffer).getUint32(0, true);
            // ```
            let bytes: [u8; 4] = match number.as_slice().try_into() {
                Ok(bytes) => bytes,
                Err(_wrong_length) => {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "the build message was not understood",
                    ));
                }
            };
            // `Ok(Some(Build { ... }))` hands the build back; `identity.clone()` owns a copy.
            return Ok(Some(Build {
                protocol: u32::from_le_bytes(bytes),
                identity: identity.clone(),
            }));
        }
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "the build message was not understood",
            ));
        }
    }
}

/// What:
///     Sends the server's one-field answer to a client's build:
///     `another` for a build that gives way,
///     and the same-build answer otherwise.
/// Why:
///     The client learns whether its connection is for its build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sendBuildAnswer(writer: Writable, another: boolean): void {
///   writeMessage(writer, [another ? BUILD_ANSWER_ANOTHER : BUILD_ANSWER_SAME]);
/// }
/// ```
pub(crate) fn send_build_answer(
    writer: &mut impl Write,
    another: bool,
) -> io::Result<()> {
    // What: `if ... { ... } else { ... }` chooses the field; `write_message` writes that one field.
    // Why:  the answer is one field and both sides compare it exactly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeMessage(writer, [another ? BUILD_ANSWER_ANOTHER : BUILD_ANSWER_SAME]);
    // ```
    if another {
        return write_message(writer, &[BUILD_ANSWER_ANOTHER]);
    }
    return write_message(writer, &[BUILD_ANSWER_SAME]);
}
