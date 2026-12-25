//! Starts what the user chose in the server's window,
//! from the client:
//! the program gets the client's environment and current folder,
//! and it does not belong to the server.

/// The variables that hold the permission to take the focus,
/// from the client's file for it.
/// What:
///     `crate::` starts a path at this program's own top;
/// `focus_permission` is the module that reads the permission.
/// Why:
///     The started program must not get them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { VARIABLES } from './picker_client_focus_permission_on_linux.ts';
/// ```
use crate::focus_permission::VARIABLES;
/// Whether to wait for a program or to leave it running,
/// from the shared crate.
/// What:
///     `browser_selector_shared_by_client_and_server::` starts a path at the crate the client and the server share.
///     `HowToStart` is the value of a "start" answer that says which of the two.
/// Why:
///     The server says it,
/// and this file does it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HowToStart } from '@monochromatic-dev/browser-selector-shared/requests-and-answers';
/// ```
use browser_selector_shared_by_client_and_server::requests_and_answers_of_client_and_server::HowToStart;
/// Start a program again when the system refuses it for lack of processes.
/// What:
///     `RetryStart` is a trait (a set of methods,
/// like a TS interface) of the starting and watching library
///     that adds `spawn_retrying` to a command.
/// Why:
///     A loaded machine can refuse a start for a moment,
///     which is no reason to say the browser could not be started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnRetrying } from '@monochromatic-dev/starting-and-watching-programs/start-retry';
/// ```
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::RetryStart;
/// Borrowed operating system text.
/// What:
///     `OsStr` is text someone else owns,
/// which need not be valid Unicode.
///     Its siblings are `str` and the owned `OsString`.
/// Why:
///     A program's path is only read here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsStr;
/// Text of the operating system,
/// owned.
/// What:
///     `OsString` is the owned form of `OsStr`.
/// Why:
///     The arguments arrive as a list of these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsString;
/// An open file.
/// What:
///     `File` is a file that can be read and written,
/// closed when the value goes out of use.
/// Why:
///     The words of a program that failed are kept in one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from 'node:fs/promises';
/// ```
use std::fs::File;
/// The method that reads from a file.
/// What:
///     `Read` is the standard trait of anything bytes come from.
/// Why:
///     A method of a trait can be called only where the trait is imported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Readable } from 'node:stream';
/// ```
use std::io::Read;
/// The method that moves a file's reading position.
/// What:
///     `Seek` is the standard trait with `seek`.
/// Why:
///     The program writes at the position it was handed,
/// which is then past the words;
/// reading starts over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A read at position 0: `handle.read(buffer, 0, length, 0)`.
/// ```
use std::io::Seek;
/// Where to move a reading position to.
/// What:
///     `SeekFrom` says from where the new position is counted;
/// `SeekFrom::Start(0)` is the very start.
/// Why:
///     The words are read from the start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // The position argument of `handle.read`.
/// ```
use std::io::SeekFrom;
/// Run another program.
/// What:
///     `Command` describes a program,
/// its arguments and its streams,
/// and starts it.
/// Why:
///     The client starts what the user chose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::Command;

/// What:
///     The most of a failed program's words that the client sends to the window,
///     in bytes.
///     `u64` is a 64-bit number without a sign (not `u32` or `usize`),
///     which is what a reading limit is counted in.
/// Why:
///     The window shows the words.
///     The open mode of the server program names at most one path in one sentence,
///     and Linux takes paths of up to 4096 bytes (`PATH_MAX` of `linux/limits.h`),
///     so twice that never cuts its words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LONGEST_REASON = 8192;
/// ```
const LONGEST_REASON: u64 = 8192;

