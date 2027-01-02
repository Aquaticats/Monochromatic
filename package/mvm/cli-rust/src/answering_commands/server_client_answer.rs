//! What:
//!     The client's door to the account's `mvm` server:
//!     finds or starts it through the server-life library,
//!     hands over the caller's words,
//!     environment,
//!     working folder and open output and error,
//!     and answers the status the server names.
//! Why:
//!     One command of one provider goes through the server first,
//!     and the door carries every fact a later command needs so the next commands use the same path.
//!     Where no server can run,
//!     the caller answers inside the client.

/// Import who asked for a command.
/// What:
///     `WhoAsked` owns the caller's words,
///     environment,
///     working folder,
///     home,
///     streams and ending wish.
///     Its sibling is `WhoAskedParts`,
/// which the server builds from one request.
/// Why:
///     The client sends the request's facts from who asked instead of this process's own environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the function that ends this program by the signal its caller sent.
/// What:
///     `end_this_process_with_the_signal_that_came` restores the signal's default action and raises it.
///     Its sibling `libc::raise` returns when the signal is caught again.
/// Why:
///     A client whose signal ended its command in the server ends as it does without a server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { endThisProcessWithTheSignalThatCame } from '../ending-this-process/the-signal-that-ended-this-process.ts';
/// ```
use crate::ending_this_process::the_signal_that_ended_this_process::end_this_process_with_the_signal_that_came;

/// Import the connection library's address builder,
/// connection type and runtime folder reader.
/// What:
///     `address_of_this_login` names the account's server,
///     `runtime_folder` names the folder its log stands under,
///     `Connection` is one client conversation,
///     and the library's start call returns one.
/// Why:
///     The client and the server find each other and exchange their messages through the shared libraries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { addressOfThisLogin, runtimeFolder, type Connection } from 'connection-between-a-client-and-its-server/connection';
/// import { readMessage, writeMessage } from 'connection-between-a-client-and-its-server/messages';
/// import { connectOrStart } from 'monochromatic-server-life';
/// ```
use connection_between_a_client_and_its_server::connection::{
    Connection,
    address_of_this_login,
    runtime_folder,
};

/// Import the connection library's bounded message codecs.
/// What:
///     `read_message` reads one bounded field list and `write_message` writes one.
/// Why:
///     The client sends its request and reads the server's status or hand-over answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readMessage, writeMessage } from 'connection-between-a-client-and-its-server/messages';
/// ```
use connection_between_a_client_and_its_server::messages::{
    read_message,
    write_message,
};

/// Import the record that describes the server program a start runs.
/// What:
///     `BackgroundServer` names the program,
///     its arguments,
///     its log file and its service manager when one is known.
///     Its sibling is the library's start call that takes it.
/// Why:
///     `connect_or_start` starts the server from this record when none answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BackgroundServer } from 'monochromatic-server-life';
/// ```
use monochromatic_server_life::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_as_a_process_of_its_own::BackgroundServer;

/// Import the helper that finds this login's service manager client.
/// What:
///     `manager_of_this_session` answers the manager's client only when the session bus stands inside this runtime folder.
///     Its sibling is the plain start that needs no manager.
/// Why:
///     A server started through the manager keeps running apart from the command that started it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { managerOfThisSession } from 'monochromatic-server-life';
/// ```
use monochromatic_server_life::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_through_the_service_manager::manager_of_this_session;

/// Import the server-life build message and connect-or-start call.
/// What:
///     `Build` is the protocol number and identity both halves compare,
///     and `connect_or_start` reaches a running server or starts one.
/// Why:
///     The client asks for its own build and never starts a second server by mistake.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { connectOrStart, type Build } from 'monochromatic-server-life';
/// ```
use monochromatic_server_life::{
    Build,
    connect_or_start,
};

/// Import the map that holds one request's environment.
/// What:
///     `HashMap` maps each variable name to its value.
///     Its sibling `BTreeMap` keeps names sorted.
/// Why:
///     The request carries one environment's variables unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: process.env is a plain object keyed by variable name.
/// ```
use std::collections::HashMap;

