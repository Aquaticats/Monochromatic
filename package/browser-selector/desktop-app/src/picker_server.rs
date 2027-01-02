//! The picker server:
//! one running program that opens a picker window for each request on its socket
//! and answers each with what the user chose.
//! A client starts it when none runs;
//! it ends on its own after a time without windows.
//!
//! Started with `--picker-on-its-own` as its first argument,
//! it is instead the picker for one link or file,
//! in this process and without a server:
//! the client runs it that way where it cannot use a server.
//!
//! Started with `--open-with-registered-application`,
//! it is instead a short program that opens one address with one registered application and ends:
//! the client runs it that way,
//! so that the browser does not belong to the server.
//!
//! Files of this program besides the library's,
//! each using only files listed before it
//! (the whole folder's list is in `lib.rs`):
//!
//! - `picker_server_open_request_actions.rs`:
//!   connecting one window's actions to its request.
//! - `picker_server_open_requests.rs`:
//!   the windows that are open and what happens to each.
//! - `picker_server_conversations.rs`:
//!   the connections and what arrives on them.
//! - `picker_server.rs`:
//!   the command line,
//!   the start and the end.
//!
//! The files that keep the pages a waiting server's next window needs in memory are part of this program:
//! - `client_file_kept_in_memory_on_linux.rs`:
//!   the client's program file.
//! - `mapped_pages_on_linux.rs`:
//!   the server's mappings and present pages.
//! - `server_private_pages_on_linux.rs`:
//!   the server's own private pages.
//! - `byte_intervals.rs`:
//!   adding and subtracting byte intervals.
//! - `file_page_priority_on_linux.rs`:
//!   which files are offered first.
//! - `file_pages_helper_on_linux.rs`:
//!   one helper program and its conversation.
//! - `present_file_pages_on_linux.rs`:
//!   finding the server's present file pages.
//! - `held_file_pages_record_on_linux.rs`:
//!   the keeper's record and its pass outcome.
//! - `held_file_pages_on_linux.rs`:
//!   the helper programs and the file pages they hold.
//! - `server_pages_kept_in_memory_on_linux.rs`:
//!   the keeper thread that runs after each window closes.

/// The server program's name.
/// What:
///     `SERVER_PROGRAM_NAME` is the file name this server program has.
/// Why:
///     The address this server binds is made from the program's name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVER_PROGRAM_NAME } from '@monochromatic-dev/browser-selector-shared/command-line';
/// ```
use browser_selector_shared_by_client_and_server::command_line_of_the_server_program::SERVER_PROGRAM_NAME;

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Read the command line.
/// What:
///     `clap` is by far the most used command line library for Rust.
///     Its aim is that a program gets polished behavior without writing it:
///     help,
///     errors and suggestions for a mistyped word all come from one description of the options.
///     `Parser`,
///     written above a type as `#[derive(Parser)]`,
///     makes the options out of the fields of that type while the program is built.
/// Why:
///     A client and a person start this program,
///     and a mistyped option needs an answer that says what to type.
///     The options are the fields of one type,
///     so the help text,
///     the checks and the code that reads them cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { object } from '@optique/core/constructs';
/// import { option } from '@optique/core/primitives';
/// import { run } from '@optique/run';
/// ```
use clap::Parser;
/// The status a program ends with.
/// What:
///     `ExitCode` is the number the operating system gets when the program ends:
///     `SUCCESS` is 0 and `FAILURE` is 1.
///     Its sibling `std::process::exit` ends at once without cleaning up.
/// Why:
///     The client reads from it whether an application was opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `process.exitCode = 1`.
/// ```
use std::process::ExitCode;
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type.
/// Why:
///     The idle limit is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `const limitMs: number`.
/// ```
use std::time::Duration;

