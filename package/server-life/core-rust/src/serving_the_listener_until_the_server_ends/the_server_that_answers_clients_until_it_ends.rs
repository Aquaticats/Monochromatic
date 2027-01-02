//! What:
//!  Serves one listener until the server ends in exactly one of three ways:
//!  idle time without a client or work,
//!  somebody asking it to stop,
//!  or a client of another build arriving.
//!  Each connection is read on a thread of its own only while its first message is read,
//!  at most `most_connections` of them at once,
//!  and a client answered "the same" is handed to the caller's handler on one thread in turn.
//! Why:
//!  Accepting must never wait for a slow or silent client,
//!  the caller's work must never run under a lock,
//!  and the end must not wait for a client that never sends its first message.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // serve.ts: serveUntilEnd(listener, settings, work, handle).
//! ```

/// The two ends of the connection library.
/// What:
///     `Connection` is one accepted or made connection and `Listener` is the bound socket that hands them out.
/// Why:
///     This file accepts from the listener and gives each connection to the caller's handler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Connection, Listener } from 'connection-between-a-client-and-its-server/connection';
/// ```
use connection_between_a_client_and_its_server::connection::{
    Connection,
    Listener,
};
/// The standard library's input and output failure.
/// What:
///     `io` is the module whose `Result` carries a read,
/// write or thread-start failure.
/// Why:
///     Serving and starting its threads can fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Error.
/// ```
use std::io;
/// A value several threads share.
/// What:
///     `Arc` counts the owners of one value and frees it after the last goes.
/// Why:
///     The server's state is shared by its accept closure,
///     its watchdog,
/// its handshake threads,
/// its dispatch thread and the caller's handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: objects are shared by reference.
/// ```
use std::sync::Arc;
/// The channels and their timeout error.
/// What:
///     `sync_channel` makes a bounded queue whose `SyncSender::send` waits when it is full,
///     and `RecvTimeoutError` says a receive timed out or every sender went away.
/// Why:
///     Handshake threads pass each taken connection to the one dispatch thread,
///     which looks at its shutdown flag between receives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { syncChannel } from './bounded-channel.js';
/// ```
use std::sync::mpsc::{
    RecvTimeoutError,
    SyncSender,
    sync_channel,
};
/// The standard library's threads.
/// What:
///     `thread` starts threads and builds them with a name.
///     Its sibling is an async runtime,
/// which this crate does not link.
/// Why:
///     Accepting,
/// reading first messages,
/// handling taken connections and watching the clock block in the kernel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Worker } from 'node:worker_threads';
/// ```
use std::thread;
/// One moment on the monotonic clock.
/// What:
///     `Instant` is the moment the server started or a client was last taken.
/// Why:
///     The idle time is measured between two such moments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// performance.now();
/// ```
use std::time::Instant;

/// The server's settings,
/// state,
/// end and handle,
/// and the two message codecs.
/// What:
///     `super::the_build_the_settings_and_the_end_of_a_server` is the sibling file that holds them.
/// Why:
///     This file uses them to decide each connection and to say how the server ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BuildAnswer, RunningServer, ServerEnd, ServerSettings, Shared, TheStateOfAServer, WorkInFlight, receiveBuild, sendAnswer } from './the_build_the_settings_and_the_end_of_a_server.js';
/// ```
use super::the_build_the_settings_and_the_end_of_a_server::{
    BuildAnswer,
    RunningServer,
    ServerEnd,
    ServerSettings,
    Shared,
    TheStateOfAServer,
    WorkInFlight,
    receive_build,
    send_answer,
};

