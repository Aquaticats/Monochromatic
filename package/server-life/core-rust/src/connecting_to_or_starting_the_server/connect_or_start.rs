//! What:
//!  One call that returns a connection to a running server,
//!  or starts the server and returns a connection when nobody answers.
//! Why:
//!  Every command of a program with a client and a server asks the same question:
//!  is the server of this build there,
//!  and if not,
//!  make exactly one server exist and connect to it.
//!  The call keeps the caller's bound,
//!  takes one starter claim so twenty callers start one server,
//!  and sends the build first so an older server can give way.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export function connectOrStart(address, server, build, wait): Connection;
//! ```

/// What:
///     The build and the two answers a server can give,
///     from the file beside this one.
/// Why:
///     The build is the first message of every connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Build, BUILD_ANSWER_ANOTHER, BUILD_ANSWER_SAME, send_build } from './the_build_the_client_asks_for.js';
/// ```
use super::the_build_the_client_asks_for::{
    BUILD_ANSWER_ANOTHER,
    BUILD_ANSWER_SAME,
    Build,
    send_build,
};
/// The connection library's address,
/// connection and connect call.
/// What:
///     `Address` names a server,
///     `Connection` is one conversation,
///     and `connect` connects within a bound and checks the peer.
/// Why:
///     The call uses the shared connection library for every connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { connect, type Address, type Connection } from 'connection-between-a-client-and-its-server/connection';
/// ```
use connection_between_a_client_and_its_server::connection::{
    Address,
    Connection,
    connect,
};
/// The standard library's input and output.
/// What:
///     `io` is the module whose `Result` carries a read or write failure.
/// Why:
///     Connecting,
/// starting and reading an answer can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
/// A span of time.
/// What:
///     `Duration` is a length of time with its unit in the type (sibling `Instant`,
/// a moment).
/// Why:
///     The caller bounds every wait of this call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a number of milliseconds.
/// ```
use std::time::Duration;

/// What a start is handed and the plain start,
/// from the start folder beside this one.
/// Why:
///     The call starts a server through that folder's one start-and-wait call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BackgroundServer } from '../starting_a_background_server_apart_from_the_command_that_needs_it/server_start_as_a_process_of_its_own.js';
/// ```
use crate::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_as_a_process_of_its_own::BackgroundServer;
/// The bounded start-and-wait and its caller trait,
/// from the start folder beside this one.
/// Why:
///     The call starts through a manager where one answers and plainly otherwise,
///     and waits until its `answers` finds this build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ANSWER_POLL, HowTheWaitEnded, ServerTheCallerKnows, start_and_wait_until_it_answers } from '../starting_a_background_server_apart_from_the_command_that_needs_it/server_start_that_waits_until_the_server_answers.js';
/// ```
#[cfg(unix)]
use crate::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_that_waits_until_the_server_answers::{
    ANSWER_POLL,
    HowTheWaitEnded,
    ServerTheCallerKnows,
    start_and_wait_until_it_answers,
};
/// The manager probe bound and the manager's extra second,
/// from the start folder beside this one.
/// Why:
///     The call keeps the caller's bound also when a manager is named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PROBE_WAIT, SCOPE_START_EXTRA } from '../starting_a_background_server_apart_from_the_command_that_needs_it/server_start_through_the_service_manager.js';
/// ```
#[cfg(unix)]
use crate::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_through_the_service_manager::{
    PROBE_WAIT,
    SCOPE_START_EXTRA,
};
/// The standard library's filesystem options.
/// What:
///     `OpenOptions` opens the starter claim file.
/// Why:
///     The starter claim file is readable and writable by the account alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
#[cfg(unix)]
use std::fs::OpenOptions;
/// Unix's permission mode on newly opened files.
/// What:
///     `OpenOptionsExt` adds `.mode(0o600)` to opening a new file.
/// Why:
///     A claim file is private to the account.
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
/// Owned text and path types.
/// What:
///     `OsString` owns an operating-system string (sibling `String`,
/// UTF-8 only),
///     and `PathBuf` owns a path (sibling `Path`,
/// borrowed).
/// Why:
///     The starter claim's path is the server's log path with a suffix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
#[cfg(unix)]
use std::{
    ffi::OsString,
    path::PathBuf,
};
/// The standard library's thread channel and cell.
/// What:
///     `mpsc` passes the build answer from a reader thread back with a timeout,
///     `RecvTimeoutError` names its two failures,
///     and `Cell` holds the connection a wait's `answers` found.
/// Why:
///     The connection has no call to clear a read limit,
///     so a reader thread bounded by `recv_timeout` reads the build answer instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `MessageChannel` and a boxed variable.
/// ```
#[cfg(unix)]
use std::{
    cell::Cell,
    sync::mpsc::{
        self,
        RecvTimeoutError,
    },
};
/// The clock's moment.
/// What:
///     `Instant` is a moment on a forward-only clock (sibling `SystemTime`).
/// Why:
///     The whole call ends at one moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// performance.now();
/// ```
#[cfg(unix)]
use std::time::Instant;
/// Read one bounded message.
/// What:
///     `read_message` reads the length-prefixed fields of the connection library.
/// Why:
///     The server's answer to the build arrives in that format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readMessage } from 'connection-between-a-client-and-its-server/messages';
/// ```
#[cfg(unix)]
use connection_between_a_client_and_its_server::messages::read_message;

