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
