//! What:
//! Writes lines for the person or for the log of the system.
//! Why:
//! The usual `println!` ends the whole program when nobody reads any more,
//! as in `secret list | head`.
//! Nothing is wrong then,
//! so these two go on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function say(line: string): void;
//! export function remark(line: string): void;
//! ```

/// What:
/// Writing and its problems.
/// Why:
/// The two ways out of a program are written to directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeSync } from 'node:fs';
/// ```
use std::io::{
    self,
    Write,
};

/// What:
/// Writes one line and its line break in one go.
/// A reader that has gone away is no problem.
/// Why:
/// Every other problem,
/// such as a full disk,
/// goes back to the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeALine(out: Writable, line: string): void
/// ```
fn write_a_line(
    out: &mut impl Write,
    line: &str,
) -> io::Result<()> {
    let whole: String = format!("{line}\n");
    return match out.write_all(whole.as_bytes()) {
        Err(problem) if problem.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        result => result,
    };
}

/// What:
/// Writes one line that belongs to the answer of a command.
/// Why:
/// Another program can read it from the standard output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function say(line: string): void
/// ```
pub fn say(line: &str) {
    if let Err(problem) = write_a_line(&mut io::stdout().lock(), line) {
        remark(&format!(
            "secret: the answer could not be written: {problem}"
        ));
    }
}

/// What:
/// Writes one line beside the answer,
/// such as a hint or a problem.
/// For the service it goes to the log of the system.
/// Why:
/// It must not get into what another program reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remark(line: string): void
/// ```
pub fn remark(line: &str) {
    // What:
    // `unwrap_or_default()` lets go of a problem without a word.
    // Why:
    // This is the last place where a problem could be told.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { writeALine(process.stderr, line); } catch { /* nobody is left to tell */ }
    // ```
    write_a_line(&mut io::stderr().lock(), line).unwrap_or_default();
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // lines_for_a_person.unit.test.ts
/// ```
#[cfg(test)]
#[path = "lines_for_a_person_tests.rs"]
mod tests;
