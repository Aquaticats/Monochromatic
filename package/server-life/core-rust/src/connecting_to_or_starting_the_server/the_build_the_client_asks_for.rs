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
use std::io::Write;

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
