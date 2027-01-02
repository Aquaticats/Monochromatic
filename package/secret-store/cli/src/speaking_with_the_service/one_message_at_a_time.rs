//! What:
//! Sends and receives one message.
//! Why:
//! A message is one line of JSON,
//! so its end is easy to see.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! socket.write(JSON.stringify(message) + '\n');
//! ```

/// What:
/// Reading and writing in the standard library.
/// `BufReader` collects what comes in,
/// `BufRead` can then read one line,
/// `Read` can set an end,
/// and `Write` sends.
/// Why:
/// The command waits for exactly one answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createInterface } from 'node:readline/promises';
/// ```
use std::io::{
    self,
    BufRead,
    BufReader,
    Read,
    Write,
};

/// What:
/// A connection within this computer.
/// Why:
/// It is a file that only its owner can open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { connect } from 'node:net';
/// ```
use std::os::unix::net::UnixStream;

/// What:
/// The path type that borrows its text.
/// Why:
/// The connection has a path like a file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;

/// What:
/// The promises of a type that it can be read and written.
/// Why:
/// The two functions here work for questions and for answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JSON.stringify and JSON.parse.
/// ```
use serde::{
    Serialize,
    de::DeserializeOwned,
};

/// What:
/// A wrapper that overwrites its contents when they are no longer needed.
/// Why:
/// An answer can hold real values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing alike: call `buffer.fill(0)` by hand on a Uint8Array.
/// ```
use zeroize::Zeroizing;

/// What:
/// What can be asked and answered.
/// Why:
/// The command sends the one and gets the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer, Question } from './questions_and_answers.ts';
/// ```
use crate::speaking_with_the_service::questions_and_answers::{
    Answer,
    Question,
};

/// What:
/// The longest question that the service reads,
/// in bytes.
/// Why:
/// A question holds at most one path,
/// and Linux allows no path longer than 4096 bytes.
/// In JSON each of them can take up six.
/// Without an end,
/// a broken program could fill the memory of the service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONGEST_QUESTION = 8 * 4096;
/// ```
pub const LONGEST_QUESTION: u64 = 8 * 4096;

/// What:
/// Turns a message into its line.
/// Why:
/// JSON writes a line break inside of a text as `\n`,
/// so the only real one is at the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asLine = (message: unknown) => JSON.stringify(message) + '\n';
/// ```
pub fn as_line<Message: Serialize>(message: &Message) -> io::Result<Zeroizing<Vec<u8>>> {
    let mut line: Zeroizing<Vec<u8>> = Zeroizing::new(serde_json::to_vec(message)?);
    line.push(b'\n');
    return Ok(line);
}

/// What:
/// Reads a message out of its line.
/// Why:
/// The message of a failure leaves out the line,
/// because it can hold a real value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fromLine = <Message>(line: string) => JSON.parse(line) as Message;
/// ```
pub fn from_line<Message: DeserializeOwned>(line: &[u8]) -> io::Result<Message> {
    return match serde_json::from_slice(line) {
        Ok(message) => Ok(message),
        Err(problem) => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "the message was not understood at column {}; if secret was just updated, type: sudo secret install",
                problem.column()
            ),
        )),
    };
}

/// What:
/// Asks the service one question and waits for the answer.
/// Why:
/// If the service is not running,
/// systemd starts it now and the question waits for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function ask(at: string, question: Question): Promise<Answer>
/// ```
pub fn ask(
    at: &Path,
    question: &Question,
) -> io::Result<Answer> {
    return ask_on(UnixStream::connect(at)?, question);
}

/// What:
/// Asks one question on a connection that is open already.
/// Why:
/// Linux tells the service who opened it.
/// The command can give up its special group between opening and asking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function askOn(connection: Socket, question: Question): Promise<Answer>
/// ```
pub fn ask_on(
    mut connection: UnixStream,
    question: &Question,
) -> io::Result<Answer> {
    // What:
    // Goes on to read when the service closed the connection before the question was written.
    // Why:
    // A service that refuses says why before it closes,
    // and that answer can be read still.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await write(connection, line).catch((problem) => { if (problem.code !== 'EPIPE') throw problem; });
    // ```
    if let Err(problem) = connection.write_all(&as_line(question)?)
        && problem.kind() != io::ErrorKind::BrokenPipe
    {
        return Err(problem);
    }
    let mut line: Zeroizing<Vec<u8>> = Zeroizing::new(Vec::new());
    BufReader::new(&connection).read_until(b'\n', &mut line)?;
    if line.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "the service ended without an answer",
        ));
    }
    return from_line(&line);
}

/// What:
/// Reads one question from a connection.
/// Why:
/// The service uses it,
/// with an end to how much it reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function readQuestion(connection: Readable): Promise<Question>
/// ```
pub fn read_question(connection: impl Read) -> io::Result<Question> {
    let mut line: Vec<u8> = Vec::new();
    BufReader::new(connection.take(LONGEST_QUESTION)).read_until(b'\n', &mut line)?;
    return from_line(&line);
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // one_message_at_a_time.unit.test.ts
/// ```
#[cfg(test)]
#[path = "one_message_at_a_time_tests.rs"]
mod tests;
