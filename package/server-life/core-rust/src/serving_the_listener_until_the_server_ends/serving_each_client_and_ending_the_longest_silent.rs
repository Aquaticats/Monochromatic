//! What:
//!  Serves each accepted client of one server,
//!  reads its first message,
//!  answers it,
//!  and ends the longest silent client when a lost reserve is won back.
//! Why:
//!  The listener knows no protocol and ends its longest silent client only through this server's handshakes.

/// The server's settings,
/// state,
/// end and handle.
/// What:
///     `super::the_settings_the_running_server_and_the_end` is the sibling file that holds them.
/// Why:
///     This file reads the server's state and raises its change number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RunningServer, ServerEnd, Shared, raiseChange, wakeHandshakes } from './the_settings_the_running_server_and_the_end.js';
/// ```
use super::the_settings_the_running_server_and_the_end::{
    RunningServer,
    ServerEnd,
    Shared,
    raise_change,
    wake_handshakes,
};
/// The build answer and the two codecs of the first message and its answer.
/// What:
///     `BuildAnswer` is the server's same or giving-way word,
///     `receive_first_message` reads the client's build and `send_answer` writes the answer.
/// Why:
///     Both halves send and read the build through the shared build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BuildAnswer, FirstMessage, receiveFirstMessage, sendAnswer } from '../the_build_a_client_and_a_server_compare/the_build_and_its_messages.js';
/// ```
use crate::the_build_a_client_and_a_server_compare::the_build_and_its_messages::{
    BuildAnswer,
    FirstMessage,
    receive_first_message,
    send_answer,
};
/// The two ends of the connection library.
/// What:
///     `Connection` is one accepted connection,
///     and `ConnectionHandler` is the shape the listener asks to end its longest silent client.
/// Why:
///     This file answers the connection library's handler and runs one client's first exchange.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Connection, ConnectionHandler } from 'connection-between-a-client-and-its-server/connection';
/// ```
use connection_between_a_client_and_its_server::connection::{
    Connection,
    ConnectionHandler,
};
/// A value several threads share.
/// What:
///     `Arc` counts the owners of one value and frees it after the last goes.
/// Why:
///     One connection's handler and the server's state both hold the shared records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: objects are shared by reference.
/// ```
use std::sync::Arc;
/// One moment on the monotonic clock.
/// What:
///     `Instant` is the moment a client last came or work last ran.
/// Why:
///     A taken client records the moment it came as the server's last activity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// performance.now();
/// ```
use std::time::Instant;

/// What:
///     The server's handler of clients that also ends its longest silent client.
/// Why:
///     The listener ends the client that has said nothing longest to free a full table's place for its reserve.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ServesClients implements ConnectionHandler { handle(connection) {...} endLongestSilent() {...} }
/// ```
pub(super) struct ServesClients<H>
where
    H: Fn(Connection, &RunningServer) + Send + Sync + 'static,
{
    /// The server's shared records,
    /// whose handshakes are the silent clients.
    shared: Arc<Shared>,
    /// The handle every connection receives.
    server: RunningServer,
    /// The caller's handler for a taken connection.
    handle: H,
}

/// What:
///     Runs the server's one-client handler and ends its longest silent client when asked.
/// Why:
///     The connection library knows no protocol,
///     so the server names which waiting client to end.
impl<H> ConnectionHandler for ServesClients<H>
where
    H: Fn(Connection, &RunningServer) + Send + Sync + 'static,
{
    /// Runs the one-client handler on this thread.
    fn handle(
        &self,
        connection: Connection,
    ) {
        handle_one_client(
            connection,
            Arc::clone(&self.shared),
            &self.server,
            &self.handle,
        );
    }

    /// Ends the silent client that has waited longest and answers whether one was ended.
    fn end_longest_silent(&self) -> bool {
        // What: The wake handle is taken under the lock and finished outside it.
        // Why:  the handler's read returns when the socket shuts down, freeing its one open file.
        let wake: Option<Connection> = {
            let state = self.shared.state.lock().expect("the server state lock");
            match state.handshakes.iter().min_by_key(handshake_number) {
                Some((_number, connection)) => connection.another_handle().ok(),
                None => None,
            }
        };
        let Some(wake) = wake else {
            return false;
        };
        wake.finish();
        return true;
    }
}