/// What:
///     What one attempt to reach a server found.
///     An enum is exactly one of these cases (TS's union of strings).
/// Why:
///     Each case asks the call for a different next step:
///     return the connection,
///     wait,
///     drop a giving-way connection,
///     or start a server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reached = { kind: 'ready'; connection: Connection } | { kind: 'another' } | { kind: 'busy' } | { kind: 'nobody' };
/// ```
#[cfg(unix)]
enum Reached {
    /// A server of this build answered the build message.
    Ready(Connection),
    /// A server of another build answered and is giving way.
    AnotherBuild,
    /// A server is there but has no place or no answer yet.
    Busy,
    /// Nothing accepted a connection.
    Nobody,
}

/// What:
///     A held kernel lock on the starter claim file beside a server's log.
///     Dropping this value closes the file and releases the lock.
/// Why:
///     One client at a time starts a server for one log;
///     the kernel releases the lock when its holder dies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StarterClaim = { _file: File }; // flock held until close
/// ```
#[cfg(unix)]
struct StarterClaim {
    /// The open claim file whose descriptor holds the kernel's lock.
    _file: std::fs::File,
}

/// What:
///     The caller the start-and-wait asks whether this build's server answers.
/// Why:
///     Its `answers` keeps the connection the server's answer brought,
///     so the wait and the connection are one step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WaitingCaller implements ServerTheCallerKnows {
///   connected: Connection | undefined;
///   answers(): boolean { ... }
///   endTheServerThatNeverAnswered(): void {}
/// }
/// ```
#[cfg(unix)]
struct WaitingCaller<'a> {
    /// Where the server listens.
    address: &'a Address,
    /// The build this connection must have.
    build: &'a Build,
    /// The connection found by the last `answers`,
    /// or nothing.
    connected: Cell<Option<Connection>>,
}

/// The two questions of `ServerTheCallerKnows` for a client that only needs its server to answer.
#[cfg(unix)]
impl ServerTheCallerKnows for WaitingCaller<'_> {
    /// Whether a server of this build answers now;
    /// the connection it brought is kept.
    fn answers(&self) -> bool {
        // What: `match` reads the attempt; `Ok(Reached::Ready(connection))` stores it and says yes.
        // Why:  the start-and-wait stops as soon as the server answers with this build.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { const connection = reachServer(this.address, this.build, ANSWER_POLL); if (connection.kind === 'ready') { this.connected.set(connection.connection); return true; } } catch {}
        // return false;
        // ```
        match reach_server(self.address, self.build, ANSWER_POLL) {
            Ok(Reached::Ready(connection)) => {
                self.connected.set(Some(connection));
                return true;
            }
            _ => return false,
        }
    }

    /// Nothing to end:
    /// a start through a manager reports the manager client's number and never the server's,
    /// so this caller cannot prove which process to end.
    fn end_the_server_that_never_answered(&self) {}
}