/// Import the operating-system string types of words and environment values.
/// What:
///     `OsString` owns one argument as the system gave it,
///     and `OsStr` borrows one.
///     Their sibling `String` holds only UTF-8 text.
/// Why:
///     A word or environment value may hold bytes that are not UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: string, or Buffer for raw bytes.
/// ```
use std::ffi::{
    OsStr,
    OsString,
};

/// Import the view of one operating-system string as its bytes.
/// What:
///     `OsStrExt::as_bytes` lends the bytes of a word or path on Unix.
///     Its sibling `OsStringExt::from_vec` builds one back on Unix.
/// Why:
///     The request message carries words,
/// environment values and the working folder as exact bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Buffer } from 'node:buffer';
/// ```
use std::os::unix::ffi::{
    OsStrExt,
    OsStringExt,
};

/// Import the owned open file descriptor the server receives for each output stream.
/// What:
///     `OwnedFd` is an open file that closes when its value goes out of use.
///     Its sibling `BorrowedFd` only lends a descriptor and closes nothing.
/// Why:
///     The server owns the copies of the client's open output and error it receives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a file descriptor number that `closeSync` closes.
/// ```
use std::os::fd::{
    BorrowedFd,
    OwnedFd,
};

/// Import the borrowed and owned path types.
/// What:
///     `Path` borrows a filesystem path and `PathBuf` owns one.
///     Their sibling `String` cannot hold path separators and non-UTF-8 bytes portably.
/// Why:
///     The caller's working folder travels as a path and the server program is a path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the span type of the server's wait.
/// What:
///     `Duration` is a length of time with its unit in the type.
///     Its sibling `Instant` is a moment on the clock.
/// Why:
///     The client bounds how long a start or an answer may take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;

/// Import the shared flag and atomic ordering for the signal watcher thread.
/// What:
///     `Arc` shares one stop flag with the watcher thread,
///     `AtomicBool` is a flag two threads read and write without a lock,
///     and `Ordering` names the memory order of those accesses.
///     Its sibling `Arc<Mutex<bool>>` guards the flag with a lock.
/// Why:
///     The main thread stops the watcher after the answer arrives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a shared object with a boolean field.
/// ```
use std::sync::{
    Arc,
    atomic::{
        AtomicBool,
        Ordering,
    },
};

/// Environment variable that switches the server on.
/// What:
///     `MVM_SERVER=1` asks the built Rust program to answer `--backend gcloud list` through the account's server.
/// Why:
///     Nothing is switched on for a person who types `mvm` today,
///     and a test of the built program sets this variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_SWITCH_ENV = 'MVM_SERVER';
/// ```
pub(crate) const SERVER_SWITCH_ENV: &str = "MVM_SERVER";

/// Environment variable that shortens the server's idle time for a test.
/// What:
///     `MVM_TEST_SERVER_IDLE_MS` gives the server a test's idle span in milliseconds,
///     like `MVM_TEST_CLOCK_MS` gives the spot listing a test's clock.
/// Why:
///     A test of the idle end cannot wait the plan's three hours.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_IDLE_MS_ENV = 'MVM_TEST_SERVER_IDLE_MS';
/// ```
pub(crate) const SERVER_IDLE_MS_ENV: &str = "MVM_TEST_SERVER_IDLE_MS";

/// Environment variable that shortens the client's wait for the server for a test.
/// What:
///     `MVM_TEST_SERVER_WAIT_MS` gives the client's wait for the server's first answer word in milliseconds.
/// Why:
///     A test of a slow server must use a short bound instead of waiting ten seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_WAIT_MS_ENV = 'MVM_TEST_SERVER_WAIT_MS';
/// ```
pub(crate) const SERVER_WAIT_MS_ENV: &str = "MVM_TEST_SERVER_WAIT_MS";

/// Environment variable that names the build's identity for a test.
/// What:
///     `MVM_TEST_SERVER_BUILD_ID` makes two test calls announce different builds.
/// Why:
///     A test of giving way needs two builds in one built program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_BUILD_ID_ENV = 'MVM_TEST_SERVER_BUILD_ID';
/// ```
pub(crate) const SERVER_BUILD_ID_ENV: &str = "MVM_TEST_SERVER_BUILD_ID";

/// The argument the client puts on the server it starts.
/// What:
///     `--internal-mvm-server` tells the same built program to run the server loop instead of the command line.
/// Why:
///     The server and the client are one program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_ARGUMENT = '--internal-mvm-server';
/// ```
pub(crate) const SERVER_ARGUMENT: &str = "--internal-mvm-server";

