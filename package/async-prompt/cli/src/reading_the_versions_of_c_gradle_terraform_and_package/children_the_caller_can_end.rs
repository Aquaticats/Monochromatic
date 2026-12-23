//! What:
//! A shared switch that ends every child command a tool-version reader starts.
//! Why:
//! The work of an earlier prompt ends when a command starts or a new prompt appears,
//! so the caller must be able to stop a slow child without waiting for its timeout,
//! and several readers may share one switch.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class ChildCancellation {
//!   endChildren(): void;
//!   isEnded(): boolean;
//!   waitFor(limitMs: number): void;
//! }
//! ```

/// Import the shared ownership pointer.
/// What:
/// `Arc` is a reference-counted pointer that lets several values own one allocation across threads.
/// Its siblings are `Rc`,
/// which is neither thread-safe nor shared across threads,
/// and `Box`,
/// which has one owner.
/// Why:
/// The caller keeps one clone of the switch while each running reader holds another.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain object shared by reference serves this role in TS.
/// ```
use std::sync::Arc;

/// Import the waiting and mutual-exclusion primitives.
/// What:
/// `Mutex` lets one thread at a time read or change a shared value,
/// and `Condvar` lets a waiting thread sleep and be woken when the value changes.
/// Why:
/// The switch is a boolean read by every reader and set once by the caller,
/// and waiting readers must wake as soon as it is set instead of waiting for a timeout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: Atomics and a waiter or SharedArrayBuffer serve this role.
/// ```
use std::sync::{
    Condvar,
    Mutex,
};

/// Import the time span type.
/// What:
/// `Duration` is a length of time held as whole seconds and nanoseconds.
/// Its siblings are `Instant`,
/// a point on the monotonic clock,
/// and `SystemTime`,
/// a point on the wall clock.
/// Why:
/// A waiting reader sleeps at most one poll interval and wakes early when the switch ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a time span is a number of milliseconds in TS.
/// ```
use std::time::Duration;

/// What:
/// One switch shared by every child a caller may end.
/// Why:
/// The caller ends its children by setting one boolean,
/// and each running command checks that boolean while waiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ChildCancellation {
///   #ended = false;
///   endChildren(): void { this.#ended = true; }
///   isEnded(): boolean { return this.#ended; }
/// }
/// ```
#[derive(Clone, Debug)]
pub struct ChildCancellation {
    /// What:
    /// The shared boolean and the condition variable that wakes waiting readers.
    /// `Mutex<bool>` guards the boolean,
    /// and `Condvar` waits beside it for a change.
    /// Why:
    /// Clones of this value share the same switch.
    shared: Arc<(Mutex<bool>, Condvar)>,
}

/// What:
/// The methods a caller and a running reader use on the switch.
/// Why:
/// The caller ends children and checks the state,
/// while the command runner waits for a change up to one poll interval.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class ChildCancellation {
///   endChildren(): void;
///   isEnded(): boolean;
///   waitFor(limitMs: number): void;
/// }
/// ```
impl ChildCancellation {
    /// What:
    /// Makes a switch with no child ended yet.
    /// Why:
    /// Each prompt's worker creates one and hands clones to every reader it starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const cancellation = new ChildCancellation();
    /// ```
    pub fn new() -> ChildCancellation {
        // What:
        // `Mutex::new(false)` holds the initial "not ended" flag,
        // `Condvar::new()` makes the wake-up condition,
        // and `Arc::new` shares the pair.
        // Why:
        // The boolean starts false because no caller has ended the children yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { ended: false };
        // ```
        return ChildCancellation {
            shared: Arc::new((Mutex::new(false), Condvar::new())),
        };
    }