/// What:
///     Connects to the server at `address`,
///     or starts `server` when none answers,
///     and returns a connection of `build` within `wait`.
///     On Windows it answers as the connection library does today.
/// Why:
///     Every command of a program with a client and a server asks for one connection here:
///     a running server of this build is reached without starting another,
///     one starter claim prevents twenty callers from making many servers,
///     another build gives way and the call waits for the next,
///     and a start that ends or never answers is reported with its log within the bound.
///
/// # Errors
///
/// A server of another user is refused,
/// a connection failure is returned,
/// the log cannot be used,
/// or the started server ended before answering or did not answer within `wait`
/// (the message names its log).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectOrStart(address: Address, server: BackgroundServer, build: Build, wait: number): Connection;
/// ```
pub fn connect_or_start(
    address: &Address,
    server: &BackgroundServer,
    build: &Build,
    wait: Duration,
) -> io::Result<Connection> {
    #[cfg(windows)]
    {
        return connect(address, wait);
    }
    #[cfg(unix)]
    {
        return connect_or_start_on_unix(address, server, build, wait);
    }
}

/// What:
///     The Unix body of `connect_or_start`.
/// Why:
///     The starter claim,
///     the reader thread and the start-and-wait are Unix calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function connectOrStartOnUnix(address, server, build, wait): Connection { ... }
/// ```
#[cfg(unix)]
fn connect_or_start_on_unix(
    address: &Address,
    server: &BackgroundServer,
    build: &Build,
    wait: Duration,
) -> io::Result<Connection> {
    // What: `Instant::now() + wait` is the moment the whole call ends.
    // Why:  every look and every start shares this one bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const deadline = performance.now() + wait;
    // ```
    let deadline: Instant = Instant::now() + wait;
    // What: `loop` repeats until a `return` leaves it.
    // Why:  a busy server, a giving-way server and another starter's wait all end in another look.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (;;) { ... }
    // ```
    loop {
        // What: `saturating_duration_since` answers what is left of the bound, or zero.
        // Why:  every wait below is bounded by what the caller's bound still has.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const remaining = Math.max(0, deadline - performance.now());
        // ```
        let remaining: Duration = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(did_not_answer(server, wait));
        }
        // What: `match` reads one attempt's outcome.
        // Why:  each outcome has its own next step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const reached = reachServer(address, build, remaining);
        // ```
        match reach_server(address, build, remaining) {
            Ok(Reached::Ready(connection)) => return Ok(connection),
            Ok(Reached::Busy) => {
                std::thread::sleep(ANSWER_POLL.min(remaining));
                continue;
            }
            Ok(Reached::AnotherBuild) => {
                std::thread::sleep(ANSWER_POLL.min(remaining));
                continue;
            }
            Ok(Reached::Nobody) => {
                // What: `let Some(claim) = ... else { ... }` tries the starter claim; another starter holds it and this waits.
                // Why:  only the client holding the claim starts the server.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const claim = takeStarterClaim(server); if (!claim) { sleep(ANSWER_POLL); continue; }
                // ```
                let Some(claim) = take_starter_claim(server)? else {
                    std::thread::sleep(ANSWER_POLL.min(remaining));
                    continue;
                };
                // What: the bound is read again after the claim.
                // Why:  opening the claim may have spent time.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const left = Math.max(0, deadline - performance.now()); if (left === 0) throw didNotAnswer(server, wait);
                // ```
                let left: Duration = deadline.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    return Err(did_not_answer(server, wait));
                }
                // What: one more look under the claim before starting.
                // Why:  another client may have started the server between the first look and the claim.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const again = reachServer(address, build, Math.min(left, ANSWER_POLL));
                // ```
                match reach_server(address, build, left.min(ANSWER_POLL)) {
                    Ok(Reached::Ready(connection)) => return Ok(connection),
                    Ok(Reached::Nobody) => {}
                    Ok(_) => {
                        drop(claim);
                        std::thread::sleep(ANSWER_POLL.min(left));
                        continue;
                    }
                    Err(error) => return Err(error),
                }
                // What: the bound is read once more before starting.
                // Why:  the second look spent some of it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const startLeft = Math.max(0, deadline - performance.now()); if (startLeft === 0) throw didNotAnswer(server, wait);
                // ```
                let start_left: Duration = deadline.saturating_duration_since(Instant::now());
                if start_left.is_zero() {
                    return Err(did_not_answer(server, wait));
                }
                // What: the start-and-wait runs with the claim held; `drop(claim)` releases it afterwards.
                // Why:  the claim covers the start and the wait for the started server to answer.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // try { return startAndConnect(address, server, build, startLeft, wait); } finally { drop(claim); }
                // ```
                let started: io::Result<Connection> =
                    start_and_connect(address, server, build, start_left, wait);
                drop(claim);
                return started;
            }
            Err(error) => return Err(error),
        }
    }
}

