//! The server program that stands beside the client's own file:
//! reaching the server,
//! starting one in the background when none answers,
//! and becoming the picker on its own where no server can be used.

/// The words the client runs the server program with,
/// from the shared crate.
/// What:
///     A fixed argument,
/// `--picker-on-its-own`.
/// Why:
///     The server program looks for the same words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PICKER_ON_ITS_OWN_ARGUMENT } from '@monochromatic-dev/browser-selector-shared/command-line';
/// ```
use browser_selector_shared_by_client_and_server::command_line_of_the_server_program::PICKER_ON_ITS_OWN_ARGUMENT;
/// The server program's file name.
/// What:
///     A fixed text of the shared crate.
/// Why:
///     The program stands under this name beside the client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVER_PROGRAM_NAME } from '@monochromatic-dev/browser-selector-shared/command-line';
/// ```
use browser_selector_shared_by_client_and_server::command_line_of_the_server_program::SERVER_PROGRAM_NAME;
/// The connection between the client and the server.
/// What:
///     The shared crate's module for the socket:
/// an address,
/// connecting,
/// listening and who is at the other end.
/// Why:
///     The client connects through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as connection from '@monochromatic-dev/browser-selector-shared/connection';
/// ```
use connection_between_a_client_and_its_server::connection as connection;
/// Everything a start of a background server needs.
/// What:
///     `BackgroundServer` is a record of the starting and watching library:
/// the program,
/// its arguments,
/// the file its output goes to and the service manager's client program,
/// if there is one to ask.
/// Why:
///     The library starts the server from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BackgroundServer } from '@monochromatic-dev/starting-and-watching-programs/server';
/// ```
use monochromatic_server_life::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_as_a_process_of_its_own::BackgroundServer;
/// The service manager of this login,
/// when there is one to ask.
/// What:
///     `manager_of_this_session` answers the manager's client program only when the session's message bus stands in
///     the runtime folder of this login and the program is on `PATH`.
/// Why:
///     A server started through the manager is looked after apart from the program that happened to start it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { managerOfThisSession } from '@monochromatic-dev/starting-and-watching-programs/server';
/// ```
use monochromatic_server_life::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_through_the_service_manager::manager_of_this_session;
/// How the wait for a started server ended.
/// What:
///     `HowTheWaitEnded` is one of three cases:
/// answered,
/// the server ended,
/// or the time ran out.
/// Why:
///     The words for a server that could not be used depend on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HowTheWaitEnded = 'answered' | 'server-ended' | 'time-ran-out';
/// ```
use monochromatic_server_life::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_that_waits_until_the_server_answers::HowTheWaitEnded;
/// What the start asks the client about its server.
/// What:
///     `ServerTheCallerKnows` is a trait (a list of functions a type promises to have,
/// a TS `interface`) with `answers` and `end_the_server_that_never_answered`.
/// Why:
///     Only the client knows what an answer of its server is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ServerTheCallerKnows } from '@monochromatic-dev/starting-and-watching-programs/server';
/// ```
use monochromatic_server_life::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_that_waits_until_the_server_answers::ServerTheCallerKnows;
/// Start a server and wait until it answers.
/// What:
///     The library's one call:
/// the service manager first when there is one,
/// a plain start otherwise,
/// then the wait.
/// Why:
///     The order and the waits are the same for every background server of this repository.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startAndWaitUntilItAnswers } from '@monochromatic-dev/starting-and-watching-programs/server';
/// ```
use monochromatic_server_life::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_that_waits_until_the_server_answers::start_and_wait_until_it_answers;
/// Replace this process with another program.
/// What:
///     `exec_retrying` of the library puts another program in this process's place,
/// trying again when the system refuses for lack of processes,
/// and returns only the failure.
/// Why:
///     The picker on its own takes over the client's process,
/// streams and environment.
///     The library's form also puts back what this process does on a broken pipe when it fails,
///     so the line that says why can still be written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { execRetrying } from '@monochromatic-dev/starting-and-watching-programs/start-retry';
/// ```
use monochromatic_starting_and_watching_programs::a_start_that_is_tried_again_and_output_that_outlives_the_command::start_retry::exec_retrying;
/// Share one value that can be set and taken through a shared reference.
/// What:
///     `Cell` holds a value that can be put in and taken out even where the holder is lent for reading only.
///     Its sibling `RefCell` lends the inside instead of moving it.
/// Why:
///     The library asks `answers` through a reference it may not change,
/// and the connection made there is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a field that is assigned.
/// ```
use std::cell::Cell;
/// Text of the operating system,
/// owned.
/// What:
///     `OsString` is an argument as the operating system holds it.
/// Why:
///     The picker on its own gets the client's arguments unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::ffi::OsString;
/// The standard library's input and output failures.
/// What:
///     The module `std::io`;
/// `io::Result` is "a value,
/// or why reading or writing failed".
/// Why:
///     Finding the program and making the log folder can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
/// The permission bits of a folder that is being made.
/// What:
///     `DirBuilderExt` adds `mode` to the folder builder on Unix.
/// Why:
///     The log's folder is readable by this user alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `mkdirSync(path, { mode: 0o700 })`.
/// ```
use std::os::unix::fs::DirBuilderExt;
/// Run another program.
/// What:
///     `Command` describes a program and its arguments.
/// Why:
///     The picker on its own is described with one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use std::process::Command;
/// An owned path.
/// What:
///     `PathBuf` is a path this value owns,
/// the sibling of the borrowed `Path`.
/// Why:
///     The program's path and the log's are built here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `string`.
/// ```
use std::path::PathBuf;
/// A length of time.
/// What:
///     `Duration` is a span of time with its unit in the type.
/// Why:
///     The wait for a server is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number of milliseconds.
/// ```
use std::time::Duration;

