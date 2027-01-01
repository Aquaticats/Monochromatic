//! Which files programs opened and which programs they started,
//! as `strace` saw it.
//!
//! A test runs the program under `strace` with the options of [`strace_options`]
//! and reads the record with [`calls_in`].
//! `--daemonize` puts the tracer beside the program,
//! so the program stays the test's own child and ending it ends the program.
//!
//! The record holds every attempt,
//! the failed ones too:
//! a search for a file that is not there costs the disk as much as one that is.

/// A piece of the operating system's text,
/// owned.
/// What:
///     `OsString` is text that need not be valid Unicode,
///     the sibling of `String`.
/// Why:
///     The options hold a path,
///     which is not always Unicode.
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
///     The record's file is only named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::Path;
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type.
/// Why:
///     A call's moment is the span since 1970,
///     which a test compares with its own start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number of microseconds.
/// ```
use std::time::Duration;

/// What:
///     The calls that are recorded:
///     the ones that open,
///     list,
///     stat,
///     access or read the link of a file,
///     the ones that sync one,
///     and the ones that run a program.
/// Why:
///     A link must not cost a look on the disk,
///     and a change to any of these calls would pass unseen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CALLS = ['open', 'openat', 'openat2', 'creat', 'getdents64', 'stat', 'lstat', 'newfstatat', 'statx', 'fstat', 'access', 'faccessat', 'faccessat2', 'readlink', 'readlinkat', 'fsync', 'fdatasync', 'execve', 'execveat'];
/// ```
const CALLS: &str = "open,openat,openat2,creat,getdents64,stat,lstat,newfstatat,statx,fstat,access,faccessat,faccessat2,readlink,readlinkat,fsync,fdatasync,execve,execveat";

/// What:
///     The file calls whose path is in the decoded stream argument rather than a quoted name.
/// Why:
///     `strace` writes `getdents64(3</folder>, ...)` and `fsync(3</file>)` without quotes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CALLS_BY_DESCRIPTOR = ['getdents64', 'fstat', 'fsync', 'fdatasync'];
/// ```
const CALLS_BY_DESCRIPTOR: &[&str] = &["getdents64", "fstat", "fsync", "fdatasync"];

/// What:
///     One recorded call.
/// Why:
///     A test asks what was opened or run between two moments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Call = { process: number; moment: number; runsAProgram: boolean; path: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Call {
    /// The name of the call,
    /// such as `openat` or `newfstatat`.
    pub called: String,
    /// The thread that made it.
    pub process: u32,
    /// When it was made,
    /// as the time since 1970.
    pub moment: Duration,
    /// Whether it asked to run a program;
    /// otherwise it opened a file.
    pub runs_a_program: bool,
    /// The file or program it named,
    /// with the folder it was looked for in put in front when the name was relative and the record tells it.
    pub path: String,
}

/// What:
///     The words to give `strace` in front of the program to trace,
///     writing into the file `record`.
///     `Vec<OsString>` is an owned list of owned words.
/// Why:
///     The reader of the record counts on these options.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function straceOptions(record: string): string[];
/// ```
pub fn strace_options(record: &Path) -> Vec<OsString> {
    // What:     `[...]` is a list written in place; `.into_iter().map(OsString::from).collect()` turns each
    //           literal into an owned word and gathers them. `let mut` lets the list grow.
    // Why:      Each option says one thing about the record's lines: follow threads and children, record only the
    //           named calls and stop for no other, stamp each line with the time since 1970, show the folder a
    //           relative name is looked for in, and stay out of the program's place in the process tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = ['--daemonize', '--follow-forks', ...];
    // ```
    let mut words: Vec<OsString> = [
        "--daemonize",
        "--follow-forks",
        "--seccomp-bpf",
        "--quiet=attach,personality",
        "--decode-fds=path",
        "--absolute-timestamps=format:unix,precision:us",
    ]
    .into_iter()
    .map(OsString::from)
    .collect();
    // What:     `format!` builds text from a template; the `!` marks a macro, code that writes code, and
    //           `{CALLS}` is the constant of that name. `.into()` turns a `String` into the list's `OsString`.
    // Why:      The two options that take a value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // words.push(`--trace=${CALLS}`, '--output', record);
    // ```
    words.push(format!("--trace={CALLS}").into());
    words.push("--output".into());
    // `record.into()` copies the path into an owned word.
    words.push(record.into());
    return words;
}

