//! What the client and the server say to each other:
//! the order of a request's fields,
//! the names of the answers
//! and the reports of the client.
//!
//! Both programs read the types of this file,
//! so neither spells a field or a name on its own.
//! `messages_between_client_and_server.rs` says how a list of fields travels.
//!
//! One conversation is one connection:
//!
//! 1. The client connects and sends one request.
//! 2. The server answers "other-version" or "other-desktop-session" and closes the connection,
//!    or it opens a window.
//! 3. When the user cancels or closes the window,
//!    the server sends "done" and closes the connection.
//! 4. When the user chooses,
//!    the server sends "start",
//!    then "wait" or "leave",
//!    then the program and its arguments.
//!    The client starts that program and reports "started",
//!    or "failed" and a text.
//!    After "started" the server closes the window and the connection.
//!    After "failed" it shows the text,
//!    and the user may choose again or cancel.
//!
//! What a client can count on beyond that:
//!
//! - A connection that ends before the first answer means that the server left;
//!   the client starts a server and asks again.
//! - "done" can arrive while the client is still starting a program,
//!   when the user cancels meanwhile.
//! - A client that closes its end takes its window with it.

/// Text of the operating system,
/// owned.
/// What:
///     `OsString` is a path,
///     an argument or a value of the environment,
///     which need not be valid Unicode.
///     Its siblings are `String` (always valid UTF-8) and the borrowed `OsStr`.
/// Why:
///     A request holds the client's paths and arguments exactly as the operating system gave them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsString;
/// The standard library's input and output failures.
/// What:
///     The module `std::io`,
///     brought in under its own name `io`;
///     `io::Result` is "a value,
///     or why reading or writing failed".
/// Why:
///     A message that does not fit this file's types fails as a message that cannot be read does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;

/// The conversion between the operating system's text and the bytes of a field,
/// from this crate.
/// What:
///     `crate::` starts a path at this crate's own top;
///     `native_text` is the module that turns text into bytes and back.
/// Why:
///     Paths and arguments travel as bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { bytesOf, textFrom } from './native_text_as_bytes_on_unix.ts';
/// ```
use crate::native_text;

/// What:
///     The identity of this build,
///     as text built into the program.
///     `env!("...")` reads a variable while the program is compiled,
///     not while it runs;
///     the `!` marks a macro,
///     code that writes code.
///     `&str` is borrowed text,
///     the sibling of the owned `String`.
/// Why:
///     `build.rs` makes it from the sources,
///     so the client and the server of one build send and expect the same text,
///     and two different builds do not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const BUILD_ID: string = import.meta.env.BROWSER_SELECTOR_BUILD_ID;
/// ```
pub const BUILD_ID: &str = env!("BROWSER_SELECTOR_BUILD_ID");

/// What:
///     `const ANSWER_OTHER_VERSION: &[u8]` is a fixed list of bytes built into the program;
///     `b"..."` writes bytes as text.
///     `&[u8]` is a borrowed run of bytes,
///     the sibling of the owned `Vec<u8>`.
/// Why:
///     A field of a message is bytes,
///     and a fixed name needs no copy.
///     This one answer must never change:
///     it is what a client of another build reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANSWER_OTHER_VERSION = 'other-version';
/// ```
const ANSWER_OTHER_VERSION: &[u8] = b"other-version";
/// The answer to a request from another desktop session than the server's.
const ANSWER_OTHER_DESKTOP_SESSION: &[u8] = b"other-desktop-session";
/// The answer when the user cancels or closes the window.
const ANSWER_DONE: &[u8] = b"done";
/// The answer when the user chooses.
const ANSWER_START: &[u8] = b"start";
/// The second field of "start" for a program the client waits for.
const HOW_WAIT: &[u8] = b"wait";
/// The second field of "start" for a program the client leaves running.
const HOW_LEAVE: &[u8] = b"leave";
/// The client's report that the program was started.
const REPORT_STARTED: &[u8] = b"started";
/// The client's report that the program could not be started.
const REPORT_FAILED: &[u8] = b"failed";

