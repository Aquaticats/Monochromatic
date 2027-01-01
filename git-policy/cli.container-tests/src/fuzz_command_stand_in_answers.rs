//! What:
//!  How the fuzz command stand-in reads a scripted answer and gives it out:
//!  a variable with a default,
//!  a status number,
//!  the output pair with its exit status and a line with its ending,
//!  and the counter that gives each fake container its own number.
//! Why:
//!  Each program the stand-in acts as answers through these,
//!  so the binary file reads as the programs it stands in for.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { envOr, statusOf, emit, newlineText, nextCount };
//! ```

/// Import the process environment.
///
/// What:
///     `std::env` reads the environment variables of this process;
///     its sibling `std::process` holds its children and exit.
/// Why:
///     a fixture scripts an answer by naming a variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env;
/// ```
use std::env;
/// Import file system calls for the fake container counter.
///
/// What:
///     `std::fs` reads and writes files on disk;
///     its sibling `std::io` holds streams and errors.
/// Why:
///     `next_count` reads and writes the stand-in's counter file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as fs from 'node:fs';
/// ```
use std::fs;
/// Import the trait that writes bytes to a stream.
///
/// What:
///     `Write` gives a stream its writing methods;
///     its sibling `Read` gives the reading ones.
/// Why:
///     `emit` writes the scripted output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(text);
/// ```
use std::io::Write;
/// Import the borrowed path type for the counter file.
///
/// What:
///     `Path` borrows one file-system path;
///     its sibling `PathBuf` owns one.
/// Why:
///     `next_count` reads the counter file the caller names without owning it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // path: string
/// ```
use std::path::Path;
/// Import the process status type.
///
/// What:
///     `ExitCode` is the status a program returns from `main`;
///     its sibling `std::process::exit` ends the process at once.
/// Why:
///     `emit` answers the status a handler returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = status;
/// ```
use std::process::ExitCode;

/// What:
///     read the environment variable `name`,
///     or `fallback` when it is unset or not UTF-8.
/// Why:
///     every configurable answer has a default,
///     and a fixture overrides it by naming the `FUZZ_STANDIN_*` variable.
/// Gotcha:
///     an unset variable and one holding non-UTF-8 bytes answer alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return process.env[name] ?? fallback;
/// ```
pub(crate) fn env_or(
    name: &str,
    fallback: &str,
) -> String {
    return env::var(name).unwrap_or_else(|_| return fallback.to_string());
}

/// What:
///     read the environment variable `name` as a signed status number,
///     or answer `fallback` when it is unset or not a whole number.
/// Why:
///     a fixture states a failing answer as one number,
///     such as `FUZZ_STANDIN_PULL_STATUS=1`,
///     without changing the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return Number(process.env[name] ?? fallback);
/// ```
pub(crate) fn status_of(
    name: &str,
    fallback: i32,
) -> i32 {
    return env_or(name, &fallback.to_string())
        .parse::<i32>()
        .unwrap_or(fallback);
}

/// What:
///     write `stdout` and `stderr` to the process streams when non-empty,
///     then return `status` as the process exit status.
/// Why:
///     every handler answers one call with its output pair and status through this one function.
/// Gotcha:
///     `status as u8` wraps a status outside 0 to 255,
/// and a failed stream write is dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(stdout); process.stderr.write(stderr); return status;
/// ```
pub(crate) fn emit(
    stdout: &str,
    stderr: &str,
    status: i32,
) -> ExitCode {
    if !stdout.is_empty() {
        let _ = std::io::stdout().write_all(stdout.as_bytes());
    }
    if !stderr.is_empty() {
        let _ = std::io::stderr().write_all(stderr.as_bytes());
    }
    return ExitCode::from(status as u8);
}

/// What:
///     return `text` followed by a newline,
///     or empty text unchanged.
/// Why:
///     a configured line prints as a line,
///     while a stream nothing configured writes nothing at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return text === '' ? '' : `${text}\n`;
/// ```
pub(crate) fn newline_text(text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    return format!("{text}\n");
}

/// What:
///     read the whole number in `path` (zero when the file is missing or unreadable),
///     add one,
///     store it back and return the new number.
/// Why:
///     each fake container gets a fresh 64-hex-digit id from the counter file `podman-counter`,
///     so two created containers never share an id.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const next = Number(readFileSync(path, 'utf8').trim() || '0') + 1;
/// writeFileSync(path, `${next}\n`); return next;
/// ```
pub(crate) fn next_count(path: &Path) -> u64 {
    let current: u64 = fs::read_to_string(path)
        .ok()
        .and_then(|text| return text.trim().parse::<u64>().ok())
        .unwrap_or(0);
    let next: u64 = current + 1;
    let _ = fs::write(path, format!("{next}\n"));
    return next;
}
