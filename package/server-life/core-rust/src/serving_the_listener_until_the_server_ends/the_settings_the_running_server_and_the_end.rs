//! What:
//!  The settings a caller hands the server,
//!  what counts as work in flight,
//!  the three ways a server ends,
//!  and the handle a caller keeps to ask a running server to end.
//! Why:
//!  The serving call and the programs that use it share one vocabulary for what the caller gives and receives.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // types.ts: ServerSettings, WorkInFlight, ServerEnd, RunningServer, and the codecs' callers.
//! ```

/// The build a client and a server compare.
/// What:
///     `Build` is the protocol number and identity both sides compare.
/// Why:
///     The settings carry the build this server answers as its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Build } from '../the_build_a_client_and_a_server_compare/the_build_and_its_messages.js';
/// ```
use crate::the_build_a_client_and_a_server_compare::the_build_and_its_messages::Build;
/// The connection library's handle that closes a listening socket and one connection to wake a blocked handshake.
/// What:
///     `Stop` is a cloneable handle whose `stop_and_wait` closes the listener from another thread,
///     and `Connection` is one accepted connection whose `finish` wakes a read that is waiting.
/// Why:
///     Ending must wake the accepting thread and every thread still reading a first message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Connection, Stop } from 'connection-between-a-client-and-its-server/connection';
/// ```
use connection_between_a_client_and_its_server::connection::{
    Connection,
    Stop,
};
/// A value several threads share.
/// What:
///     `Arc` is a reference count around one value;
/// the value is freed after the last clone goes.
///     Its sibling `Rc` cannot cross threads.
/// Why:
///     The watchdog,
///     the connection handler threads and the handle a caller keeps all read the same server state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: every object is shared by reference.
/// ```
use std::sync::Arc;
/// A value threads wait on and wake one another through.
/// What:
///     `Condvar` lets a thread sleep until another thread says the state it waits for may have changed.
///     Its sibling is a channel from `std::sync::mpsc`,
/// which carries a value rather than waking a waiter over a shared value.
/// Why:
///     The watch and the wait for work sleep until a state change or the idle deadline,
///     so an idle server wakes on no fixed step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Atomics.wait and Atomics.notify on a SharedArrayBuffer.
/// ```
use std::sync::Condvar;
/// A value one thread at a time may change.
/// What:
///     `Mutex` guards a value and hands a guard to one holder at a time.
///     Its sibling `RefCell` checks the same rule on one thread only.
/// Why:
///     The ending reason,
///     the idle clock and the two counts are changed by several threads.
///     The guard is never held while caller's code runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: JavaScript runs one thread on a value.
/// ```
use std::sync::Mutex;
/// A pointer to a value that does not keep the value alive.
/// What:
///     `Weak` points at an `Arc` value and answers nothing once the last `Arc` goes.
///     Its sibling `Arc` counts owners and keeps the value alive.
/// Why:
///     The notice a caller's work keeps must not keep a finished server's records alive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a WeakRef.
/// ```
use std::sync::Weak;
/// A span of time.
/// What:
///     `Duration` is a length of time with its unit in the type,
///     such as the idle limit or one handshake's limit.
/// Why:
///     The caller hands in every limit as this type,
/// so none is read in the wrong unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a number of milliseconds, as with setTimeout.
/// ```
use std::time::Duration;
/// One moment on a clock that only moves forward.
/// What:
///     `Instant` is a moment on the monotonic clock;
///     its sibling `SystemTime` follows the wall clock and can jump.
/// Why:
///     Idle time is measured from the last activity,
///     which a changed wall clock must not move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// performance.now();
/// ```
use std::time::Instant;

