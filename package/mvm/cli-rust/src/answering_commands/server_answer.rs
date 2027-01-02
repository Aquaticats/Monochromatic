//! What:
//!     The server loop of the built `mvm` program:
//!     listens at the account's address,
//!     serves until the server-life library ends it,
//!     and answers each client's command on its own connection.
//! Why:
//!     One server for the account answers many commands at once,
//!     ends after its idle time,
//!     and gives way to a newer build.

/// Import who asked for a command and its parts.
/// What:
///     `WhoAsked` holds one request's facts,
///     `WhoAskedParts` builds one from a client's pieces,
///     and `AskedToEnd` is the request's own ending wish.
///     Their sibling `WhoAsked::of_this_process` is the client process's value.
/// Why:
///     Every request gets a `WhoAsked` built from the client's words,
///     environment,
///     folder and open streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::{
    AskedToEnd,
    WhoAsked,
    WhoAskedParts,
};

/// Import the connection library's listener and connection types and message codecs.
/// What:
///     `Connection` is one client conversation,
///     `listen` binds the account address,
///     `address_of_this_login` names it,
///     and `read_message` and `write_message` carry one bounded field list each.
/// Why:
///     The server takes the listener from the connection library and speaks the same messages as its client.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addressOfThisLogin, listen } from 'connection-between-a-client-and-its-server/connection';
/// import { readMessage, writeMessage } from 'connection-between-a-client-and-its-server/messages';
/// ```
use connection_between_a_client_and_its_server::connection::{
    Connection,
    address_of_this_login,
    listen,
};

/// Import the connection library's bounded message codecs.
/// What:
///     `read_message` reads one bounded field list and `write_message` writes one.
/// Why:
///     The server reads each client's request and writes its status or hand-over answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readMessage, writeMessage } from 'connection-between-a-client-and-its-server/messages';
/// ```
use connection_between_a_client_and_its_server::messages::{
    read_message,
    write_message,
};

/// Import the server-life library's serving call and its settings.
/// What:
///     `serve_until_end` serves the listener until an idle end or another build,
///     `ServerSettings` names the limits,
///     `WorkInFlight` says whether other work runs,
///     and `Build` is the shared build message.
/// Why:
///     The server's start,
///     idle end and giving way belong to the shared library and not this program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { serveUntilEnd, type Build, type ServerSettings, type WorkInFlight } from 'monochromatic-server-life';
/// ```
use monochromatic_server_life::{
    Build,
    RunningServer,
    ServerSettings,
    WorkInFlight,
    serve_until_end,
};

/// Import the terminal width reader and its width type.
/// What:
///     `terminal_size_of` asks one output stream for its columns and rows,
///     and `Width` wraps the column count.
/// Why:
///     A listing pads its name column to the width of the open output the client passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // process.stdout.columns
/// ```
use terminal_size::{
    Width,
    terminal_size_of,
};

/// Import the standard library's input and output failure type.
/// What:
///     `io` is the module whose `Result` carries a failure.
/// Why:
///     Binding the address or serving can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Error.
/// ```
use std::io;

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a path and `PathBuf` owns one.
/// Why:
///     `main` names the executable's path and the request carries the client's working folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the owned operating-system string type of a word or environment value.
/// What:
///     `OsString` owns one word or value as the system gave it.
///     Its sibling `String` holds only UTF-8 text.
/// Why:
///     A client's words and environment values may hold bytes that are not UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string, or Buffer for raw bytes.
/// ```
use std::ffi::OsString;

/// Import the span type of the server's settings.
/// What:
///     `Duration` is a length of time with its unit in the type.
/// Why:
///     The idle time and the bounds are spans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;

/// Import the opening of a file from the received descriptor.
/// What:
///     `File` owns an open file and implements reading and writing.
///     Its sibling `OwnedFd` is the bare descriptor it is built from.
/// Why:
///     The server writes its answer straight into the client's open output and error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FileHandle } from 'node:fs/promises';
/// ```
use std::fs::File;

/// Import the server's shared client codecs and constants.
/// What:
///     `build_of` makes the build message,
///     `decode_request` reads one request,
///     `received_streams` splits the two open files,
///     `server_idle` reads the idle span,
///     and the words and constants are the message fields.
/// Why:
///     Both halves speak one message format and compare one build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ANSWERED_WORD, GO_WORD, HAND_OVER_WORD, READY_WORD, SERVER_IDLE_MS_ENV, buildOf, decodeRequest, receivedStreams, serverIdle } from './server-client-answer.js';
/// ```
use super::server_client_answer::{
    ANSWERED_WORD,
    GO_WORD,
    HAND_OVER_WORD,
    READY_WORD,
    build_of,
    decode_request,
    received_streams,
    server_idle,
};

