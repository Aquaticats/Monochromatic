//! Tests the sentences a window shows when it has no rows,
//! which need no display and no browser of this machine.

/// What reading the command line found.
/// What:
///     `Reading` is the enum of a message or a target.
/// Why:
///     The new test compares its two cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Reading } from './picker_window.ts';
/// ```
use super::Reading;
/// The functions under test,
/// from the file this one belongs to.
/// What:
///     `super::` starts a path at the module that declares this one.
/// Why:
///     The tests call them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { contentFor } from './picker_window.ts';
/// ```
use super::content_for;
/// The content from a reading already made.
/// What:
///     `content_from_reading` builds a window's content from a reading.
/// Why:
///     The new test checks both reading cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { contentFromReading } from './picker_window.ts';
/// ```
use super::content_from_reading;
/// The message of a failed opening.
/// What:
///     `could_not_open` builds it.
/// Why:
///     The last test reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { couldNotOpen } from './picker_window.ts';
/// ```
use super::could_not_open;
/// Reading the command line.
/// What:
///     `read` asks the disk about a local path and answers the reading.
/// Why:
///     The new test reads a web link,
/// a file and a missing file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { read } from './picker_window.ts';
/// ```
use super::read;
/// The method that makes a file's address.
/// What:
///     `FileExt` gives `gio::File` its `uri`.
/// Why:
///     The test makes the same escaped address as the code under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { pathToFileURL } from 'node:url';
/// ```
use gio::prelude::FileExt;
/// Text of the operating system,
/// owned.
/// What:
///     `OsString` is an argument.
/// Why:
///     The function takes arguments as the operating system gives them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsString;
/// A borrowed path.
/// What:
///     `Path` is a path someone else owns.
/// Why:
///     The current folder of a request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
/// A shared pointer whose value can cross threads.
/// What:
///     `Arc` counts the owners of a value and frees it after the last.
/// Why:
///     The content's rows are held in one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Shared by reference: every holder sees the same array.
/// ```
use std::sync::Arc;

/// What:
///     No argument,
///     two arguments and an address that is neither a web link nor a file each give a sentence and no row.
///     `#[test]` marks a test.
/// Why:
///     None of the three reads the browsers of this machine,
///     so the test depends on nothing outside the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('content without rows', () => { });
/// ```
#[test]
fn a_request_without_one_usable_address_says_what_to_do() {
    // What:     `Path::new("/")` views fixed text as a path. `assert_eq!` fails unless the two are equal; the `!`
    //           marks a macro, code that writes code.
    // Why:      The root folder stands for the client's current folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.equal(contentFor([], '/').message, 'Open a link or HTML file to choose a browser.');
    // ```
    let nothing = content_for(&[], Path::new("/"));
    assert_eq!(
        nothing.message,
        "Open a link or HTML file to choose a browser."
    );
    assert!(nothing.choices.is_empty());
    // `OsString::from` turns fixed text into operating system text, and `&[...]` lends a list of two.
    let two = content_for(&[OsString::from("a"), OsString::from("b")], Path::new("/"));
    assert_eq!(two.message, "Open one link or local file per request.");
    let neither = content_for(&[OsString::from("ftp://example.test/file")], Path::new("/"));
    assert_eq!(
        neither.message,
        "Open an HTTP or HTTPS link, or a local file."
    );
    assert!(neither.address.is_empty());
}

/// The message names the row and gives the reason.
#[test]
fn the_failure_message_names_the_row_and_the_reason() {
    assert_eq!(
        could_not_open("Firefox · Work", "No such file or directory").as_str(),
        "Could not open Firefox · Work. No such file or directory"
    );
}

/// What:
///     Reading keeps a web link unchanged,
///     resolves a relative file to its escaped address,
///     says why a missing file cannot be opened,
///     and content from a reading carries the message or adds no-browser text.
///     `anyhow::Result<()>` lets the test use `?` for file failures.
/// Why:
///     The server reads off the event loop and must produce the same window as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a reading keeps addresses and messages', () => { });
/// ```
#[test]
fn a_reading_keeps_a_link_and_names_a_missing_file() -> anyhow::Result<()> {
    let build = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::create_dir_all(&build)?;
    let fixture = tempfile::tempdir_in(&build)?;
    let file_name = "a # b% 雪.htm";
    let page = fixture.path().join(file_name);
    std::fs::write(&page, "<title>Fixture</title>")?;
    let link = "https://example.test/path?q=%23#tab";
    let web = read(&[OsString::from(link)], fixture.path());
    // `match` on the reading checks its target case.
    let Reading::Target {
        shown_target,
        address,
    } = web
    else {
        panic!("a web link should be a target");
    };
    assert_eq!(shown_target, link);
    assert_eq!(address, link);
    let local = read(&[OsString::from(file_name)], fixture.path());
    let Reading::Target {
        shown_target: local_shown_target,
        address: local_address,
    } = local
    else {
        panic!("a file should be a target");
    };
    assert_eq!(local_shown_target, page.display().to_string());
    let expected = gio::File::for_path(&page).uri().to_string();
    assert_eq!(local_address, expected);
    let missing = read(&[OsString::from("missing.htm")], fixture.path());
    let Reading::Message(message) = missing else {
        panic!("a missing file should be a message");
    };
    assert!(message.contains("could not be opened"), "{message}");
    let message_content = content_from_reading(Reading::Message(message), Arc::new(Vec::new()));
    assert!(message_content.address.is_empty());
    assert!(message_content.choices.is_empty());
    assert!(message_content.message.contains("could not be opened"));
    let target_content = content_from_reading(
        Reading::Target {
            shown_target: link.to_owned(),
            address: link.to_owned(),
        },
        Arc::new(Vec::new()),
    );
    assert_eq!(target_content.shown_target, link);
    assert_eq!(target_content.address, link);
    assert_eq!(
        target_content.message,
        "No browsers are registered on this desktop."
    );
    return Ok(());
}
