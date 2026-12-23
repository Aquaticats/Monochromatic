//! What:
//! Reads what one folder kept between prompts and writes it whole by renaming a new file into place.
//! Why:
//! Two shells in one folder must never leave a file that holds half of each write,
//! and a file that cannot be read must act as if the folder had none.
//! The file stores only rows by width and shown segment text;
//! it never stores a raw value or the folder's own path.
//! The design leaves the file's text layout open,
//! so this piece writes one tab-separated record per line with escaped field text,
//! and a damaged record makes the whole file count as missing.
//! Its reader and writer take the state folder as an argument;
//! `state_directory()` gives the default folder,
//! which lets tests use disposable folders without changing process-wide variables.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // keeping_what_a_folder_needed/reading_and_writing_a_folders_state.ts
//! function readKeptState(folder: string, stateDirectory: string): KeptForFolder;
//! function writeKeptState(folder: string, stateDirectory: string, kept: KeptForFolder): void;
//! ```

/// Import the file functions.
/// What:
/// `fs` is the part of the standard library that reads,
/// writes,
/// renames and protects files.
/// Its functions wait until the work is done and hand back a failure as a value instead of throwing it.
/// Why:
/// The state file is read,
/// read by a new name,
/// and renamed over the old one here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync, mkdirSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;

/// Import the way to state a file's permission bits.
/// What:
/// `PermissionsExt` is a trait that gives `Permissions::from_mode` and the raw permission mode on Unix.
/// It is under `os::unix` because permission bits are a Unix concept;
/// Windows uses access control lists instead.
/// Why:
/// The state folder must be `0700` and its file `0600`,
/// which a person's umask could otherwise decide.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chmodSync } from 'node:fs';
/// ```
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

/// Import the path that is only lent.
/// What:
/// `Path` is a file path that belongs to someone else.
/// A function that takes one can look at it but cannot keep it;
/// its sibling `PathBuf` owns its text.
/// Why:
/// Reading and writing a folder's state only looks at the two paths given to them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// function readKeptState(folder: string, stateDirectory: string): KeptForFolder;
/// ```
use std::path::Path;

/// Import the path that can be kept.
/// What:
/// `PathBuf` is a file path that owns its text and can grow.
/// Rust has a type of its own for paths because a file name on Linux may hold bytes that are no valid text;
/// its sibling `Path` is the same thing,
/// only lent.
/// Why:
/// The state file path and its temporary neighbour are put together here and kept while they are used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// // A path is a plain string in TS.
/// ```
use std::path::PathBuf;

/// Import the integer that concurrent writers share.
/// What:
/// `AtomicU64` is a whole number of 64 bits that can be changed safely from several threads at once,
/// unlike a plain `u64`,
/// and without a lock unlike `Mutex<u64>`.
/// Why:
/// Each temporary file needs a number of its own even if two writes happen together in one process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// let nextNumber: bigint = 0n;
/// ```
use std::sync::atomic::AtomicU64;

/// Import the memory-order choice for that shared number.
/// What:
/// `Ordering` says how strictly an atomic operation orders other memory operations;
/// `Relaxed` only guarantees that the operation itself is one indivisible step.
/// Why:
/// The number only has to be different for each caller in this process,
/// so no other memory needs ordering around it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: JS changes numbers on one thread.
/// ```
use std::sync::atomic::Ordering;

/// Import the data one folder keeps.
/// What:
/// `KeptForFolder` holds the row count for each width and the last shown text of each slow segment.
/// Why:
/// Reading builds this value and writing turns it back into the file's text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KeptForFolder } from './kept_for_a_folder.ts';
/// ```
use crate::keeping_what_a_folder_needed::kept_for_a_folder::KeptForFolder;

/// Import the function that names a folder's state file.
/// What:
/// `state_file_for` canonicalizes the folder and hashes its path into a file under the state folder.
/// Why:
/// Both reading and writing must find the same file for the same folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stateFileFor } from './where_the_state_of_a_folder_lives.ts';
/// ```
use crate::keeping_what_a_folder_needed::where_the_state_of_a_folder_lives::state_file_for;