/// The color scheme of the desktop,
/// from the library.
/// What:
///     `browser_selector::` is this package's library.
/// Why:
///     It is read before the first window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as colorScheme from '@monochromatic-dev/browser-selector/color-scheme';
/// ```
use browser_selector::color_scheme;
/// The permission to take the keyboard focus.
/// What:
///     The library's module that gives each window its permission.
/// Why:
///     It sets up the windowing system.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as focusPermission from '@monochromatic-dev/browser-selector/focus-permission';
/// ```
use browser_selector::focus_permission;
/// The picker that runs in a process of its own,
/// from the library.
/// What:
///     The library's module with the picker that needs no server.
/// Why:
///     This program is that picker when its first argument says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pickerOnItsOwn from '@monochromatic-dev/browser-selector/picker-on-its-own';
/// ```
use browser_selector::picker_on_its_own;
/// The desktop's registered browsers.
/// What:
///     The library's module for them.
/// Why:
///     The short mode of this program opens with one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as registeredApplications from '@monochromatic-dev/browser-selector/registered-applications';
/// ```
use browser_selector::registered_applications;
/// The argument that makes this program the picker on its own,
/// from the crate shared with the client.
/// What:
///     A fixed text,
///     `--picker-on-its-own`.
/// Why:
///     The client passes it and this program looks for it,
///     so one constant keeps them the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PICKER_ON_ITS_OWN_ARGUMENT } from '@monochromatic-dev/browser-selector-shared/command-line';
/// ```
use browser_selector_shared_by_client_and_server::command_line_of_the_server_program::PICKER_ON_ITS_OWN_ARGUMENT;
/// The desktop session this program runs in.
/// What:
///     The library's module that names it.
/// Why:
///     Requests of another session are refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as desktopSession from '@monochromatic-dev/browser-selector/desktop-session';
/// ```
use browser_selector_shared_by_client_and_server::desktop_session;
/// The connection between the client and the server.
/// What:
///     The library's module for everything about the socket.
/// Why:
///     The server listens on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as connection from '@monochromatic-dev/browser-selector/connection';
/// ```
use connection_between_a_client_and_its_server::connection;
/// A program's own lines.
/// What:
///     `write_line` writes to standard error and never ends the program over it.
/// Why:
///     A server says what it does there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeLine } from '@monochromatic-dev/browser-selector/lines';
/// ```
use connection_between_a_client_and_its_server::lines_written_to_standard_error::write_line;
/// The method that lends a stream's number.
/// What:
///     `AsFd` is the standard trait (a set of methods,
///     like a TS interface) with `as_fd`,
///     which lends the number the kernel knows an open stream by.
/// Why:
///     A method of a trait can be called only where the trait is imported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `process.stderr.fd`.
/// ```
use std::os::fd::AsFd;
/// An owned number of an open stream.
/// What:
///     `OwnedFd` is the kernel's number of an open stream,
///     closed when the value goes out of use.
///     Its sibling `BorrowedFd` only lends it.
/// Why:
///     The copy of standard error is kept while standard error names something else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from 'node:fs/promises';
/// ```
use std::os::fd::OwnedFd;

/// The browser list kept in memory and read again only after a folder it comes from changes.
#[path = "browser_list_kept_in_memory_on_linux.rs"]
mod browser_list_kept_in_memory;
/// Adding and subtracting byte intervals.
mod byte_intervals;
/// What a changed path means and why a change wakes the reading thread.
#[path = "changes_waking_the_browser_list_reading_thread_on_linux.rs"]
mod changes_waking_the_browser_list_reading_thread;
/// What:
///     `#[path = "..."] mod name;` makes the named file a module of this program under that module name.
/// Why:
///     The file's name says it is for Linux and the module's name does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as clientFileKeptInMemory from './client_file_kept_in_memory_on_linux.ts';
/// ```
#[path = "client_file_kept_in_memory_on_linux.rs"]
mod client_file_kept_in_memory;
/// Which files are offered to helpers first.
#[path = "file_page_priority_on_linux.rs"]
mod file_page_priority;
/// One helper program and its conversation.
#[path = "file_pages_helper_on_linux.rs"]
mod file_pages_helper;
/// The thread that hears GIO's monitor.
#[path = "gio_monitor_thread_of_the_browser_list_on_linux.rs"]
mod gio_monitor_thread_of_the_browser_list;
/// The helper programs that hold the server's file pages in memory.
#[path = "held_file_pages_on_linux.rs"]
mod held_file_pages;
/// The keeper's record and its pass outcome.
#[path = "held_file_pages_record_on_linux.rs"]
mod held_file_pages_record;
/// The bounded log lines about changes to the browser list.
#[path = "lines_about_changes_to_the_browser_list_on_linux.rs"]
mod lines_about_changes_to_the_browser_list;
/// What:
///     `#[path = "..."] mod name;` makes the named file a module of this program under that module name.
/// Why:
///     The files' names say they are for Linux and the module names do not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as mappedPages from './mapped_pages_on_linux.ts';
/// ```
#[path = "mapped_pages_on_linux.rs"]
mod mapped_pages;
/// What:
///     `mod name;` makes the file of that name part of this program.
/// Why:
///     The windows and the connections each have their own file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as conversations from './picker_server_conversations.ts';
/// ```
mod picker_server_conversations;
/// The windows that are open and what happens to each.
mod picker_server_open_requests;
/// Finding the server's present file pages.
#[path = "present_file_pages_on_linux.rs"]
mod present_file_pages;
/// The keeper thread that runs after each window closes.
#[path = "server_pages_kept_in_memory_on_linux.rs"]
mod server_pages_kept_in_memory;
/// The server's own private pages kept in memory.
#[path = "server_private_pages_on_linux.rs"]
mod server_private_pages;