/// The program name that names the account's server address.
/// What:
///     `mvm` is folded with the account's runtime folder into the socket address.
/// Why:
///     An older TypeScript `mvm` keeps its own names and addresses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_PROGRAM_NAME = 'mvm';
/// ```
const SERVER_PROGRAM_NAME: &str = "mvm";

/// The first field of the client's request message.
/// What:
///     `command` tells the server this message carries one command line,
/// its environment and its folder.
/// Why:
///     Later requests add their own words after the shared build exchange.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REQUEST_WORD = Buffer.from('command');
/// ```
const REQUEST_WORD: &[u8] = b"command";

/// The first field of the server's answer when the command was answered.
/// What:
///     `status` says the second field is the command's exit status in decimal text.
/// Why:
///     The server writes the command's streams straight to the client's open files and returns only status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ANSWERED_WORD = Buffer.from('status');
/// ```
pub(crate) const ANSWERED_WORD: &[u8] = b"status";

/// The field the server sends before it runs anything.
/// What:
///     `ready` says the server has read the request and will run nothing until the client sends its word to go.
/// Why:
///     A server that runs only after the client's word can never answer a command the client gave up on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const READY_WORD = Buffer.from('ready');
/// ```
pub(crate) const READY_WORD: &[u8] = b"ready";

/// The field the client sends to let the server run the command.
/// What:
///     `go` tells the server the client still stands and will wait for the answer,
///     so the command may run now.
/// Why:
///     Once the write of `go` succeeds the client never answers the command itself,
///     and a write that fails leaves nothing run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GO_WORD = Buffer.from('go');
/// ```
pub(crate) const GO_WORD: &[u8] = b"go";

/// The sentence the client prints when the server ended after it took the command.
/// What:
///     `SERVER_LOST_SENTENCE` names what is not known and how to look with `mvm list`.
/// Why:
///     A person whose command may or may not have run must learn the outcome is unknown and how to see it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_LOST_SENTENCE = 'mvm: the server stopped after it took this command, so whether it finished is not known; run `mvm list` to see the current state.';
/// ```
pub(crate) const SERVER_LOST_SENTENCE: &str = "mvm: the server stopped after it took this command, so whether it finished is not known; run `mvm list` to see the current state.";

/// The first field of the client's message that asks the server to end its command.
/// What:
///     `end` says the second field is the ending signal's number in decimal text.
/// Why:
///     A signal that reaches the client ends only its own command in the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const END_WORD = Buffer.from('end');
/// ```
pub(crate) const END_WORD: &[u8] = b"end";

/// The first field of the server's answer when the caller ended the command.
/// What:
///     `signal` says the second field is the ending signal's name as `signal_name` spells it.
/// Why:
///     The client ends by the same signal a client without a server ends by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SIGNAL_WORD = Buffer.from('signal');
/// ```
pub(crate) const SIGNAL_WORD: &[u8] = b"signal";

/// The only field of the server's answer when the command stays for today's program.
/// What:
///     `hand-over` says the server did not answer and the client answers locally or hands over.
/// Why:
///     The server answers only the cut it owns,
/// and a call that would hand over must still hand over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HAND_OVER_WORD = Buffer.from('hand-over');
/// ```
pub(crate) const HAND_OVER_WORD: &[u8] = b"hand-over";

/// The folder under the runtime folder that holds the server's log.
/// What:
///     The log stands in this account-private folder so two accounts never meet.
/// Why:
///     The starting library needs one file for the server's own output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_LOG_FOLDER_NAME = 'monochromatic-mvm';
/// ```
const SERVER_LOG_FOLDER_NAME: &str = "monochromatic-mvm";

/// The file name of the server's log inside that folder.
/// What:
///     `mvm-server.log` holds whatever the server process writes on its standard error.
/// Why:
///     A start that ends or never answers names this file in its message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_LOG_FILE_NAME = 'mvm-server.log';
/// ```
const SERVER_LOG_FILE_NAME: &str = "mvm-server.log";