/// What:
///     The number that orders one silent client among the others.
/// Why:
///     The smallest number is the client that has waited longest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const handshakeNumber = (waiting: [number, Connection]): number => waiting[0];
/// ```
fn handshake_number(waiting: &&(usize, Connection)) -> usize {
    return waiting.0;
}

/// What:
///     The lowered count of one connection the handler took:
///     dropping it lowers `taken` on the way out,
///     also when the handler panics.
/// Why:
///     A handler that panics must not leave the server waiting for a connection forever.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class TakenConnection { constructor(private shared: Shared) {} drop() { shared.count--; } }
/// ```
struct ATakenConnection {
    /// The records whose taken count this connection still holds.
    shared: Arc<Shared>,
}

/// What:
///     Lowers the taken count when a handled connection goes away.
/// Why:
///     Every path out of handling,
///     including a panic,
///     must give the count back.
impl Drop for ATakenConnection {
    /// What:
    ///     Lowers the number of taken connections by one under the short state lock.
    /// Why:
    ///     The end waits until this is nought,
    ///     so it must happen for every handled connection.
    fn drop(&mut self) {
        let mut state = self.shared.state.lock().expect("the server state lock");
        state.taken -= 1;
        raise_change(&self.shared.changed, &mut state);
    }
}

/// What:
///     Drops one connection's entry from the handshakes still reading their first message.
/// Why:
///     A later end must not cut a connection whose first read already ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// lock(() => { state.handshakes = state.handshakes.filter(([id]) => id !== handshakeId); });
/// ```
fn forget_the_waiting_handshake(
    shared: &Arc<Shared>,
    handshake_id: usize,
) {
    // The lock holds the list only while the found entry is taken out.
    let mut state = shared.state.lock().expect("the server state lock");
    let mut at: usize = 0;
    while at < state.handshakes.len() {
        if state.handshakes[at].0 == handshake_id {
            let _removed = state.handshakes.swap_remove(at);
            break;
        }
        at += 1;
    }
}

/// What:
///     What a connection's handler does after the server answers it,
///     besides writing that answer.
/// Why:
///     A taken client runs the caller's handler,
///     a refused client is closed,
///     and an ending client needs the listener closed and silent handshakes woken.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AfterAnswer = 'take' | 'close' | 'end';
/// ```
#[derive(Clone, Copy)]
enum AfterAnswer {
    /// The connection was given a place and runs the caller's handler.
    Take,
    /// The connection is closed after its answer.
    Close,
    /// The server begins its end after the answer.
    End,
}