/// What:
///     The first text in double quotes,
///     read back from the way `strace` writes it,
///     or nothing when there is none.
///     `&str` is text lent to read.
/// Why:
///     The file's name is the first quoted argument of every recorded call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstQuoted(text: string): string | undefined;
/// ```
fn first_quoted(text: &str) -> Option<String> {
    // What:     `.find('"')?` is the place of the first quote; `&text[at + 1..]` is what follows it, and
    //           `.bytes()` walks it byte by byte, because `strace` writes a byte outside ASCII as `\NNN` in
    //           octal. `Vec::new()` collects the bytes.
    // Why:      A character of several bytes comes back whole when its bytes are put together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes: number[] = [];
    // ```
    let at = text.find('"')?;
    let mut bytes = Vec::new();
    let mut rest = text[at + 1..].bytes().peekable();
    // What:     `while let Some(one) = rest.next()` takes bytes until there are none. `b'"'` is the byte of
    //           the quote character. `.peekable()` lets `next_if` take the next byte only when it fits.
    // Why:      The first quote that no backslash precedes ends the text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const one of rest) { if (one === '"') break; ... }
    // ```
    while let Some(one) = rest.next() {
        if one == b'"' {
            // What:     `Some(...)` is "here is the text"; `String::from_utf8_lossy` reads bytes as text, with
            //           a replacement character where they are none, and `.into_owned()` makes it owned.
            // Why:      The closing quote was found.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return new TextDecoder().decode(new Uint8Array(bytes));
            // ```
            return Some(String::from_utf8_lossy(&bytes).into_owned());
        }
        if one != b'\\' {
            bytes.push(one);
            continue;
        }
        // `?` leaves with nothing for a line that ends in the middle of an escape.
        let escaped = rest.next()?;
        if escaped.is_ascii_digit() {
            // What:     `u32::from(x)` widens a byte to a number. An octal escape has up to three digits, each
            //           worth eight times the one before.
            // Why:      That number is the byte.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let value = Number(escaped); while (/[0-7]/.test(peek())) value = value * 8 + Number(next());
            // ```
            let mut value = u32::from(escaped - b'0');
            for _ in 0..2 {
                // `next_if(f)` takes the next byte only when the function says yes.
                let Some(digit) = rest.next_if(is_an_octal_digit) else {
                    break;
                };
                value = value * 8 + u32::from(digit - b'0');
            }
            // `as u8` cuts the number to one byte.
            bytes.push(value as u8);
        } else if escaped == b'n' {
            bytes.push(b'\n');
        } else if escaped == b't' {
            bytes.push(b'\t');
        } else {
            bytes.push(escaped);
        }
    }
    return None;
}

/// Whether a byte is a digit of an octal number.
/// `&u8` is one byte lent to read,
/// and `(b'0'..=b'7').contains(digit)` asks whether it lies from `0` to `7`.
fn is_an_octal_digit(digit: &u8) -> bool {
    return (b'0'..=b'7').contains(digit);
}

/// What:
///     The folder that `--decode-fds=path` writes behind the first argument of a call,
///     as in `AT_FDCWD</folder>` or `5</folder>`,
///     or nothing when the argument shows none.
///     `Option<&str>` is "a piece of the given text,
///     or nothing".
/// Why:
///     A relative name is looked for in that folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function folderOf(args: string): string | undefined;
/// ```
fn folder_of(arguments: &str) -> Option<&str> {
    // What:     `.split_once(", ")?` cuts off the first argument or leaves with nothing; the two cuts after it
    //           take what stands between `<` and `>`.
    // Why:      Only the first argument can be a folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return /^[^,<]*<([^>]*)>/.exec(args)?.[1];
    // ```
    let first = arguments
        .split_once(", ")
        .map_or(arguments, |(first, _)| return first);
    let (_, after) = first.split_once('<')?;
    let (inside, _) = after.split_once('>')?;
    return Some(inside);
}

/// What:
///     The call one line of the record tells of,
///     or nothing for a line that tells of none:
///     the end of a call told of before,
///     a signal or an end of a process.
/// Why:
///     The record is read line by line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function callOf(line: string): Call | undefined;
/// ```
fn call_of(line: &str) -> Option<Call> {
    // What:     `.split_once(' ')` cuts at the first space; `.trim_start()` drops the padding after it.
    // Why:      A line is `process  seconds.micros call(arguments) = answer`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [process, time, rest] = ...;
    // ```
    let (process, after_the_process) = line.split_once(' ')?;
    let (stamp, after_the_stamp) = after_the_process.trim_start().split_once(' ')?;
    let (name, arguments) = after_the_stamp.split_once('(')?;
    let runs_a_program = name == "execve" || name == "execveat";
    if !runs_a_program && !CALLS.split(',').any(|called| return called == name) {
        return None;
    }
    // What:     `CALLS_BY_DESCRIPTOR.contains(&name)` asks whether the path is behind the descriptor.
    // Why:      Those calls have no quoted path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = callsByDescriptor.includes(name) ? folderOf(arguments) : resolve(...firstQuoted(arguments));
    // ```
    let path = if CALLS_BY_DESCRIPTOR.contains(&name) {
        let decoded = folder_of(arguments)?.to_owned();
        if decoded.starts_with("socket:[")
            || decoded.starts_with("pipe:[")
            || decoded.starts_with("anon_inode:[")
        {
            return None;
        }
        decoded
    } else {
        let named = first_quoted(arguments)?;
        // A name that does not begin with `/` is looked for in the folder of the first argument.
        match folder_of(arguments) {
            Some(inside) if !named.starts_with('/') => format!("{inside}/{named}"),
            _ => named,
        }
    };
    // What:     The stamp is `seconds.micros`. `Duration::from_secs` and `from_micros` make spans, and `+` adds
    //           them.
    // Why:      The call's moment since 1970.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [seconds, micros] = stamp.split('.').map(Number);
    // ```
    let (seconds, micros) = stamp.split_once('.')?;
    let moment =
        Duration::from_secs(seconds.parse().ok()?) + Duration::from_micros(micros.parse().ok()?);
    return Some(Call {
        called: name.to_owned(),
        process: process.parse().ok()?,
        moment,
        runs_a_program,
        path,
    });
}

/// What:
///     Every call the record tells of,
///     in the record's order.
/// Why:
///     A test cuts the list at its own moments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function callsIn(record: string): Call[];
/// ```
pub fn calls_in(record: &str) -> Vec<Call> {
    // `.lines().filter_map(call_of).collect()` keeps what `call_of` answers for each line.
    return record.lines().filter_map(call_of).collect();
}

/// The tests of the reading of a record,
/// in the file beside this one.
#[cfg(test)]
#[path = "files_and_programs_opened_tests.rs"]
mod files_and_programs_opened_tests;
