//! What:
//!  Serves one listener until the server ends in exactly one of three ways:
//!  idle time without a client or work,
//!  somebody asking it to stop,
//!  or a client of another build arriving.
//!  Each connection runs on a thread of its own:
//!  at most `most_connections` taken places and as many again reading a first message,
//!  so the caller's handler runs there and never waits for another client's work.
//! Why:
//!  Accepting must never wait for a slow or silent client,
//!  the caller's work must never run under a lock or in one turn after another,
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
/// its connection handler threads and the caller's handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: objects are shared by reference.
/// ```
use std::sync::Arc;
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
/// A span of time.
/// What:
///     `Duration` is a length of time with its unit in the type;
///     its sibling `Instant` is a moment on the same clock.
/// Why:
///     The idle time and the step for a work that cannot tell are spans.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds.
/// ```
use std::time::Duration;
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
/// end and handle.
/// What:
///     `super::the_settings_the_running_server_and_the_end` is the sibling file that holds them.
/// Why:
///     This file uses them to decide each connection and to say how the server ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { RunningServer, ServerEnd, ServerSettings, Shared, TheStateOfAServer, WorkInFlight, wakeHandshakes } from './the_settings_the_running_server_and_the_end.js';
/// ```
use super::the_settings_the_running_server_and_the_end::{
    RunningServer,
    ServerEnd,
    ServerSettings,
    Shared,
    TheStateOfAServer,
    WorkInFlight,
    WorkNotice,
    raise_change,
    wake_handshakes,
};
/// How long the watch sleeps before looking again at work that cannot tell it changed.
/// Why:
///     A caller's work that keeps no notice answers false,
///     so the watch looks again at the 100 milliseconds the mvm server used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOOK_AGAIN_AFTER = 100;
/// ```
const LOOK_AGAIN_AFTER: Duration = Duration::from_millis(100);

/// What:
///     The handler that runs one client and ends the longest silent one.
/// Why:
///     The serving call hands it to the listener,
///     which wins a lost reserve back through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServesClients } from './serving_each_client_and_ending_the_longest_silent.js';
/// ```
use super::serving_each_client_and_ending_the_longest_silent::ServesClients;