/// What:
/// The permission bits for the folder that holds the state files.
/// `u32` is the whole number type `Permissions::from_mode` takes;
/// its siblings `u64` and `i32` would need a conversion first.
/// Why:
/// Only the owner may enter this folder,
/// as the design requires `0700`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATE_FOLDER_MODE = 0o700;
/// ```
const STATE_FOLDER_MODE: u32 = 0o700;

/// What:
/// The permission bits for each state file.
/// `u32` is used for the same reason as `STATE_FOLDER_MODE`.
/// Why:
/// Only the owner may read or write a state file,
/// as the design requires `0600`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const STATE_FILE_MODE = 0o600;
/// ```
const STATE_FILE_MODE: u32 = 0o600;

/// What:
/// Sets one state folder's or file's permission bits on Unix and leaves them unchanged on Windows.
/// Why:
/// Unix requires `0700` folders and `0600` files despite a person's umask,
/// while Windows uses access lists instead of these bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setPrivatePermissions(path: string, mode: number): void { if (process.platform !== 'win32') chmodSync(path, mode); }
/// ```
#[cfg(unix)]
fn set_private_permissions(
    path: &Path,
    mode: u32,
) -> Result<(), std::io::Error> {
    // `Permissions::from_mode(mode)` builds the exact permission bits to apply.
    return fs::set_permissions(path, fs::Permissions::from_mode(mode));
}

/// What:
/// Leaves a Windows state folder's or file's permissions unchanged.
/// Why:
/// The write already succeeded,
/// and access lists are not Unix permission bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setPrivatePermissions(path: string, mode: number): void {}
/// ```
#[cfg(not(unix))]
fn set_private_permissions(
    _path: &Path,
    _mode: u32,
) -> Result<(), std::io::Error> {
    // `Ok(())` reports success without changing any access list.
    return Ok(());
}

/// What:
/// The first field of a line that holds a row count for a width.
/// Why:
/// A state file holds two kinds of records,
/// and reading can tell them apart before checking their fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECORD_FOR_ROWS = 'rows';
/// ```
const RECORD_FOR_ROWS: &str = "rows";

/// What:
/// The first field of a line that holds a segment's last shown text.
/// Why:
/// Reading needs one name for this record kind,
/// written by `state_as_text` in the same place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECORD_FOR_VALUE = 'value';
/// ```
const RECORD_FOR_VALUE: &str = "value";

/// What:
/// The character that separates the fields of one record.
/// `char` is one Unicode character;
/// its siblings `u8` and `&str` would hold one byte that may split a character or a borrowed text.
/// Why:
/// A tab cannot appear in an unescaped text field,
/// so splitting on it recovers the fields cleanly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIELD_SEPARATOR = '\t';
/// ```
const FIELD_SEPARATOR: char = '\t';

/// What:
/// How many fields one record's line has.
/// `usize` is what `Vec::len` returns;
/// its siblings `u32` and `u64` would need a conversion before comparing.
/// Why:
/// Every record has a kind and two values,
/// so any other count makes the whole file unreadable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECORD_FIELD_COUNT = 3;
/// ```
const RECORD_FIELD_COUNT: usize = 3;

/// What:
/// The position of the field that names a record's kind.
/// `usize` indexes a list;
/// its siblings `u32` and `u64` would need a conversion first.
/// Why:
/// The state format writes the kind first,
/// and naming its position keeps the format out of the reading code as a bare number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIELD_OF_KIND = 0;
/// ```
const FIELD_OF_KIND: usize = 0;

/// What:
/// The position of the first value field in a record.
/// Why:
/// Both record kinds hold their first number or name after the kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIELD_OF_FIRST_VALUE = 1;
/// ```
const FIELD_OF_FIRST_VALUE: usize = 1;

/// What:
/// The position of the second value field in a record.
/// Why:
/// Both record kinds hold their row count or shown text after the first value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIELD_OF_SECOND_VALUE = 2;
/// ```
const FIELD_OF_SECOND_VALUE: usize = 2;

/// What:
/// The character that starts an escaped character inside a field.
/// Why:
/// A stored segment name or value may hold a tab,
/// a newline or a carriage return,
/// so those characters are written as escape pairs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ESCAPE_MARK = '\\';
/// ```
const ESCAPE_MARK: char = '\\';