/// What:
///     How long the client waits for a started server to answer.
///     `Duration::from_secs` is a span of whole seconds.
/// Why:
///     The server listens before it loads anything,
///     so it answers as soon as its program runs:
///     on a rented 4-processor machine that ran nothing else,
///     inside the nested compositor,
///     30 starts answered a connection after 2.9 ms at the median and 5.2 ms at the slowest (2026-12-25).
///     A wait that runs out costs a picker on its own,
///     which opens all the same,
///     so the bound is far above the measurement:
///     a machine under memory pressure reads the program from disk again,
///     which was not measured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_WAIT = 10_000;
/// ```
const SERVER_WAIT: Duration = Duration::from_secs(10);

/// What:
///     How long one connect to the picker server may wait.
/// Why:
///     The server accepts a connection as soon as its program runs,
///     and the measurement beside `SERVER_WAIT` has the slowest answer of thirty starts at 5.2 ms.
///     A server that stopped accepting leaves a full queue where a connect waits for ever,
///     so one second is far above the measurement while leaving the rest of `SERVER_WAIT` to the start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONNECT_WAIT = 1_000;
/// ```
const CONNECT_WAIT: Duration = Duration::from_secs(1);

/// What:
///     The folder,
///     inside this login's runtime folder,
///     that holds the server's log.
///     `&str` is borrowed text.
/// Why:
///     The runtime folder belongs to this user alone and is emptied when the login ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOG_FOLDER_NAME = 'monochromatic-browser-selector';
/// ```
const LOG_FOLDER_NAME: &str = "monochromatic-browser-selector";

/// The name of the server's log in that folder.
const LOG_FILE_NAME: &str = "picker-server.log";

/// What:
///     The path of the server program:
///     the file of that name beside the client's own file.
///     `io::Result<PathBuf>` is "the path,
///     or why there is none".
/// Why:
///     Client and server are installed together,
///     so no search and no setting is needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const serverProgram = () => join(dirname(process.execPath), SERVER_PROGRAM_NAME);
/// ```
fn server_program() -> io::Result<PathBuf> {
    // What:     `std::env::current_exe()?` is the path of this program's file, and `?` returns at once when there is
    //           none. `.with_file_name(...)` replaces the last part of the path. `Ok(...)` is the success case.
    // Why:      After the client's file was replaced by a newer one, the system answers the old path with a note
    //           added to the name; replacing the whole name still gives the folder's server program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(dirname(process.execPath), SERVER_PROGRAM_NAME);
    // ```
    return Ok(std::env::current_exe()?.with_file_name(SERVER_PROGRAM_NAME));
}

/// What:
///     The server's log,
///     in a folder made here for this user alone.
/// Why:
///     The server's standard output and standard error go there,
///     also what it says about each request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function logFile(): string; // makes its folder
/// ```
fn log_file() -> io::Result<PathBuf> {
    // What:     `connection::runtime_folder()?` reads this login's runtime folder, and `.join(...)` appends a name.
    // Why:      See `LOG_FOLDER_NAME`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folder = join(runtimeFolder(), LOG_FOLDER_NAME);
    // ```
    let folder = connection::runtime_folder()?.join(LOG_FOLDER_NAME);
    // What:     `std::fs::DirBuilder::new()` describes a folder to make; `.recursive(true)` accepts one that is there
    //           already, `.mode(0o700)` gives its owner alone the right to use it (`0o` starts an octal number), and
    //           `.create(&folder)?` makes it, lending the path.
    // Why:      A second client finds the folder made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mkdirSync(folder, { recursive: true, mode: 0o700 });
    // ```
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&folder)?;
    return Ok(folder.join(LOG_FILE_NAME));
}

