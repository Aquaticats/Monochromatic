//! Recovering a mutex whose previous holder panicked.
//!
//! What:
//! `lock_recovering_from_poison` takes a mutex guard even when the mutex is poisoned,
//! and logs that the poison was found.
//! Why:
//! a panic in one holder must not make the guarded state vanish for every later caller;
//! the state behind these locks is plain lists,
//! sets and counters that stay readable after a panic.

/// Imports the mutex and guard types used by the recovery helper.
use std::sync::{
    Mutex,
    MutexGuard,
};

/// What:
/// `lock_recovering_from_poison` locks `mutex`;
/// a poisoned lock is logged at warn and its guard recovered through the poison error.
/// Why:
/// callers keep their state instead of dropping work after another thread panicked,
/// and the log names why the state was taken from a poisoned lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lockRecoveringFromPoison<T>(mutex: Mutex<T>): Guard<T> {
///   try { return mutex.lock(); } catch (poisoned) { log.warn(poisoned); return poisoned.intoInner(); }
/// }
/// ```
pub fn lock_recovering_from_poison<T>(
    mutex: &Mutex<T>,
) -> MutexGuard<'_, T> {
    return match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => {
            tracing::warn!(error = %poisoned, "mutex lock was poisoned; recovering the guarded state");
            poisoned.into_inner()
        }
    };
}

/// Unit tests of `mutex_poison_recovery`,
/// in the sidecar file `mutex_poison_recovery_tests.rs`.
/// Role of the module:
/// recovering a mutex whose previous holder panicked.
#[cfg(test)]
#[path = "mutex_poison_recovery_tests.rs"]
mod tests;