/// What:
///     Serves `listener` until the server ends in one of three ways,
///     handing each client whose build matches `settings.build` to `handle`,
///     and answers `handle` with how it ended.
///     `impl FnMut(Connection, &RunningServer) + Send + 'static` is any closure that takes one connection
///     and the running server's handle,
///     in turn,
///     and may move into its thread.
/// Why:
///     A program's server ends only when nobody needs it,
///     when its own program asks it to stop,
///     or when a client of another build takes over;
///     and every connection is the caller's to serve.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// serveUntilEnd(listener, settings, work, handle): Promise<ServerEnd>
/// ```
pub fn serve_until_end(
    listener: Listener,
    settings: ServerSettings,
    work: &dyn WorkInFlight,
    mut handle: impl FnMut(Connection, &RunningServer) + Send + 'static,
) -> io::Result<ServerEnd> {
    // The handle closes the listener from whichever thread decides the end.
    let stop = listener.stop_handle();
    // The longest wait before the dispatch thread looks at its shutdown flag.
    let look_every = settings.look_every;
    // The queue holds at most this many taken connections while the handler is busy.
    let queue_length = settings.most_connections.max(1);
    // What: `Arc::new` shares one set of records among every thread the call starts.
    // Why:  the end request, the idle clock and the counts must be the same for all of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shared = new Shared(settings, stop);
    // ```
    let shared = Arc::new(Shared {
        build: settings.build,
        idle: settings.idle,
        look_every: settings.look_every,
        handshake_limit: settings.handshake_limit,
        most_connections: settings.most_connections,
        state: std::sync::Mutex::new(TheStateOfAServer {
            ending: None,
            last_activity: Instant::now(),
            taken: 0,
            handshakes: 0,
            closing: false,
        }),
        stop,
    });
    // What: `sync_channel` is the bounded queue from handshake threads to the dispatch thread.
    // Why:  the dispatch thread is the one caller of `handle`, so no lock is held while the caller's code runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [readySender, readyReceiver] = syncChannel<Connection>(queueLength);
    // ```
    let (ready_sender, ready_receiver) = sync_channel::<Connection>(queue_length);
    let dispatch_shared = Arc::clone(&shared);
    // What: `thread::Builder::new().name(...).spawn(closure)?` starts the one thread that calls `handle`.
    // Why:  `?` reports a start failure instead of ending the program.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dispatch = new Worker(() => dispatchLoop(readyReceiver));
    // ```
    let dispatch_thread = thread::Builder::new()
        .name(String::from("server dispatch"))
        .spawn(move || {
            let server = RunningServer::new(Arc::clone(&dispatch_shared));
            loop {
                match ready_receiver.recv_timeout(look_every) {
                    // A taken connection is handled in turn, and its count of taken clients lowered however handling ends.
                    Ok(connection) => {
                        let _taken = ATakenConnection {
                            shared: Arc::clone(&dispatch_shared),
                        };
                        handle(connection, &server);
                    }
                    // A quiet queue is the moment to look whether serving ended.
                    Err(RecvTimeoutError::Timeout) => {
                        let state = dispatch_shared.state.lock().expect("the server state lock");
                        if state.closing {
                            break;
                        }
                    }
                    // Every sender gone means no handshake thread can send another connection.
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
        })?;
    // What: `thread::scope` lets the watchdog borrow the caller's `work` while this call runs.
    // Why:  `work` is lent, not owned, so it cannot be moved into a thread of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = await serveScope();
    // ```
    let served = thread::scope(|scope| -> io::Result<ServerEnd> {
        let watchdog_shared = Arc::clone(&shared);
        let watchdog = thread::Builder::new()
            .name(String::from("server idle"))
            .spawn_scoped(scope, move || watch_for_the_end(&watchdog_shared, work))?;
        let accept_shared = Arc::clone(&shared);
        let accept_sender = ready_sender.clone();
        // What: `listener.serve(closure)` accepts until a stop handle closes the socket and hands each connection to the closure.
        // Why:  accepting only starts handshake threads, so a silent client never blocks it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const accepted = listener.serve((connection) => admitConnection(connection, acceptShared, acceptSender));
        // ```
        let accepted = listener.serve(move |connection| {
            admit_a_connection(connection, &accept_shared, &accept_sender);
        });
        wait_until_no_work_runs(&shared, work);
        let ending = {
            let mut state = shared.state.lock().expect("the server state lock");
            state.closing = true;
            state.ending
        };
        match watchdog.join() {
            Ok(()) => {}
            Err(payload) => std::panic::resume_unwind(payload),
        }
        accepted?;
        // What: `let Some(ending) = ending else` takes the reason out or fails instead of ending silently.
        // Why:  `listener.serve` answers success only after a stop handle closed it, which an end request did.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (ending === undefined) throw new Error('the server stopped without a reason');
        // return ending;
        // ```
        let Some(ending) = ending else {
            return Err(io::Error::new(
                io::ErrorKind::Other,
                "the server stopped without a reason",
            ));
        };
        return Ok(ending);
    });
    match dispatch_thread.join() {
        Ok(()) => {}
        Err(payload) => std::panic::resume_unwind(payload),
    }
    return served;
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
    }
}

/// What:
///     The lowered count of one first message being read:
///     dropping it lowers `handshakes` on the way out,
///     also when the read ends in an error.
/// Why:
///     The bound on threads reading first messages must be given back on every way out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HandshakingConnection { constructor(private shared: Shared) {} drop() { shared.handshakes--; } }
/// ```
struct AConnectionBeingHandshaked {
    /// The records whose handshake count this read still holds.
    shared: Arc<Shared>,
}

/// What:
///     Lowers the handshake count when a first-message read ends.
/// Why:
///     Every path out of the read must give its slot back for a later connection.
impl Drop for AConnectionBeingHandshaked {
    /// What:
    ///     Lowers the number of first messages being read by one under the short state lock.
    /// Why:
    ///     A later connection may be read only after this thread's slot is free.
    fn drop(&mut self) {
        let mut state = self.shared.state.lock().expect("the server state lock");
        state.handshakes -= 1;
    }
}

/// What:
///     Takes one connection accepted by the listener:
///     starts a thread to read its first message when fewer than `most_connections` are being read,
///     and closes it otherwise without blocking the accepting thread.
/// Why:
///     The bound is the number of threads reading first messages at once,
///     so a flood of silent clients costs a bounded number of threads and accepts none of them into the handler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (handshakes >= mostConnections) { connection.finish(); return; }
/// handshakes++; new Worker(() => { handshaking++; handleOneClient(...); });
/// ```
fn admit_a_connection(
    connection: Connection,
    shared: &Arc<Shared>,
    sender: &SyncSender<Connection>,
) {
    // What: the lock is held only to test and take one handshake slot.
    // Why:  the accepting thread must not wait while a new thread starts or a client reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let admitted = false; { const s = lock(); if (!s.closing && s.handshakes < mostConnections) { s.handshakes++; admitted = true; } }
    // ```
    let admitted = {
        let mut state = shared.state.lock().expect("the server state lock");
        if state.closing || state.handshakes >= shared.most_connections {
            false
        } else {
            state.handshakes += 1;
            true
        }
    };
    if !admitted {
        connection.finish();
        return;
    }
    let thread_shared = Arc::clone(shared);
    let thread_sender = sender.clone();
    let spawned = thread::Builder::new()
        .name(String::from("server handshake"))
        .spawn(move || {
            let _reading = AConnectionBeingHandshaked {
                shared: Arc::clone(&thread_shared),
            };
            handle_one_client(connection, thread_shared, &thread_sender);
        });
    if spawned.is_err() {
        let mut state = shared.state.lock().expect("the server state lock");
        state.handshakes -= 1;
    }
}

/// What:
///     Reads one client's first message within `handshake_limit`,
///     answers it,
///     and either hands it to the dispatch thread or closes it.
/// Why:
///     One client's build decides whether the server takes it,
///     gives way,
///     or is already ending and tells it to go elsewhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// connection.setReadLimit(handshakeLimit);
/// const build = receiveBuild(connection);
/// if (build !== ours) { ending = 'gave-way'; sendAnswer('give-way'); stop(); return; }
/// taken++; sendAnswer('same'); sender.send(connection);
/// ```
fn handle_one_client(
    mut connection: Connection,
    shared: Arc<Shared>,
    sender: &SyncSender<Connection>,
) {
    if connection.set_read_limit(shared.handshake_limit).is_err() {
        connection.finish();
        return;
    }
    // `receive_build` answers `None` when the client closed before its first message, and a failure on a cut-off one.
    let build = match receive_build(&mut connection) {
        Ok(Some(build)) => build,
        Ok(None) => return,
        Err(_) => {
            connection.finish();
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
    let (answer, stops_listener) = {
        let mut state = shared.state.lock().expect("the server state lock");
        if state.closing || state.ending.is_some() {
            (BuildAnswer::GiveWay, false)
        } else if build == shared.build {
            state.taken += 1;
            state.last_activity = Instant::now();
            (BuildAnswer::Same, false)
        } else {
            state.ending = Some(ServerEnd::GaveWay);
            (BuildAnswer::GiveWay, true)
        }
    };
    match answer {
        BuildAnswer::Same => {
            if send_answer(&mut connection, BuildAnswer::Same).is_err() {
                let mut state = shared.state.lock().expect("the server state lock");
                state.taken -= 1;
                connection.finish();
                return;
            }
            // `sender.send` gives the connection to the dispatch thread, waiting when its queue is full.
            if sender.send(connection).is_err() {
                let mut state = shared.state.lock().expect("the server state lock");
                state.taken -= 1;
            }
        }
        BuildAnswer::GiveWay => {
            let _sent = send_answer(&mut connection, BuildAnswer::GiveWay);
            connection.finish();
            if stops_listener {
                shared.stop.stop_and_wait();
            }
        }
    }
}

/// What:
///     Looks at the idle clock and the work in flight until the server ends or serving stops,
///     and sets the end to idle and closes the listener when nobody came and no work ran for `idle`.
/// Why:
///     The idle end is the one end no client asks for and no handler triggers,
///     so a thread looks at the clock without one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (;;) { sleep(lookEvery); if (closing || ending) return; if (work.isRunning() || taken > 0) lastActivity = now(); else if (now() - lastActivity >= idle) { ending = 'idle'; stop(); return; } }
/// ```
fn watch_for_the_end(
    shared: &Arc<Shared>,
    work: &dyn WorkInFlight,
) {
    loop {
        thread::sleep(shared.look_every);
        // What: the lock is held only to read the end and the closing flag.
        // Why:  `work.is_running()` is the caller's code and must not run under it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // { const s = lock(); if (s.closing || s.ending !== undefined) return; }
        // ```
        let stopped = {
            let state = shared.state.lock().expect("the server state lock");
            state.closing || state.ending.is_some()
        };
        if stopped {
            return;
        }
        // `work.is_running()` is called without any lock, because it is the caller's own code.
        let running = work.is_running();
        let mut state = shared.state.lock().expect("the server state lock");
        if state.closing || state.ending.is_some() {
            return;
        }
        if running || state.taken > 0 {
            state.last_activity = Instant::now();
            continue;
        }
        if state.last_activity.elapsed() >= shared.idle {
            state.ending = Some(ServerEnd::Idle);
            drop(state);
            shared.stop.stop_and_wait();
            return;
        }
    }
}

/// What:
///     Waits until no client is being handled and no work is in flight.
/// Why:
///     An end finishes the work the server has before it answers,
///     and no handler runs after the call returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (true) { const taken = lock(() => state.taken); if (taken === 0 && !work.isRunning()) return; sleep(lookEvery); }
/// ```
fn wait_until_no_work_runs(
    shared: &Arc<Shared>,
    work: &dyn WorkInFlight,
) {
    loop {
        // What: the lock is held only to read the count of taken connections.
        // Why:  the handler's work and `is_running` are not run under it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const taken = lock(() => state.taken);
        // ```
        let taken = {
            let state = shared.state.lock().expect("the server state lock");
            state.taken
        };
        if taken == 0 && !work.is_running() {
            return;
        }
        thread::sleep(shared.look_every);
    }
}

/// The controls of this file,
/// each with a real server process and a real client.
#[cfg(test)]
#[path = "the_server_that_answers_clients_until_it_ends_tests.rs"]
mod the_server_that_answers_clients_until_it_ends_tests;
