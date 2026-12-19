//! What:
//! Unit tests of `readable_path` in `readable_path.rs`.
//! Why:
//! The `link` command's failure line must name the directory argument's own bytes,
//! so the text must keep a byte that is not valid UTF-8 instead of replacing it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // readable-path.unit.test.ts
//! describe('readablePath', () => { ... });
//! ```

/// Imports the function under test.
use crate::readable_path::readable_path;

/// Imports the borrowed operating-system text type.
use std::ffi::OsStr;

/// What:
/// `use std::os::unix::ffi::OsStrExt;` imports the trait that adds `from_bytes` to `OsStr`.
/// Why:
/// The test builds a path from a list of bytes that is not valid UTF-8,
/// which no string literal can hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Buffer.from([0x2f, 0xff]) needs no import.
/// ```
use std::os::unix::ffi::OsStrExt;

/// Imports the borrowed path type.
use std::path::Path;

/// Imports the scratch directories.
use crate::test_scratch::scratch;

/// An ordinary directory path is written as it is,
/// with no quotes and no escapes,
/// because that is the text every other message of the crate already uses for it.
#[test]
fn writes_a_path_of_valid_text_as_it_is() {
    let root = scratch();
    let path = root.path().join("home/.cache/bin");
    assert_eq!(
        readable_path(path.as_path()),
        path.to_str().expect("the path is UTF-8")
    );
}

/// A path holding a byte that is not valid UTF-8 keeps that byte as `\xFF` inside quotes,
/// so the text names the same directory the program used.
#[test]
fn keeps_a_byte_that_is_not_valid_text() {
    let path = Path::new(OsStr::from_bytes(b"/tmp/linkdir\xff"));

    assert_eq!(readable_path(path), "\"/tmp/linkdir\\xFF\"");
}

/// The replacement character `Path::display` substitutes never appears in the text,
/// because a reader would take it for a byte somebody really typed.
#[test]
fn never_writes_the_replacement_character() {
    let path = Path::new(OsStr::from_bytes(b"/tmp/linkdir\xff"));

    // `.contains(...)` asks whether the character is anywhere in the text.
    assert!(!readable_path(path).contains('\u{fffd}'));
}

/// A name that really holds a backslash is doubled in the quoted form,
/// so it cannot be read as an escape for a byte that is not valid UTF-8.
#[test]
fn doubles_a_backslash_in_the_quoted_form() {
    let path = Path::new(OsStr::from_bytes(b"/tmp/linkdir\\\xff"));

    assert_eq!(readable_path(path), "\"/tmp/linkdir\\\\\\xFF\"");
}