/// What:
///     The server a start made,
///     as the client can ask about it.
///     `struct` declares a record type;
///     `'address` names how long the lent address lives:
///     the record cannot outlive it.
///     `Cell<Option<Connection>>` is a slot for "a connection or nothing".
/// Why:
///     The library asks `answers` until the server is there,
///     and the connection made then carries the request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartedServer = { address: Address; connected?: Connection };
/// ```
struct StartedServer<'address> {
    /// Where the server listens.
    address: &'address connection::Address,
    /// The connection `answers` made,
    /// until it is taken.
    connected: Cell<Option<connection::Connection>>,
}

/// What:
///     `impl ServerTheCallerKnows for StartedServer<'_>` gives the record the two functions the library asks
///     for;
///     `'_` says the lent address's lifetime needs no name here.
/// Why:
///     The library's start needs them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StartedServer implements ServerTheCallerKnows { }
/// ```
impl ServerTheCallerKnows for StartedServer<'_> {
    /// The server answers when a connection to its address succeeds;
    /// that connection is kept.
    fn answers(&self) -> bool {
        // What:     `match` on the `Result`: `Ok(connected)` is a connection, `.set(Some(connected))` puts it in the
        //           slot; `Err(_)` is nobody listening yet.
        // Why:      Asking and keeping in one step means the server cannot leave between them unnoticed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { this.connected = connect(this.address, CONNECT_WAIT); return true; } catch { return false; }
        // ```
        match connection::connect(self.address, CONNECT_WAIT) {
            Ok(connected) => {
                self.connected.set(Some(connected));
                return true;
            }
            Err(_) => return false,
        }
    }

    /// A start through the service manager whose server never answered leaves nothing this client can end:
    /// the number it reports names the manager's program,
    /// not the server.
    /// A server that comes up later finds another one listening and ends by itself.
    fn end_the_server_that_never_answered(&self) {}
}

/// What:
///     The service manager to start the server through,
///     or nothing.
///     `Option<PathBuf>` is "the manager's client program,
///     or nothing".
/// Why:
///     The library's own rule decides whether this login has one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function managerOfThisLogin(): string | undefined;
/// ```
fn manager_of_this_login() -> Option<PathBuf> {
    // What:     `std::env::var_os` reads a variable as "a value or nothing", `.map(PathBuf::from)` turns a value into
    //           a path. `connection::runtime_folder().ok()?` turns a failure into nothing and leaves at once.
    //           `std::env::var` reads a variable as UTF-8 text, and `.ok()` drops the failure. `.as_deref()` lends the
    //           inside of each.
    // Why:      The library compares the folder the environment names, the folder used and the bus's address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return managerOfThisSession(process.env.XDG_RUNTIME_DIR, runtimeFolder(), process.env.DBUS_SESSION_BUS_ADDRESS);
    // ```
    let named = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
    let folder = connection::runtime_folder().ok()?;
    let bus = std::env::var("DBUS_SESSION_BUS_ADDRESS").ok();
    return manager_of_this_session(named.as_deref(), &folder, bus.as_deref());
}

/// What:
///     The words for a failure to find the picker server program.
/// Why:
///     The message names the failure without a closure.
fn error_without_the_picker_server_program(error: io::Error) -> String {
    return format!("the picker server's program could not be found: {error}");
}

/// What:
///     The words for a failure to make the picker server's log folder.
/// Why:
///     The message names the failure without a closure.
fn error_without_the_picker_server_log(error: io::Error) -> String {
    return format!("the folder of the picker server's log could not be made: {error}");
}

/// What:
///     The words for a failure to start the picker server.
/// Why:
///     The message names the failure without a closure.
fn error_starting_the_picker_server(error: io::Error) -> String {
    return format!("the picker server could not be started: {error}");
}

