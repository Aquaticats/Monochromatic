//! The program the desktop starts for one link or local file:
//! the picker server's client.
//! It sends the link to the server,
//! which shows the picker,
//! and starts what the user chose there,
//! so that the browser never belongs to the server.
//! It starts a server when none answers,
//! and where it cannot use one,
//! it puts the picker on its own in its own place,
//! so a link always opens a picker.
//!
//! It is small and uses none of the package's library:
//! that one links GIO,
//! SQLite and Slint,
//! and this program must load nothing beyond the C library,
//! so that it starts at once.
//!
//! Files of this program besides the shared crate's,
//! each using only files listed before it
//! (the whole folder's list is in `lib.rs`):
//!
//! - `identity_of_this_build.rs`:
//!   the text the server compares.
//! - `picker_client_focus_permission_on_linux.rs`:
//!   the permission to take the focus.
//! - `picker_client_starting_a_program_on_linux.rs`:
//!   starting what the user chose.
//! - `picker_client_server_program_on_linux.rs`:
//!   the server program beside this one.
//! - `picker_client_conversation.rs`:
//!   one link's conversation with the server.
//! - `picker_client.rs`:
//!   this file.

/// The server program's name.
/// What:
///     `SERVER_PROGRAM_NAME` is the file name the server program has beside this one.
/// Why:
///     The address this client looks up is made from the program's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVER_PROGRAM_NAME } from '@monochromatic-dev/browser-selector-shared/command-line';
/// ```
use browser_selector_shared_by_client_and_server::command_line_of_the_server_program::SERVER_PROGRAM_NAME;

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// The identity of this build.
/// What:
///     `mod name;` makes the file of that name part of this program;
/// the library includes the same file.
/// Why:
///     Each request starts with the identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as identityOfThisBuild from './identity_of_this_build.ts';
/// ```
mod identity_of_this_build;

/// One link's conversation with the server.
/// What:
///     `#[path = "..."] mod name;` makes the named file a module of this program under that module name.
/// Why:
///     The file's name says which program it belongs to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as conversation from './picker_client_conversation.ts';
/// ```
#[path = "picker_client_conversation.rs"]
mod conversation;
/// The permission to take the focus.
#[path = "picker_client_focus_permission_on_linux.rs"]
mod focus_permission;
/// The server program beside this one.
#[path = "picker_client_server_program_on_linux.rs"]
mod server_program;
/// Starting what the user chose.
#[path = "picker_client_starting_a_program_on_linux.rs"]
mod starting_a_program;

/// The desktop session this program runs in.
/// What:
///     The shared crate's module that names it.
/// Why:
///     The server opens no window for a link of another session.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as desktopSession from '@monochromatic-dev/browser-selector-shared/desktop-session';
/// ```
use browser_selector_shared_by_client_and_server::desktop_session;
/// A request.
/// What:
///     `Request` is the record of what a client asks.
/// Why:
///     This program fills one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Request } from '@monochromatic-dev/browser-selector-shared/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::Request;
/// The socket between the client and the server,
/// from the shared crate.
/// What:
///     The module for the address and the connection.
/// Why:
///     The address of this login's server is read once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as connection from '@monochromatic-dev/browser-selector-shared/connection';
/// ```
use connection_between_a_client_and_its_server::connection;
/// A program's own lines.
/// What:
///     `write_line` writes to standard error and never ends the program over it.
/// Why:
///     The reason for a picker on its own is one such line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeLine } from '@monochromatic-dev/browser-selector-shared/lines';
/// ```
use connection_between_a_client_and_its_server::lines_written_to_standard_error::write_line;
/// Text of the operating system,
/// owned.
/// What:
///     `OsString` is an argument as the operating system holds it.
/// Why:
///     The arguments reach the server unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsString;
/// An owned path.
/// What:
///     `PathBuf` is a path this value owns.
/// Why:
///     The current folder arrives as one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::PathBuf;
/// The status a program ends with.
/// What:
///     `ExitCode` is the number the operating system gets when the program ends.
/// Why:
///     The desktop reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `process.exitCode`.
/// ```
use std::process::ExitCode;