/// What:
///     Everything a caller gives a server before it starts serving:
///     its build,
///     how long it may stay idle,
///     how long a client has to send its first message,
///     and how many connections are handled at once.
/// Why:
///     The idle time and every bound are the caller's,
///     so each program picks its own and every test picks small ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServerSettings = { idle: number; handshakeLimit: number; mostConnections: number; build: Build };
/// ```
#[derive(Clone, Debug)]
pub struct ServerSettings {
    /// What:
    ///     How long no client came and no work ran before the server ends idle.
    /// Why:
    ///     The caller of the server chooses its idle life,
    ///     such as three hours for an account's server.
    pub idle: Duration,
    /// What:
    ///     The longest a client may take to send its first message before its connection is closed.
    /// Why:
    ///     A client that sends nothing or half a message must hold up neither the others nor the end.
    pub handshake_limit: Duration,
    /// What:
    ///     The most clients whose work the caller's handler runs at once.
    ///     As many again may be reading their first messages,
    ///     and a client beyond that reading bound is answered `full` at once.
    /// Why:
    ///     A thread for each connection would grow without a bound under a flood of silent clients,
    ///     and the exchange of the builds must still be heard when every place is taken.
    pub most_connections: usize,
    /// What:
    ///     The build this server has,
    ///     compared with every client's first message.
    /// Why:
    ///     A client of another build is told the server gives way.
    pub build: Build,
}

/// What:
///     The handle a caller's work keeps to tell its server that its running work may have changed.
/// Why:
///     A work that can tell lets the server sleep until its idle deadline or a change,
///     and a work that cannot tell leaves the server looking on its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WorkNotice { tell(): void { this.shared?.wakeWaiters(); } }
/// ```
#[derive(Clone)]
pub struct WorkNotice {
    /// The server whose watch this notice wakes,
    /// kept weakly so it never keeps a finished server's records alive.
    shared: Weak<Shared>,
}

/// What:
///     The calls on a notice a caller's work keeps.
/// Why:
///     The serving call makes the notice and the caller's work calls `tell` when its state changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WorkNotice { constructor(shared: Shared); tell(): void { ... } }
/// ```
impl WorkNotice {
    /// What:
    ///     Makes a notice that wakes the watch of the server whose records `shared` are.
    /// Why:
    ///     The serving call hands it to the caller's work before any thread waits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new WorkNotice(new WeakRef(shared));
    /// ```
    pub(crate) fn watching(shared: &Arc<Shared>) -> Self {
        return Self {
            shared: Arc::downgrade(shared),
        };
    }

    /// What:
    ///     Wakes the server's watch after the caller's work may have started or ended.
    /// Why:
    ///     The watch must see the new state at once instead of sleeping to its idle deadline.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// notice.tell();
    /// ```
    pub fn tell(&self) {
        // What: `let Some(shared) = ... else { return; }` takes the live server out or leaves a notice of a finished one alone.
        // Why:  the server may have ended and dropped its records before its work said anything.
        let Some(shared) = self.shared.upgrade() else {
            return;
        };
        shared.state_changed();
    }
}

/// What:
///     What a caller's server is doing that counts as work in flight.
///     `Sync` names that several threads may lend it at once,
///     which the server's own thread does while the caller keeps it.
/// Why:
///     A run whose client has gone is still work:
///     the server must not end while it runs or count the idle time during it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface WorkInFlight { isRunning(): boolean; tellWhenRunningChanges(notice: WorkNotice): boolean }
/// ```
pub trait WorkInFlight: Sync {
    /// What:
    ///     Whether the caller still has work running that the server must let finish.
    /// Why:
    ///     The idle end waits while it is true,
    ///     and an end asked for or given way also waits for it.
    fn is_running(&self) -> bool;

    /// What:
    ///     Takes the handle to call when work starts or stops,
    ///     and answers whether this work will call it.
    /// Why:
    ///     A work that can tell lets the server sleep until something happens,
    ///     while one that cannot tell answers false and the server keeps looking on its own.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tellWhenRunningChanges(notice: WorkNotice): boolean { return false; }
    /// ```
    fn tell_when_running_changes(
        &self,
        _notice: WorkNotice,
    ) -> bool {
        return false;
    }
}