/// What:
/// The beginning of a temporary file's name beside the state file.
/// Why:
/// A dot hides it from a person's ordinary listing,
/// and the rest of the name says it is a file on its way into place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEMPORARY_FILE_PREFIX = '.temporary-';
/// ```
const TEMPORARY_FILE_PREFIX: &str = ".temporary-";

/// What:
/// The first number a temporary file can get in a process.
/// Why:
/// A counter starts at its first whole number,
/// which is named here instead of written in the static's initializer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FIRST_TEMPORARY_FILE_NUMBER = 0n;
/// ```
const FIRST_TEMPORARY_FILE_NUMBER: u64 = 0;

/// What:
/// How much the temporary file counter grows for each new file.
/// Why:
/// Each call must get the next number,
/// so the step is one and is named beside the counter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEXT_TEMPORARY_FILE_NUMBER_STEP = 1n;
/// ```
const NEXT_TEMPORARY_FILE_NUMBER_STEP: u64 = 1;

/// What:
/// The last number given to a temporary file in this process.
/// `AtomicU64` is shared safely between threads and `Mutex<u64>` would add a lock nobody needs.
/// Why:
/// Two writes in one process must not choose the same temporary file name,
/// and with this counter the choice needs no lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let nextTemporaryFileNumber = FIRST_TEMPORARY_FILE_NUMBER;
/// ```
static NEXT_TEMPORARY_FILE_NUMBER: AtomicU64 = AtomicU64::new(FIRST_TEMPORARY_FILE_NUMBER);

/// What:
/// Escapes the characters that could split a record or mark an escape inside a field.
/// Why:
/// A segment name or shown value may hold a tab,
/// a newline,
/// a carriage return or a backslash,
/// and the text must read back exactly as it was written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function escapeField(text: string): string {
///   return text
///     .replaceAll('\\', '\\\\')
///     .replaceAll('\n', '\\n')
///     .replaceAll('\r', '\\r')
///     .replaceAll('\t', '\\t');
/// }
/// ```
fn escape_field(text: &str) -> String {
    // What:
    // `String::new()` makes an empty owned text buffer.
    // `String` is growable and owned;
    // its sibling `&str` is a borrowed view and cannot be appended to.
    // Why:
    // The escaped copy is built one character at a time and handed back to the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let escaped = '';
    // ```
    let mut escaped: String = String::new();
    // What:
    // `.chars()` walks the text as whole Unicode characters instead of bytes.
    // Why:
    // A byte loop could split a character such as `é`,
    // while every character here is pushed whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const character of text) { /* ... */ }
    // ```
    for character in text.chars() {
        // What:
        // `match` compares the character with each arm in turn,
        // and `other` catches every character not named before.
        // Why:
        // Each delimiter and the escape mark itself must be written as two characters.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (character) { /* ... */ }
        // ```
        match character {
            // `ESCAPE_MARK =>` writes one backslash as two backslashes,
            // so reading knows the first one escapes the second.
            ESCAPE_MARK => escaped.push_str("\\\\"),
            // A newline is written as a backslash and the letter `n`.
            '\n' => escaped.push_str("\\n"),
            // A carriage return is written as a backslash and the letter `r`.
            '\r' => escaped.push_str("\\r"),
            // A tab is written as a backslash and the letter `t`.
            '\t' => escaped.push_str("\\t"),
            // Any other character is copied exactly as it was.
            other => escaped.push(other),
        }
    }
    // `return escaped;` hands the completed escaped text to the caller.
    return escaped;
}