/// What:
///     How long the server runs without a window before it ends,
///     unless `--idle-seconds` says otherwise:
///     three hours.
///     `u64` is a whole number without a sign,
///     64 bits wide (not `u32` or `i64`).
/// Why:
///     The owner:
///     "And follow Bazel's 3h rule."
///     Bazel's `--max_idle_secs` is 10800 by default.
///     `u64` is what a `Duration` in seconds is built from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DEFAULT_IDLE_SECONDS = 3 * 60 * 60;
/// ```
const DEFAULT_IDLE_SECONDS: u64 = 3 * 60 * 60;

/// What:
///     The option that turns this program into the one that opens an application,
///     written as `--open-with-registered-application`.
///     `pub(crate)` offers it to the other files of this program.
/// Why:
///     The server puts it into its answers,
///     and the command line below reads it;
///     one constant keeps them the same.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const OPEN_WITH_OPTION = 'open-with-registered-application';
/// ```
pub(crate) const OPEN_WITH_OPTION: &str = "open-with-registered-application";

/// What:
///     The command line of this program.
///     `#[derive(Parser)]` makes the parser from the fields while the program is built;
///     `#[command(...)]` sets the name,
///     the version and the description of the help text.
/// Why:
///     See the import of `Parser`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Options = { idleSeconds: number; openWithRegisteredApplication?: [string, string] };
/// ```
#[derive(Parser)]
#[command(
    name = "monochromatic-browser-selector-server",
    version,
    about = "Opens a browser picker window for each request of its client",
    after_help = "With --picker-on-its-own as the first argument, this program is instead the picker for the one link or file that follows, in this process, without a server."
)]
struct Options {
    /// Seconds without a window after which the server ends.
    /// Zero means it never ends on its own.
    /// What:
    ///     `#[arg(long, default_value_t = ...)]` makes the field the option `--idle-seconds` with that default.
    #[arg(long, default_value_t = DEFAULT_IDLE_SECONDS)]
    idle_seconds: u64,
    /// Open ADDRESS with the registered application IDENTIFIER and end,
    /// without a server.
    /// What:
    ///     `Option<Vec<String>>` is "a list of texts or nothing";
    ///     `num_args = 2` asks for exactly two values after the option.
    #[arg(long = OPEN_WITH_OPTION, num_args = 2, value_names = ["IDENTIFIER", "ADDRESS"])]
    open_with_registered_application: Option<Vec<String>>,
}

