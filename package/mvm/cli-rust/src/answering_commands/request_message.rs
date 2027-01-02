//! What:
//!     Encodes one client's request as message fields,
//!     decodes the fields on the server,
//!     and takes the two or three open files a request passes.
//! Why:
//!     The client and the server share one request format,
//!     and a command that wants its input passes its caller's open input file as a third file.

/// Import who asked for a command.
/// What:
///     `WhoAsked` holds the caller's words,
/// environment,
/// working folder and output terminal width.
///     Its sibling is `WhoAskedParts`,
/// which a server builds from these decoded fields.
/// Why:
///     The request carries only facts who asked holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the map that holds one request's environment.
/// What:
///     `HashMap` maps each variable name to its value.
///     Its sibling `BTreeMap` keeps names sorted.
/// Why:
///     The request carries one environment's variables unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env is a plain object keyed by variable name.
/// ```
use std::collections::HashMap;

/// Import the operating-system string types of words and environment values.
/// What:
///     `OsString` owns one argument or value as the system gave it.
///     Its sibling `String` holds only UTF-8 text.
/// Why:
///     A word or environment value may hold bytes that are not UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string, or Buffer for raw bytes.
/// ```
use std::ffi::OsString;

/// Import the view of one operating-system string as its bytes and back.
/// What:
///     `OsStrExt::as_bytes` lends the bytes of a word or path,
///     and `OsStringExt::from_vec` builds one back.
///     Their sibling `String::from_utf8` accepts only UTF-8.
/// Why:
///     The request message carries words and the working folder as exact bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Buffer } from 'node:buffer';
/// ```
use std::os::unix::ffi::{
    OsStrExt,
    OsStringExt,
};

/// Import the owned open file descriptor a client passes for its output and input.
/// What:
///     `OwnedFd` is an open file that closes when its value goes out of use.
///     Its sibling `BorrowedFd` only lends a descriptor and closes nothing.
/// Why:
///     A server takes the output,
///     error and input files the client sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a file descriptor number that `closeSync` closes.
/// ```
use std::os::fd::OwnedFd;

/// Import the owned path type of the caller's working folder.
use std::path::PathBuf;

/// The first field of the client's request message.
/// What:
///     `command` tells the server this message carries one command line,
/// its environment and its folder.
/// Why:
///     Later requests add their own words after the shared build exchange.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REQUEST_WORD = Buffer.from('command');
/// ```
const REQUEST_WORD: &[u8] = b"command";

/// Put one request's words,
/// environment,
/// working folder and output terminal width into message fields.
/// What:
///     `pub(crate) fn encode_request` writes the `command` word,
/// counts,
/// each word,
/// each name and value,
/// the folder and the terminal width.
/// Why:
///     The server rebuilds a `WhoAsked` from these fields without this process's own environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const encodeRequest = (who) => [Buffer.from('command'), count(who.words.length), ...who.words, count(env.size), ...envPairs, cwdPresent, ...cwd, columns];
/// ```
pub(crate) fn encode_request(who: &WhoAsked) -> Vec<Vec<u8>> {
    let mut fields: Vec<Vec<u8>> = Vec::new();
    fields.push(REQUEST_WORD.to_vec());
    fields.push(who.words().len().to_string().into_bytes());
    for word in who.words() {
        fields.push(word.as_bytes().to_vec());
    }
    let environment: &HashMap<OsString, OsString> = who.environment_entries();
    fields.push(environment.len().to_string().into_bytes());
    for (name, value) in environment {
        fields.push(name.as_bytes().to_vec());
        fields.push(value.as_bytes().to_vec());
    }
    match who.working_folder() {
        Some(folder) => {
            fields.push(b"1".to_vec());
            fields.push(folder.as_os_str().as_bytes().to_vec());
        }
        None => {
            fields.push(b"0".to_vec());
        }
    }
    let columns: Vec<u8> = match who.output_terminal_columns() {
        Some(count) => count.to_string().into_bytes(),
        None => Vec::new(),
    };
    fields.push(columns);
    return fields;
}

