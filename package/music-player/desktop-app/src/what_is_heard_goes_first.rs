//! One sign that says "something is about to be heard:
//! ask the drive for nothing else now".
//!
//! Whoever opens,
//! seeks or fills the sound buffer raises it and holds the guard while that lasts;
//! dropping the guard lowers it.
//! Threads that read in the background look at it between two small
//! pieces of a file,
//! not between two files.
//! A read-ahead uses it like this:
//! `let _heard = HeardFirst::shared().raise();`.

/// Import the locks of the standard library.
/// What:
///     `Arc<T>` is a shared owning pointer,
/// `Condvar` lets a thread sleep until another wakes it,
///     `Mutex<T>` lets one thread at a time touch a value,
/// `OnceLock` is a value set once,
///     and `PoisonError` is what a lock gives after a holder panicked.
/// Why:
///     The sign is shared by threads,
/// and waiting readers must sleep,
/// not spin.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a Promise that resolves when the sign is lowered.
/// ```
use std::sync::{
    Arc,
    Condvar,
    Mutex,
    OnceLock,
    PoisonError,
};

/// How often the sign was raised and how many guards hold it up now.
#[derive(Debug, Default)]
struct Raised {
    /// Guards alive.
    holders: usize,
    /// Every raise since the start,
    /// so a reader can tell that one happened while it did not look.
    times: u64,
}

/// The sign itself.
#[derive(Debug, Default)]
pub struct HeardFirst {
    /// The counts,
    /// under one lock held only to read or change them.
    raised: Mutex<Raised>,
    /// Wakes waiting readers when the last guard goes.
    lowered: Condvar,
}

/// Keeps the sign raised until it is dropped.
#[derive(Debug)]
pub struct Heard {
    /// The sign this guard holds up.
    sign: Arc<HeardFirst>,
}

/// The one sign of the program.
static SHARED: OnceLock<Arc<HeardFirst>> = OnceLock::new();

/// Raising,
/// looking and waiting.
impl HeardFirst {
    /// The sign every part of the program shares.
    pub fn shared() -> Arc<HeardFirst> {
        // What:     `get_or_init` makes the value on the first call; `Arc::clone` gives another owner of it.
        //           `Arc::default` passed as a function builds an empty sign.
        // Why:      One drive serves the whole program, so there is one sign.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return (shared ??= new HeardFirst());
        // ```
        return Arc::clone(SHARED.get_or_init(Arc::default));
    }

    /// Raises the sign;
    /// it stays up until the returned guard is dropped.
    #[must_use]
    pub fn raise(self: &Arc<HeardFirst>) -> Heard {
        // What:     lock, recovering the value if a holder panicked, and count one more guard.
        // Why:      Several raisers may overlap, for instance an opening and a buffer fill.
        let mut raised = self.raised.lock().unwrap_or_else(PoisonError::into_inner);
        raised.holders += 1;
        raised.times += 1;
        return Heard {
            sign: Arc::clone(self),
        };
    }

    /// True while any guard is alive.
    pub fn is_raised(&self) -> bool {
        return self
            .raised
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .holders
            > 0;
    }

    /// How often the sign was raised.
    pub fn times_raised(&self) -> u64 {
        return self
            .raised
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .times;
    }

    /// Make every waiter look again,
    /// after the drive began to leave.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// wakeWaiters(): void
    /// ```
    pub(crate) fn wake_waiters(&self) {
        // Holding the lock means no waiter is between its look and its sleep.
        let _raised = self.raised.lock().unwrap_or_else(PoisonError::into_inner);
        self.lowered.notify_all();
    }

    /// Sleeps until no guard is alive.
    pub fn wait_until_lowered(&self) {
        let mut raised = self.raised.lock().unwrap_or_else(PoisonError::into_inner);
        // What:     `wait` releases the lock, sleeps until woken, and takes the lock again.
        // Why:      A thread can wake without cause, so the count is checked in a loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (raised.holders > 0) await lowered;
        // ```
        // An eject ends the wait: a waiting reader may hold a file open on the drive, and its next read is refused.
        // A quit ends it too: the waiting reader then checks the quit before it asks the drive for anything.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (raised.holders > 0 && !SweepGate.shared().isDriveLeaving() && !SweepGate.shared().isQuitting()) await lowered;
        // ```
        while raised.holders > 0
            && !crate::sweep_gate::SweepGate::shared().is_drive_leaving()
            && !crate::sweep_gate::SweepGate::shared().is_quitting()
        {
            raised = self
                .lowered
                .wait(raised)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }
}

/// Lowers the sign when the guard goes,
/// however its owner ends.
impl Drop for Heard {
    /// Lowers the sign when no guard is left.
    fn drop(&mut self) {
        let mut raised = self
            .sign
            .raised
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        raised.holders -= 1;
        if raised.holders == 0 {
            self.sign.lowered.notify_all();
        }
    }
}

/// Declares the tests of the sign.
#[cfg(test)]
#[path = "what_is_heard_goes_first_tests.rs"]
mod tests;
