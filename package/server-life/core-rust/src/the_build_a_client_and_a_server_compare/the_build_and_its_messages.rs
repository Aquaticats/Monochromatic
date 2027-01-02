//! What:
//!  The words a client and a server say first:
//!  the build a client announces,
//!  the two answers a server may give,
//!  and the one encoding of both.
//! Why:
//!  Both halves of server life speak one build message,
//!  so a client of `connect_or_start` and a server of `serve_until_end` understand each other.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // build.ts: Build, BuildAnswer, sendBuild, receiveBuild, sendAnswer, receiveAnswer.
//! ```

/// The bounded message format of the connection library.
/// What:
///     `read_message` reads one list of byte fields and `write_message` writes one.
///     Both bound the field count and the total bytes.
/// Why:
///     The build and its answer are two such messages,
///     so a peer cannot make either side wait for an endless one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readMessage, writeMessage } from 'connection-between-a-client-and-its-server/messages';
/// ```
use connection_between_a_client_and_its_server::messages::{
    read_message,
    write_message,
};
/// The standard library's input and output.
/// What:
///     `io` is the module whose `Result` carries a read or write failure,
///     `Read` is anything bytes come from and `Write` is anything bytes go to.
/// Why:
///     The codecs take any reader or writer,
///     so a test can use them over memory as well as over a socket.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Readable, Writable } from 'node:stream';
/// ```
use std::io::{
    self,
    Read,
    Write,
};

/// What:
///     The fixed first field of a client's first message.
/// Why:
///     The format is fixed for good,
///     so the word is written here once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BUILD_WORD = new TextEncoder().encode('build');
/// ```
const BUILD_WORD: &[u8] = b"build";

/// What:
///     The fixed first field of the server's answer.
/// Why:
///     The answer is told from any other message by this word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANSWER_WORD = new TextEncoder().encode('answer');
/// ```
const ANSWER_WORD: &[u8] = b"answer";

/// What:
///     The second field of an answer that says the server has the same build.
/// Why:
///     The word is fixed for good beside `GIVE_WAY_WORD`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SAME_WORD = new TextEncoder().encode('same');
/// ```
const SAME_WORD: &[u8] = b"same";

/// What:
///     The second field of an answer that says the server gives way.
/// Why:
///     A client that reads it goes to another server instead of sending its request here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIVE_WAY_WORD = new TextEncoder().encode('give-way');
/// ```
const GIVE_WAY_WORD: &[u8] = b"give-way";

/// What:
///     The build a client announces in its first message:
///     a protocol number and an identity of arbitrary bytes.
///     `u32` is a 32-bit unsigned number,
///     the sibling of `u64`,
///     `usize` and `i32`;
///     `Vec<u8>` is an owned growable byte list,
///     the sibling of `&[u8]` and `String`.
/// Why:
///     The server compares both with its own build:
///     `u32` for the protocol,
///     whose size is the same everywhere,
///     and owned bytes for the identity,
///     which may be a hash or any text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Build = { protocol: number; identity: Uint8Array };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Build {
    /// What:
    ///     The number of the message protocol the client speaks.
    /// Why:
    ///     It is the first half of what makes two builds different.
    pub protocol: u32,
    /// What:
    ///     Bytes the build chose to name itself,
    ///     such as a source hash.
    /// Why:
    ///     Two programs of one protocol still give way unless their identity bytes are equal.
    pub identity: Vec<u8>,
}

/// What:
///     The two words a server may answer with.
///     The sibling `bool` would hide which word is which at every use.
/// Why:
///     A client reads exactly one of them and knows whether to send its work here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BuildAnswer = 'same' | 'give-way';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BuildAnswer {
    /// The server has the same build and will take the client's work.
    Same,
    /// The server ends and takes nobody new;
    /// the client goes to another server.
    GiveWay,
}

/// What:
///     Writes one client's first message,
///     the fixed shape of three fields:
///     `build`,
///     the decimal protocol number,
///     the identity bytes.
/// Why:
///     Both a client and the tests send the one shape an older server understands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeMessage(writer, [BUILD_WORD, Buffer.from(String(build.protocol)), build.identity]);
/// ```
pub fn send_build(
    writer: &mut impl Write,
    build: &Build,
) -> io::Result<()> {
    // `to_string()` makes the decimal text of the protocol number; `.as_bytes()` views it as bytes.
    let protocol = build.protocol.to_string();
    return write_message(writer, &[BUILD_WORD, protocol.as_bytes(), &build.identity]);
}

/// What:
///     Reads a client's first message and returns its build,
///     or `None` when the other side closed before sending anything.
/// Why:
///     The server needs the build before deciding whether to take the client,
///     and a closed connection is not a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fields = readMessage(reader); if (fields === undefined) return undefined;
/// if (fields.length !== 3 || fields[0] !== 'build') throw new Error('...');
/// return { protocol: Number(text(fields[1])), identity: fields[2] };
/// ```
pub fn receive_build(reader: &mut impl Read) -> io::Result<Option<Build>> {
    // `let Some(fields) = ... else` takes the message out, or returns the closed answer.
    let Some(fields) = read_message(reader)? else {
        return Ok(None);
    };
    if fields.len() != 3 || fields[0].as_slice() != BUILD_WORD {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the first message is not a build",
        ));
    }
    // `from_utf8` refuses bytes that are not text, and a refusal becomes our failure.
    let Ok(protocol_text) = std::str::from_utf8(fields[1].as_slice()) else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the protocol is not text",
        ));
    };
    let Ok(protocol) = protocol_text.parse::<u32>() else {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the protocol is not a number",
        ));
    };
    let identity = fields[2].clone();
    return Ok(Some(Build {
        protocol,
        identity,
    }));
}

/// What:
///     Writes the server's answer,
///     the fixed shape of two fields:
///     `answer` and `same` or `give-way`.
/// Why:
///     The client reads this before it sends anything else,
///     and an old client must understand every newer server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeMessage(writer, [ANSWER_WORD, answer === 'same' ? SAME_WORD : GIVE_WAY_WORD]);
/// ```
pub fn send_answer(
    writer: &mut impl Write,
    answer: BuildAnswer,
) -> io::Result<()> {
    // `match` picks the fixed word for each case.
    let word: &[u8] = match answer {
        BuildAnswer::Same => SAME_WORD,
        BuildAnswer::GiveWay => GIVE_WAY_WORD,
    };
    return write_message(writer, &[ANSWER_WORD, word]);
}

/// What:
///     Reads the server's answer,
///     or `None` when the connection ended before any answer came.
/// Why:
///     A client and the tests decide whether the server took them or gave way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fields = readMessage(reader); if (fields === undefined) return undefined;
/// if (fields.length !== 2 || fields[0] !== 'answer') throw new Error('...');
/// if (fields[1] === 'same') return 'same'; if (fields[1] === 'give-way') return 'give-way';
/// throw new Error('...');
/// ```
pub fn receive_answer(reader: &mut impl Read) -> io::Result<Option<BuildAnswer>> {
    // A closed connection before the answer is no answer at all.
    let Some(fields) = read_message(reader)? else {
        return Ok(None);
    };
    if fields.len() != 2 || fields[0].as_slice() != ANSWER_WORD {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the message is not a build answer",
        ));
    }
    let word = fields[1].as_slice();
    if word == SAME_WORD {
        return Ok(Some(BuildAnswer::Same));
    }
    if word == GIVE_WAY_WORD {
        return Ok(Some(BuildAnswer::GiveWay));
    }
    return Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "the build answer is neither the same nor give-way",
    ));
}