/// What:
///     Asks whether a received message was sent by a program of this build.
///     `&[Vec<u8>]` lends the list of fields;
///     `-> bool` answers yes or no.
/// Why:
///     The build identity is the first field of a request.
///     It is compared before anything else is read,
///     because another build may lay out the rest differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function isOfThisBuild(fields: readonly Uint8Array[]): boolean;
/// ```
pub fn is_of_this_build(fields: &[Vec<u8>]) -> bool {
    // What:     `.first()` gives the first field as an `Option`, Rust's "a value or nothing".
    //           `.is_some_and(|field| ...)` is true when there is one and the test holds; `|field| ...` is an
    //           arrow function with its parameter between the bars. `.as_slice()` views the owned list as
    //           borrowed bytes and `.as_bytes()` views the text as bytes.
    // Why:      A request with no field at all is of no build.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return fields[0] !== undefined && equalBytes(fields[0], BUILD_ID);
    // ```
    return fields
        .first()
        .is_some_and(|field| return field.as_slice() == BUILD_ID.as_bytes());
}

/// What:
///     `#[derive(Debug, PartialEq)]` makes the compiler write two methods for the record:
///     a printable form for failure messages and `==`.
///     `struct` declares a record type and `pub` offers it to other files.
///     The fields stand in the order they travel in.
/// Why:
///     This is the one place that says what a request holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Request = {
///   buildId: Uint8Array;
///   desktopSession: string;
///   focusPermission: string;
///   currentFolder: string;
///   arguments: string[];
/// };
/// ```
#[derive(Debug, PartialEq)]
pub struct Request {
    /// The identity of the client's build.
    /// What:
    ///     `Vec<u8>` is an owned list of bytes,
    ///     the sibling of the borrowed `[u8]`.
    /// Why:
    ///     A request from another build holds another text,
    ///     which this program must keep as it came.
    pub build_id: Vec<u8>,
    /// The desktop session the link was opened from.
    /// On Linux it is the full path of the Wayland socket.
    /// Empty where a system has none.
    pub desktop_session: OsString,
    /// The permission to take the keyboard focus that the desktop gave the client,
    /// which the new window uses.
    /// On Linux it is the activation token.
    /// Empty when there is none.
    pub focus_permission: OsString,
    /// The client's current folder,
    /// which a relative path is read against.
    pub current_folder: OsString,
    /// Every command line argument of the client after its own name.
    /// What:
    ///     `Vec<OsString>` is an owned list of owned texts.
    /// Why:
    ///     The server reads them as the picker reads its own arguments.
    pub arguments: Vec<OsString>,
}

/// What:
///     `impl Request { ... }` adds functions to the record,
///     as the body of a TS `class` does.
///     `Self` inside it is the record's own type.
/// Why:
///     Turning a request into fields and back belongs to the request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Request { toFields(): Uint8Array[] { } static fromFields(fields: Uint8Array[]): Request { } }
/// ```
impl Request {
    /// What:
    ///     Lends the fields of the request in the order they travel in.
    ///     `&self` is `this` lent to read,
    ///     and `Vec<&[u8]>` is a new list of borrowed runs of bytes,
    ///     each pointing into the record.
    /// Why:
    ///     The message writer takes borrowed fields,
    ///     so nothing is copied twice.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// toFields(): Uint8Array[]
    /// ```
    pub fn to_fields(&self) -> Vec<&[u8]> {
        // What:     `vec![...]` builds a list from its elements; `let mut` declares a local that may change.
        //           `&self.desktop_session` lends the field to `bytes_of`.
        // Why:      The fixed fields come first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fields = [this.buildId, bytesOf(this.desktopSession), ...];
        // ```
        let mut fields: Vec<&[u8]> = vec![
            self.build_id.as_slice(),
            native_text::bytes_of(&self.desktop_session),
            native_text::bytes_of(&self.focus_permission),
            native_text::bytes_of(&self.current_folder),
        ];
        // What:     `for argument in &self.arguments` walks the list without taking it over; `.push` appends.
        // Why:      The arguments follow, one field each.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const argument of this.arguments) fields.push(bytesOf(argument));
        // ```
        for argument in &self.arguments {
            fields.push(native_text::bytes_of(argument));
        }
        return fields;
    }