/// The server's idle time:
/// three hours without a client or work.
/// What:
///     `SERVER_IDLE` is the idle limit the plan names from the decision's three hours.
/// Why:
///     The decision says the server ends after three hours without work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_IDLE = 3 * 60 * 60 * 1000;
/// ```
const SERVER_IDLE: Duration = Duration::from_secs(3 * 60 * 60);

/// How long the client waits for its started server to answer.
/// What:
///     `SERVER_WAIT` is the bound of the shared start-and-connect call.
/// Why:
///     The picker server's measurement on 2026-12-25 had thirty starts answer within 5.2 ms,
///     and this bound is far above it while still ending a broken start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_WAIT = 10_000;
/// ```
const SERVER_WAIT: Duration = Duration::from_secs(10);

/// The protocol number of the build message.
/// What:
///     `SERVER_PROTOCOL` names the fixed build exchange of the shared server-life library.
/// Why:
///     Both halves compare this number and the build identity before any request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVER_PROTOCOL = 1;
/// ```
const SERVER_PROTOCOL: u32 = 1;

/// What the server's door answered for one command.
/// What:
///     `Answered` carries the status the server named,
///     `NotTaken` says the server did not run the command,
///     and `LostAfterTaking` says the client gave its word to go and then the server ended before answering.
/// Why:
///     Before the client gives its word it may answer locally,
///     and after it does the client must wait or report the lost answer instead of running the command again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServerAnswer = { kind: 'answered'; status: number } | { kind: 'notTaken' } | { kind: 'lostAfterTaking' };
/// ```
pub(crate) enum ServerAnswer {
    /// The server answered the command with this status.
    Answered(
        /// The command's exit status as the server named it.
        i32,
    ),
    /// The server did not run the command.
    NotTaken,
    /// The client gave its word to go and the server ended before answering.
    LostAfterTaking,
}

/// Read one ending signal's number from the name the server sends.
/// What:
///     `signal_number_of` maps `SIGINT`,
/// `SIGTERM` and `SIGHUP` to their numbers.
///     Its sibling `signal_name` maps a number back to its name.
/// Why:
///     The server names the signal in its answer and the client raises it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const signalNumberOf = (name: string) => name === 'SIGINT' ? 2 : name === 'SIGTERM' ? 15 : name === 'SIGHUP' ? 1 : undefined;
/// ```
fn signal_number_of(name: &str) -> Option<i32> {
    return match name {
        // Built in: the interrupt signal.
        "SIGINT" => Some(libc::SIGINT),
        // Built in: the termination signal.
        "SIGTERM" => Some(libc::SIGTERM),
        // Built in: the closed-terminal signal.
        "SIGHUP" => Some(libc::SIGHUP),
        // Any other name is not an ending signal this program sends.
        _ => Option::None,
    };
}

/// End this process by its caller's signal when one was recorded.
/// What:
///     `end_when_asked` raises the recorded signal and never returns when one arrived.
/// Why:
///     A signal that ended the client's command must end the client the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endWhenAsked(who: WhoAsked): void { if (who.endingSignal !== undefined) endThisProcessWithTheSignalThatCame(who); }
/// ```
fn end_when_asked(who: &WhoAsked) {
    if who.ending_signal().is_some() {
        end_this_process_with_the_signal_that_came(who);
    }
}

/// What the client sends to the server:
/// one command line,
/// its environment and its working folder.
/// What:
///     `ClientStreams` lends the client's open output and error and names the built program to start.
/// Why:
///     The server writes straight to the client's open files and starts the same built program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ClientStreams = { output: number; error: number; executable: string };
/// ```
pub(crate) struct ClientStreams<'a> {
    /// The client's open standard output.
    pub(crate) output: BorrowedFd<'a>,
    /// The client's open standard error.
    pub(crate) error: BorrowedFd<'a>,
    /// The client's open standard input,
    /// sent as a third open file only when the command asks for its input.
    pub(crate) input: BorrowedFd<'a>,
    /// The built program the client starts as the server.
    pub(crate) executable: PathBuf,
}

/// Whether the caller's environment switches the server on.
/// What:
///     `asked_for_the_server` reads `MVM_SERVER` from who asked and accepts `1`.
/// Why:
///     Only a call that sets the switch goes through the server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const askedForTheServer = (who) => who.environment.get('MVM_SERVER') === '1';
/// ```
pub(crate) fn asked_for_the_server(who: &WhoAsked) -> bool {
    return who.environment_text(SERVER_SWITCH_ENV) == Some("1");
}