    /// What:
    /// Ends every child started with this switch and wakes readers waiting on it.
    /// Why:
    /// A command starting or a new prompt makes the earlier prompt's results unwanted at once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cancellation.ended = true;
    /// ```
    pub fn end_children(&self) {
        // What:
        // `&*self.shared` borrows the pair inside the `Arc`,
        // and the tuple pattern lends its mutex and condition variable.
        // Why:
        // Setting the boolean needs the mutex and waking others needs the condition variable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { ended, wake } = cancellation;
        // ```
        let (lock, wake) = &*self.shared;
        // What:
        // `lock.lock()` returns `Result<MutexGuard<bool>, PoisonError<_>>`;
        // the `match` takes the guard from `Ok`,
        // and from a poisoned lock takes the inner guard so one panic does not stop ending children.
        // Why:
        // Ending children must work even if another reader failed while holding the lock.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = lock;
        // ```
        let mut ended = match lock.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        // What:
        // `*ended = true` writes through the guard into the shared boolean.
        // Why:
        // Every reader checks this flag before and while it waits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ended.value = true;
        // ```
        *ended = true;
        // What:
        // `wake.notify_all()` wakes every thread waiting on the condition variable.
        // Why:
        // Each reader returns without waiting for its poll interval.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // wake.notifyAll();
        // ```
        wake.notify_all();
    }

    /// What:
    /// Says whether the caller has ended the children.
    /// Why:
    /// A reader checks this before starting another command and before returning a result.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function isEnded(): boolean
    /// ```
    pub fn is_ended(&self) -> bool {
        // What:
        // `&*self.shared` borrows the shared pair.
        // Why:
        // Only the boolean inside the mutex is read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { lock } = cancellation;
        // ```
        let (lock, _wake) = &*self.shared;
        // What:
        // `lock.lock()` takes the guard, accepting a poisoned guard through `into_inner`.
        // Why:
        // The flag is read even after another thread panicked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = lock;
        // ```
        let guard = match lock.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        // What:
        // `*guard` reads the boolean behind the guard.
        // Why:
        // Its value is the answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return ended.value;
        // ```
        return *guard;
    }

    /// What:
    /// Sleeps until the switch ends or `limit` passes.
    /// Why:
    /// A waiting command wakes immediately on a cancel and otherwise checks its child and deadline at most one poll interval apart.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function waitFor(limitMs: number): void
    /// ```
    pub(crate) fn wait_for(
        &self,
        limit: Duration,
    ) {
        // What:
        // `&*self.shared` borrows the shared pair for a wait.
        // Why:
        // `wait_timeout` needs both the mutex and the condition variable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { lock, wake } = cancellation;
        // ```
        let (lock, wake) = &*self.shared;
        // What:
        // The `match` takes the guard from `lock.lock()`,
        // recovering the inner guard from a poisoned lock.
        // Why:
        // A panic elsewhere must not leave this wait stuck.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const guard = lock;
        // ```
        let guard = match lock.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        // What:
        // `wake.wait_timeout(guard, limit)` releases the lock while sleeping and returns both the guard
        // and whether the wait timed out.
        // Why:
        // The parameter names both outputs,
        // and the guard is dropped when the call returns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // JavaScript has no direct condition variable; a promise with a timer serves this role.
        // ```
        let (guard_after_wait, _timed_out) = match wake.wait_timeout(guard, limit) {
            Ok(result) => result,
            Err(poisoned) => poisoned.into_inner(),
        };
        // What:
        // `drop(guard_after_wait)` releases the mutex right away.
        // Why:
        // The caller only wanted to wait;
        // it holds no lock after the wait.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // The lock is released when the wait finishes.
        // ```
        drop(guard_after_wait);
    }
}

/// What:
/// Builds a switch with no child ended yet,
/// as `ChildCancellation::new` does.
/// Why:
/// A value that can be made with no arguments follows Rust's `Default` convention.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ChildCancellation.default()
/// ```
impl Default for ChildCancellation {
    /// What:
    /// Returns `ChildCancellation::new()`.
    /// Why:
    /// The switch has no state beyond its empty initial flag.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return new ChildCancellation();
    /// ```
    fn default() -> Self {
        // What:
        // `Self::new()` builds a fresh unended switch and returns it as the tail expression.
        // Why:
        // The default has the same state as `new`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new ChildCancellation();
        // ```
        return Self::new();
    }
}