/// Import the command dispatcher's answer type and local answer call.
/// What:
///     `answer` answers one command line from who asked,
///     and `Answer` is its help,
///     refusal,
///     backend,
///     answered or hand-over case.
/// Why:
///     The server answers through the same code the client would run itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { answer, type Answer } from './command-line-answer.js';
/// ```
use super::command_line_answer::{
    Answer,
    answer,
};

/// The program name that names the account's server address.
/// What:
///     `mvm` is folded with the account's runtime folder into the socket address.
/// Why:
///     The client asks at this same name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_PROGRAM_NAME = 'mvm';
/// ```
const SERVER_PROGRAM_NAME: &str = "mvm";

/// How often the server looks at its idle clock and its work.
/// What:
///     `SERVER_LOOK_EVERY` is the shared library's watchdog pause.
/// Why:
///     The server must not spin while it waits,
///     and the library's README example uses one hundred milliseconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_LOOK_EVERY = 100;
/// ```
const SERVER_LOOK_EVERY: Duration = Duration::from_millis(100);

/// How long a client may take to send its first message.
/// What:
///     `SERVER_HANDSHAKE_LIMIT` bounds the shared handshake read.
/// Why:
///     The library's README example uses ten seconds to keep a silent client bounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_HANDSHAKE_LIMIT = 10_000;
/// ```
const SERVER_HANDSHAKE_LIMIT: Duration = Duration::from_secs(10);

/// How many connections the server handles at once.
/// What:
///     `SERVER_MOST_CONNECTIONS` bounds the shared library's handler threads.
/// Why:
///     The decision recorded thirty-one commands running at once,
///     and this limit leaves room for the next command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_MOST_CONNECTIONS = 32;
/// ```
const SERVER_MOST_CONNECTIONS: usize = 32;

/// What the server counts as work in flight.
/// What:
///     `NoWorkInFlight` says no work runs outside taken connections.
/// Why:
///     This cut runs each command inside its connection's handler,
///     which the serving library already counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const noWorkInFlight = { isRunning: () => false };
/// ```
struct NoWorkInFlight;

/// What:
///     `impl WorkInFlight for NoWorkInFlight` tells the serving library that nothing runs outside connections.
/// Why:
///     This cut's commands run inside the serving library's handler threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NoWorkInFlight implements WorkInFlight { isRunning() { return false; } }
/// ```
impl WorkInFlight for NoWorkInFlight {
    /// Say no work outside taken connections runs.
    fn is_running(&self) -> bool {
        return false;
    }
}

/// Run this process as the account's `mvm` server until it ends.
/// What:
///     `run_server` builds the build message from the running program,
///     binds the account address,
///     and serves every connection through `serve_until_end`.
/// Why:
///     The same program started with the internal server argument answers its clients.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runServer(who, executable): void {
///   const build = buildOf(executable, who);
///   const listener = listen(addressOfThisLogin('mvm'));
///   if (!listener) return;
///   serveUntilEnd(listener, settings, noWorkInFlight, handleConnection);
/// }
/// ```
pub(crate) fn run_server(
    who: &WhoAsked,
    executable: &Path,
) -> io::Result<()> {
    let build: Build = match build_of(executable, who) {
        Some(build) => build,
        None => {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                "the server could not read its own executable to name its build",
            ));
        }
    };
    let address = address_of_this_login(SERVER_PROGRAM_NAME)?;
    let Some(listener) = listen(&address)? else {
        return Ok(());
    };
    let settings = ServerSettings {
        idle: server_idle(who),
        look_every: SERVER_LOOK_EVERY,
        handshake_limit: SERVER_HANDSHAKE_LIMIT,
        most_connections: SERVER_MOST_CONNECTIONS,
        build,
    };
    let _ended = serve_until_end(listener, settings, &NoWorkInFlight, handled_connection)?;
    return Ok(());
}

/// Read the column count out of one terminal size.
/// What:
///     `columns_of_terminal_size` unpacked the width and height `terminal_size_of` answers.
///     Its sibling `terminal_size_of` reads the terminal.
/// Why:
///     A named function takes the place of a closure that would only rename the width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const columnsOfTerminalSize = ([width, height]) => width;
/// ```
fn columns_of_terminal_size(size: (Width, terminal_size::Height)) -> usize {
    let (Width(columns), _height) = size;
    return usize::from(columns);
}

