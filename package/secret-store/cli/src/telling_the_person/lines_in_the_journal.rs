//! What:
//! Writes one line into the journal of the system.
//! Why:
//! A hook of Podman and a runtime of a build step have no terminal of the person,
//! and Podman throws away what they write to standard error.
//! The journal is where a person looks afterwards.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { syslog } from 'node:os';
//! syslog('warning', `secret: ${line}`);
//! ```

/// What:
/// A text with an end,
/// which is what the C function of the system takes.
/// Its sibling `OsString` may hold bytes that are no text.
/// Why:
/// A line for the journal is text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent; strings are NUL-terminated for the C call in the binding.
/// ```
use std::ffi::CString;

/// What:
/// Calls into the C library of the system.
/// `rustix` covers files and processes,
/// and `libc` has the call that sends a line to the journal.
/// Why:
/// There is no Rust library here that sends to the journal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in through `syslog`, which Node.js does not offer.
/// ```
use libc::{
    LOG_DAEMON,
    LOG_PID,
    LOG_WARNING,
    openlog,
    syslog,
};

/// What:
/// Makes a text one line without control characters.
/// Why:
/// A line break would start a second line of its own in the journal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const oneLine = (line: string) => line.replace(/[\u0000-\u001f\u007f]/g, ' ');
/// ```
fn one_line(line: &str) -> String {
    let mut clean: String = String::new();
    for sign in line.chars() {
        if sign.is_control() {
            clean.push(' ');
        } else {
            clean.push(sign);
        }
    }
    return clean;
}

/// What:
/// Writes one line at warning level.
/// Why:
/// A container that was left as it was should be explainable afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function journal(line: string): void
/// ```
pub fn journal(line: &str) {
    // What:
    // `CString::new` adds the zero byte and refuses one inside the text.
    // Why:
    // A text with a zero byte cannot be sent; that one line is lost.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (text.includes('\0')) return;
    // ```
    let Ok(text) = CString::new(one_line(line)) else {
        return;
    };
    // What:
    // `openlog` names the program in each line,
    // and `syslog` hands one text to the journal of the system.
    // Why:
    // `openlog` and `syslog` are calls of the C library that take no Rust values.
    // The format string is a literal that consumes exactly one text,
    // and the identifier is a static text that lives for the whole program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // openlog('secret', LOG_PID, LOG_DAEMON);
    // syslog(LOG_WARNING, '%s', text);
    // ```
    //
    // SAFETY: the format string consumes one `char *` argument, which is alive and zero-terminated during the call.
    unsafe {
        openlog(
            c"secret".as_ptr(),
            LOG_PID,
            LOG_DAEMON,
        );
        syslog(
            LOG_WARNING,
            c"%s".as_ptr(),
            text.as_ptr(),
        );
    }
    return;
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // lines_in_the_journal.unit.test.ts
/// ```
#[cfg(test)]
#[path = "lines_in_the_journal_tests.rs"]
mod tests;