/// What:
///     Opens `address` with the registered application `identifier`.
///     `&str` is text lent to read.
/// Why:
///     The client runs this when the user chose a plain browser row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function openWithRegisteredApplication(identifier: string, address: string): void;
/// ```
fn open_with_registered_application(
    identifier: &str,
    address: &str,
) -> anyhow::Result<()> {
    // What:     `.ok_or_else(f)` turns "nothing" into the failure `f` builds, and `?` returns it at once.
    //           `anyhow::anyhow!` builds a failure from a formatted text; the `!` marks a macro, code that writes
    //           code.
    // Why:      The application can be gone between the window and the choice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const application = withIdentifier(identifier) ?? fail(`The application ${identifier} is not registered.`);
    // ```
    let application = registered_applications::with_identifier(identifier).ok_or_else(|| {
        return anyhow::anyhow!("The application {identifier} is no longer registered.");
    })?;
    // What:     `std::io::stderr().as_fd()` lends this program's standard error as the number the kernel knows it by,
    //           and `.try_clone_to_owned()` makes a second such number for the same stream. The copy is closed by
    //           itself in any program this one starts. `OwnedFd` closes it when it goes out of use.
    // Why:      The client reads this program's standard error as the reason a start failed, in a file of its own.
    //           The browser started below inherits this program's streams, so without the next step it would write
    //           into that file for as long as it runs, where nobody reads it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ownErrors = dup(process.stderr.fd);
    // ```
    let own_errors: OwnedFd = std::io::stderr().as_fd().try_clone_to_owned()?;
    // What:     `rustix::stdio::dup2_stderr` makes standard error name the same stream as the one lent to it, here
    //           `rustix::stdio::stdout()`, this program's standard output.
    // Why:      The browser gets two streams that stay open: the client's standard output, twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // dup2(process.stdout.fd, process.stderr.fd);
    // ```
    rustix::stdio::dup2_stderr(rustix::stdio::stdout())?;
    // The desktop's own start. Its failure is kept until standard error is this program's own again.
    let outcome = application.open(address);
    // `&own_errors` lends the kept copy, which becomes standard error again.
    rustix::stdio::dup2_stderr(&own_errors)?;
    return outcome;
}