/// What:
///     Reads one client's first message within `handshake_limit`,
///     answers it,
///     and either calls the caller's handler on this thread or closes it.
/// Why:
///     One client's build decides whether the server takes it,
///     gives way,
///     or is already ending and tells it to go elsewhere,
///     and the connection library runs this on a thread of its own for each connection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// connection.setReadLimit(handshakeLimit);
/// const build = receiveBuild(connection);
/// if (build !== ours) { ending = 'gave-way'; sendAnswer('give-way'); wakeHandshakes(); stop(); return; }
/// taken++; sendAnswer('same'); handle(connection, server);
/// ```
fn handle_one_client<H>(
    mut connection: Connection,
    shared: Arc<Shared>,
    server: &RunningServer,
    handle: &H,
) where
    H: Fn(Connection, &RunningServer),
{
    if connection.set_read_limit(shared.handshake_limit).is_err() {
        connection.finish();
        return;
    }
    // What: `another_handle` keeps a second handle to this same connection, sharing its one open file,
    // so an end can wake its blocked read.
    // Why:  the connection library joins this thread when it stops, and a silent client needs no second file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wakeHandle = connection.anotherHandle();
    // ```
    let wake_handle = match connection.another_handle() {
        Ok(clone) => clone,
        Err(_) => {
            connection.finish();
            return;
        }
    };
    // What: the lock stores the wake handle under the next number and says whether an end was already decided.
    // Why:  a connection whose end was decided before it registered must be woken at once rather than wait its limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [handshakeId, alreadyEnding] = lock(() => { const id = state.nextHandshake++; state.handshakes.push([id, wakeHandle]); return [id, state.closing || state.ending !== undefined]; });
    // ```
    let (handshake_id, already_ending) = {
        let mut state = shared.state.lock().expect("the server state lock");
        let ending = state.closing || state.ending.is_some();
        // What: the lock refuses a reader beyond the bound with `full` before any read can wait.
        // Why:  a flood of silent clients must not take every handler thread from the places and builds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!ending && state.handshakes.length >= shared.most_readers) { sendAnswer(connection, 'full'); connection.finish(); return; }
        // ```
        if !ending && state.handshakes.len() >= shared.most_readers {
            drop(state);
            let _sent = send_answer(&mut connection, BuildAnswer::Full);
            connection.finish();
            return;
        }
        let number = state.next_handshake;
        state.next_handshake += 1;
        state.handshakes.push((number, wake_handle));
        (number, ending)
    };
    if already_ending {
        wake_handshakes(&shared);
    }
    // `receive_first_message` answers `None` when the client closed before its first message, and a failure on a cut-off one.
    let read_first_message = receive_first_message(&mut connection);
    let first_message = match read_first_message {
        Ok(Some(first_message)) => {
            // What: the lock drops this connection's wake handle now that its first read is over.
            // Why:  a later end must not cut a connection that is already handed to the caller's handler.
            forget_the_waiting_handshake(&shared, handshake_id);
            first_message
        }
        Ok(None) => {
            // What: the connection is dropped before its handshake entry goes.
            // Why:  a reserve lost to another open is won back only once the ended client's file is closed.
            drop(connection);
            forget_the_waiting_handshake(&shared, handshake_id);
            return;
        }
        Err(_) => {
            connection.finish();
            drop(connection);
            forget_the_waiting_handshake(&shared, handshake_id);
            return;
        }
    };
    // What: the lock decides the answer, then drops before any message is written or the stop handle called.
    // Why:  writing to a peer or waiting for the socket to close must never hold the state lock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // {
    //   const s = lock();
    //   if (s.closing || s.ending !== undefined) { unlock; sendAnswer('give-way'); finish; return; }
    //   if (!sameBuild(build, shared.build)) { s.ending = 'gave-way'; unlock; sendAnswer('give-way'); finish; stop(); return; }
    //   s.taken++; s.lastActivity = now();
    // }
    // ```
    let (build, asks_to_end) = match first_message {
        FirstMessage::Build(build) => (build, false),
        FirstMessage::AskToEnd(build) => (build, true),
    };
    let (answer, action) = {
        let mut state = shared.state.lock().expect("the server state lock");
        if state.closing || state.ending.is_some() {
            (BuildAnswer::GiveWay, AfterAnswer::Close)
        } else if build != shared.build {
            state.ending = Some(ServerEnd::GaveWay);
            raise_change(&shared.changed, &mut state);
            (BuildAnswer::GiveWay, AfterAnswer::End)
        } else if asks_to_end {
            state.ending = Some(ServerEnd::AskedToStop);
            raise_change(&shared.changed, &mut state);
            (BuildAnswer::Same, AfterAnswer::End)
        } else if state.taken >= shared.most_connections {
            (BuildAnswer::Full, AfterAnswer::Close)
        } else {
            state.taken += 1;
            state.last_activity = Instant::now();
            raise_change(&shared.changed, &mut state);
            (BuildAnswer::Same, AfterAnswer::Take)
        }
    };
    match action {
        AfterAnswer::Take => {
            // The guard lowers the taken count however sending the answer or the caller's handler ends.
            let _taken = ATakenConnection {
                shared: Arc::clone(&shared),
            };
            if send_answer(&mut connection, answer).is_err() {
                connection.finish();
                return;
            }
            // The caller's handler runs on this connection's own thread, so a long run holds up no other client.
            handle(connection, server);
        }
        AfterAnswer::Close | AfterAnswer::End => {
            let _sent = send_answer(&mut connection, answer);
            connection.finish();
            if matches!(action, AfterAnswer::End) {
                wake_handshakes(&shared);
                shared.stop.stop_and_wait();
            }
        }
    }
}
