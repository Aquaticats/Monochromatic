//! Tests the sentences a window shows when it has no rows,
//! which need no display and no browser of this machine.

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
    assert_eq!(nothing.message, "Open a link or HTML file to choose a browser.");
    assert!(nothing.choices.is_empty());
    // `OsString::from` turns fixed text into operating system text, and `&[...]` lends a list of two.
    let two = content_for(
        &[OsString::from("a"), OsString::from("b")],
        Path::new("/"),
    );
    assert_eq!(two.message, "Open one link or local file per request.");
    let neither = content_for(&[OsString::from("ftp://example.test/file")], Path::new("/"));
    assert_eq!(neither.message, "Open an HTTP or HTTPS link, or a local file.");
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
