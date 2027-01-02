//! What:
//! Counts what the service is doing at the moment.
//! Why:
//! It stops itself when nothing has happened for a while,
//! and never while a connection is open.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class Work { begin(): Disposable; nothingFor(milliseconds: number): Promise<void> }
//! ```

/// What:
/// Sharing between tasks and counting.
/// `AtomicUsize` is a number that several threads can change without getting in the way of each other.
/// Why:
/// Connections begin and end on all threads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: JavaScript runs on one thread.
/// ```
use std::sync::{
    Arc,
    atomic::{
        AtomicUsize,
        Ordering,
    },
};

/// What:
/// A length of time.
/// Why:
/// The caller says how long the service should wait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A number of milliseconds.
/// ```
use std::time::Duration;

/// What:
/// A bell that wakes whoever waits for it.
/// Why:
/// A new connection starts the waiting anew.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EventEmitter } from 'node:events';
/// ```
use tokio::sync::Notify;

/// What:
///  The list of connections waiting for their first byte,
///  and one task's registration in it.
/// Why:
///  A service that lost its reserve ends the longest waiting connection and is told when it closed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ConnectionsWaitingForTheirFirstByte, WaitingForAFirstByte } from './connections_waiting_for_their_first_byte.ts';
/// ```
use crate::passing_requests_on::connections_waiting_for_their_first_byte::{
    ConnectionsWaitingForTheirFirstByte,
    WaitingForAFirstByte,
};

/// What:
/// How long a connection may say nothing before its door answers it,
/// in seconds.
/// Why:
/// Every door and the command are local and answer at once,
/// so a connection that says nothing for ten seconds gives its place to another one.
/// The door inside a container already waits this long for a request or an answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WAITING_LIMIT = 10_000;
/// ```
pub const WAITING_LIMIT: Duration = Duration::from_secs(10);

/// What:
///  What a client hears when every open file of the service is in use.
/// Why:
///  A client must hear that the service is full instead of nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_OPEN_FILE_LEFT = 'the service has no open file left';
/// ```
pub const NO_OPEN_FILE_LEFT: &str = "the service has no open file left";

/// What:
///  What a silent connection hears when it is ended to win an open file back.
/// Why:
///  A client must hear why the service cut its silent connection instead of silence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EVICTED_FOR_NO_OPEN_FILE_LEFT = 'the service has no open file left and ended this silent connection to answer another';
/// ```
pub const EVICTED_FOR_NO_OPEN_FILE_LEFT: &str =
    "the service has no open file left and ended this silent connection to answer another";

/// What:
///  How long a program being refused may take to send its request.
/// Why:
///  The request is read before the refusal so a TCP reset cannot discard the refusal,
///  and a program that says nothing must hold the one free file for only a moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REFUSED_REQUEST_LIMIT = 100;
/// ```
pub const REFUSED_REQUEST_LIMIT: Duration = Duration::from_millis(100);

/// What:
/// How many connections are open.
/// Why:
/// There is one of these for the whole service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Work { #open = 0; #changed = new EventEmitter(); }
/// ```
#[derive(Debug, Default)]
pub struct Work {
    /// The number right now.
    open: AtomicUsize,
    /// Rings each time the number changes.
    changed: Notify,
    /// What:
    ///  The connections that have not sent a byte yet.
    /// Why:
    ///  A lost reserve ends the longest waiting one and waits for its file to close.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // waiting: ConnectionsWaitingForTheirFirstByte;
    /// ```
    waiting: Arc<ConnectionsWaitingForTheirFirstByte>,
}

/// What:
/// A connection that counts for as long as this value exists.
/// Why:
/// It cannot be forgotten to say that a connection has ended,
/// also when it ended with a problem.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Begun = Disposable;
/// ```
#[derive(Debug)]
pub struct Begun {
    /// Where it is counted.
    work: Arc<Work>,
}

/// What:
/// Beginning something and waiting for quiet.
/// Why:
/// Everything that keeps the service busy begins here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Work { /* ... */ }
/// ```
impl Work {
    /// What:
    /// Counts one more until the returned value goes away.
    /// Why:
    /// The caller only has to keep the value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// begin(): Disposable
    /// ```
    #[must_use]
    pub fn begin(self: &Arc<Work>) -> Begun {
        self.open.fetch_add(1, Ordering::SeqCst);
        self.changed.notify_waiters();
        return Begun {
            work: Arc::clone(self),
        };
    }

    /// What:
    ///  Registers one connection that has not sent a byte yet.
    /// Why:
    ///  The service can end the longest waiting one when it lost its reserve.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // waitingForAFirstByte(self: Arc<Work>): WaitingForAFirstByte
    /// ```
    pub fn waiting_for_a_first_byte(self: &Arc<Work>) -> WaitingForAFirstByte {
        // What: `begin` adds one entry to the shared waiting list.
        // Why:  the accept loop finds and removes the oldest entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return ConnectionsWaitingForTheirFirstByte.begin(self.waiting);
        // ```
        return ConnectionsWaitingForTheirFirstByte::begin(&self.waiting);
    }

    /// What:
    ///  Ends the connection that has been waiting longest and answers when it closed.
    /// Why:
    ///  A lost reserve needs one closed file before it can be duplicated back.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // async endLongestWaitingForAFirstByte(): Promise<boolean>
    /// ```
    pub async fn end_longest_waiting_for_a_first_byte(&self) -> bool {
        // What: `end_longest` finds the earliest entry, tells its task and waits for the acknowledgement.
        // Why:  the caller learns whether another silent connection existed to end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return self.waiting.endLongest();
        // ```
        return self.waiting.end_longest().await;
    }

    /// What:
    /// Waits until nothing at all has happened for this long.
    /// Why:
    /// A short connection in the middle starts the time anew.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async nothingFor(milliseconds: number): Promise<void>
    /// ```
    pub async fn nothing_for(
        &self,
        time: Duration,
    ) {
        loop {
            // What:
            // `notified` is a promise for the next ring,
            // and `enable` makes it hear every ring from now on.
            // Why:
            // Otherwise one between looking at the number and waiting would be missed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const nextRing = once(this.#changed, 'ring');
            // ```
            let mut next_ring = std::pin::pin!(self.changed.notified());
            next_ring.as_mut().enable();
            if self.open.load(Ordering::SeqCst) > 0 {
                next_ring.await;
                continue;
            }
            if tokio::time::timeout(time, next_ring).await.is_err() {
                return;
            }
        }
    }
}

/// What:
/// Counts one less.
/// Why:
/// Rust calls this by itself when the value goes away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [Symbol.dispose]() { this.#work.open -= 1; }
/// ```
impl Drop for Begun {
    /// Says that the connection has ended.
    fn drop(&mut self) {
        self.work.open.fetch_sub(1, Ordering::SeqCst);
        self.work.changed.notify_waiters();
    }
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // how_busy_it_is.unit.test.ts
/// ```
#[cfg(test)]
#[path = "how_busy_it_is_tests.rs"]
mod tests;