/// What:
///     Runs the server until it is idle for too long,
///     or until a client of another build asked it to leave and its windows are closed.
///     `idle_seconds` is zero for no idle end.
/// Why:
///     The whole life of the server,
///     in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function serve(idleSeconds: number): void;
/// ```
fn serve(idle_seconds: u64) -> anyhow::Result<()> {
    // What:     `desktop_session::name_the_usual_wayland_socket_for_winit()` writes `WAYLAND_DISPLAY` when the
    //           process has no Wayland variable and a socket named `wayland-0` stands in `XDG_RUNTIME_DIR`.
    // Why:      winit reads only the variables when it chooses the Wayland backend, and this runs before any thread
    //           starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // desktopSession.nameTheUsualWaylandSocketForWinit();
    // ```
    desktop_session::name_the_usual_wayland_socket_for_winit();
    // What:     Removes the focus permission this process was started with.
    // Why:      It changes the environment, so it comes before anything starts a thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // focusPermission.ignorePermissionGivenToThisProcess();
    // ```
    focus_permission::ignore_permission_given_to_this_process();
    // What:     `std::env::current_exe()?` is the path of this program's file.
    // Why:      It is read at the start: after a newer build replaced the file, asking again would answer a path
    //           that no longer exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const thisProgram = process.execPath;
    // ```
    let this_program = std::env::current_exe()?;
    // What:     The address of this login's server, then a socket bound to it. `let Some(listener) = ... else
    //           { ... };` takes the listener out of the `Option` ("a value or nothing"), or runs the block, which
    //           leaves the function. `&address` lends the address.
    // Why:      Binding first means that of two servers started at once, one ends here with nothing done, and
    //           that requests sent meanwhile wait in the socket.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listener = listen(addressOfThisLogin()); if (listener === undefined) return;
    // ```
    let address = connection::address_of_this_login(SERVER_PROGRAM_NAME)?;
    let Some(listener) = connection::listen(&address)? else {
        write_line("picker server: another server is running already");
        return Ok(());
    };
    // What:     `!desktop_session::wayland_desktop_is_available()` is true when no Wayland variable names a display
    //           and no socket named `wayland-0` stands in `XDG_RUNTIME_DIR`; `anyhow::anyhow!(...)` builds the
    //           failure the words tell; `return Err(...)` ends at once.
    // Why:      The windows speak Wayland alone, so a start without one says what it needs and ends before it
    //           starts a thread, even when `DISPLAY` offers an X11 display. It comes after the address was asked
    //           for: a second server has nothing to open, so it leaves with success whatever its desktop offers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!waylandDesktopIsAvailable()) return fail(NEEDS_WAYLAND_DESKTOP);
    // ```
    if !desktop_session::wayland_desktop_is_available() {
        return Err(anyhow::anyhow!(desktop_session::NEEDS_WAYLAND_DESKTOP));
    }
    // What:     `set_current_dir("/")` moves this process to the root folder.
    // Why:      A server would otherwise hold the folder of whoever started it for hours; paths of requests are
    //           read against the client's folder, which the request carries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.chdir('/');
    // ```
    std::env::set_current_dir("/")?;
    // What:     Starts the thread that maps the client's program file beside this one and locks its pages in
    //           memory; `if let Err(error) = ...` writes one line when no such thread could be started.
    // Why:      A link must not wait for the client's own file to come back from the disk, and the address is
    //           free by now so a second server leaves before it touches any file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { keepClientFileBeside(thisProgram); } catch (error) { writeLine(`picker server: ${error}`); }
    // ```
    if let Err(error) = client_file_kept_in_memory::keep_client_file_beside(&this_program) {
        write_line(&format!(
            "picker server: the client file is not kept in memory: {error}"
        ));
    }
    // What:     Starts the thread that after each closed window locks the server's private pages and offers
    //           its present file pages to helper programs; `if let Err(error) = ...` writes one line when no
    //           such thread could be started.
    // Why:      The waiting server then holds what its next window needs, and the pass runs off the event loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { startPagesKeeper(thisProgram); } catch (error) { writeLine(`picker server: ${error}`); }
    // ```
    if let Err(error) = server_pages_kept_in_memory::start(&this_program) {
        write_line(&format!(
            "picker server: the pages a window needs are not kept in memory: {error}"
        ));
    }
    // What:     Reads the desktop's color scheme, sets up the windowing system, then makes Slint's context (its
    //           global state) and gives it the scheme. `.map_err(|error| ...)` turns Slint's error into
    //           `anyhow`'s; `|error|` is the arrow function's parameter.
    // Why:      The first window is made with the right colors, and the windowing system is chosen before the
    //           context exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scheme = colorSchemeOfTheDesktop(); const permissions = selectWindowSystem();
    // ensureContext().colorScheme = scheme;
    // ```
    let scheme = color_scheme::color_scheme_of_the_desktop();
    let permissions = focus_permission::select_window_system()
        .map_err(|error| return anyhow::anyhow!("{error}"))?;
    slint::private_unstable_api::ensure_context()
        .map_err(|error| return anyhow::anyhow!("{error}"))?
        .set_color_scheme(scheme);
    // What:     `(idle_seconds > 0).then(|| ...)` is "the value when the condition holds, else nothing".
    //           `Duration::from_secs` builds the span.
    // Why:      Zero means never, as with Bazel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const idleLimit = idleSeconds > 0 ? idleSeconds * 1000 : undefined;
    // ```
    let idle_limit = (idle_seconds > 0).then(|| return Duration::from_secs(idle_seconds));
    let browser_list = browser_list_kept_in_memory::BrowserList::start();
    picker_server_open_requests::start(picker_server_open_requests::Settings {
        permissions,
        this_program,
        stop: listener.stop_handle(),
        idle_limit,
        browser_list,
    });
    // What:     `std::sync::mpsc::channel()` carries an accepting-thread failure out of the event loop callback.
    // Why:      The callback runs only once the loop started, so the error cannot be returned with `?` there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const startFailure = Promise.withResolvers<Error>();
    // ```
    let (start_failure_sender, start_failure_receiver) =
        std::sync::mpsc::channel::<std::io::Error>();
    // What:     `slint::invoke_from_event_loop(...)` queues the start until the event loop runs.
    //           Inside, `picker_server_conversations::start` starts the accepting thread.
    // Why:      The greeting must follow the event loop's own setup,
    //           so a state that lowers the open-file limit right after a client's first word finds it ready.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // invokeFromEventLoop(() => {
    //   try { startAccepting(listener); } catch (error) { startFailure.reject(error); quitEventLoop(); }
    // });
    // ```
    slint::invoke_from_event_loop(move || {
        if let Err(error) = picker_server_conversations::start(
            listener,
            desktop_session::desktop_session_of_this_process(),
        ) {
            write_line(&format!(
                "picker server: the accepting thread could not be started: {error}"
            ));
            let _ = start_failure_sender.send(error);
            let _ = slint::quit_event_loop();
        }
    })
    .map_err(|error| return anyhow::anyhow!("{error}"))?;
    // What:     Runs Slint's event loop on this thread, which handles every window, until `quit_event_loop` is
    //           called; closing the last window does not end it.
    // Why:      The server keeps running without windows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runUntilQuit();
    // ```
    slint::run_event_loop_until_quit().map_err(|error| return anyhow::anyhow!("{error}"))?;
    if let Ok(error) = start_failure_receiver.try_recv() {
        return Err(anyhow::anyhow!(error));
    }
    return Ok(());
}