/// What:
///     A connection to this login's server,
///     starting one in the background when none answers.
///     `Result<connection::Connection, String>` is "a connection,
///     or why there is none" in words.
/// Why:
///     Every ask of the conversation begins here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function connectStartingAServerWhenNoneAnswers(address: Address): Connection; // throws the words
/// ```
pub(crate) fn connect_starting_a_server_when_none_answers(
    address: &connection::Address
) -> Result<connection::Connection, String> {
    // What:     `match` with a guard: `Err(error) if ...` takes that branch only for the named kind of failure.
    //           `.to_string()` turns the failure into its words.
    // Why:      A server of another user is refused and never replaced: the address is theirs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return connect(address, CONNECT_WAIT); } catch (error) { if (error.code === 'EACCES') throw error; }
    // ```
    match connection::connect(address, CONNECT_WAIT) {
        Ok(connected) => return Ok(connected),
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
            return Err(error.to_string());
        }
        // A full server is there already, so starting another would only find its address taken.
        Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
            return Err("the picker server is full".to_owned());
        }
        Err(_nobody_listens) => {}
    }
    // What:     `.map_err(|error| ...)` turns a failure into words; `|error|` is an arrow function's parameter, and
    //           `?` returns them at once. `format!` builds a text; the `!` marks a macro, code that writes code.
    // Why:      Without the program or the log nothing can be started.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = serverProgram(); const log = logFile();
    // ```
    let program = server_program().map_err(error_without_the_picker_server_program)?;
    let log = log_file().map_err(error_without_the_picker_server_log)?;
    // What:     A record of the start: `Vec::new()` is no argument, `log.clone()` copies the path, which is used in
    //           words below too.
    // Why:      The server takes its defaults: it ends after three hours without a window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const server = { program, arguments: [], log, manager: managerOfThisLogin() };
    // ```
    let server = BackgroundServer {
        program,
        arguments: Vec::new(),
        log: log.clone(),
        manager: manager_of_this_login(),
    };
    // `Cell::new(None)` is an empty slot.
    let started = StartedServer {
        address,
        connected: Cell::new(None),
    };
    // What:     `&server` and `&started` lend the two records; the answer says how the wait ended.
    // Why:      See the import.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = startAndWaitUntilItAnswers(server, SERVER_WAIT, started);
    // ```
    let ended = start_and_wait_until_it_answers(&server, SERVER_WAIT, &started)
        .map_err(error_starting_the_picker_server)?;
    // What:     `.take()` empties the slot and hands over what was in it; `match` on the pair looks at both.
    // Why:      A kept connection is the success; without one the words say how the wait ended.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (started.connected) return started.connected;
    // ```
    match (started.connected.take(), ended) {
        (Some(connected), _) => return Ok(connected),
        (None, HowTheWaitEnded::TimeRanOut) => {
            // `.as_secs()` is the span in whole seconds; `.display()` writes a path for people.
            return Err(format!(
                "the picker server did not answer within {} seconds (its output is in {})",
                SERVER_WAIT.as_secs(),
                log.display()
            ));
        }
        (None, _) => {
            // What:     One more `connection::connect`: `Ok(connected)` is a connection, the `Err` with a guard a server of
            //           another user, and the last branch every other failure.
            // Why:      The server this call started may have ended because another one holds the address, which by now
            //           listens. A server of another user that took the address meanwhile is the reason to say.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try { return connect(address, CONNECT_WAIT); } catch (error) { if (error.code === 'EACCES') throw error; }
            // ```
            match connection::connect(address, CONNECT_WAIT) {
                Ok(connected) => return Ok(connected),
                Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
                    return Err(error.to_string());
                }
                // A full server is still there and busy, so the picker runs on its own instead.
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    return Err("the picker server is full".to_owned());
                }
                Err(_nobody_listens) => {
                    return Err(format!(
                        "the picker server ended before it answered (its output is in {})",
                        log.display()
                    ));
                }
            }
        }
    }
}

/// What:
///     Puts the server program,
///     as the picker on its own,
///     in this process's place,
///     with the same arguments and environment.
///     It returns only when that failed,
///     with the words why.
/// Why:
///     A link always opens a picker,
///     also where no server can be used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function becomeThePickerOnItsOwn(argumentsGiven: string[]): string; // returns only on failure
/// ```
pub(crate) fn become_the_picker_on_its_own(arguments: &[OsString]) -> String {
    // What:     `match` on the `Result`; a failure to find the program is returned as words at once.
    // Why:      Without the program there is no picker to become.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = serverProgram();
    // ```
    let program = match server_program() {
        Ok(program) => program,
        Err(error) => return format!("the picker's program could not be found: {error}"),
    };
    // What:     `Command::new(&program)` describes the program, lent; `.arg(...)` adds one argument and `.args(...)`
    //           a list of them.
    // Why:      The mode's argument comes first, then the client's own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = [program, PICKER_ON_ITS_OWN_ARGUMENT, ...argumentsGiven];
    // ```
    let mut command = Command::new(&program);
    command.arg(PICKER_ON_ITS_OWN_ARGUMENT).args(arguments);
    // `&mut command` lends the description to be run in this process's place.
    let error = exec_retrying(&mut command);
    return format!("{} could not be run: {error}", program.display());
}
