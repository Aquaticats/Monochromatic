//! Tests that every request,
//! answer and report comes back as it was written,
//! through the message format,
//! and that a malformed one is refused.

/// The types under test,
/// from the file this one belongs to.
/// What:
///     `super::` starts a path at the module that declares this one.
/// Why:
///     The tests build and read them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Answer } from './requests_and_answers_of_client_and_server.ts';
/// ```
use super::Answer;
/// Whether to wait for a program.
/// What:
///     `HowToStart` of the file under test.
/// Why:
///     A "start" answer holds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HowToStart } from './requests_and_answers_of_client_and_server.ts';
/// ```
use super::HowToStart;
/// The client's reports.
/// What:
///     `Report` of the file under test.
/// Why:
///     The third test reads them back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Report } from './requests_and_answers_of_client_and_server.ts';
/// ```
use super::Report;
/// A request.
/// What:
///     `Request` of the file under test.
/// Why:
///     The first test reads one back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Request } from './requests_and_answers_of_client_and_server.ts';
/// ```
use super::Request;
/// The build identity check.
/// What:
///     `is_of_build` of the file under test.
/// Why:
///     The server asks it before reading further.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isOfBuild } from './requests_and_answers_of_client_and_server.ts';
/// ```
use super::is_of_build;
/// Read one message.
/// What:
///     `read_message` of the message format.
/// Why:
///     The tests send through it,
///     as the programs do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readMessage } from './messages_between_client_and_server.ts';
/// ```
use connection_between_a_client_and_its_server::messages::read_message;
/// Write one message.
/// What:
///     `write_message` of the message format.
/// Why:
///     See `read_message`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeMessage } from './messages_between_client_and_server.ts';
/// ```
use connection_between_a_client_and_its_server::messages::write_message;
/// Text of the operating system,
/// owned.
/// What:
///     `OsString` is text which need not be valid Unicode.
/// Why:
///     Requests and answers hold it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsString;
/// Make operating system text of bytes that are not Unicode.
/// What:
///     `OsStringExt` gives `OsString` its `from_vec`.
/// Why:
///     A path need not be UTF-8,
///     and it must arrive as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Buffer } from 'node:buffer';
/// ```
use std::os::unix::ffi::OsStringExt;

/// What:
///     A made-up build identity.
///     `&str` is borrowed text,
///     the sibling of the owned `String`.
/// Why:
///     The real one is made by the programs' build script,
///     which this crate does not have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_BUILD = 'the identity of a build';
/// ```
const A_BUILD: &str = "the identity of a build";

/// What:
///     Sends fields through the message format and reads them back.
///     `&[&[u8]]` lends a list of borrowed byte strings.
/// Why:
///     The tests see what the other side of a connection sees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sent(fields: readonly Uint8Array[]): Uint8Array[];
/// ```
fn sent(fields: &[&[u8]]) -> std::io::Result<Vec<Vec<u8>>> {
    // What:     `Vec::new()` is an empty list standing for the connection; `&mut` lends it to be written and
    //           `.as_slice()` views it for reading. `.expect(text)` takes the value out of an `Option`.
    // Why:      No socket is needed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeMessage(connection, fields); return readMessage(connection)!;
    // ```
    let mut connection = Vec::new();
    write_message(&mut connection, fields)?;
    return Ok(read_message(&mut connection.as_slice())?.expect("a message"));
}

/// What:
///     A request with quotes,
///     spaces,
///     a number sign,
///     a non-Latin character,
///     a byte that is not UTF-8 and empty fields comes back unchanged,
///     with the build identity first.
/// Why:
///     Paths and addresses must reach the server exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a request comes back', () => { });
/// ```
#[test]
fn a_request_comes_back_as_it_was_sent() -> std::io::Result<()> {
    // What:     `.into()` converts fixed text into `OsString`; `OsString::from_vec` makes one from bytes;
    //           `vec![...]` builds a list.
    // Why:      The hostile cases, in one request.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = { buildId: A_BUILD, desktopSession: '/run/user/1000/wayland-0', /* ... */ };
    // ```
    let request = Request {
        build_id: A_BUILD.into(),
        desktop_session: "/run/user/1000/wayland-0".into(),
        focus_permission: OsString::new(),
        current_folder: OsString::from_vec(vec![b'/', 0xff]),
        arguments: vec!["a \"b\" 'c' #d 雪.html".into(), OsString::new()],
    };
    let fields = sent(&request.to_fields())?;
    assert!(is_of_build(&fields, A_BUILD.as_bytes()));
    assert_eq!(fields[0], A_BUILD.as_bytes());
    // `assert_eq!` fails unless the two are equal.
    assert_eq!(Request::from_fields(fields)?, request);
    return Ok(());
}

