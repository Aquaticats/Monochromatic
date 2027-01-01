//! What:
//! Showing what changed in the rules,
//! and reading the copy safely.
//! Why:
//! The administrator could read every file and must not be led to one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('changing the rules', () => {});
//! ```

/// What:
/// The standard library's files and links.
/// Why:
/// The tests put different things in the place of the copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { symlink, writeFile } from 'node:fs/promises';
/// ```
use std::{
    fs,
    os::unix::fs::symlink,
};

/// What:
/// A function that makes a folder for one test,
/// which is deleted when the test ends.
/// Why:
/// Every test has files of its own,
/// and they are in the build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempDisposable } from 'node:fs/promises';
/// ```
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::fixture;

/// What:
/// The functions under test.
/// Why:
/// Each test calls one of them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readTheCopy, whatIsDifferent } from './changing_the_rules.ts';
/// ```
use super::{
    read_the_copy,
    what_is_different,
};

/// Only the lines in the middle are shown.
/// Signs that a terminal would act on are spelled out,
/// so they cannot hide a line.
#[test]
fn only_different_lines_are_shown() {
    assert_eq!(
        what_is_different("a\nb\nc\n", "a\nx\ny\nc\n"),
        ["- b", "+ x", "+ y"]
    );
    assert_eq!(what_is_different("a\n", "a\nb\n"), ["+ b"]);
    assert_eq!(what_is_different("a\na\n", "a\n"), ["- a"]);
    assert_eq!(what_is_different("", "\u{1b}[2K"), ["+ \\u{1b}[2K"]);
}

/// Quotes,
/// backslashes and tabs look the same as in the file,
/// and so do letters of every language.
/// A sign that turns the direction of writing around is spelled out.
#[test]
fn rules_are_shown_as_they_are_written() {
    for written in [
        r#"  "goesTo": ["api[.]example"],"#,
        "\t'é\\.日'",
        "\"\"",
        "",
    ] {
        assert_eq!(
            what_is_different("x\n", &format!("x\n{written}\n")),
            [format!("+ {written}")]
        );
    }
    assert_eq!(what_is_different("", "\"\u{202e}\""), ["+ \"\\u{202e}\""]);
}

/// An ordinary file of the person is read.
/// A link,
/// a folder and a file of somebody else are not.
#[test]
fn only_their_own_file_is_read() {
    let folder = fixture("rules-copy");
    let me: u32 = rustix::process::getuid().as_raw();
    fs::write(folder.join("copy"), "text").expect("writes");
    symlink(folder.join("copy"), folder.join("link")).expect("links");
    assert_eq!(
        read_the_copy(&folder.join("copy"), me).expect("is mine"),
        "text"
    );
    read_the_copy(&folder.join("copy"), me + 1).expect_err("is not theirs");
    read_the_copy(&folder.join("link"), me).expect_err("is a link");
    read_the_copy(&folder, me).expect_err("is a folder");
}