/// What:
/// Reads a field written by `escape_field` back into its original text.
/// Why:
/// A field that holds an unknown escape or ends inside one is not a valid record,
/// and the whole state file is then treated as missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unescapeField(text: string): string | undefined {
///   let unescaped = '';
///   for (let i = 0; i < text.length; i += 1) {
///     const character = text[i];
///     if (character !== '\\') { unescaped += character; continue; }
///     i += 1;
///     const following = text[i];
///     if (following === '\\') unescaped += '\\';
///     else if (following === 'n') unescaped += '\n';
///     else if (following === 'r') unescaped += '\r';
///     else if (following === 't') unescaped += '\t';
///     else return undefined;
///   }
///   return unescaped;
/// }
/// ```
fn unescape_field(text: &str) -> Option<String> {
    // `String::new()` makes an empty owned buffer for the recovered text.
    let mut unescaped: String = String::new();
    // What:
    // `.chars()` gives an iterator that hands over one character at a time,
    // and keeping it in a variable lets the loop read a second character after an escape mark.
    // Why:
    // The character after a backslash changes what the pair means.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const characters = [...text];
    // ```
    let mut characters = text.chars();
    // What:
    // `while let Some(character) = characters.next()` calls the iterator and runs the body
    // while it gives a present `Option` value,
    // stopping when it gives `None`.
    // Why:
    // The loop ends cleanly when every character has been read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const character of characters) { /* ... */ }
    // ```
    while let Some(character) = characters.next() {
        // A character that is not the escape mark is ordinary text and is copied as it is.
        if character != ESCAPE_MARK {
            unescaped.push(character);
            continue;
        }
        // What:
        // `characters.next()?` reads the character after the escape mark.
        // The `?` ends this function with `None` when the iterator has no next character,
        // which happens when the field ends in a lone backslash.
        // Why:
        // A trailing backslash is not a complete escape pair and makes the record invalid.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const following = characters.next();
        // if (following === undefined) return undefined;
        // ```
        let following: char = characters.next()?;
        // `match` turns the character after the backslash into the character it stands for.
        match following {
            // Two backslashes stand for one backslash.
            ESCAPE_MARK => unescaped.push(ESCAPE_MARK),
            // `\n` stands for a newline.
            'n' => unescaped.push('\n'),
            // `\r` stands for a carriage return.
            'r' => unescaped.push('\r'),
            // `\t` stands for a tab.
            't' => unescaped.push('\t'),
            // What:
            // `_` catches every other following character,
            // and `return None;` is the absent variant of `Option`.
            // Why:
            // An unknown escape means the file was not written by this program or is damaged.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // default: return undefined;
            // ```
            _ => return None,
        }
    }
    // What:
    // `Some(unescaped)` wraps the recovered text as a present value of `Option`.
    // Why:
    // Every escape pair was understood and the text is ready for the caller.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return unescaped;
    // ```
    return Some(unescaped);
}

/// What:
/// Turns one folder's kept state into the whole text of its state file.
/// Why:
/// Writing whole text and renaming it into place is what keeps a reader from seeing half a write.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stateAsText(kept: KeptForFolder): string {
///   let text = '';
///   for (const [width, rows] of kept.rowsByWidth) text += `rows\t${width}\t${rows}\n`;
///   for (const [name, value] of kept.lastValues) text += `value\t${escapeField(name)}\t${escapeField(value)}\n`;
///   return text;
/// }
/// ```
fn state_as_text(kept: &KeptForFolder) -> String {
    // `String::new()` makes the empty text that the records are appended to.
    let mut text: String = String::new();
    // What:
    // `&kept.rows_by_width` borrows the map for reading instead of taking it out of `kept`.
    // Why:
    // The caller still owns `kept` after its text has been written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [width, rows] of kept.rows_by_width) { /* ... */ }
    // ```
    for (width, rows) in &kept.rows_by_width {
        // `format!` builds one complete line with the record kind, both numbers and a newline.
        let line: String =
            format!("{RECORD_FOR_ROWS}{FIELD_SEPARATOR}{width}{FIELD_SEPARATOR}{rows}\n");
        // `push_str(&line)` appends the line's text; `&line` lends it without moving it.
        text.push_str(&line);
    }
    // This second loop writes one value record per slow segment.
    for (segment_name, value) in &kept.last_values {
        // `escape_field` protects the segment name from the tab and newline delimiters.
        let escaped_name: String = escape_field(segment_name);
        // `escape_field` protects the shown text from the same delimiters.
        let escaped_value: String = escape_field(value);
        // `format!` builds one complete value record with its two escaped fields.
        let line: String = format!(
            "{RECORD_FOR_VALUE}{FIELD_SEPARATOR}{escaped_name}{FIELD_SEPARATOR}{escaped_value}\n"
        );
        // `push_str(&line)` appends that record's text.
        text.push_str(&line);
    }
    // `return text;` hands the complete file text to the writer.
    return text;
}