/// What:
///     Each answer comes back,
///     and "other-version" is one field of exactly that word.
/// Why:
///     That word is what a client of another build reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('answers come back', () => { });
/// ```
#[test]
fn each_answer_comes_back_as_it_was_sent() -> std::io::Result<()> {
    let answers = [
        Answer::OtherVersion,
        Answer::OtherDesktopSession,
        Answer::Done,
        Answer::Start {
            how: HowToStart::WaitUntilItEnds,
            program: "/a b/program".into(),
            arguments: vec!["--open".into(), "file:///%22#雪".into()],
        },
        Answer::Start {
            how: HowToStart::LeaveItRunning,
            program: "browser".into(),
            arguments: Vec::new(),
        },
    ];
    for answer in answers {
        assert_eq!(Answer::from_fields(sent(&answer.to_fields())?)?, answer);
    }
    assert_eq!(
        Answer::OtherVersion.to_fields(),
        vec![b"other-version".as_slice()]
    );
    return Ok(());
}

/// What:
///     Both reports come back,
///     and a text of bytes that are not UTF-8 is still readable.
/// Why:
///     The text is shown in the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('reports come back', () => { });
/// ```
#[test]
fn each_report_comes_back_as_it_was_sent() -> std::io::Result<()> {
    for report in [
        Report::Started,
        Report::Failed {
            // `.to_owned()` copies fixed text into owned text.
            text: "it said \"no\" 雪".to_owned(),
        },
    ] {
        assert_eq!(Report::from_fields(sent(&report.to_fields())?)?, report);
    }
    let odd = Report::from_fields(vec![b"failed".to_vec(), vec![b'x', 0xff]])?;
    assert_eq!(
        odd,
        Report::Failed {
            text: "x\u{fffd}".to_owned()
        }
    );
    return Ok(());
}

/// What:
///     Too few fields,
///     too many,
///     unknown names,
///     a zero byte in a path and another build are all refused.
/// Why:
///     Nothing half-read may become a window or a program to start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('malformed messages are refused', () => { });
/// ```
#[test]
fn malformed_messages_are_refused() {
    // `.is_err()` is true when the `Result` is a failure; `.to_vec()` copies the bytes into an owned list.
    assert!(Request::from_fields(vec![b"id".to_vec(), Vec::new(), Vec::new()]).is_err());
    assert!(
        Request::from_fields(vec![
            b"id".to_vec(),
            b"a\0b".to_vec(),
            Vec::new(),
            Vec::new()
        ])
        .is_err()
    );
    assert!(Answer::from_fields(Vec::new()).is_err());
    assert!(Answer::from_fields(vec![b"maybe".to_vec()]).is_err());
    assert!(Answer::from_fields(vec![b"done".to_vec(), Vec::new()]).is_err());
    assert!(
        Answer::from_fields(vec![b"start".to_vec(), b"later".to_vec(), b"p".to_vec()]).is_err()
    );
    assert!(Answer::from_fields(vec![b"start".to_vec(), b"wait".to_vec()]).is_err());
    assert!(Report::from_fields(vec![b"failed".to_vec()]).is_err());
    assert!(Report::from_fields(vec![b"started".to_vec(), Vec::new()]).is_err());
    assert!(!is_of_build(
        &[b"another build".to_vec()],
        A_BUILD.as_bytes()
    ));
    assert!(!is_of_build(&[], A_BUILD.as_bytes()));
}
