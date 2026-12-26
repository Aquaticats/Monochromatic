//! What:
//!     The license notices the binary carries,
//!     printed by `monochromatic-system-monitor --licenses`.
//! Why:
//!     A release has to carry the notices of everything built into it,
//!     and the program itself is the one place a person can ask for them
//!     without a display or a folder of installed files.
//!
//! `build.rs` copies the notice file named by `SYSTEM_MONITOR_THIRD_PARTY_LICENSES` into the build output,
//! and this module embeds it.
//! Without that variable a build embeds a short note that says how to get the notices.
//! A release build sets `SYSTEM_MONITOR_REQUIRE_THIRD_PARTY_LICENSES=true`,
//! which turns a missing notice file into a build failure.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const NOTICES: string = embedFile(`${OUT_DIR}/third_party_licenses.txt`);
//! export function writeNotices(sink: Writable): void;
//! ```

/// What:
///     `use std::io::{ErrorKind, Write};`.
///     `Write` is the trait of a place bytes can be written to (`write_all`,
///     `flush`),
///     and `ErrorKind` names the class of an I/O error.
/// Why:
///     The printer writes to any sink,
///     so tests can hand it a buffer or a sink that fails,
///     and a closed pipe can be told apart from a real failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Writable } from "node:stream";
/// ```
use std::io::{
    ErrorKind,
    Write,
};

/// What:
///     `pub static NOTICES: &str` is the whole notice text,
///     compiled into the binary from the file `build.rs` wrote into `OUT_DIR`.
/// Why:
///     The notices must travel inside the program,
///     because a release archive may be unpacked without its other files.
///     It is a `static`,
///     not a `const`:
///     a `const` is copied into every crate that uses it,
///     while a `static` has one address shared by the binary and the library.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const NOTICES: string = embedFile(`${OUT_DIR}/third_party_licenses.txt`);
/// ```
pub static NOTICES: &str = include_str!(concat!(env!("OUT_DIR"), "/third_party_licenses.txt"));

/// What:
///     `pub fn write_notices(sink: &mut impl Write) -> std::io::Result<()>`
///     writes [`NOTICES`] to `sink` and flushes it.
/// Why:
///     `--licenses` output is long and is often piped into a pager or `head`;
///     a reader that closes the pipe early is a normal end,
///     so a broken pipe returns `Ok` instead of a failure.
///
/// # Errors
///
/// Returns the sink's error for every failure other than a closed pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeNotices(sink: Writable): void {
///   try { sink.write(NOTICES); sink.flush(); }
///   catch (error) { if (error.code !== "EPIPE") throw error; }
/// }
/// ```
pub fn write_notices(sink: &mut impl Write) -> std::io::Result<()> {
    // What: `write_all` asks the sink to accept every byte, then `flush` asks it to hand them on.
    // Why: The notices must be printed byte for byte, and a write error may surface at the flush.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // sink.write(NOTICES); sink.flush();
    // ```
    let written = match sink.write_all(NOTICES.as_bytes()) {
        Ok(()) => sink.flush(),
        Err(error) => Err(error),
    };
    // What: `match written` treats a `BrokenPipe` as the end of the listing and returns every other result.
    // Why: `--licenses | head` must end with status 0, while a full disk must still be an error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (written?.kind === "BrokenPipe") return;
    // return written;
    // ```
    return match written {
        Err(error) if error.kind() == ErrorKind::BrokenPipe => Ok(()),
        other => other,
    };
}

/// What:
///     `#[cfg(test)] #[path = "licenses_tests.rs"] mod tests;`
///     pulls the unit tests in from the sibling file `licenses_tests.rs`.
/// Why:
///     The tests sit beside the code without making this file longer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import "./licenses_tests";
/// ```
#[cfg(test)]
#[path = "licenses_tests.rs"]
mod tests;
