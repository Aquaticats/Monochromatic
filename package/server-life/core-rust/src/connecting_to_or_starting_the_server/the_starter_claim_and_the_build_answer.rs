//! What:
//!  The starter claim a client takes beside a server's log,
//!  and the bounded read of the server's answer to the build.
//! Why:
//!  One starter claim prevents twenty callers from starting many servers,
//!  and the build answer must arrive within the caller's bound without leaving a read limit on the connection.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export type StarterClaim; export function takeStarterClaim; export function readAnswer;
//! ```

/// The standard library's input and output.
/// What:
///     `io` is the module whose `Result` carries a read or write failure.
/// Why:
///     Opening the claim and reading the answer can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `Error`.
/// ```
use std::io;
/// One end of a conversation.
/// What:
///     `Connection` is the client's connection to its server.
/// Why:
///     The answer reader returns the same connection after reading the build answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Connection } from 'connection-between-a-client-and-its-server/connection';
/// ```
use connection_between_a_client_and_its_server::connection::Connection;
/// The build answer and its bounded reader.
/// What:
///     `BuildAnswer` is the server's same or giving-way word,
///     and `receive_answer` reads it as one bounded message.
/// Why:
///     The client reads the one answer a server of any build sends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { receiveAnswer, type BuildAnswer } from '../the_build_a_client_and_a_server_compare/the_build_and_its_messages.js';
/// ```
use crate::the_build_a_client_and_a_server_compare::the_build_and_its_messages::{
    BuildAnswer,
    receive_answer,
};
/// What a start is handed,
/// from the start folder beside this one.
/// Why:
///     The starter claim file sits beside the server's log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BackgroundServer } from '../starting_a_background_server_apart_from_the_command_that_needs_it/server_start_as_a_process_of_its_own.js';
/// ```
use crate::starting_a_background_server_apart_from_the_command_that_needs_it::server_start_as_a_process_of_its_own::BackgroundServer;
/// The standard library's filesystem options.
/// What:
///     `OpenOptions` opens or makes the starter claim file.
/// Why:
///     The claim is readable and writable by the account alone.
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
///     The claim path is the log path with a suffix.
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
/// The standard library's thread channel.
/// What:
///     `mpsc` passes the build answer from a reader thread back with a timeout,
///     and `RecvTimeoutError` names its two failures.
/// Why:
///     The connection has no call to clear a read limit,
///     so a thread bounded by `recv_timeout` reads the answer instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `MessageChannel`.
/// ```
#[cfg(unix)]
use std::sync::mpsc::{
    self,
    RecvTimeoutError,
};
/// A span of time.
/// What:
///     `Duration` is a length of time with its unit in the type (sibling `Instant`,
/// a moment).
/// Why:
///     The answer read is bounded by the caller's time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;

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
pub(super) struct StarterClaim {
    /// The open claim file whose descriptor holds the kernel's lock.
    _file: std::fs::File,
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
/// function readAnswer(connection: Connection, within: number): [Connection, BuildAnswer | undefined];
/// ```
#[cfg(unix)]
pub(super) fn read_answer(
    connection: Connection,
    within: Duration,
) -> io::Result<(Connection, Option<BuildAnswer>)> {
    // What: `another_handle()` shares this connection's one open file, used to finish it if the wait times out.
    // Why:  finishing the socket wakes the reader thread so it ends without taking a second open file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const watcher = connection.anotherHandle();
    // ```
    let watcher: Connection = connection.another_handle()?;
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
            let mut answer_reader = connection;
            let answer = receive_answer(&mut answer_reader);
            let _ = sender.send((answer_reader, answer));
        })?;
    // What: `receiver.recv_timeout(within)` waits for the thread's message within the bound.
    // Why:  a server that never answers must not hold the caller longer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const received = receiver.recvTimeout(within);
    // ```
    match receiver.recv_timeout(within) {
        Ok((answered_connection, answer)) => {
            let _ = reader.join();
            return Ok((answered_connection, answer?));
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
pub(super) fn take_starter_claim(server: &BackgroundServer) -> io::Result<Option<StarterClaim>> {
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