    /// What:
    ///     Reads a request out of received fields.
    ///     `Vec<Vec<u8>>` is taken over,
    ///     so the bytes move into the record.
    ///     `io::Result<Self>` is "a request,
    ///     or why there is none".
    /// Why:
    ///     The server works with named values and not with numbered fields.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static fromFields(fields: Uint8Array[]): Request // throws when a field is missing or unusable
    /// ```
    pub fn from_fields(fields: Vec<Vec<u8>>) -> io::Result<Self> {
        // What:     `.into_iter()` turns the list into a cursor that hands over one field at a time.
        // Why:      The fields are read in order and the rest are the arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rest = fields[Symbol.iterator]();
        // ```
        let mut rest = fields.into_iter();
        // What:     `.next()` gives the next field as an `Option`. `.ok_or_else(f)` turns "nothing" into the
        //           failure `f` builds, and `?` returns that failure from this function at once.
        // Why:      A request without its fixed fields is not a request.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const buildId = rest.next().value ?? fail('a field is missing');
        // ```
        let build_id = rest.next().ok_or_else(missing_field)?;
        // `&mut rest` lends the cursor to be moved on.
        let desktop_session = next_text(&mut rest)?;
        let focus_permission = next_text(&mut rest)?;
        let current_folder = next_text(&mut rest)?;
        // What:     `Vec::new()` is an empty list; the loop fills it with one text for each field left.
        // Why:      The number of arguments is not fixed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const args: string[] = [];
        // for (const field of rest) args.push(textFrom(field));
        // ```
        let mut arguments = Vec::new();
        for field in rest {
            arguments.push(native_text::text_from(field)?);
        }
        // What:     `Ok(Self { ... })` is the success case holding the record; a field named alone, as
        //           `build_id`, is short for `build_id: build_id`.
        // Why:      The caller gets the whole request or a failure.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new Request(buildId, desktopSession, focusPermission, currentFolder, args);
        // ```
        return Ok(Self {
            build_id,
            desktop_session,
            focus_permission,
            current_folder,
            arguments,
        });
    }
}

/// What:
///     An `enum` is a type whose value is exactly one of the listed cases,
///     a TS union of tags.
///     `#[derive(Clone, Copy)]` also lets a value be copied like a number.
/// Why:
///     The client either waits for the program or leaves it running,
///     and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type HowToStart = 'wait' | 'leave';
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HowToStart {
    /// The program opens the address and ends;
    /// its exit status says whether that worked.
    WaitUntilItEnds,
    /// The program is the browser itself,
    /// which stays running after the client is gone.
    LeaveItRunning,
}

/// What:
///     The server's answers.
///     A case with `{ ... }` carries values,
///     as one member of a TS tagged union does.
/// Why:
///     This is the one place that says what an answer holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Answer =
///   | { name: 'other-version' }
///   | { name: 'other-desktop-session' }
///   | { name: 'done' }
///   | { name: 'start'; how: HowToStart; program: string; arguments: string[] };
/// ```
#[derive(Debug, PartialEq)]
pub enum Answer {
    /// The request came from another build.
    /// The server accepts no more requests.
    OtherVersion,
    /// The request came from another desktop session.
    OtherDesktopSession,
    /// The user cancelled or closed the window.
    Done,
    /// The user chose:
    /// the client starts `program` with `arguments`.
    Start {
        /// Whether the client waits for the program.
        how: HowToStart,
        /// The program's path.
        program: OsString,
        /// The program's arguments,
        /// the address among them.
        arguments: Vec<OsString>,
    },
}