/// Whether one argument of this process names the server mode.
/// What:
///     `is_server_argument` compares one argument with `--internal-mvm-server`.
/// Why:
///     `main` checks it before reading a command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isServerArgument = (argument: string) => argument === SERVER_ARGUMENT;
/// ```
pub(crate) fn is_server_argument(argument: &OsStr) -> bool {
    return argument == OsStr::new(SERVER_ARGUMENT);
}

/// Build the server's identity from the running program.
/// What:
///     `build_of` answers the shared build message,
///     using the test variable when set and otherwise the executable's length and modification time.
/// Why:
///     A replaced build has a new file length or time,
///     so its client makes the old server give way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const buildOf = (executable, who) => ({ protocol: 1, identity: Buffer.from(who.environment.get(SERVER_BUILD_ID_ENV) ?? statSignature(executable)) });
/// ```
pub(crate) fn build_of(
    executable: &Path,
    who: &WhoAsked,
) -> Option<Build> {
    if let Some(identity) = who.environment_text(SERVER_BUILD_ID_ENV)
        && !identity.is_empty()
    {
        return Some(Build {
            protocol: SERVER_PROTOCOL,
            identity: identity.as_bytes().to_vec(),
        });
    }
    let metadata = std::fs::metadata(executable).ok()?;
    let length = metadata.len();
    let modified = metadata.modified().ok()?;
    let nanos: u128 = match modified.duration_since(std::time::UNIX_EPOCH) {
        Ok(span) => span.as_nanos(),
        Err(_) => 0,
    };
    return Some(Build {
        protocol: SERVER_PROTOCOL,
        identity: format!("{length}:{nanos}").into_bytes(),
    });
}

/// The server's idle span,
/// or the test's shortened one.
/// What:
///     `server_idle` reads `MVM_TEST_SERVER_IDLE_MS` from who asked when it holds a positive whole number.
/// Why:
///     The plan's idle time is three hours,
/// and a test sets a short one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const serverIdle = (who) => { const ms = Number(who.environment.get(SERVER_IDLE_MS_ENV)); return Number.isInteger(ms) && ms > 0 ? ms : SERVER_IDLE; };
/// ```
pub(crate) fn server_idle(who: &WhoAsked) -> Duration {
    if let Some(text) = who.environment_text(SERVER_IDLE_MS_ENV)
        && let Ok(milliseconds) = text.trim().parse::<u64>()
        && milliseconds > 0
    {
        return Duration::from_millis(milliseconds);
    }
    return SERVER_IDLE;
}

/// The client's wait for the server's first answer word,
/// or the test's shortened one.
/// What:
///     `server_wait` reads `MVM_TEST_SERVER_WAIT_MS` from who asked when it holds a positive whole number.
/// Why:
///     The bound covers the start and the wait for the server's first word,
/// and a test sets a short one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const serverWait = (who) => { const ms = Number(who.environment.get(SERVER_WAIT_MS_ENV)); return Number.isInteger(ms) && ms > 0 ? ms : SERVER_WAIT; };
/// ```
pub(crate) fn server_wait(who: &WhoAsked) -> Duration {
    if let Some(text) = who.environment_text(SERVER_WAIT_MS_ENV)
        && let Ok(milliseconds) = text.trim().parse::<u64>()
        && milliseconds > 0
    {
        return Duration::from_millis(milliseconds);
    }
    return SERVER_WAIT;
}