/// What:
/// Reads the text of a state file back into the kept state.
/// Why:
/// Any line that does not fit the format makes the whole file count as missing,
/// so a damaged file never brings back half a prompt's state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stateFromText(text: string): KeptForFolder | undefined {
///   const kept = { rowsByWidth: new Map(), lastValues: new Map() };
///   for (const line of text.split('\n')) {
///     if (line === '') continue;
///     const fields = line.split('\t');
///     if (fields.length !== RECORD_FIELD_COUNT) return undefined;
///     if (fields[0] === RECORD_FOR_ROWS) {
///       const width = Number(fields[1]);
///       const rows = Number(fields[2]);
///       if (!Number.isInteger(width) || !Number.isInteger(rows)) return undefined;
///       kept.rowsByWidth.set(width, rows);
///     } else if (fields[0] === RECORD_FOR_VALUE) {
///       const name = unescapeField(fields[1]);
///       const value = unescapeField(fields[2]);
///       if (name === undefined || value === undefined) return undefined;
///       kept.lastValues.set(name, value);
///     } else return undefined;
///   }
///   return kept;
/// }
/// ```
fn state_from_text(text: &str) -> Option<KeptForFolder> {
    // What:
    // `KeptForFolder::default()` makes a value with both maps empty.
    // `Default` is Rust's trait for a type's ordinary starting value.
    // Why:
    // Each record read from the file fills one entry of these maps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept = { rowsByWidth: new Map(), lastValues: new Map() };
    // ```
    let mut kept: KeptForFolder = KeptForFolder::default();
    // What:
    // `.lines()` walks the text one line at a time and drops the final newline.
    // Why:
    // Every record in the file is written as one line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of text.split('\n')) { /* ... */ }
    // ```
    for line in text.lines() {
        // What:
        // `line.split(FIELD_SEPARATOR).collect()` splits the borrowed line at each tab
        // and collects the borrowed pieces into `Vec<&str>`.
        // `Vec` is a growable owned list; its sibling `[&str; N]` needs the count at compile time.
        // `&str` is a borrowed slice into the line; `String` would copy each field needlessly.
        // Why:
        // A record has a fixed count of fields and reading checks that count next.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const fields = line.split('\t');
        // ```
        let fields: Vec<&str> = line.split(FIELD_SEPARATOR).collect();
        // A line with too few or too many fields is not a record this program wrote.
        if fields.len() != RECORD_FIELD_COUNT {
            return None;
        }
        // `fields[FIELD_OF_KIND]` borrows the field at the named kind position.
        let kind: &str = fields[FIELD_OF_KIND];
        // `match` chooses how to read the rest of the fields from the record kind.
        match kind {
            RECORD_FOR_ROWS => {
                // The field at the first value position holds the window width as decimal digits.
                let width_text: &str = fields[FIELD_OF_FIRST_VALUE];
                // The field at the second value position holds the row count as decimal digits.
                let rows_text: &str = fields[FIELD_OF_SECOND_VALUE];
                // What:
                // `.parse()` reads decimal digits into a number and returns a `Result`.
                // `.ok()` turns that `Result` into an `Option`, dropping the error,
                // and `?` returns `None` from `state_from_text` when it is absent.
                // Why:
                // Non-numeric text means the file is damaged and counts as missing.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const width = Number.parseInt(widthText, 10);
                // if (Number.isNaN(width)) return undefined;
                // ```
                let width: usize = width_text.parse().ok()?;
                // `rows_text.parse().ok()?` reads the row count and fails the same way.
                let rows: usize = rows_text.parse().ok()?;
                // `.insert` sets the row count for this width, replacing any earlier one.
                kept.rows_by_width.insert(width, rows);
            }
            RECORD_FOR_VALUE => {
                // `unescape_field` recovers the segment name, and `?` fails on a bad escape.
                let segment_name: String = unescape_field(fields[FIELD_OF_FIRST_VALUE])?;
                // `unescape_field` recovers the shown text, failing the same way.
                let value: String = unescape_field(fields[FIELD_OF_SECOND_VALUE])?;
                // `.insert` sets the last shown text for this segment name.
                kept.last_values.insert(segment_name, value);
            }
            // An unknown record kind makes the whole file count as missing.
            _ => return None,
        }
    }
    // `Some(kept)` wraps the complete state as a present `Option` value.
    return Some(kept);
}

