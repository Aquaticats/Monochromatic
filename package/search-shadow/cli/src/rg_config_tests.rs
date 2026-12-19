//! What:
//! Unit tests of the reader of ripgrep's configuration file (`rg_config.rs`).
//! Why:
//! The reader turns a file into the words ripgrep prepends to a command line,
//! and each case is a way that file can exist or fail to exist:
//! unset,
//! empty,
//! switched off by `--no-config`,
//! readable,
//! not valid text,
//! unreadable,
//! and held by a pipe,
//! a socket or a device.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // rg-config.unit.test.ts
//! describe('readRipgrepConfig', () => { it('reads one word per line', () => { ... }); });
//! ```

/// What:
/// Imports the reader and the record it returns.
/// Why:
/// Every case calls `read` directly,
/// with the value the environment would have held.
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
/// Imports `OsString` (owned operating-system text;
/// the sibling `String` is UTF-8 only).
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
/// The fixture is a real file on disk,
/// which is what the reader opens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;

/// What:
/// Imports `std::os::unix::ffi::OsStrExt`,
/// whose `as_bytes` gives a path's own bytes.
/// Why:
/// One case names a path built by a system call,
/// and the system call takes bytes,
/// not text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytes = Buffer.from(path, 'utf8');
/// ```
use std::os::unix::ffi::OsStrExt;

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

/// After `--` the word `--no-config` is a pattern or a path,
/// not the flag,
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