/// What:
///     Serves `listener` until the server ends in one of three ways,
///     handing each client whose build matches `settings.build` to `handle`,
///     and answers `handle` with how it ended.
///     `impl Fn(Connection, &RunningServer) + Send + Sync + 'static` is any closure that takes one connection
///     and the running server's handle on that connection's own thread.
/// Why:
///     A program's server ends only when nobody needs it,
///     when its own program asks it to stop,
///     or when a client of another build takes over;
///     and every connection is the caller's to serve on its own thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// serveUntilEnd(listener, settings, work, handle): Promise<ServerEnd>
/// ```
pub fn serve_until_end(
    listener: Listener,
    settings: ServerSettings,
    work: &dyn WorkInFlight,
    handle: impl Fn(Connection, &RunningServer) + Send + Sync + 'static,
) -> io::Result<ServerEnd> {
    // The handle closes the listener from whichever thread decides the end.
    let stop = listener.stop_handle();
    // The places the caller's handler may fill at once.
    let most_places = settings.most_connections.max(1);
    // The clients only reading a first message get as many threads as there are places,
    // so a full server still hears builds while silent clients cannot take every thread.
    let most_readers = most_places;
    // The connection library serves this many connections at once and answers the rest full.
    let most_handlers = most_places.saturating_add(most_readers);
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
        handshake_limit: settings.handshake_limit,
        most_connections: settings.most_connections,
        most_readers,
        state: std::sync::Mutex::new(TheStateOfAServer {
            ending: None,
            last_activity: Instant::now(),
            taken: 0,
            handshakes: Vec::new(),
            next_handshake: 0,
            closing: false,
            wake_epoch: 0,
        }),
        // What: `Condvar::new()` makes the condition variable the server's waiters sleep on.
        // Why:  the watch sleeps until a state change or its idle deadline rather than on a fixed step.
        changed: std::sync::Condvar::new(),
        stop,
    });
    // What: `WorkNotice::watching` builds the handle the caller's work calls when its state changes.
    // Why:  a work that can tell lets the server sleep until something happens.
    let work_notice = WorkNotice::watching(&shared);
    // What: `tell_when_running_changes` hands the notice over and says whether the work will call it.
    // Why:  a work that cannot tell leaves the watch looking again on its own.
    let work_tells: bool = work.tell_when_running_changes(work_notice);
    // What: `thread::scope` lets the watchdog borrow the caller's `work` while this call runs.
    // Why:  `work` is lent, not owned, so it cannot be moved into a thread of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outcome = await serveScope();
    // ```
    let served = thread::scope(move |scope| -> io::Result<ServerEnd> {
        let watchdog_shared = Arc::clone(&shared);
        let watchdog = thread::Builder::new()
            .name(String::from("server idle"))
            .spawn_scoped(scope, move || {
                watch_for_the_end(&watchdog_shared, work, work_tells)
            })?;
        // What: `ServesClients` wraps the shared records and the caller's handler once for every connection
        // and can end the longest silent one when a lost reserve is won back.
        // Why:  each connection thread receives the same stopping handle and no lock is held while caller work runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const server = new RunningServer(shared);
        // const serving = new ServesClients(shared, server, handle);
        // ```
        let serving = ServesClients {
            shared: Arc::clone(&shared),
            server: RunningServer::new(Arc::clone(&shared)),
            handle,
        };
        // What: `listener.serve(most_handlers, serving)` greets each client, runs the handler on a thread of its own and answers full or ending itself.
        // Why:  accepting and greeting come from the connection library, and a silent client holds only its own bounded handler thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const accepted = listener.serve(mostHandlers, serving);
        // ```
        let accepted = listener.serve_with_handler(most_handlers, serving);
        wait_until_no_work_runs(&shared, work, work_tells);
        let reason = {
            let mut state = shared.state.lock().expect("the server state lock");
            state.closing = true;
            raise_change(&shared.changed, &mut state);
            state.ending
        };
        match watchdog.join() {
            Ok(()) => {}
            Err(payload) => std::panic::resume_unwind(payload),
        }
        accepted?;
        // What: `let Some(ending) = reason else` takes the reason out or fails instead of ending silently.
        // Why:  `listener.serve` answers success only after a stop handle closed it, which an end request did.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (reason === undefined) throw new Error('the server stopped without a reason');
        // return reason;
        // ```
        let Some(ending) = reason else {
            return Err(io::Error::other("the server stopped without a reason"));
        };
        return Ok(ending);
    });
    return served;
}