/// What:
///     Starts `program` with `arguments` the way the server's answer says.
///     `&OsStr` and `&[OsString]` are lent;
///     `Result<(), String>` is "started,
///     or why not" in words.
/// Why:
///     The words go back to the server,
///     whose window shows them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function start(how: HowToStart, program: string, argumentsGiven: string[]): void; // throws the words
/// ```
pub(crate) fn start(
    how: HowToStart,
    program: &OsStr,
    arguments: &[OsString],
) -> Result<(), String> {
    // What:     `match how { ... }` picks the branch for the case the value is, as a `switch` does; the compiler
    //           refuses a `match` that leaves a case out.
    // Why:      The two ways are two functions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (how) { case 'wait': return runUntilItEnds(program, argumentsGiven); case 'leave': return leaveRunning(program, argumentsGiven); }
    // ```
    match how {
        HowToStart::WaitUntilItEnds => return run_until_it_ends(program, arguments),
        HowToStart::LeaveItRunning => return leave_running(program, arguments),
    }
}

/// What:
///     `program` described with its arguments,
///     without the permission to take the focus that this process was started
///     with.
///     `Command` is the description of a program before it starts.
/// Why:
///     The permission went into the request and the picker's window used it.
///     The activation protocol has the launched program unset the variable after reading it,
///     so that its own children do not get it
///     (`xdg-activation-v1.xml`:
///     "in order to avoid propagating it to other child processes"),
///     and the picker on its own does so through winit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function programToStart(program: string, argumentsGiven: string[]): Command;
/// ```
fn program_to_start(
    program: &OsStr,
    arguments: &[OsString],
) -> Command {
    // What:     `Command::new(program)` describes the program and `.args(arguments)` adds its arguments; `let mut`
    //           declares a local that may change. `for name in VARIABLES` walks the two names, and `.env_remove(name)`
    //           leaves that variable out of the program's environment; all others are this process's own.
    // Why:      See above.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const env = { ...process.env }; for (const name of VARIABLES) delete env[name];
    // ```
    let mut command = Command::new(program);
    command.args(arguments);
    for name in VARIABLES {
        command.env_remove(name);
    }
    return command;
}