/// A `--no-config` word that ripgrep reads as a value is a value,
/// not the switch,
/// so the file is still read:
/// the word after a value-taking flag is that flag's value,
/// so is the word after a one-letter cluster ending in a value letter,
/// and a value spelled inside one word with `=` reaches no flag at all.
/// Measured with ripgrep 16.0.0:
/// with a configuration file holding `--hidden`,
/// `rg -e --no-config` searched the hidden file,
/// so that word was the pattern and not the switch.
#[test]
fn no_config_as_a_value_does_not_stop_the_read() {
    let directory = crate::test_scratch::scratch();
    let path = file(directory.path(), "rgrc", b"--hidden\n");
    let expected = RipgrepConfig::Words {
        path: path.clone(),
        words: texts(&["--hidden"]),
    };

    for arguments in [
        &["-e", "--no-config"][..],
        &["--regexp", "--no-config"],
        &["-ne", "--no-config"],
        &["-ue", "--no-config"],
        &["-e", "--no-config", "visible.txt"],
        &["--glob", "--no-config"],
        &["--glob=--no-config", "needle"],
        &["-e=--no-config"],
        &["-e--no-config"],
        &["--regexp=--no-config"],
        &["-e", "--no-config", "--", "--no-config"],
    ] {
        assert_eq!(
            read(Some(path.clone().into_os_string()), &texts(arguments)),
            expected,
            "{arguments:?}"
        );
    }

    // The switch itself still stops the read,
    // and it does so beside a `--no-config` that is a value.
    assert_eq!(
        read(
            Some(path.into_os_string()),
            &texts(&["--no-config", "-e", "--no-config"]),
        ),
        RipgrepConfig::NotRead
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

/// A path that names a file nobody can find is one ripgrep warns about and searches without,
/// so it adds no word.
#[test]
fn a_missing_file_is_unreadable() {
    let directory = crate::test_scratch::scratch();
    let path = directory.path().join("no-such-rgrc");

    assert_eq!(
        read(Some(path.clone().into_os_string()), &nothing()),
        RipgrepConfig::Unreadable {
            path
        }
    );
}

/// A directory named in place of a file is one ripgrep answers `Is a directory` about and searches without,
/// so it adds no word either.
#[test]
fn a_directory_is_unreadable() {
    let directory = crate::test_scratch::scratch();
    let path = directory.path().join("a-directory");
    fs::create_dir(&path).expect("make the directory");

    assert_eq!(
        read(Some(path.clone().into_os_string()), &nothing()),
        RipgrepConfig::Unreadable {
            path
        }
    );
}

/// A pipe named in place of a file is what `mkfifo` makes:
/// a path that is neither a file nor a directory.
/// ripgrep reads it and applies its words,
/// and a second reader would take the bytes ripgrep then misses,
/// so the shadow says the words cannot be known.
#[test]
fn a_pipe_is_a_path_whose_words_cannot_be_known() {
    let directory = crate::test_scratch::scratch();
    let path = directory.path().join("a-pipe");
    // What:     `CString::new(bytes)` copies a byte list into C's own string form, which ends at a zero byte.
    // `OsStrExt::as_bytes()` borrows the path's own bytes.
    // Why:      The system call below takes a pointer to bytes that end with a zero byte, and no `String` is one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const name = Buffer.concat([Buffer.from(path), Buffer.from([0])]);
    // ```
    let name: std::ffi::CString =
        std::ffi::CString::new(path.as_os_str().as_bytes()).expect("a path holds no zero byte");
    // What:     `libc::mkfifo(name.as_ptr(), 0o600)` asks the kernel to make a pipe in the file system at that path,
    // with read and write for this user alone (`0o600` is the mode).
    // The `unsafe` block is needed because the call is C.
    // Why:      A pipe is the fixture: ripgrep reads such a path as its configuration file, and so would a second
    // reader, which is exactly the case this test names.
    // Gotcha:   The pipe is never opened here: opening it would wait for a writer, and the reader under test answers
    // before any open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkfifoSync(name, 0o600);
    // ```
    let made: libc::c_int = unsafe { libc::mkfifo(name.as_ptr(), 0o600) };
    assert_eq!(made, 0, "the kernel did not make the fixture pipe");

    assert_eq!(
        read(Some(path.clone().into_os_string()), &nothing()),
        RipgrepConfig::WordsCannotBeKnown {
            path
        }
    );
}

/// A file whose bytes are not valid text is still read,
/// because ripgrep reads the bytes and skips only the lines that start with `#`:
/// the word below the bad byte is the word ripgrep prepends.
#[test]
fn a_file_that_is_not_text_still_yields_its_words() {
    let directory = crate::test_scratch::scratch();
    let path = file(directory.path(), "rgrc", b"#\xff\n--hidden\n");

    assert_eq!(
        read(Some(path.clone().into_os_string()), &nothing()),
        RipgrepConfig::Words {
            path,
            words: texts(&["--hidden"]),
        }
    );
}

/// A word that is not valid text is one word,
/// kept as the text `U+FFFD` stands in for it,
/// which is what ripgrep parses the line as.
#[test]
fn a_word_that_is_not_text_is_one_word() {
    let directory = crate::test_scratch::scratch();
    let path = file(directory.path(), "rgrc", b"--hidden\n\xff\n");

    assert_eq!(
        read(Some(path.clone().into_os_string()), &nothing()),
        RipgrepConfig::Words {
            path,
            words: texts(&["--hidden", "\u{fffd}"]),
        }
    );
}

/// Each case of the record answers what the refusal may decide on:
/// every case but a path whose words cannot be known is a reading ripgrep makes in full.
#[test]
fn only_a_path_whose_words_cannot_be_known_leaves_the_reading_short() {
    let root = crate::test_scratch::scratch();
    let path: PathBuf = root.path().join("home/.ripgreprc");
    assert!(RipgrepConfig::NotRead.words_are_known());
    assert!(
        RipgrepConfig::Words {
            path: path.clone(),
            words: texts(&["--hidden"]),
        }
        .words_are_known()
    );
    assert!(
        RipgrepConfig::Unreadable {
            path: path.clone(),
        }
        .words_are_known()
    );
    assert!(
        !RipgrepConfig::WordsCannotBeKnown {
            path,
        }
        .words_are_known()
    );
}
