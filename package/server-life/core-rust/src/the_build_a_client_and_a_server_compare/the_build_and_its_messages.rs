//! What:
//!  The words a client and a server say first:
//!  the build a client announces,
//!  whether it asks for work or asks the server to end,
//!  the three answers a server may give,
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
///     The second field of an answer that says every place is taken.
/// Why:
///     A client of the same build learns that the server is full after the build exchange,
///     while another build and an end request are still heard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FULL_WORD = new TextEncoder().encode('full');
/// ```
const FULL_WORD: &[u8] = b"full";

/// What:
///     The fixed first field of a client's message that asks the server to end.
/// Why:
///     The request has the same three-field shape as a build message,
///     so the server compares the build and can hear the request before it counts a place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ASK_TO_END_WORD = new TextEncoder().encode('ask-to-end');
/// ```
const ASK_TO_END_WORD: &[u8] = b"ask-to-end";

/// What:
///     The two messages a client may send first:
///     one asking to be served its build's work,
///     and one asking the server to end.
///     The sibling is `BuildAnswer`,
///     which the server sends back.
/// Why:
///     The server learns the client's build and its intent in one bounded message,
///     before it takes a place for the client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FirstMessage = { kind: 'build' | 'ask-to-end'; build: Build };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FirstMessage {
    /// The client asks the server to serve its build's work.
    Build(
        /// The build the client asks the server to serve.
        Build,
    ),
    /// The client asks the server to end,
    /// heard even when every place is taken.
    AskToEnd(
        /// The build the client asks the server to end as its own.
        Build,
    ),
}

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
///     The three words a server may answer with.
///     The sibling `bool` would hide which word is which at every use.
/// Why:
///     A client reads one of them and knows whether to send its work here,
///     go elsewhere,
///     or wait for a place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BuildAnswer = 'same' | 'give-way' | 'full';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BuildAnswer {
    /// The server has the same build and will take the client's work.
    Same,
    /// The server ends and takes nobody new;
    /// the client goes to another server.
    GiveWay,
    /// The server has the same build but every place is taken;
    /// the client sends no work yet.
    Full,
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
    return send_first_message(writer, BUILD_WORD, build);
}

/// What:
///     Writes one client's request that the server end,
///     in the same three-field shape as the build message with `ask-to-end` first.
/// Why:
///     Every server built on `serve_until_end` hears the request in its own build exchange,
///     even when its places are all taken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeMessage(writer, [ASK_TO_END_WORD, Buffer.from(String(build.protocol)), build.identity]);
/// ```
pub fn send_ask_to_end(
    writer: &mut impl Write,
    build: &Build,
) -> io::Result<()> {
    return send_first_message(writer, ASK_TO_END_WORD, build);
}

/// What:
///     Writes the three-field first message with `word` first,
///     the decimal protocol number second,
///     and the identity bytes last.
/// Why:
///     A build message and a request to end share one shape,
///     so only this place spells that encoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sendFirstMessage(writer, word: Uint8Array, build: Build): void {
///   writeMessage(writer, [word, Buffer.from(String(build.protocol)), build.identity]);
/// }
/// ```
fn send_first_message(
    writer: &mut impl Write,
    word: &[u8],
    build: &Build,
) -> io::Result<()> {
    // `to_string()` makes the decimal text of the protocol number; `.as_bytes()` views it as bytes.
    let protocol = build.protocol.to_string();
    return write_message(writer, &[word, protocol.as_bytes(), &build.identity]);
}

/// What:
///     Reads a client's first message and returns its build and whether it asks the server to end,
///     or `None` when the other side closed before sending anything.
/// Why:
///     The server needs the build and the intent before it takes a place,
///     and a closed connection is not a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fields = readMessage(reader); if (fields === undefined) return undefined;
/// const word = text(fields[0]);
/// if (fields.length !== 3 || (word !== 'build' && word !== 'ask-to-end')) throw new Error('...');
/// const build = { protocol: Number(text(fields[1])), identity: fields[2] };
/// return { kind: word === 'ask-to-end' ? 'ask-to-end' : 'build', build };
/// ```
pub fn receive_first_message(reader: &mut impl Read) -> io::Result<Option<FirstMessage>> {
    // `let Some(fields) = ... else` takes the message out, or returns the closed answer.
    let Some(fields) = read_message(reader)? else {
        return Ok(None);
    };
    let word: &[u8] = fields[0].as_slice();
    if fields.len() != 3 || (word != BUILD_WORD && word != ASK_TO_END_WORD) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the first message is neither a build nor a request to end",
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
    let build = Build {
        protocol,
        identity: fields[2].clone(),
    };
    if word == ASK_TO_END_WORD {
        return Ok(Some(FirstMessage::AskToEnd(build)));
    }
    return Ok(Some(FirstMessage::Build(build)));
}

/// What:
///     Writes the server's answer,
///     the fixed shape of two fields:
///     `answer` and `same`,
///     `give-way` or `full`.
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
        BuildAnswer::Full => FULL_WORD,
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
    if word == FULL_WORD {
        return Ok(Some(BuildAnswer::Full));
    }
    return Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "the build answer is neither the same, give-way nor full",
    ));
}