/// What:
///     The three ways a server ends,
///     and the only three.
///     The siblings are the `Result` and `Option` types,
///     which carry the same idea of exactly one of a few cases.
/// Why:
///     A caller logs why its server ended and a test checks which way it did.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServerEnd = 'idle' | 'gave-way' | 'asked-to-stop';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ServerEnd {
    /// Nobody came and no work ran for the idle time.
    Idle,
    /// A client of another build came,
    /// so the server takes nobody new.
    GaveWay,
    /// The caller asked the running server to stop.
    AskedToStop,
}

/// What:
///     The state several threads of one server read and change:
///     why it is ending,
///     when a client last came or work last ran,
///     how many clients were taken and not yet finished,
///     which connections are still reading their first message,
///     and whether serving is over.
/// Why:
///     One short lock holds the facts that decide the idle end and the wait for work,
///     and it is released before any caller's code runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheStateOfAServer = { ending: ServerEnd | undefined; lastActivity: number; taken: number; handshakes: [number, Connection][]; nextHandshake: number; closing: boolean };
/// ```
pub(crate) struct TheStateOfAServer {
    /// The reason the server is ending,
    /// once one was set;
    /// the first reason stays.
    pub(crate) ending: Option<ServerEnd>,
    /// The moment a client was last taken or work last seen running.
    pub(crate) last_activity: Instant,
    /// The connections answered "the same" that the handler has not finished yet.
    pub(crate) taken: usize,
    /// The cloned handles of connections still reading their first message,
    /// each under the number that tells it from the others.
    pub(crate) handshakes: Vec<(usize, Connection)>,
    /// The number the next connection reading its first message gets.
    pub(crate) next_handshake: usize,
    /// Whether serving has ended,
    /// so the watchdog leaves.
    pub(crate) closing: bool,
    /// The number every change to these records raises,
    /// so a waiter that read it before looking at the caller's work knows the records changed while it looked.
    pub(crate) wake_epoch: u64,
}

/// What:
///     All that one running server shares:
///     its settings,
///     its state behind a lock,
///     the condition variable its waiters sleep on,
///     and the handle that closes its listener.
/// Why:
///     The handle a caller keeps and the server's own threads reach the same records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Shared = { build: Build; idle: number; handshakeLimit: number; state: Mutex<TheStateOfAServer>; changed: Condvar; stop: Stop };
/// ```
pub(crate) struct Shared {
    /// The build this server answers as the same.
    pub(crate) build: Build,
    /// How long without a client or work ends the server idle.
    pub(crate) idle: Duration,
    /// How long one client's first message may take.
    pub(crate) handshake_limit: Duration,
    /// The most clients the caller's handler runs at once.
    pub(crate) most_connections: usize,
    /// The most clients whose first messages are being read at once.
    pub(crate) most_readers: usize,
    /// The state the threads change,
    /// under one short lock.
    pub(crate) state: Mutex<TheStateOfAServer>,
    /// The condition variable every waiter on the state sleeps on,
    /// woken when a state change raises the epoch.
    pub(crate) changed: Condvar,
    /// The handle that closes the listener when an end begins.
    pub(crate) stop: Stop,
}

/// What:
///     The calls on the records one running server shares.
/// Why:
///     A work that tells the server changes the records and wakes the watch without holding a lock itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods of Shared
/// ```
impl Shared {
    /// What:
    ///     Raises the change number and wakes every waiter on the server's state.
    /// Why:
    ///     A waiter that read the old state looks again instead of sleeping on a stale value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lock(() => { state.wakeEpoch += 1; }); changed.notifyAll();
    /// ```
    pub(crate) fn state_changed(&self) {
        let mut state = self.state.lock().expect("the server state lock");
        raise_change(&self.changed, &mut state);
    }
}

/// What:
///     Raises the state's change number and wakes every thread waiting on `changed`,
///     with the state's lock already held.
/// Why:
///     Every change to the state must wake its waiters at once,
///     and a caller that holds the lock must not take it again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const raiseChange = (changed: Condvar, state: TheStateOfAServer) => { state.wakeEpoch += 1; changed.notifyAll(); };
/// ```
pub(crate) fn raise_change(
    changed: &Condvar,
    state: &mut TheStateOfAServer,
) {
    state.wake_epoch = state.wake_epoch.wrapping_add(1);
    changed.notify_all();
}