/// What:
///     Runs `program` and waits for it to end;
///     status 0 is success,
///     and anything else fails with the words it wrote on standard error.
/// Why:
///     A program of this kind opens the address and ends,
///     and its status says whether that worked.
///     Its standard error is a file of this process's memory and not a pipe:
///     the program may start others that keep its streams,
///     and a pipe read to its end would wait for them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runUntilItEnds(program: string, argumentsGiven: string[]): void; // throws the words
/// ```
fn run_until_it_ends(
    program: &OsStr,
    arguments: &[OsString],
) -> Result<(), String> {
    // What:     `rustix::fs::memfd_create` makes an unnamed file that lives in memory, closed by itself in a program
    //           this one starts (`CLOEXEC`). `File::from` wraps the number it gives in a `File`. `.map_err(|error|
    //           ...)` turns a failure into words, with `|error|` the arrow function's parameter, and `?` returns them
    //           at once. `format!` builds a text; the `!` marks a macro, code that writes code.
    // Why:      It needs no folder, no name and no removal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const said = memfdCreate('program-errors'); // no Node equivalent: an anonymous temporary file
    // ```
    let memory = rustix::fs::memfd_create(
        "monochromatic-browser-selector-program-errors",
        rustix::fs::MemfdFlags::CLOEXEC,
    )
    .map_err(|error| return format!("No place for the program's error text: {error}."))?;
    let mut said = File::from(memory);
    // What:     `.try_clone()` makes a second number for the same open file, which the program is given as its
    //           standard error. `?` returns at once when that fails.
    // Why:      This process keeps the first one to read afterwards.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const forTheProgram = dup(said.fd);
    // ```
    let for_the_program = said
        .try_clone()
        .map_err(|error| return format!("No place for the program's error text: {error}."))?;
    // What:     `Command::new(program)` describes the program; `.args(arguments)` its arguments;
    //           `.stderr(for_the_program)` its standard error; `.spawn_retrying()` starts it. The environment, the
    //           current folder and the other streams are this process's own.
    // Why:      The browser belongs to the client's environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const child = spawn(program, argumentsGiven, { stdio: ['inherit', 'inherit', forTheProgram] });
    // ```
    let mut child = program_to_start(program, arguments)
        .stderr(for_the_program)
        .spawn_retrying()
        .map_err(|error| return could_not_be_started(program, &error))?;
    // `.wait()` blocks until the program ends and answers its status.
    let status = child.wait().map_err(|error| {
        return format!("Waiting for {} failed: {error}.", program.display());
    })?;
    // `.success()` is true for status 0.
    if status.success() {
        return Ok(());
    }
    // What:     `.seek(SeekFrom::Start(0))` moves the reading position back to the start.
    // Why:      The program's writing moved it: both numbers share one position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // read from position 0
    // ```
    said.seek(SeekFrom::Start(0))
        .map_err(|error| return format!("The program's error text could not be read: {error}."))?;
    // What:     `Vec::new()` is an empty list of bytes; `.take(LONGEST_REASON)` makes a reader that stops after that
    //           many bytes, and `.read_to_end(&mut words)` reads all of them into the list lent to it.
    // Why:      See `LONGEST_REASON`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = await read(said, { position: 0, length: LONGEST_REASON });
    // ```
    let mut words = Vec::new();
    said.take(LONGEST_REASON)
        .read_to_end(&mut words)
        .map_err(|error| return format!("The program's error text could not be read: {error}."))?;
    // What:     `String::from_utf8_lossy` reads the bytes as UTF-8, with a replacement character where they are not;
    //           `.trim()` drops the line end and `.to_owned()` copies the borrowed result into owned text.
    // Why:      A window shows Unicode text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = new TextDecoder().decode(words).trim();
    // ```
    let text = String::from_utf8_lossy(&words).trim().to_owned();
    // `.is_empty()` is true for a program that wrote nothing.
    if text.is_empty() {
        return Err(format!(
            "{} ended with {status} and said nothing.",
            program.display()
        ));
    }
    // `Err(...)` is the failure case of `Result`.
    return Err(text);
}

/// What:
///     Starts `program` and does not wait for it.
/// Why:
///     A program of this kind is the browser itself,
///     which stays running after the client has ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leaveRunning(program: string, argumentsGiven: string[]): void; // throws the words
/// ```
fn leave_running(
    program: &OsStr,
    arguments: &[OsString],
) -> Result<(), String> {
    // What:     The same start, with every stream this process's own. `Ok(started)` of the `match` holds the
    //           handle of the running program; `drop` lets go of the handle, which leaves the program running.
    // Why:      Nothing waits for a browser: this process ends, and the program is then looked after by the system.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // spawn(program, argumentsGiven, { stdio: 'inherit' }).unref();
    // ```
    match program_to_start(program, arguments).spawn_retrying() {
        Ok(started) => {
            drop(started);
            return Ok(());
        }
        // `&error` lends the failure to the function that words it.
        Err(error) => return Err(could_not_be_started(program, &error)),
    }
}

/// What:
///     The words for a program that could not be started,
///     naming it.
///     `&std::io::Error` is the system's failure,
///     lent.
/// Why:
///     The window shows them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const couldNotBeStarted = (program: string, error: Error) => `${program} could not be started: ${error.message}.`;
/// ```
fn could_not_be_started(
    program: &OsStr,
    error: &std::io::Error,
) -> String {
    // What:     `.display()` writes the path for people, with replacement characters where it is not UTF-8.
    // Why:      The person has to see which file it was.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return couldNotBeStarted(program, error);
    // ```
    return format!("{} could not be started: {error}.", program.display());
}

/// The tests of this file stand beside it.
#[cfg(test)]
#[path = "picker_client_starting_a_program_on_linux_tests.rs"]
mod picker_client_starting_a_program_on_linux_tests;