/// What:
///     The failure of a call that spent the caller's bound without a connection,
///     naming the server's log.
/// Why:
///     The caller learns what happened and where the server's output lies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const didNotAnswer = (server, wait) => new Error(`the server did not answer within ${wait} ms (its output is in ${server.log})`);
/// ```
#[cfg(unix)]
fn did_not_answer(
    server: &BackgroundServer,
    wait: Duration,
) -> io::Error {
    // `io::Error::new` keeps the `TimedOut` kind and builds words naming the bound and the log.
    return io::Error::new(
        io::ErrorKind::TimedOut,
        format!(
            "the server did not answer within {} ms (its output is in {})",
            wait.as_millis(),
            server.log.display()
        ),
    );
}

/// What:
///     The failure of a started program that ended before it answered,
///     naming the server's log.
/// Why:
///     The caller learns that the program ended and where its output lies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const endedBeforeAnswering = (server) => new Error(`the server ended before it answered (its output is in ${server.log})`);
/// ```
#[cfg(unix)]
fn ended_before_answering(server: &BackgroundServer) -> io::Error {
    // `io::Error::other` builds a failure with words naming the log.
    return io::Error::other(format!(
        "the server ended before it answered (its output is in {})",
        server.log.display()
    ));
}

/// What:
///     One look for a server of `build` at `address`,
///     bounded by `within`.
///     A server of another user is an error,
///     a full or silent server is `Busy`,
///     another build is `AnotherBuild`,
///     and nothing listening is `Nobody`.
/// Why:
///     The call separates a connection to keep from one to wait for and one to replace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reachServer(address: Address, build: Build, within: number): Reached;
/// ```
#[cfg(unix)]
fn reach_server(
    address: &Address,
    build: &Build,
    within: Duration,
) -> io::Result<Reached> {
    // What: `Instant::now()` marks the start so connect and the build answer share `within`.
    // Why:  the caller's bound covers the whole attempt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const began = performance.now();
    // ```
    let began: Instant = Instant::now();
    // What: `connect(address, within)` connects and waits for the connection library's served answer.
    // Why:  a server of another user is refused and its failure is returned;
    //       full, ending, refused and timed-out servers are cases this call waits out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let connection;
    // try { connection = connect(address, within); } catch (error) { if (error.code === 'EACCES') throw error; if (error.code === 'EAGAIN') return { kind: 'busy' }; if (error.code === 'ECONNREFUSED' || error.code === 'ETIMEDOUT') return { kind: 'nobody' }; throw error; }
    // ```
    let mut connection: Connection = match connect(address, within) {
        Ok(connection) => connection,
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => return Err(error),
        Err(error) if error.kind() == io::ErrorKind::WouldBlock => return Ok(Reached::Busy),
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::ConnectionRefused
                    | io::ErrorKind::TimedOut
                    | io::ErrorKind::NotFound
            ) =>
        {
            return Ok(Reached::Nobody);
        }
        Err(error) => return Err(error),
    };
    // What: `.saturating_sub` answers what is left of the bound after the connect.
    // Why:  the build answer shares the same bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const left = Math.max(0, within - (performance.now() - began));
    // ```
    let left: Duration = within.saturating_sub(began.elapsed());
    if left.is_zero() {
        return Ok(Reached::Busy);
    }
    // What: `send_build(&mut connection, build)` sends the build as the first message; a closed socket is nobody.
    // Why:  the server learns the client's build before any other message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { sendBuild(connection, build); } catch (error) { if (error.code === 'EPIPE' || error.code === 'ECONNRESET') return { kind: 'nobody' }; throw error; }
    // ```
    if let Err(error) = send_build(&mut connection, build) {
        if matches!(
            error.kind(),
            io::ErrorKind::BrokenPipe
                | io::ErrorKind::ConnectionReset
                | io::ErrorKind::UnexpectedEof
        ) {
            return Ok(Reached::Nobody);
        }
        return Err(error);
    }
    // What: `read_answer(connection, left)` waits for the server's one-message answer within what is left.
    // Why:  the connection returns only after the server has the same build;
    //       a closed or silent server is tried again later.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const answer = readAnswer(connection, left);
    // ```
    let (connection, answer) = match read_answer(connection, left) {
        Ok((connection, Some(fields))) => (connection, fields),
        Ok((_connection, None)) => return Ok(Reached::Nobody),
        Err(error) if error.kind() == io::ErrorKind::TimedOut => return Ok(Reached::Busy),
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::BrokenPipe
                    | io::ErrorKind::ConnectionReset
                    | io::ErrorKind::UnexpectedEof
            ) =>
        {
            return Ok(Reached::Nobody);
        }
        Err(error) => return Err(error),
    };
    // What: `match answer.as_slice()` compares the one field with the two known answers.
    // Why:  same build is a connection to keep, another build is one to replace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const word = answer[0];
    // if (word.equals(BUILD_ANSWER_SAME)) return { kind: 'ready', connection };
    // if (word.equals(BUILD_ANSWER_ANOTHER)) return { kind: 'another' };
    // throw new Error('the server\'s answer to the build was not understood');
    // ```
    match answer.as_slice() {
        [said] if said.as_slice() == BUILD_ANSWER_SAME => {
            return Ok(Reached::Ready(connection));
        }
        [said] if said.as_slice() == BUILD_ANSWER_ANOTHER => {
            return Ok(Reached::AnotherBuild);
        }
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "the server's answer to the build was not understood",
            ));
        }
    }
}

