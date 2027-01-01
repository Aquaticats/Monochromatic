//! The helper program that holds a waiting picker server's file pages in memory:
//! a small program of its own beside the client and the server.
//! The server starts it with `exec`,
//! tells it over a pipe which parts of which files to hold,
//! and the helper locks them into memory and answers what it holds.
//! Its sleep is a read on its pipe,
//! whose writing end only the server holds,
//! so it ends when the server ends,
//! however the server ends.
//!
//! Its Linux part stands in a file whose name ends in `_on_linux.rs`,
//! behind a module name that does not say Linux.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// The Linux part that reads requests and locks the file pages.
/// What:
///     `#[path = "..."] mod name;` makes the named file a module of this program under that module name.
/// Why:
///     The file's name says it is for Linux and the module's name does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as holdingFilePages from './holding_file_pages_on_linux.ts';
/// ```
#[path = "holding_file_pages_on_linux.rs"]
mod holding_file_pages;

/// A program's own lines.
/// What:
///     `write_line` writes one line to standard error and never ends the program over it.
/// Why:
///     A failure to read a request is written where a person can see it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeLine } from '@monochromatic-dev/browser-selector-shared/lines';
/// ```
use browser_selector_shared_by_client_and_server::lines_written_to_standard_error::write_line;
/// The status a program ends with.
/// What:
///     `ExitCode` is the number the operating system gets when the program ends:
///     `SUCCESS` is 0 and `FAILURE` is 1.
///     Its sibling `std::process::exit` ends at once without cleaning up.
/// Why:
///     The server and the tests read whether the helper ended cleanly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `process.exitCode`.
/// ```
use std::process::ExitCode;

/// What:
///     The operating system starts this function.
///     `-> ExitCode` is the status the program ends with.
/// Why:
///     The helper ends with success when its pipe closes and with failure when a request is broken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): 0 | 1;
/// ```
fn main() -> ExitCode {
    // What:     `std::env::args_os()` walks the command line as the operating system holds it; `.nth(1)` takes the
    //           first argument after the program's own name as an `Option`, "a value or nothing"; `.as_deref()`
    //           lends the text inside; `Some(std::ffi::OsStr::new("--version"))` is "there is a value and it is
    //           those bytes".
    // Why:      The version is printed without reading the pipe or holding any page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (process.argv[2] === '--version') { console.log(`${name} ${version}`); return 0; }
    // ```
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("--version")) {
        // `println!` prints a line on standard output; `env!("CARGO_PKG_VERSION")` is the package's version,
        // read while the program is compiled; the `!` marks a macro, code that writes code.
        println!(
            "monochromatic-browser-selector-file-pages-holder {}",
            env!("CARGO_PKG_VERSION")
        );
        return ExitCode::SUCCESS;
    }
    // What:     `match holding_file_pages::run()` picks a branch for the outcome: `Ok(())` is the clean end
    //           when the pipe closed; `Err(error)` is a broken conversation.
    // Why:      The server ends its helper by closing the pipe, which is no failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { run(); return 0; } catch (error) { console.error(String(error)); return 1; }
    // ```
    return match holding_file_pages::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            // `format!` builds the line; the `!` marks a macro, code that writes code.
            write_line(&format!("file pages holder: {error}"));
            ExitCode::FAILURE
        }
    };
}