/// Put one request's words,
/// environment and working folder into message fields.
/// What:
///     `encode_request` writes the `command` word,
/// counts,
/// each word,
/// each name and value,
/// and the folder.
/// Why:
///     The server rebuilds a `WhoAsked` from these fields without this process's own environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const encodeRequest = (who) => [Buffer.from('command'), count(who.words.length), ...who.words, count(env.size), ...envPairs, cwdPresent, ...cwd];
/// ```
fn encode_request(who: &WhoAsked) -> Vec<Vec<u8>> {
    let mut fields: Vec<Vec<u8>> = Vec::new();
    fields.push(REQUEST_WORD.to_vec());
    fields.push(who.words().len().to_string().into_bytes());
    for word in who.words() {
        fields.push(word.as_bytes().to_vec());
    }
    let environment: &HashMap<OsString, OsString> = who.environment_entries();
    fields.push(environment.len().to_string().into_bytes());
    for (name, value) in environment {
        fields.push(name.as_bytes().to_vec());
        fields.push(value.as_bytes().to_vec());
    }
    match who.working_folder() {
        Some(folder) => {
            fields.push(b"1".to_vec());
            fields.push(folder.as_os_str().as_bytes().to_vec());
        }
        None => {
            fields.push(b"0".to_vec());
        }
    }
    let columns: Vec<u8> = match who.output_terminal_columns() {
        Some(count) => count.to_string().into_bytes(),
        None => Vec::new(),
    };
    fields.push(columns);
    return fields;
}

/// Read one count field,
/// or nothing when it is not a decimal whole number.
/// What:
///     `read_count` parses one text field of a request message.
/// Why:
///     The server reads how many words and environment pairs follow before reading them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readCount = (bytes) => { const n = Number(Buffer.from(bytes).toString()); return Number.isInteger(n) && n >= 0 ? n : undefined; };
/// ```
fn read_count(bytes: &[u8]) -> Option<usize> {
    let text: &str = std::str::from_utf8(bytes).ok()?;
    return text.parse::<usize>().ok();
}

/// Rebuild one request's words,
/// environment and working folder from message fields.
/// What:
///     `decode_request` checks the tag and counts and answers the caller's pieces,
///     or nothing when the message is malformed.
/// Why:
///     The server answers one command with the asker that command's client sent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const decodeRequest = (fields) => { ... };
/// ```
pub(crate) fn decode_request(
    fields: &[Vec<u8>]
) -> Option<(Vec<OsString>, HashMap<OsString, OsString>, Option<PathBuf>, Option<usize>)> {
    let mut index: usize = 0;
    if fields.get(index)?.as_slice() != REQUEST_WORD {
        return None;
    }
    index += 1;
    let word_count: usize = read_count(fields.get(index)?.as_slice())?;
    index += 1;
    let mut words: Vec<OsString> = Vec::new();
    for _ in 0..word_count {
        let bytes: Vec<u8> = fields.get(index)?.clone();
        words.push(OsString::from_vec(bytes));
        index += 1;
    }
    let environment_count: usize = read_count(fields.get(index)?.as_slice())?;
    index += 1;
    let mut environment: HashMap<OsString, OsString> = HashMap::new();
    for _ in 0..environment_count {
        let name: Vec<u8> = fields.get(index)?.clone();
        index += 1;
        let value: Vec<u8> = fields.get(index)?.clone();
        index += 1;
        environment.insert(OsString::from_vec(name), OsString::from_vec(value));
    }
    let folder_marker: &[u8] = fields.get(index)?.as_slice();
    index += 1;
    let working_folder: Option<PathBuf> = if folder_marker == b"1".as_slice() {
        let folder: Vec<u8> = fields.get(index)?.clone();
        index += 1;
        Some(PathBuf::from(OsString::from_vec(folder)))
    } else if folder_marker == b"0".as_slice() {
        None
    } else {
        return None;
    };
    let output_columns: Option<usize> = if index < fields.len() {
        let column_bytes: Vec<u8> = fields.get(index)?.clone();
        index += 1;
        if column_bytes.is_empty() {
            None
        } else {
            let text: &str = std::str::from_utf8(column_bytes.as_slice()).ok()?;
            Some(text.parse::<usize>().ok()?)
        }
    } else {
        None
    };
    if index != fields.len() {
        return None;
    }
    return Some((words, environment, working_folder, output_columns));
}

/// The output and error files the server received from one client.
/// What:
///     `received_streams` takes exactly two open descriptors from the received list.
/// Why:
///     A request that did not pass both streams is not served.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const receivedStreams = (files) => files.length === 2 ? [files[0], files[1]] : undefined;
/// ```
pub(crate) fn received_streams(
    files: Vec<OwnedFd>
) -> Option<(OwnedFd, OwnedFd, Option<OwnedFd>)> {
    let mut remaining = files.into_iter();
    let output: OwnedFd = remaining.next()?;
    let error: OwnedFd = remaining.next()?;
    let input: Option<OwnedFd> = remaining.next();
    if remaining.next().is_some() {
        return None;
    }
    return Some((output, error, input));
}