/// The answers as fields and back.
impl Answer {
    /// What:
    ///     Lends the fields of the answer,
    ///     its name first.
    /// Why:
    ///     The server writes them as one message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// toFields(): Uint8Array[]
    /// ```
    pub fn to_fields(&self) -> Vec<&[u8]> {
        // What:     `match self { ... }` picks the branch for the case the value is, as a `switch` on a tag does;
        //           the compiler refuses a `match` that leaves a case out. `Self::OtherVersion` names a case.
        // Why:      Every answer has its own fields.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (this.name) { case 'other-version': return [ANSWER_OTHER_VERSION]; /* ... */ }
        // ```
        match self {
            Self::OtherVersion => return vec![ANSWER_OTHER_VERSION],
            Self::OtherDesktopSession => return vec![ANSWER_OTHER_DESKTOP_SESSION],
            Self::Done => return vec![ANSWER_DONE],
            // What:     `Self::Start { how, program, arguments }` takes the case's values out under those names.
            // Why:      They become the fields after the name.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const { how, program, arguments: args } = this;
            // ```
            Self::Start {
                how,
                program,
                arguments,
            } => {
                // `match` on the small `enum` gives the field that names it.
                let how_field = match how {
                    HowToStart::WaitUntilItEnds => HOW_WAIT,
                    HowToStart::LeaveItRunning => HOW_LEAVE,
                };
                let mut fields = vec![ANSWER_START, how_field, native_text::bytes_of(program)];
                for argument in arguments {
                    fields.push(native_text::bytes_of(argument));
                }
                return fields;
            }
        }
    }

    /// What:
    ///     Reads an answer out of received fields.
    /// Why:
    ///     The client and the tests act on the case and not on the bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static fromFields(fields: Uint8Array[]): Answer // throws on an unknown or malformed answer
    /// ```
    pub fn from_fields(fields: Vec<Vec<u8>>) -> io::Result<Self> {
        let mut rest = fields.into_iter();
        let name = rest.next().ok_or_else(missing_field)?;
        // What:     `match name.as_slice()` compares the bytes of the name with the fixed names; `_` is the
        //           `default` branch.
        // Why:      The name says what follows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (name) { case ANSWER_DONE: return { name: 'done' }; /* ... */ default: fail('unknown answer'); }
        // ```
        let answer = match name.as_slice() {
            ANSWER_OTHER_VERSION => Self::OtherVersion,
            ANSWER_OTHER_DESKTOP_SESSION => Self::OtherDesktopSession,
            ANSWER_DONE => Self::Done,
            ANSWER_START => {
                let how_field = rest.next().ok_or_else(missing_field)?;
                let how = match how_field.as_slice() {
                    HOW_WAIT => HowToStart::WaitUntilItEnds,
                    HOW_LEAVE => HowToStart::LeaveItRunning,
                    _ => return Err(unusable("an unknown way to start a program")),
                };
                let program = next_text(&mut rest)?;
                let mut arguments = Vec::new();
                // What:     `.by_ref()` lends the cursor to the loop, so it can still be asked afterwards.
                // Why:      The check that nothing follows reads it again.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (const field of rest) args.push(textFrom(field));
                // ```
                for field in rest.by_ref() {
                    arguments.push(native_text::text_from(field)?);
                }
                Self::Start {
                    how,
                    program,
                    arguments,
                }
            }
            _ => return Err(unusable("an unknown answer")),
        };
        // `?` returns at once when a field follows that the answer does not have.
        nothing_follows(rest.next())?;
        return Ok(answer);
    }
}

/// What:
///     The client's two reports after "start".
/// Why:
///     The server closes the window on one and shows a text on the other.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Report = { name: 'started' } | { name: 'failed'; text: string };
/// ```
#[derive(Debug, PartialEq)]
pub enum Report {
    /// The program was started.
    Started,
    /// The program could not be started.
    Failed {
        /// Why not,
        /// in words the window shows.
        /// What:
        ///     `String` is owned UTF-8 text,
        ///     the sibling of the borrowed `&str`.
        /// Why:
        ///     A window shows Unicode text.
        text: String,
    },
}

