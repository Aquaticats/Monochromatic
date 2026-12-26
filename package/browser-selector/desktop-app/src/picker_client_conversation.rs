//! One link's conversation with the picker server:
//! the request,
//! the answers,
//! the programs started for them and the reports.
//! `requests_and_answers_of_client_and_server.rs` of the shared crate says what each side sends.

/// The client's file that starts what the user chose.
/// What:
///     `crate::` starts a path at this program's own top.
/// Why:
///     A "start" answer is carried out by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as startingAProgram from './picker_client_starting_a_program_on_linux.ts';
/// ```
use crate::starting_a_program;
/// The connection between the client and the server.
/// What:
///     `Connection` is one end of a conversation.
/// Why:
///     The conversation reads and writes one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Connection } from '@monochromatic-dev/browser-selector-shared/connection';
/// ```
use browser_selector_shared_by_client_and_server::connection_between_client_and_server::Connection;
/// Read one message.
/// What:
///     `read_message` returns a message's fields,
/// or nothing when the other end closed.
/// Why:
///     Every answer is one message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readMessage } from '@monochromatic-dev/browser-selector-shared/messages';
/// ```
use browser_selector_shared_by_client_and_server::messages_between_client_and_server::read_message;
/// Send one message.
/// What:
///     `write_message` writes a list of fields as one message.
/// Why:
///     The request and each report are one message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeMessage } from '@monochromatic-dev/browser-selector-shared/messages';
/// ```
use browser_selector_shared_by_client_and_server::messages_between_client_and_server::write_message;
/// The server's answers.
/// What:
///     `Answer` is one of four cases.
/// Why:
///     The conversation acts on the case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer } from '@monochromatic-dev/browser-selector-shared/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Answer;
/// Whether to wait for a program.
/// What:
///     `HowToStart` is the second part of a "start" answer.
/// Why:
///     It travels with the program to the file that starts it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HowToStart } from '@monochromatic-dev/browser-selector-shared/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::HowToStart;
/// The client's reports.
/// What:
///     `Report` is "started" or "failed" with words.
/// Why:
///     The server waits for one after each "start".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Report } from '@monochromatic-dev/browser-selector-shared/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Report;
/// A request.
/// What:
///     `Request` is the record of what a client asks.
/// Why:
///     The conversation sends one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Request } from '@monochromatic-dev/browser-selector-shared/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Request;
/// Text of the operating system,
/// owned.
/// What:
///     `OsString` is a path or an argument as the operating system holds it.
/// Why:
///     A "start" answer names the program and its arguments so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsString;
/// The standard library's input and output failures.
/// What:
///     The module `std::io`.
/// Why:
///     An answer that cannot be understood is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;

/// What:
///     How often one link is asked of a server before the client gives up on servers.
///     `usize` is a count the size of an address (not `u8` or `u32`),
///     which is what a range counts in.
/// Why:
///     A server can leave between the connection and the answer:
///     it ended after its idle time,
///     or a newer build
///     asked it to leave.
///     The first ask can meet such a server,
///     the second its successor,
///     and the third covers one that left in the same way.
///     A server that ends every conversation is not helped by a fourth.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const ASKS_PER_LINK = 3;
/// ```
pub(crate) const ASKS_PER_LINK: usize = 3;

/// What:
///     The next thing the server said.
///     An `enum` is a type whose value is exactly one of the listed cases;
///     a case with `(...)` carries a value.
/// Why:
///     The two places that wait for an answer decide on these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Heard = { answer: Answer } | 'server-left' | { notUnderstood: Error };
/// ```
enum Heard {
    /// An answer of the format.
    Answer(
        /// The answer itself.
        Answer,
    ),
    /// The connection ended.
    ServerLeft,
    /// Fields that are no answer of the format.
    NotUnderstood(
        /// Why they are none.
        io::Error,
    ),
}

/// What:
///     Waits for the server's next message.
///     `&mut Connection` lends the connection to be read,
///     which moves its position.
/// Why:
///     A server that left is told apart from one that said something else than an answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nextAnswer(connection: Connection): Heard;
/// ```
fn next_answer(connection: &mut Connection) -> Heard {
    // What:     `match` on the `Result` of an `Option`: `Ok(Some(fields))` is a message, `Ok(None)` a closed
    //           connection and `Err(_)` a failed read, which a server that died also gives.
    // Why:      Both ends of a conversation that was cut off are "the server left".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let fields; try { fields = readMessage(connection); } catch { return 'server-left'; }
    // if (fields === undefined) return 'server-left';
    // ```
    let fields = match read_message(connection) {
        Ok(Some(received)) => received,
        Ok(None) | Err(_) => return Heard::ServerLeft,
    };
    match Answer::from_fields(fields) {
        Ok(answer) => return Heard::Answer(answer),
        Err(error) => return Heard::NotUnderstood(error),
    }
}