/// What:
/// Names a new temporary file beside the state files,
/// different for every call in this process.
/// Why:
/// Two writes must never share a temporary file,
/// and the temporary file must sit in the same folder as its destination so renaming is one step.
/// A temporary file left by a crash is not swept;
/// the design leaves removing old files unchosen,
/// and the next write replaces a stale file with the same process and number before renaming it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function temporaryFilePath(stateDirectory: string): string {
///   const number = nextTemporaryFileNumber;
///   nextTemporaryFileNumber += 1n;
///   return join(stateDirectory, `.temporary-${process.pid}-${number}`);
/// }
/// ```
fn temporary_file_path(state_directory: &Path) -> PathBuf {
    // What:
    // `.fetch_add(NEXT_TEMPORARY_FILE_NUMBER_STEP, Ordering::Relaxed)` returns the old number
    // and adds the named step in one indivisible step.
    // `Ordering::Relaxed` is enough because only the number's uniqueness matters.
    // Why:
    // Even two threads writing at the same moment get different numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = nextTemporaryFileNumber;
    // nextTemporaryFileNumber += NEXT_TEMPORARY_FILE_NUMBER_STEP;
    // ```
    let number: u64 =
        NEXT_TEMPORARY_FILE_NUMBER.fetch_add(NEXT_TEMPORARY_FILE_NUMBER_STEP, Ordering::Relaxed);
    // What:
    // `std::process::id` gives this process's number from the operating system.
    // `u32` is the type it returns on Linux;
    // its siblings `u64` and `i32` would need a conversion before printing.
    // Why:
    // Two shells are two processes,
    // so their process numbers keep their temporary files apart too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const processNumber = process.pid;
    // ```
    let process_number: u32 = std::process::id();
    // `format!` joins the prefix, the process number and the counter into a file name.
    let name: String = format!("{TEMPORARY_FILE_PREFIX}{process_number}-{number}");
    // `state_directory.join(name)` puts that file name in the same folder as the state file.
    return state_directory.join(name);
}

/// What:
/// Reads what `folder` kept,
/// or gives an empty `KeptForFolder` when there is no state to read.
/// Why:
/// A missing folder,
/// a missing state folder,
/// a missing state file and a damaged or unreadable file all mean the same thing to a prompt:
/// show nothing old and reserve what a new folder needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readKeptState(folder: string, stateDirectory: string): KeptForFolder {
///   const path = stateFileFor(folder, stateDirectory);
///   if (path === undefined) return emptyKeptForFolder();
///   let text: string;
///   try { text = readFileSync(path, 'utf8'); } catch { return emptyKeptForFolder(); }
///   return stateFromText(text) ?? emptyKeptForFolder();
/// }
/// ```
pub fn read_kept_state(
    folder: &Path,
    state_directory: &Path,
) -> KeptForFolder {
    // What:
    // `let Some(path) = ... else { ... }` reads the present variant out of the returned `Option`
    // and runs the `else` block when it is `None`.
    // `KeptForFolder::default()` builds the empty state to return instead.
    // Why:
    // A folder that cannot be canonicalized has no state file to read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = stateFileFor(folder, state_directory);
    // if (path === undefined) return emptyKeptForFolder();
    // ```
    let Some(path) = state_file_for(folder, state_directory) else {
        return KeptForFolder::default();
    };
    // What:
    // `fs::read_to_string(&path)` reads the file's bytes as text and returns a `Result`.
    // `Result` has two variants: `Ok(text)` holds the finished value,
    // and `Err(error)` holds what went wrong.
    // `match` reads whichever variant is present,
    // and `&path` lends the path to the read without moving it.
    // Why:
    // A file that is missing,
    // is not readable,
    // or does not hold valid text is treated as missing state, never as a failure to show a prompt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let text: string;
    // try { text = readFileSync(path, 'utf8'); } catch { return emptyKeptForFolder(); }
    // ```
    let text: String = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(_) => return KeptForFolder::default(),
    };
    // This second `let Some` turns a malformed file's failed parse into the empty state.
    let Some(kept) = state_from_text(&text) else {
        return KeptForFolder::default();
    };
    // `return kept;` hands the read state to the caller.
    return kept;
}