/// What:
///     What a caller holds while its server runs:
///     the way to ask it to stop,
///     and the way to make it give way.
///     It is lent to the handler of each connection and copied from nowhere else.
/// Why:
///     A program's own stop request reaches the serving call without a signal or a global.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RunningServer { giveWay(): void; stop(): void; }
/// ```
pub struct RunningServer {
    /// The records the server's threads share.
    shared: Arc<Shared>,
}

/// What:
///     The handle a caller keeps while its server runs.
/// Why:
///     Its two methods ask the serving call for either end a caller can ask for.
impl RunningServer {
    /// What:
    ///     Wraps the shared records of one server in the handle its handler receives.
    /// Why:
    ///     The handler of every connection needs the same handle,
    ///     and the serving call makes exactly one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new RunningServer(shared);
    /// ```
    pub(crate) fn new(shared: Arc<Shared>) -> Self {
        return Self {
            shared,
        };
    }

    /// What:
    ///     Asks the server to give way:
    ///     it takes nobody new,
    ///     finishes its work and ends with `ServerEnd::GaveWay`.
    /// Why:
    ///     A program that knows a newer build is ready asks its old server this.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// askEnd(shared, 'gave-way');
    /// ```
    pub fn give_way(&self) {
        ask_end(&self.shared, ServerEnd::GaveWay);
    }

    /// What:
    ///     Asks the server to stop:
    ///     it takes nobody new,
    ///     finishes its work and ends with `ServerEnd::AskedToStop`.
    /// Why:
    ///     A program's own stop request,
    ///     such as a typed shutdown,
    ///     ends its server this way.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// askEnd(shared, 'asked-to-stop');
    /// ```
    pub fn stop(&self) {
        ask_end(&self.shared, ServerEnd::AskedToStop);
    }
}

/// What:
///     Ends every connection still reading its first message,
///     so no silent or half-spoken client keeps the server from ending.
/// Why:
///     The connection library waits for its handler threads when it stops,
///     and a read of a first message would otherwise wait out its whole limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wakeHandshakes(shared: Shared): void {
///   const held = shared.state.handshakes; shared.state.handshakes = [];
///   for (const [, connection] of held) connection.finish();
/// }
/// ```
pub(crate) fn wake_handshakes(shared: &Arc<Shared>) {
    // What: `drain(..)` takes every stored handle out under the short lock.
    // Why:  `finish` is a syscall and must not run while another thread waits for the lock.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = [];
    // { const s = lock(); held.push(...s.handshakes); s.handshakes = []; }
    // ```
    let held: Vec<Connection> = {
        let mut state = shared.state.lock().expect("the server state lock");
        let mut drained: Vec<Connection> = Vec::with_capacity(state.handshakes.len());
        for (_number, connection) in state.handshakes.drain(..) {
            drained.push(connection);
        }
        drained
    };
    for connection in held {
        connection.finish();
    }
}

/// What:
///     Records the first reason for the end,
///     wakes every handshake still reading,
///     and closes the listening socket once.
/// Why:
///     No end may be taken back,
///     no silent first-message client keeps the end waiting,
///     and a server of a newer build takes the address as soon as the socket is closed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ours = lock(() => { if (state.ending) return false; state.ending = reason; return true; });
/// if (ours) { wakeHandshakes(shared); stop.stopAndWait(); }
/// ```
fn ask_end(
    shared: &Arc<Shared>,
    reason: ServerEnd,
) {
    // What: the lock is held only to read and set the reason, then dropped.
    // Why:  the caller's handler is not a lock holder while it does its work.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let ours = false; { const s = lock(); if (s.ending === undefined) { s.ending = reason; ours = true; } }
    // ```
    let ours = {
        let mut state = shared.state.lock().expect("the server state lock");
        if state.ending.is_some() {
            false
        } else {
            state.ending = Some(reason);
            raise_change(&shared.changed, &mut state);
            true
        }
    };
    if ours {
        wake_handshakes(shared);
        shared.stop.stop_and_wait();
    }
}