/// Read the server's first answer word within `wait`.
/// What:
///     `read_first_answer` reads one message on a thread while the caller waits at most `wait`,
///     and answers the connection and the message only when both arrived within the bound.
/// Why:
///     The connection has no call to put a read timeout back to none,
///     so a thread bounded by `recv_timeout` bounds only this first word and lets later reads wait as long as the server lives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readFirstAnswer(connection: Connection, wait: number): [Connection, Uint8Array[]] | undefined {
///   const watcher = connection.tryClone();
///   const [sender, receiver] = channel();
///   const reader = spawnThread(() => { const message = readMessage(connection); sender.send([connection, message]); });
///   const received = receiver.recvTimeout(wait);
///   if (received.kind === 'timeout') { watcher.finish(); reader.join(); return undefined; }
///   reader.join();
///   const [answered, message] = received.value;
///   return message.ok?.length ? [answered, message.value] : undefined;
/// }
/// ```
fn read_first_answer(
    connection: Connection,
    wait: Duration,
) -> Option<(Connection, Vec<Vec<u8>>)> {
    let watcher: Connection = connection.try_clone().ok()?;
    let (sender, receiver) = std::sync::mpsc::channel();
    let reader = std::thread::Builder::new()
        .name("server-ready".to_owned())
        .spawn(move || {
            let mut answer_reader = connection;
            let answer = read_message(&mut answer_reader);
            let _ = sender.send((answer_reader, answer));
        })
        .ok()?;
    match receiver.recv_timeout(wait) {
        Ok((answered_connection, Ok(Some(fields)))) => {
            let _ = reader.join();
            return Some((answered_connection, fields));
        }
        Ok((_answered_connection, _)) => {
            let _ = reader.join();
            return None;
        }
        Err(_) => {
            watcher.finish();
            let _ = reader.join();
            return None;
        }
    }
}

