//! What:
//! Unit tests of the reader of ripgrep's configuration file (`rg_config.rs`).
//! Why:
//! The reader turns a file into the words ripgrep prepends to a command line,
//! and each case is a way that file can exist or fail to exist:
//! unset,
//! empty,
//! switched off by `--no-config`,
//! readable,
//! or unreadable in one of the three ways the shadow must not guess about.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rg-config.unit.test.ts
//! describe('readRipgrepConfig', () => { it('reads one word per line', () => { ... }); });
//! ```

/// What:
/// Imports the reader and the record it returns.
/// Why:
/// Every case calls `read` directly, with the value the environment would have held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { read, RipgrepConfig } from './rg-config.ts';
/// ```
use super::{
    RipgrepConfig,
    read,
};

/// What:
/// Imports `OsString` (owned operating-system text; the sibling `String` is UTF-8 only).
/// Why:
/// The reader takes the environment's value in the same type the environment hands out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Environment values are strings in Node.
/// ```
use std::ffi::OsString;

/// What:
/// Imports the file-system module (write the fixture files).
/// Why:
/// The fixture is a real file on disk, which is what the reader opens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;

/// What:
/// Imports `Path` (borrowed) and `PathBuf` (owned).
/// Why:
/// The fixture's path is borrowed while writing it and owned inside the expected record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Paths are plain strings in TS.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// `fn text(value: &str) -> OsString` wraps a UTF-8 literal in the operating-system text type.
/// Why:
/// Cases read better as short literals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = (value: string): string => value;
/// ```
fn text(value: &str) -> OsString {
    // `OsString::from(value)` copies the borrowed text into an owned operating-system string.
    return OsString::from(value);
}

/// What:
/// `fn nothing() -> Vec<String>` builds the empty command line several cases need.
/// Why:
/// A case about the variable alone still has to pass a command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nothing = (): string[] => [];
/// ```
fn nothing() -> Vec<String> {
    // `Vec::new()` makes an empty growable list.
    return Vec::new();
}

/// What:
/// `fn texts(items: &[&str]) -> Vec<String>` builds an owned command line from short literals.
/// Why:
/// The `--no-config` cases need one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const texts = (items: string[]): string[] => [...items];
/// ```
fn texts(items: &[&str]) -> Vec<String> {
    let mut owned: Vec<String> = Vec::new();
    for item in items {
        // `.to_string()` copies each borrowed item into an owned `String`.
        owned.push((*item).to_string());
    }
    return owned;
}

/// What:
/// `fn file(directory: &Path, name: &str, body: &[u8]) -> PathBuf` writes one fixture file and answers its path.
/// Why:
/// Three cases differ only in the bytes the file holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const file = (directory: string, name: string, body: Buffer): string => { const path = join(directory, name); fs.writeFileSync(path, body); return path; };
/// ```
fn file(
    directory: &Path,
    name: &str,
    body: &[u8],
) -> PathBuf {
    // `directory.join(name)` appends the file name to the fixture directory.
    let path: PathBuf = directory.join(name);
    // `fs::write(&path, body)` creates or replaces the file with exactly these bytes.
    fs::write(&path, body).expect("write the fixture configuration file");
    return path;
}

/// An unset variable reads no file.
#[test]
fn an_unset_variable_reads_no_file() {
    assert_eq!(read(None, &nothing()), RipgrepConfig::NotRead);
}

/// A variable set to the empty text reads no file,
/// as ripgrep's manual says ("set and is non-empty").
#[test]
fn an_empty_variable_reads_no_file() {
    assert_eq!(read(Some(text("")), &nothing()), RipgrepConfig::NotRead);
}

/// `--no-config` on the command line stops the read even when the file is there and readable.
#[test]
fn no_config_on_the_command_line_stops_the_read() {
    let directory = crate::test_scratch::scratch();
    let path = file(directory.path(), "rgrc", b"--hidden\n");

    assert_eq!(
        read(
            Some(path.into_os_string()),
            &texts(&["--no-config", "needle"]),
        ),
        RipgrepConfig::NotRead
    );
}

/// After `--` the word `--no-config` is a pattern or a path, not the flag,
/// so the file is still read.
#[test]
fn no_config_after_a_double_dash_does_not_stop_the_read() {
    let directory = crate::test_scratch::scratch();
    let path = file(directory.path(), "rgrc", b"--hidden\n");

    assert_eq!(
        read(
            Some(path.clone().into_os_string()),
            &texts(&["--", "--no-config"]),
        ),
        RipgrepConfig::Words {
            path,
            words: texts(&["--hidden"]),
        }
    );
}

/// One word per line after trimming whitespace,
/// with comments and blank lines dropped,
/// and the file's own path kept beside them.
#[test]
fn a_readable_file_is_split_into_the_words_ripgrep_prepends() {
    let directory = crate::test_scratch::scratch();
    let path = file(
        directory.path(),
        "rgrc",
        b"# a comment\n\n  --hidden  \n\t--no-ignore\r\n   \n",
    );

    assert_eq!(
        read(Some(path.clone().into_os_string()), &nothing()),
        RipgrepConfig::Words {
            path,
            words: texts(&["--hidden", "--no-ignore"]),
        }
    );
}

/// A path that names a file nobody can find is one the shadow cannot read.
#[test]
fn a_missing_file_is_unknown() {
    let directory = crate::test_scratch::scratch();
    let path = directory.path().join("no-such-rgrc");

    assert_eq!(
        read(Some(path.clone().into_os_string()), &nothing()),
        RipgrepConfig::Unknown { path }
    );
}

/// A directory named in place of a file is one the shadow cannot read.
#[test]
fn a_directory_is_unknown() {
    let directory = crate::test_scratch::scratch();
    let path = directory.path().join("a-directory");
    fs::create_dir(&path).expect("make the directory");

    assert_eq!(
        read(Some(path.clone().into_os_string()), &nothing()),
        RipgrepConfig::Unknown { path }
    );
}

/// A file that is not valid UTF-8 is one the shadow cannot read,
/// and one ripgrep refuses as well.
#[test]
fn a_file_that_is_not_utf8_is_unknown() {
    let directory = crate::test_scratch::scratch();
    let path = file(directory.path(), "rgrc", b"--hidden\n\xff\n");

    assert_eq!(
        read(Some(path.clone().into_os_string()), &nothing()),
        RipgrepConfig::Unknown { path }
    );
}