/// What:
///     The operating system starts this function.
///     `-> ExitCode` is the status the program ends with.
/// Why:
///     A failure's words go to standard error,
///     where the client reads why an application was not opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function main(): 0 | 1;
/// ```
fn main() -> ExitCode {
    // What:     `std::env::args_os()` walks the command line as the operating system holds it; `.skip(1)` leaves out
    //           the program's own name and `.next()` takes the first argument as an `Option`, "a value or nothing".
    //           `.is_some_and(|first| ...)` is true when there is one and the test holds; `|first| ...` is an arrow
    //           function with its parameter between the bars. `let mut` declares a local that may change: walking
    //           the arguments moves it on.
    // Why:      The picker on its own is told apart before the command line parser sees anything, so every argument
    //           after the first reaches it exactly as given, also one that starts with a hyphen or is not UTF-8.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [first, ...rest] = process.argv.slice(2);
    // if (first === PICKER_ON_ITS_OWN_ARGUMENT) return runThePickerOnItsOwn(rest);
    // ```
    let mut arguments = std::env::args_os().skip(1);
    if arguments
        .next()
        .is_some_and(|first| return first == PICKER_ON_ITS_OWN_ARGUMENT)
    {
        // What:     `.collect()` gathers what is left into a list; `match` picks the branch for success or failure
        //           of the picker, and `{error:#}` prints the failure with each of its causes on one line.
        // Why:      A failure to show the window is said where the desktop keeps this program's output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { run(rest); return 0; } catch (error) { console.error(String(error)); return 1; }
        // ```
        match picker_on_its_own::run(arguments.collect()) {
            Ok(()) => return ExitCode::SUCCESS,
            Err(error) => {
                write_line(&format!("{error:#}"));
                return ExitCode::FAILURE;
            }
        }
    }
    // What:     `Options::parse()` reads the command line, printing help or an error and ending by itself where
    //           that is what the line asks for.
    // Why:      See the import of `Parser`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const options = run(optionsParser);
    // ```
    let options = Options::parse();
    // What:     `match ... .as_deref()` lends the list inside the `Option`; `Some([identifier, address])` is the
    //           case "there is a list of exactly these two".
    // Why:      The one option decides which program this is.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = options.openWithRegisteredApplication ? open(...options.openWithRegisteredApplication) : serve();
    // ```
    let outcome = match options.open_with_registered_application.as_deref() {
        Some([identifier, address]) => open_with_registered_application(identifier, address),
        _ => serve(options.idle_seconds),
    };
    // What:     `match` on the `Result`: `{error:#}` prints the failure with each of its causes on one line.
    // Why:      The client shows that text in the window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (failed) { console.error(String(error)); return 1; } return 0;
    // ```
    match outcome {
        Ok(()) => return ExitCode::SUCCESS,
        Err(error) => {
            write_line(&format!("{error:#}"));
            return ExitCode::FAILURE;
        }
    }
}