/// What:
///     Reads the server's one-message answer on a thread,
///     waiting no longer than `within` for it,
///     and returns the connection and the message.
/// Why:
///     A connection has no call to clear a read limit,
///     so the thread keeps the connection free of a timeout while the caller's `recv_timeout` bounds the wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAnswer(connection: Connection, within: number): [Connection, Uint8Array[][] | undefined];
/// ```
#[cfg(unix)]
fn read_answer(
    connection: Connection,
    within: Duration,
) -> io::Result<(Connection, Option<Vec<Vec<u8>>>)> {
    // What: `try_clone()` is a second handle on the same socket, used to finish it if the wait times out.
    // Why:  finishing the socket wakes the reader thread so it ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const watcher = connection.tryClone();
    // ```
    let watcher: Connection = connection.try_clone()?;
    // What: `mpsc::channel()` makes the channel the reader thread sends its answer and connection through.
    // Why:  `recv_timeout` bounds the wait for that message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [sender, receiver] = messageChannel();
    // ```
    let (sender, receiver) = mpsc::channel();
    // What: `std::thread::Builder::new().name(...).spawn(...)` makes a named thread for the read.
    // Why:  the read blocks until the answer arrives, and the caller's bound is on `recv_timeout`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const reader = spawnThread(() => { const answer = readMessage(connection); sender.send([connection, answer]); });
    // ```
    let reader = std::thread::Builder::new()
        .name("build-answer".to_owned())
        .spawn(move || {
            // What: `let mut connection = connection` and `read_message(&mut connection)` read one bounded message.
            // Why:  the thread reads the answer and keeps the connection to send back.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const answer = readMessage(connection);
            // ```
            let mut connection = connection;
            let answer = read_message(&mut connection);
            let _ = sender.send((connection, answer));
        })?;
    // What: `receiver.recv_timeout(within)` waits for the thread's message within the bound.
    // Why:  a server that never answers must not hold the caller longer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const received = receiver.recvTimeout(within);
    // ```
    match receiver.recv_timeout(within) {
        Ok((connection, answer)) => {
            let _ = reader.join();
            return Ok((connection, answer?));
        }
        Err(RecvTimeoutError::Timeout) => {
            watcher.finish();
            let _ = reader.join();
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "the server did not answer the build within the bound",
            ));
        }
        Err(RecvTimeoutError::Disconnected) => {
            watcher.finish();
            let _ = reader.join();
            return Err(io::Error::other(
                "the reader of the build answer ended without one",
            ));
        }
    }
}