/// Read one client's request and answer it on its own connection.
/// What:
///     `handled_connection` takes the two open files and the request message,
///     rebuilds the client's `WhoAsked`,
///     answers through the command dispatcher,
///     writes the answer's streams to the passed files and returns its status,
///     or answers that the client must answer or hand over itself.
/// Why:
///     The client gets byte-for-byte the same answer it gets without a server,
///     and writes go straight to the files it opened.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handledConnection(connection): void {
///   const [output, error] = receivedStreams(connection.receiveOpenFiles());
///   const [words, environment, folder] = decodeRequest(readMessage(connection));
///   const who = whoAskedFrom({ words, environment, folder, output, error });
///   if (writeMessage(connection, ['ready']).failed) return;
///   const go = readMessageWithin(connection, handshakeLimit);
///   if (go?.[0] !== 'go') return;
///   const result = answer(who);
///   if (result.kind === 'answered') { who.writeOutput(result.stdout); who.writeError(result.stderr); writeMessage(connection, ['status', result.status]); }
///   else writeMessage(connection, ['hand-over']);
/// }
/// ```
fn handled_connection(
    mut connection: Connection,
    _server: &RunningServer,
) {
    let files = match connection.receive_open_files() {
        Ok(files) => files,
        Err(_error) => return,
    };
    let Some((output_fd, error_fd)) = received_streams(files) else {
        return;
    };
    let request_fields = match read_message(&mut connection) {
        Ok(Some(fields)) => fields,
        _ => return,
    };
    let Some((words, environment, working_folder)) = decode_request(request_fields.as_slice())
    else {
        return;
    };
    let home: Option<PathBuf> = match environment.get(&OsString::from("HOME")) {
        Some(value) if !value.is_empty() => Some(PathBuf::from(value)),
        _ => None,
    };
    let output_file = File::from(output_fd);
    let error_file = File::from(error_fd);
    let output_columns: Option<usize> =
        terminal_size_of(&output_file).map(columns_of_terminal_size);
    let who = WhoAsked::from_parts(WhoAskedParts {
        words,
        environment,
        working_folder,
        home,
        output: Box::new(output_file),
        error: Box::new(error_file),
        output_columns,
        ending: AskedToEnd::new(),
    });
    // What: `write_message` writes the `ready` word and reports a failure; a failed write ends the handler.
    // Why:  a client that cannot hear `ready` never sends its word to go, so nothing may run for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (writeMessage(connection, [READY_WORD]).failed) return;
    // ```
    if write_message(&mut connection, &[READY_WORD]).is_err() {
        return;
    }
    // What: `set_read_limit` bounds the socket wait for the client's word to go to the server's handshake limit.
    // Why:  a client that is stopped holds a place of the server for that ordinary wait at most.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (connection.setReadLimit(SERVER_HANDSHAKE_LIMIT).failed) return;
    // ```
    if connection.set_read_limit(SERVER_HANDSHAKE_LIMIT).is_err() {
        return;
    }
    // What: `read_message` reads the client's next bounded message, or nothing when the connection ended.
    // Why:  the command runs only after the client's word to go arrived whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const goFields = readMessage(connection);
    // ```
    let go_fields: Vec<Vec<u8>> = match read_message(&mut connection) {
        Ok(Some(fields)) => fields,
        _ => return,
    };
    // What: the match accepts only the one field `go`; every other message leaves nothing run.
    // Why:  a client that left or sent another word must never have its command answered here.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (goFields.length !== 1 || goFields[0] !== GO_WORD) return;
    // ```
    match go_fields.as_slice() {
        [word] if word.as_slice() == GO_WORD => {}
        _ => return,
    }
    let result: Answer = answer(&who);
    match result {
        Answer::Answered {
            stdout,
            stderr,
            status,
        } => {
            if who.write_output(stdout.as_bytes()).is_err() {
                return;
            }
            if who.write_error(stderr.as_bytes()).is_err() {
                return;
            }
            let status_text: String = status.to_string();
            let _ = write_message(&mut connection, &[ANSWERED_WORD, status_text.as_bytes()]);
        }
        Answer::HandOver
        | Answer::Help {
            ..
        }
        | Answer::Refusal {
            ..
        }
        | Answer::Backend {
            ..
        } => {
            let _ = write_message(&mut connection, &[HAND_OVER_WORD]);
        }
    }
}
