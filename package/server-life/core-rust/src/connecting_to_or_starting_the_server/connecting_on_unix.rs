//! What:
//!  The Unix work of one call that returns a connection to a running server,
//!  or starts the server and returns a connection when nobody answers:
//!  reaching a server,
//!  reading its build answer,
//!  the starter claim and the start-and-wait.
//! Why:
//!  The starter claim,
//!  the reader thread and the start-and-wait are Unix calls,
//!  and the public call in the file after this one chooses this body on Unix.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export function connectOrStartOnUnix(address, server, build, wait): Connection;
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
/// The starter claim and bounded build answer,
/// from the file before this one.
/// Why:
///     Reaching a server and the call hold or read them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StarterClaim, readAnswer, takeStarterClaim } from './the_starter_claim_and_the_build_answer.js';
/// ```
use super::the_starter_claim_and_the_build_answer::{
    StarterClaim,
    read_answer,
    take_starter_claim,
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
/// A value that can be changed through a shared reference.
/// What:
///     `Cell` is a box whose value can be changed through a shared reference;
///     its sibling `Mutex` locks between threads instead.
/// Why:
///     The start-and-wait calls `answers` through `&self` and the connection it finds is kept in this `Cell`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let connected: Connection | undefined = undefined;
/// ```
#[cfg(unix)]
use std::cell::Cell;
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
    Ready(
        /// The connection of this build to keep.
        Connection,
    ),
    /// A server of another build answered and is giving way.
    AnotherBuild,
    /// A server is there but has no place or no answer yet.
    Busy,
    /// Nothing accepted a connection.
    Nobody,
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
pub(super) fn connect_or_start_on_unix(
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
    let (answered_connection, answer) = match read_answer(connection, left) {
        Ok((answered, Some(fields))) => (answered, fields),
        Ok((_answered, None)) => return Ok(Reached::Nobody),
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
            return Ok(Reached::Ready(answered_connection));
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
