//! Writes the lines a program says about itself to its standard error.
//!
//! A server outlives the program that started it,
//! so its standard error can be a pipe nobody reads any more.
//! The usual way to print there ends the program when the write fails;
//! this one drops the line and goes on.

/// The methods that write text into a stream.
/// What:
///     `Write` is the standard trait (a set of methods,
///     like a TS interface) that gives a stream `write_all` and `write_fmt`,
///     which the `writeln!` macro calls.
///     A method of a trait can be called only where the trait is imported.
/// Why:
///     A line is written to standard error with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `process.stderr.write(text)`.
/// ```
use std::io::Write;

/// What:
///     Writes `line` and a line end to standard error.
///     `&str` is text lent to read,
///     the sibling of the owned `String`;
///     `pub` lets every program of this package call it.
/// Why:
///     `&str` because the caller keeps its text.
///     The failure of the write is dropped on purpose:
///     nothing can be done about a line nobody can receive.
/// Gotcha:
///     `eprintln!`,
///     Rust's usual `console.error`,
///     ends the program when standard error cannot be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function writeLine(line: string): void {
///   process.stderr.write(`${line}\n`, () => {});
/// }
/// ```
pub fn write_line(line: &str) {
    // What:     `writeln!` writes formatted text and a line end into a stream; the `!` marks a macro, code that
    //           writes code, and `"{line}"` puts the variable of that name into the text. `std::io::stderr()` is
    //           the stream and `.lock()` keeps other threads out of it until the line is done. `::` walks a path
    //           of names, as `.` walks an object. `let _ = ...` discards the answer, a `Result` ("success or
    //           error").
    // Why:      A failed write is not an error here, and two threads must not mix their lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.stderr.write(`${line}\n`, () => {});
    // ```
    let _ = writeln!(std::io::stderr().lock(), "{line}");
}