/// The reports as fields and back.
impl Report {
    /// What:
    ///     Lends the fields of the report,
    ///     its name first.
    /// Why:
    ///     The client writes them as one message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// toFields(): Uint8Array[]
    /// ```
    pub fn to_fields(&self) -> Vec<&[u8]> {
        match self {
            Self::Started => return vec![REPORT_STARTED],
            Self::Failed { text } => return vec![REPORT_FAILED, text.as_bytes()],
        }
    }

    /// What:
    ///     Reads a report out of received fields.
    /// Why:
    ///     The server acts on the case.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static fromFields(fields: Uint8Array[]): Report // throws on an unknown or malformed report
    /// ```
    pub fn from_fields(fields: Vec<Vec<u8>>) -> io::Result<Self> {
        let mut rest = fields.into_iter();
        let name = rest.next().ok_or_else(missing_field)?;
        let report = match name.as_slice() {
            REPORT_STARTED => Self::Started,
            REPORT_FAILED => {
                let text = rest.next().ok_or_else(missing_field)?;
                // What:     `String::from_utf8_lossy` reads the bytes as UTF-8 and puts a replacement character
                //           where they are not; `.into_owned()` makes the result text this record owns.
                // Why:      An error text of another program need not be valid UTF-8, and it is still worth
                //           showing.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // new TextDecoder().decode(text);
                // ```
                Self::Failed {
                    text: String::from_utf8_lossy(&text).into_owned(),
                }
            }
            _ => return Err(unusable("an unknown report")),
        };
        nothing_follows(rest.next())?;
        return Ok(report);
    }
}

/// What:
///     Takes the next field from the cursor and makes operating system text of it.
///     `&mut std::vec::IntoIter<Vec<u8>>` lends the cursor to be moved on.
/// Why:
///     Three fields of a request and one of an answer are read this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nextText(rest: Iterator<Uint8Array>): string;
/// ```
fn next_text(rest: &mut std::vec::IntoIter<Vec<u8>>) -> io::Result<OsString> {
    let field = rest.next().ok_or_else(missing_field)?;
    return native_text::text_from(field);
}

/// What:
///     Fails when the cursor still had a field.
///     `Option<Vec<u8>>` is "a field or nothing" and `()` is "no value".
/// Why:
///     A message with more fields than its name asks for was not written by this format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nothingFollows(next: Uint8Array | undefined): void; // throws when there is one
/// ```
fn nothing_follows(next: Option<Vec<u8>>) -> io::Result<()> {
    // What:     `.is_some()` is true when the `Option` holds a value.
    // Why:      See above.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (next !== undefined) fail('the message holds a field too many');
    // ```
    if next.is_some() {
        return Err(unusable("a field too many"));
    }
    return Ok(());
}

/// What:
///     The failure for a message that ends before a field it needs.
/// Why:
///     Several places meet it,
///     and all of them say the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const missingField = () => new Error('the message holds a field too few');
/// ```
fn missing_field() -> io::Error {
    return unusable("a field too few");
}

/// What:
///     Builds the failure for a message this file cannot use,
///     naming what is wrong.
/// Why:
///     The caller logs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unusable = (problem: string) => new Error(`the message holds ${problem}`);
/// ```
fn unusable(problem: &str) -> io::Error {
    return io::Error::new(
        io::ErrorKind::InvalidData,
        format!("the message holds {problem}"),
    );
}

/// What:
///     `#[cfg(test)]` compiles the next line only for tests;
///     `#[path = "..."] mod ...;` makes the named file a module of this one.
/// Why:
///     The tests of this file stand beside it,
///     and see its private names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A separate *.unit.test.ts file.
/// ```
#[cfg(test)]
#[path = "requests_and_answers_of_client_and_server_tests.rs"]
mod requests_and_answers_of_client_and_server_tests;