/// What:
/// Writes what `folder` kept as one whole file and puts it in place by renaming it over the old one.
/// Why:
/// Renaming within one folder is one file system step,
/// so a reader sees either the old file or the new one,
/// never half of each,
/// and the later of two writers wins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeKeptState(folder: string, stateDirectory: string, kept: KeptForFolder): void {
///   const path = stateFileFor(folder, stateDirectory);
///   if (path === undefined) throw new Error('cannot find the folder');
///   mkdirSync(stateDirectory, { recursive: true });
///   chmodSync(stateDirectory, STATE_FOLDER_MODE);
///   const temporaryPath = temporaryFilePath(stateDirectory);
///   writeFileSync(temporaryPath, stateAsText(kept));
///   chmodSync(temporaryPath, STATE_FILE_MODE);
///   renameSync(temporaryPath, path);
/// }
/// ```
pub fn write_kept_state(
    folder: &Path,
    state_directory: &Path,
    kept: &KeptForFolder,
) -> Result<(), String> {
    // `let Some` reads the present path out of `Option`,
    // and the `else` block returns the failure variant `Err` with a message.
    let Some(path) = state_file_for(folder, state_directory) else {
        return Err(format!(
            "cannot find the folder {} to keep what it needed",
            folder.display()
        ));
    };
    // What:
    // `.map_err(|error| ...)` turns a failed `Result`'s error into our own message
    // while leaving a successful result alone.
    // The closure `|error| { ... }` is a small unnamed function that receives the error;
    // `return format!(...)` builds the message with the closure's return.
    // The `?` after the call returns that failure from this function at once.
    // `state_directory.display()` writes the path in a form a person can read.
    // Why:
    // A caller that cannot keep state should learn which folder and why,
    // and the message names the folder rather than a raw path type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { mkdirSync(state_directory, { recursive: true }); }
    // catch (error) { throw new Error(`cannot make the state folder ${state_directory}: ${error}`); }
    // ```
    fs::create_dir_all(state_directory).map_err(|error| {
        return format!(
            "cannot make the state folder {}: {error}",
            state_directory.display()
        );
    })?;
    // What:
    // `fs::Permissions::from_mode(STATE_FOLDER_MODE)` builds permission bits from the named `0700` mode,
    // and `fs::set_permissions` applies them to the folder.
    // Why:
    // An existing folder could have wider permissions,
    // and a new folder takes whatever the umask leaves unless its bits are set explicitly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(state_directory, STATE_FOLDER_MODE);
    // ```
    set_private_permissions(state_directory, STATE_FOLDER_MODE).map_err(|error| {
        return format!(
            "cannot keep the state folder {} private: {error}",
            state_directory.display()
        );
    })?;
    // `state_as_text` builds the complete new contents from the maps.
    let text: String = state_as_text(kept);
    // `temporary_file_path` names a new file beside the state files for this write alone.
    let temporary_path: PathBuf = temporary_file_path(state_directory);
    // What:
    // `fs::write(&temporary_path, text.as_bytes())` creates or truncates the temporary file
    // and writes every byte of the text.
    // `.as_bytes()` lends the text's UTF-8 bytes without copying them.
    // Why:
    // The old state file stays whole while the new contents are written elsewhere.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(temporary_path, Buffer.from(text, 'utf8'));
    // ```
    fs::write(&temporary_path, text.as_bytes()).map_err(|error| {
        return format!(
            "cannot write the state file {}: {error}",
            temporary_path.display()
        );
    })?;
    // `fs::set_permissions` gives the temporary file exactly `0600` before it replaces the old file.
    set_private_permissions(&temporary_path, STATE_FILE_MODE).map_err(|error| {
            return format!(
                "cannot keep the state file {} private: {error}",
                temporary_path.display()
            );
        },
    )?;
    // What:
    // `fs::rename(&temporary_path, &path)` moves the finished temporary file onto the state file's name
    // in one step,
    // replacing an older file there if one exists.
    // Why:
    // This is the whole write that a reader can see:
    // before it the old file is whole, and after it the new file is whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // renameSync(temporary_path, path);
    // ```
    fs::rename(&temporary_path, &path).map_err(|error| {
        return format!(
            "cannot put the state file {} into place: {error}",
            path.display()
        );
    })?;
    // What:
    // `Ok(())` constructs the success variant of `Result` with no value inside.
    // Why:
    // The caller learns that the state file is in place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}