/// What:
///     Sleeps until a state change or the idle deadline,
///     and sets the end to idle and closes the listener when nobody came and no work ran for `idle`,
///     or returns when serving ends.
/// Why:
///     The idle end is the one end no client asks for and no handler triggers,
///     so a thread watches for it and wakes at once on the end or another build,
///     without a fixed step on an idle server.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let wasBusy = false;
/// for (;;) {
///   const [stopped, epoch] = lock(() => [s.closing || s.ending !== undefined, s.wakeEpoch]);
///   if (stopped) return;
///   const running = work.isRunning();
///   const s = lock();
///   if (s.closing || s.ending !== undefined) return;
///   if (s.wakeEpoch !== epoch) continue;
///   if (running || s.taken > 0) { s.lastActivity = now(); wasBusy = true; wait(s, tells ? undefined : LOOK_AGAIN_AFTER); continue; }
///   if (wasBusy) { s.lastActivity = now(); wasBusy = false; }
///   const elapsed = now() - s.lastActivity;
///   if (elapsed >= idle) { s.ending = 'idle'; unlock; wakeHandshakes(); stop(); return; }
///   wait(s, idle - elapsed, tells);
/// }
/// ```
fn watch_for_the_end(
    shared: &Arc<Shared>,
    work: &dyn WorkInFlight,
    work_tells: bool,
) {
    // What: `was_busy` remembers that the last look saw a client or work.
    // Why:  the moment the last client or work ends is itself activity,
    // even after a long busy stretch with no wake.
    let mut was_busy: bool = false;
    loop {
        // What: the lock is held only to read the end and the change number.
        // Why:  `work.is_running()` is the caller's code and must not run under it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // { const s = lock(); if (s.closing || s.ending !== undefined) return; }
        // ```
        let (stopped, epoch) = {
            let state = shared.state.lock().expect("the server state lock");
            (state.closing || state.ending.is_some(), state.wake_epoch)
        };
        if stopped {
            return;
        }
        // `work.is_running()` is called without any lock, because it is the caller's own code.
        let running: bool = work.is_running();
        let mut state = shared.state.lock().expect("the server state lock");
        if state.closing || state.ending.is_some() {
            return;
        }
        // What: the change number moving means another thread changed the state while this look asked the work.
        // Why:  the look's answer may be stale, so it looks again instead of sleeping.
        if state.wake_epoch != epoch {
            continue;
        }
        if running || state.taken > 0 {
            state.last_activity = Instant::now();
            was_busy = true;
            // What: a work that tells waits for its notice or an end; one that cannot tell looks again on the fixed step.
            // Why:  no thread wakes an idle server, and a work without a notice must still be seen ending.
            if work_tells {
                let _woke = shared.changed.wait(state).expect("the server state lock");
            } else {
                let _woke = shared
                    .changed
                    .wait_timeout(state, LOOK_AGAIN_AFTER)
                    .expect("the server state lock");
            }
            continue;
        }
        if was_busy {
            state.last_activity = Instant::now();
            was_busy = false;
        }
        let elapsed: Duration = state.last_activity.elapsed();
        if elapsed >= shared.idle {
            state.ending = Some(ServerEnd::Idle);
            drop(state);
            wake_handshakes(shared);
            shared.stop.stop_and_wait();
            return;
        }
        // What: waits for the rest of the idle time, or for the fixed step when the work cannot tell.
        // Why:  the server ends on its deadline and still looks at a work that cannot wake it.
        let left: Duration = shared.idle - elapsed;
        let wait_for: Duration = if work_tells {
            left
        } else {
            left.min(LOOK_AGAIN_AFTER)
        };
        let _woke = shared
            .changed
            .wait_timeout(state, wait_for)
            .expect("the server state lock");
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
/// for (;;) {
///   const epoch = lock(() => s.wakeEpoch);
///   const running = work.isRunning();
///   const s = lock();
///   if (s.wakeEpoch !== epoch) continue;
///   if (s.taken === 0 && !running) return;
///   wait(s, tells ? undefined : LOOK_AGAIN_AFTER);
/// }
/// ```
fn wait_until_no_work_runs(
    shared: &Arc<Shared>,
    work: &dyn WorkInFlight,
    work_tells: bool,
) {
    loop {
        // What: the lock is held only to read the change number.
        // Why:  the handler's work and `is_running` are not run under it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const epoch = lock(() => state.wakeEpoch);
        // ```
        let epoch: u64 = {
            let state = shared.state.lock().expect("the server state lock");
            state.wake_epoch
        };
        let running: bool = work.is_running();
        let state = shared.state.lock().expect("the server state lock");
        if state.wake_epoch != epoch {
            continue;
        }
        if state.taken == 0 && !running {
            return;
        }
        // What: wakes at once on the last client or work ending, or looks again at the fixed step for work that cannot tell.
        // Why:  the server ends as soon as its work ends, and still sees a work that cannot wake it.
        if work_tells {
            let _woke = shared.changed.wait(state).expect("the server state lock");
        } else {
            let _woke = shared
                .changed
                .wait_timeout(state, LOOK_AGAIN_AFTER)
                .expect("the server state lock");
        }
    }
}

/// The controls of this file,
/// each with a real server process and a real client.
#[cfg(test)]
#[path = "the_server_that_answers_clients_until_it_ends_tests.rs"]
mod the_server_that_answers_clients_until_it_ends_tests;