/// Read one count field,
/// or nothing when it is not a decimal whole number.
/// What:
///     `fn read_count` parses one text field of a request message.
/// Why:
///     The server reads how many words and environment pairs follow before reading them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readCount = (bytes) => { const n = Number(Buffer.from(bytes).toString()); return Number.isInteger(n) && n >= 0 ? n : undefined; };
/// ```
fn read_count(bytes: &[u8]) -> Option<usize> {
    let text: &str = std::str::from_utf8(bytes).ok()?;
    return text.parse::<usize>().ok();
}

/// Rebuild one request's words,
/// environment,
/// working folder and output terminal width from message fields.
/// What:
///     `pub(crate) fn decode_request` checks the tag and counts and answers the caller's pieces,
///     or nothing when the message is malformed.
/// Why:
///     The server answers one command with the asker that command's client sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const decodeRequest = (fields) => { ... };
/// ```
pub(crate) fn decode_request(
    fields: &[Vec<u8>]
) -> Option<(
    Vec<OsString>,
    HashMap<OsString, OsString>,
    Option<PathBuf>,
    Option<usize>,
)> {
    let mut index: usize = 0;
    if fields.get(index)?.as_slice() != REQUEST_WORD {
        return None;
    }
    index += 1;
    let word_count: usize = read_count(fields.get(index)?.as_slice())?;
    index += 1;
    let mut words: Vec<OsString> = Vec::new();
    for _ in 0..word_count {
        let bytes: Vec<u8> = fields.get(index)?.clone();
        words.push(OsString::from_vec(bytes));
        index += 1;
    }
    let environment_count: usize = read_count(fields.get(index)?.as_slice())?;
    index += 1;
    let mut environment: HashMap<OsString, OsString> = HashMap::new();
    for _ in 0..environment_count {
        let name: Vec<u8> = fields.get(index)?.clone();
        index += 1;
        let value: Vec<u8> = fields.get(index)?.clone();
        index += 1;
        environment.insert(OsString::from_vec(name), OsString::from_vec(value));
    }
    let folder_marker: &[u8] = fields.get(index)?.as_slice();
    index += 1;
    let working_folder: Option<PathBuf> = if folder_marker == b"1".as_slice() {
        let folder: Vec<u8> = fields.get(index)?.clone();
        index += 1;
        Some(PathBuf::from(OsString::from_vec(folder)))
    } else if folder_marker == b"0".as_slice() {
        None
    } else {
        return None;
    };
    let output_columns: Option<usize> = if index < fields.len() {
        let column_bytes: Vec<u8> = fields.get(index)?.clone();
        index += 1;
        if column_bytes.is_empty() {
            None
        } else {
            let text: &str = std::str::from_utf8(column_bytes.as_slice()).ok()?;
            Some(text.parse::<usize>().ok()?)
        }
    } else {
        None
    };
    if index != fields.len() {
        return None;
    }
    return Some((words, environment, working_folder, output_columns));
}

/// The output,
/// error and optional input files the server received from one client.
/// What:
///     `pub(crate) fn received_streams` takes two or three open descriptors in that order.
/// Why:
///     A request without its two output streams is not served,
///     and a third file carries the caller's standard input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const receivedStreams = (files) => files.length === 2 || files.length === 3 ? [files[0], files[1], files[2]] : undefined;
/// ```
pub(crate) fn received_streams(
    files: Vec<OwnedFd>
) -> Option<(OwnedFd, OwnedFd, Option<OwnedFd>)> {
    let mut remaining = files.into_iter();
    let output: OwnedFd = remaining.next()?;
    let error: OwnedFd = remaining.next()?;
    let input: Option<OwnedFd> = remaining.next();
    if remaining.next().is_some() {
        return None;
    }
    return Some((output, error, input));
}