/// What:
///     Takes the kernel's non-blocking lock on the starter claim file beside `server.log`,
///     or answers nothing when another client holds it.
/// Why:
///     One client starts one server;
///     a client whose holder dies takes the claim over because the kernel releases the lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeStarterClaim(server: BackgroundServer): StarterClaim | undefined {
///   const file = openSync(`${server.log}.starting`, 'a+', 0o600);
///   return tryFlock(file) ? { _file: file } : undefined;
/// }
/// ```
#[cfg(unix)]
fn take_starter_claim(server: &BackgroundServer) -> io::Result<Option<StarterClaim>> {
    // What: `OsString` copies the log's path so `.starting` can be appended to it.
    // Why:  the claim sits beside the log of the same server and needs no address name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = server.log + '.starting';
    // ```
    let mut claim_path: OsString = server.log.as_os_str().to_os_string();
    claim_path.push(".starting");
    let path: PathBuf = PathBuf::from(claim_path);
    // What: `OpenOptions` opens or makes the claim file, readable and writable by the account alone.
    // Why:  `.truncate(false)` keeps an old taker's empty file as it was.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = openSync(path, 'a+', 0o600);
    // ```
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(path.as_path())?;
    // What: `file.try_lock()` asks for the kernel's exclusive lock without waiting.
    // Why:  a held lock is another starter, and `WouldBlock` means this client waits for its server.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { file.tryLock(); return { _file: file }; } catch (error) { if (error.code === 'EAGAIN') return undefined; throw error; }
    // ```
    match file.try_lock() {
        Ok(()) => {
            return Ok(Some(StarterClaim {
                _file: file,
            }));
        }
        Err(std::fs::TryLockError::WouldBlock) => return Ok(None),
        Err(std::fs::TryLockError::Error(error)) => return Err(error),
    }
}

/// What:
///     Starts `server` and waits until a connection of `build` answers,
///     within `remaining`,
///     and answers that connection.
/// Why:
///     The start folder's one start-and-wait can answer a manager's or a plain start,
///     and its caller trait keeps the connection of the one answer that is this build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startAndConnect(address, server, build, remaining, wait): Connection;
/// ```
#[cfg(unix)]
fn start_and_connect(
    address: &Address,
    server: &BackgroundServer,
    build: &Build,
    remaining: Duration,
    wait: Duration,
) -> io::Result<Connection> {
    // What: a copy of the server with its manager kept only while the bound can pay for its probe and extra second.
    // Why:  a manager's probe and extra wait never make the call wait longer than the caller's bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let bounded = { ...server }; let startWait = remaining;
    // if (bounded.manager) { if (remaining > PROBE_WAIT + SCOPE_START_EXTRA) startWait = remaining - PROBE_WAIT - SCOPE_START_EXTRA; else { bounded.manager = undefined; } }
    // ```
    let mut bounded: BackgroundServer = server.clone();
    let mut start_wait: Duration = remaining;
    if bounded.manager.is_some() {
        if remaining > PROBE_WAIT + SCOPE_START_EXTRA {
            start_wait = remaining - PROBE_WAIT - SCOPE_START_EXTRA;
        } else {
            bounded.manager = None;
        }
    }
    // What: the caller stores the connection its `answers` makes.
    // Why:  the connection and the answer are one step and cannot be lost between them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const caller = { address, build, connected: undefined };
    // ```
    let caller: WaitingCaller<'_> = WaitingCaller {
        address,
        build,
        connected: Cell::new(None),
    };
    // What: `start_and_wait_until_it_answers` asks the manager then starts plainly and waits.
    // Why:  the order and its bounds are the start folder's, and `?` returns its system failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = startAndWaitUntilItAnswers(bounded, startWait, caller);
    // ```
    let ended: HowTheWaitEnded = start_and_wait_until_it_answers(&bounded, start_wait, &caller)?;
    // What: `.take()` empties the slot; `if let Some` returns the connection when one came.
    // Why:  answered with a connection is the success of this call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (caller.connected) return caller.connected;
    // ```
    if let Some(connection) = caller.connected.take() {
        return Ok(connection);
    }
    // What: `match ended` turns the two failures without a connection into errors naming the log.
    // Why:  the caller hears what happened and where the started program's output lies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (ended) { case 'server-ended': throw endedBeforeAnswering(server); case 'time-ran-out': throw didNotAnswer(server, wait); default: throw new Error('the server answered without a connection'); }
    // ```
    return match ended {
        HowTheWaitEnded::ServerEnded => Err(ended_before_answering(server)),
        HowTheWaitEnded::TimeRanOut => Err(did_not_answer(server, wait)),
        HowTheWaitEnded::Answered => Err(io::Error::other(format!(
            "the server answered without a connection (its output is in {})",
            server.log.display()
        ))),
    };
}

/// Controls of the call stay out of the release executable.
#[cfg(all(test, unix))]
#[path = "connect_or_start_tests.rs"]
mod tests;