/// Answer one command through the account's server,
/// or ask the caller to answer locally.
/// What:
///     `answer_on_server` finds or starts the server through `connect_or_start`,
///     passes the open output and error and the request fields,
///     waits within the bound for the server's `ready` word,
///     sends the word to go,
///     then waits as long as the server lives for its status,
///     or reports the answer lost when the server ends after the word to go.
/// Why:
///     The client hands over its words,
///     environment,
///     folder and open streams,
///     and falls back to the same code inside itself only where the server runs nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answerOnServer(who, streams): ServerAnswer {
///   const build = buildOf(streams.executable, who);
///   const address = addressOfThisLogin('mvm');
///   const connection = connectOrStart(address, serverOf(streams.executable), build, wait);
///   connection.sendOpenFiles([streams.output, streams.error]);
///   writeMessage(connection, encodeRequest(who));
///   const first = readFirstAnswer(connection, wait);
///   if (first?.[0] !== 'ready') return { kind: 'notTaken' };
///   if (writeMessage(first[1], ['go']) failed) return { kind: 'notTaken' };
///   const answer = readMessage(first[1]);
///   return answer?.[0] === 'status' ? { kind: 'answered', status: Number(answer[1]) } : { kind: 'lostAfterTaking' };
/// }
/// ```
pub(crate) fn answer_on_server(
    who: &WhoAsked,
    streams: ClientStreams<'_>,
    send_input: bool,
) -> ServerAnswer {
    let _ = who.watch_for_ending();
    let Some(build) = build_of(streams.executable.as_path(), who) else {
        return ServerAnswer::NotTaken;
    };
    let Ok(address) = address_of_this_login(SERVER_PROGRAM_NAME) else {
        return ServerAnswer::NotTaken;
    };
    let Ok(runtime) = runtime_folder() else {
        return ServerAnswer::NotTaken;
    };
    let log_folder: PathBuf = runtime.join(SERVER_LOG_FOLDER_NAME);
    if std::fs::create_dir_all(log_folder.as_path()).is_err() {
        return ServerAnswer::NotTaken;
    }
    let named_runtime: Option<PathBuf> = who.environment_text("XDG_RUNTIME_DIR").map(PathBuf::from);
    let bus_address: Option<&str> = who.environment_text("DBUS_SESSION_BUS_ADDRESS");
    let manager: Option<PathBuf> =
        manager_of_this_session(named_runtime.as_deref(), runtime.as_path(), bus_address);
    let server = BackgroundServer {
        program: streams.executable,
        arguments: vec![OsString::from(SERVER_ARGUMENT)],
        log: log_folder.join(SERVER_LOG_FILE_NAME),
        manager,
    };
    let wait: Duration = server_wait(who);
    let Ok(mut connection) = connect_or_start(&address, &server, &build, wait) else {
        return ServerAnswer::NotTaken;
    };
    end_when_asked(who);
    let mut files: Vec<BorrowedFd<'_>> = vec![streams.output, streams.error];
    if send_input {
        files.push(streams.input);
    }
    if connection.send_open_files(files.as_slice()).is_err() {
        return ServerAnswer::NotTaken;
    }
    let request_fields: Vec<Vec<u8>> = encode_request(who);
    let mut borrowed: Vec<&[u8]> = Vec::with_capacity(request_fields.len());
    for field in request_fields.iter() {
        borrowed.push(field.as_slice());
    }
    if write_message(&mut connection, borrowed.as_slice()).is_err() {
        return ServerAnswer::NotTaken;
    }
    let Some((mut answered_connection, first_fields)) = read_first_answer(connection, wait) else {
        return ServerAnswer::NotTaken;
    };
    match first_fields.as_slice() {
        [word] if word.as_slice() == READY_WORD => {}
        _ => return ServerAnswer::NotTaken,
    }
    end_when_asked(who);
    if write_message(&mut answered_connection, &[GO_WORD]).is_err() {
        return ServerAnswer::NotTaken;
    }
    // What: whether the watcher thread should stop looking for this process's ending signal.
    // Why:  the answer arrived, so no further end message may be sent.
    let stop: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    // What: the watcher thread's handle, when its connection could be cloned.
    // Why:  the main thread joins it before returning so no thread outlives the call.
    let mut watcher: Option<std::thread::JoinHandle<()>> = Option::None;
    if let Ok(mut end_connection) = answered_connection.try_clone() {
        let watcher_stop: Arc<AtomicBool> = Arc::clone(&stop);
        let watcher_who: WhoAsked = who.clone();
        watcher = std::thread::Builder::new()
            .name("client-end-watch".to_owned())
            .spawn(move || {
                loop {
                    if watcher_stop.load(Ordering::SeqCst) {
                        return;
                    }
                    if let Some(signal) = watcher_who.ending_signal() {
                        let text: String = signal.to_string();
                        let _ = write_message(&mut end_connection, &[END_WORD, text.as_bytes()]);
                        return;
                    }
                    std::thread::sleep(Duration::from_millis(5));
                }
            })
            .ok();
    }
    let read_answer = read_message(&mut answered_connection);
    stop.store(true, Ordering::SeqCst);
    if let Some(handle) = watcher {
        let _ = handle.join();
    }
    let answer_fields: Vec<Vec<u8>> = match read_answer {
        Ok(Some(loaded)) => loaded,
        _ => {
            end_when_asked(who);
            return ServerAnswer::LostAfterTaking;
        }
    };
    end_when_asked(who);
    return match answer_fields.as_slice() {
        [word, status_bytes] if word.as_slice() == ANSWERED_WORD => {
            let Ok(text) = std::str::from_utf8(status_bytes.as_slice()) else {
                return ServerAnswer::LostAfterTaking;
            };
            match text.parse::<i32>() {
                Ok(status) => ServerAnswer::Answered(status),
                Err(_) => ServerAnswer::LostAfterTaking,
            }
        }
        [word, name_bytes] if word.as_slice() == SIGNAL_WORD => {
            let Ok(name) = std::str::from_utf8(name_bytes.as_slice()) else {
                return ServerAnswer::LostAfterTaking;
            };
            let Some(signal) = signal_number_of(name) else {
                return ServerAnswer::LostAfterTaking;
            };
            who.ask_to_end(signal);
            end_this_process_with_the_signal_that_came(who);
        }
        [word] if word.as_slice() == HAND_OVER_WORD => ServerAnswer::NotTaken,
        _ => ServerAnswer::LostAfterTaking,
    };
}