/// What:
///     Has a server show the picker for one request and carries out what the user chooses.
///     `impl FnMut() -> Result<Connection, String>` is any function or closure that answers a connection or the
///     words why there is none.
///     `Ok(())` means the link was dealt with;
///     `Err(words)` that the picker must run without a server,
///     and why.
/// Why:
///     The client's whole work with a server.
///     The way to a connection is handed in,
///     so a test can talk to a server of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function haveThePickerShown(request: Request, connect: () => Connection): void; // throws the words
/// ```
pub(crate) fn have_the_picker_shown(
    request: &Request,
    mut connect: impl FnMut() -> Result<Connection, String>,
) -> Result<(), String> {
    // `.to_fields()` lends the request's fields, in the order they travel in.
    let fields = request.to_fields();
    // What:     `for _ in 0..ASKS_PER_LINK` repeats that many times; `_` says the count is not read.
    // Why:      See `ASKS_PER_LINK`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let ask = 0; ask < ASKS_PER_LINK; ask++) { ... }
    // ```
    for _ in 0..ASKS_PER_LINK {
        // `connect()?` returns the words at once when there is no connection.
        let mut connection = connect()?;
        // What:     `write_message` sends the request; `.is_err()` is true when that failed, and `continue` goes on to
        //           the next ask.
        // Why:      A connection that cannot be written to is a server that left.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { writeMessage(connection, fields); } catch { continue; }
        // ```
        if write_message(&mut connection, &fields).is_err() {
            continue;
        }
        match next_answer(&mut connection) {
            // What:     `Heard::Answer(Answer::OtherVersion)` matches the case inside the case. `|` joins two
            //           patterns that share a branch.
            // Why:      A server that left, or one of another build that has already closed its socket, is followed
            //           by a new one: the next ask starts it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (heard === 'server-left' || heard.answer.name === 'other-version') continue;
            // ```
            Heard::ServerLeft | Heard::Answer(Answer::OtherVersion) => continue,
            // `.to_owned()` copies fixed text into owned text; `Err(...)` is the failure case of `Result`.
            Heard::Answer(Answer::OtherDesktopSession) => {
                return Err(
                    "the picker server shows its windows in another desktop session".to_owned(),
                );
            }
            Heard::Answer(Answer::Done) => return Ok(()),
            // What:     `Answer::Start { how, program, arguments }` takes the case's values out under those names.
            // Why:      The user chose.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const { how, program, arguments: given } = heard.answer;
            // ```
            Heard::Answer(Answer::Start {
                how,
                program,
                arguments,
            }) => return start_what_was_chosen(connection, how, program, arguments),
            Heard::NotUnderstood(error) => {
                return Err(format!(
                    "the picker server's answer could not be understood ({error})"
                ));
            }
        }
    }
    return Err(format!(
        "no picker server took the link in {ASKS_PER_LINK} tries: each one left or is of another build"
    ));
}

/// What:
///     Starts the chosen program,
///     reports how that went,
///     and after a failure waits for the user's next choice.
///     `mut connection` takes the connection over,
///     so it closes when this function returns.
/// Why:
///     The window stays until the server is told the program started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startWhatWasChosen(connection: Connection, how: HowToStart, program: string, argumentsGiven: string[]): void;
/// ```
fn start_what_was_chosen(
    mut connection: Connection,
    mut how: HowToStart,
    mut program: OsString,
    mut arguments: Vec<OsString>,
) -> Result<(), String> {
    // `loop` repeats until a `return` leaves it: once for each choice the user makes.
    loop {
        // What:     `starting_a_program::start` with the program and arguments lent; `match` turns its two outcomes
        //           into the two reports.
        // Why:      The server's window shows the words of a failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let report: Report; try { start(how, program, argumentsGiven); report = 'started'; } catch (e) { report = { failed: e }; }
        // ```
        let report = match starting_a_program::start(how, &program, &arguments) {
            Ok(()) => Report::Started,
            Err(text) => Report::Failed {
                text,
            },
        };
        // What:     `let _ = ...` discards the answer of the write.
        // Why:      The server may have closed its end already, after the user cancelled: what it said before is
        //           still read below, and a program that started needs no reader.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { writeMessage(connection, report.toFields()); } catch {}
        // ```
        let _ = write_message(&mut connection, &report.to_fields());
        // `==` compares the two records.
        if report == Report::Started {
            return Ok(());
        }
        match next_answer(&mut connection) {
            // The user cancelled, during the start or after reading why it failed.
            Heard::Answer(Answer::Done) => return Ok(()),
            // Another choice: `how: chosen_how` takes the value out under a new name.
            Heard::Answer(Answer::Start {
                how: chosen_how,
                program: chosen_program,
                arguments: chosen_arguments,
            }) => {
                how = chosen_how;
                program = chosen_program;
                arguments = chosen_arguments;
            }
            // Anything else leaves the link unopened and no window to choose in.
            Heard::Answer(Answer::OtherVersion | Answer::OtherDesktopSession)
            | Heard::ServerLeft
            | Heard::NotUnderstood(_) => {
                return Err("the picker server ended while its window showed why a program could not be started".to_owned());
            }
        }
    }
}

/// The tests of this file stand beside it.
#[cfg(test)]
#[path = "picker_client_conversation_tests.rs"]
mod picker_client_conversation_tests;