/// What:
///     Sends this link to the server,
///     starting one when none answers,
///     and carries out the choice.
///     `&[OsString]` lends the arguments;
///     `Result<(), String>` is "done,
///     or why the server cannot be used".
/// Why:
///     The whole work of the client with a server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function haveTheServerShowThePicker(argumentsGiven: string[]): void; // throws the words
/// ```
fn have_the_server_show_the_picker(arguments: &[OsString]) -> Result<(), String> {
    // What:     `connection::address_of_this_login(SERVER_PROGRAM_NAME)` is where this login's server listens. `.map_err(|error| ...)`
    //           turns a failure into words; `|error|` is an arrow function's parameter and `?` returns the words at
    //           once. `format!` builds a text; the `!` marks a macro, code that writes code.
    // Why:      Without a runtime folder there is no server.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const address = addressOfThisLogin();
    // ```
    let address = connection::address_of_this_login(SERVER_PROGRAM_NAME)
        .map_err(|error| return format!("no address for the picker server: {error}"))?;
    // What:     A record of what this program knows that the server does not. `.into()` converts the identity's text
    //           into bytes. `std::env::current_dir()` is this process's folder as a `Result`; `.map_or_else(a, b)`
    //           answers `a` for a failure (`|_|` ignores it) and `b` turns a success into operating system text.
    //           `.to_vec()` copies the arguments into an owned list.
    // Why:      A relative path is read against this folder; where it cannot be read, the root stands in, as it
    //           does for the picker on its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = { buildId: BUILD_ID, desktopSession: desktopSessionOfThisProcess(), ... };
    // ```
    let request = Request {
        build_id: identity_of_this_build::BUILD_ID.into(),
        desktop_session: desktop_session::desktop_session_of_this_process(),
        focus_permission: focus_permission::of_this_process(),
        current_folder: std::env::current_dir()
            .map_or_else(|_| return OsString::from("/"), PathBuf::into_os_string),
        arguments: arguments.to_vec(),
    };
    // `|| ...` is an arrow function without parameters; `&address` lends the address.
    return conversation::have_the_picker_shown(&request, || {
        return server_program::connect_starting_a_server_when_none_answers(&address);
    });
}

/// What:
///     The operating system starts this function when the desktop opens a link.
///     `-> ExitCode` is the status the program ends with.
/// Why:
///     The link is shown by the server where one can be used,
///     and by the picker on its own otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): 0 | 1;
/// ```
fn main() -> ExitCode {
    // What:     `std::env::args_os()` walks the command line as the operating system holds it; `.skip(1)` leaves out
    //           the program's own name and `.collect()` gathers the rest into a list.
    // Why:      Paths do not need to be UTF-8.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argumentsGiven = process.argv.slice(2);
    // ```
    let arguments: Vec<OsString> = std::env::args_os().skip(1).collect();
    // What:     `.first()` is the first element as an `Option`; `.is_some_and(...)` is true when there is one and the
    //           test holds.
    // Why:      Help is printed here, without a server.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (argumentsGiven[0] === '--help') { console.log(usage); return 0; }
    // ```
    if arguments
        .first()
        .is_some_and(|first| return first == "--help")
    {
        // `println!` prints a line on standard output.
        println!("Usage: monochromatic-browser-selector URL-or-file");
        return ExitCode::SUCCESS;
    }
    // What:     `.first()` is the first element as an `Option`; `.map(OsString::as_os_str)` lends the text inside;
    //           `Some(OsStr::new("--version"))` is "there is a value and it is those bytes".
    // Why:      The version is printed here, without a server or a picker on its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (argumentsGiven[0] === '--version') { console.log(`${name} ${version}`); return 0; }
    // ```
    if arguments.first().map(OsString::as_os_str) == Some(std::ffi::OsStr::new("--version")) {
        // `println!` prints a line on standard output; `env!("CARGO_PKG_VERSION")` is the package's version,
        // read while the program is compiled; the `!` marks a macro, code that writes code.
        println!(
            "monochromatic-browser-selector {}",
            env!("CARGO_PKG_VERSION")
        );
        return ExitCode::SUCCESS;
    }
    // What:     `!desktop_session::wayland_desktop_is_available()` is true when no Wayland variable names a display
    //           and no socket named `wayland-0` stands in `XDG_RUNTIME_DIR`; `write_line(...)` writes a line to
    //           standard error.
    // Why:      The windows speak Wayland alone, so a link started without one says what it needs and ends
    //           failing instead of starting a server that cannot open a window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!desktopSession.waylandDesktopIsAvailable()) { console.error(desktopSession.NEEDS_WAYLAND_DESKTOP); return 1; }
    // ```
    if !desktop_session::wayland_desktop_is_available() {
        write_line(desktop_session::NEEDS_WAYLAND_DESKTOP);
        return ExitCode::FAILURE;
    }
    // What:     `let Err(reason) = ... else { ... };` takes the words out of a failure, or runs the block for a
    //           success. `&arguments` lends the list.
    // Why:      A success is the end of the work.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { haveTheServerShowThePicker(argumentsGiven); return 0; } catch (reason) { ... }
    // ```
    let Err(reason) = have_the_server_show_the_picker(&arguments) else {
        return ExitCode::SUCCESS;
    };
    write_line(&format!(
        "monochromatic-browser-selector: {reason}; the picker runs on its own instead"
    ));
    // What:     Puts the server program, as the picker on its own, in this process's place; it returns only when that
    //           failed.
    // Why:      See the file's own comment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failure = becomeThePickerOnItsOwn(argumentsGiven);
    // ```
    let failure = server_program::become_the_picker_on_its_own(&arguments);
    write_line(&format!("monochromatic-browser-selector: {failure}"));
    return ExitCode::FAILURE;
}
