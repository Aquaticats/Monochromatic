//! The pause gate of the background true-peak sweep (D107,
//! D84).
//!
//! D26 keeps a Pause and Resume control for the analysis,
//! read as a temporary pause that does not make analysis optional (D84).
//! The control lives on the system indicator (`analysis_notification`),
//! and this gate is what it pauses:
//! every sweep worker asks the gate for admission before it claims the next track,
//! so a pause stops new claims at once,
//! a track already being decoded finishes,
//! and a resume wakes the parked workers.
//! `close` ends the gate for good at shutdown,
//! so parked workers leave instead of waiting for a resume that cannot come.

/// Imports the shared ownership,
/// lock,
/// condition variable,
/// one-time initialization and poison types of the gate.
use std::sync::{
    Arc,
    Condvar,
    Mutex,
    MutexGuard,
    OnceLock,
    PoisonError,
};

/// What:
/// `Admission` is the answer a worker gets before it claims a track.
/// Why:
/// a worker either goes on or leaves;
/// there is no third state to handle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Admission {
    /// Claim the next track.
    Proceed,
    /// The gate is closed for good;
    /// leave the loop.
    Stop,
}

/// What:
/// `GateState` is where the gate is.
/// Why:
/// `Closed` outranks `Paused`,
/// so a pause can never revive a gate that was closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GateState {
    /// The sweep runs.
    Running,
    /// The sweep waits for a resume.
    Paused,
    /// The sweep is over;
    /// waiting threads wake and stop,
    /// and a pause cannot reopen the gate.
    Closed,
}

/// What:
/// `SweepGate` is the shared pause flag with the condition workers park on.
/// Why:
/// a flag alone would make paused workers spin;
/// the condition variable parks them until resume or close.
#[derive(Debug)]
pub struct SweepGate {
    /// The state,
    /// guarded so that a pause,
    /// a resume and a close never race.
    state: Mutex<GateState>,
    /// What:
    ///     `AtomicBool` is a true or false several threads read without the lock.
    /// Why:
    ///     An eject holds the workers apart from the person's pause,
    ///     and reading threads ask it at every read.
    drive_leaving: std::sync::atomic::AtomicBool,
    /// What:
    ///     `AtomicBool` that says a quit has been asked for.
    ///     Its sibling is the `Closed` state under the lock,
    ///     which a worker reads by admission;
    ///     this copy lets each piece wait read the answer without taking the lock.
    /// Why:
    ///     every new measuring read asks whether the player is quitting,
    ///     and that check runs beside every small read of a file.
    quitting: std::sync::atomic::AtomicBool,
    /// Parks the sweep threads until a resume or a close.
    wake: Condvar,
}

/// What:
/// `SHARED` is the gate the app's sweeps use.
/// Why:
/// the pause comes from the indicator and the sweeps start from the controller,
/// which share no other object;
/// tests build their own gates and never touch this one.
static SHARED: OnceLock<Arc<SweepGate>> = OnceLock::new();

/// What:
/// `new_shared_gate` makes the one gate that the whole process shares.
/// Why:
/// the shared slot is filled by the first caller,
/// and the filling step is a function with no state of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const newSharedGate = (): SweepGate => new SweepGate();
/// ```
fn new_shared_gate() -> Arc<SweepGate> {
    return Arc::new(SweepGate::new());
}

/// Methods of `SweepGate`.
impl SweepGate {
    /// What:
    /// `new` builds a running gate.
    /// Why:
    /// a sweep that nobody paused must not wait.
    pub fn new() -> SweepGate {
        return SweepGate {
            state: Mutex::new(GateState::Running),
            wake: Condvar::new(),
            drive_leaving: std::sync::atomic::AtomicBool::new(false),
            // What: the flag starts false: no quit has been asked for yet.
            // Why: a running player measures normally.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // quitting: false
            // ```
            quitting: std::sync::atomic::AtomicBool::new(false),
        };
    }

    /// What:
    /// `shared` returns the app-wide gate,
    /// making it on first use.
    /// Why:
    /// see `SHARED`.
    pub fn shared() -> Arc<SweepGate> {
        return Arc::clone(SHARED.get_or_init(new_shared_gate));
    }

    /// What:
    /// `lock` takes the state lock and ignores poisoning.
    /// Why:
    /// the state is one enum that every writer replaces whole,
    /// so a panic elsewhere cannot leave it half-written.
    fn lock(&self) -> MutexGuard<'_, GateState> {
        return self.state.lock().unwrap_or_else(PoisonError::into_inner);
    }

    /// What:
    /// `set_paused` pauses (`true`) or resumes (`false`) the sweep;
    /// a closed gate stays closed.
    /// Why:
    /// resume must wake every parked worker,
    /// and a late resume after shutdown must not reopen the gate.
    pub fn set_paused(
        &self,
        paused: bool,
    ) {
        let mut state = self.lock();
        if *state == GateState::Closed {
            tracing::debug!(paused, "sweep pause change ignored: the gate is closed");
            return;
        }
        let next = if paused {
            GateState::Paused
        } else {
            GateState::Running
        };
        if *state != next {
            tracing::info!(paused, "sweep gate changed");
            *state = next;
            self.wake.notify_all();
        }
    }

    /// What:
    /// `is_paused` is true while workers are held back.
    /// Why:
    /// callers and tests read the state without parking.
    pub fn is_paused(&self) -> bool {
        return *self.lock() == GateState::Paused;
    }

    /// Hold the workers while the drive is being ejected,
    /// or let them go on.
    /// What:
    ///     the lock is taken although the flag does not need it,
    ///     so that a worker cannot fall asleep between its look at the flag and the wake.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setDriveLeaving(leaving: boolean): void
    /// ```
    pub fn set_drive_leaving(
        &self,
        leaving: bool,
    ) {
        let _state = self.lock();
        // What: `store` writes the flag; `Release` makes the write seen by a thread that reads it next.
        self.drive_leaving
            .store(leaving, std::sync::atomic::Ordering::Release);
        self.wake.notify_all();
        if leaving {
            crate::what_is_heard_goes_first::HeardFirst::shared().wake_waiters();
        }
    }

    /// Whether the drive is being ejected.
    pub fn is_drive_leaving(&self) -> bool {
        return self
            .drive_leaving
            .load(std::sync::atomic::Ordering::Acquire);
    }

    /// What:
    /// `close` ends the gate for good and wakes every parked worker and waiting piece.
    /// Why:
    /// at shutdown a paused sweep would otherwise keep its coordinator waiting on workers that never wake,
    /// and a measuring read that already passed its turn must not start the next piece.
    pub fn close(&self) {
        let mut state = self.lock();
        tracing::info!("sweep gate closed");
        *state = GateState::Closed;
        // What: `store` writes true into the quit flag, `Release` publishing it to every reader.
        // Why: no new measuring read may start once a quit is asked for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.quitting = true;
        // ```
        self.quitting
            .store(true, std::sync::atomic::Ordering::Release);
        self.wake.notify_all();
        // What: wake threads waiting for the sign of what is heard to lower.
        // Why: a header reader already waiting is then free to see the quit and stop before its next read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // HeardFirst.shared().wakeWaiters();
        // ```
        crate::what_is_heard_goes_first::HeardFirst::shared().wake_waiters();
    }

    /// What:
    /// `is_quitting` says whether a quit was asked for and the gate closed.
    /// Why:
    /// every new measuring read checks this before it asks the drive.
    pub fn is_quitting(&self) -> bool {
        // What: `load` reads the flag, `Acquire` seeing everything written before it was raised.
        // Why: a read that sees true starts nothing more.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.quitting;
        // ```
        return self.quitting.load(std::sync::atomic::Ordering::Acquire);
    }

    /// What:
    /// `admit` blocks while the gate is paused,
    /// then says whether to claim the next track.
    /// Why:
    /// this is the check before each cursor claim;
    /// a track already claimed is not interrupted.
    pub fn admit(&self) -> Admission {
        let mut state = self.lock();
        while *state == GateState::Paused
            || (*state != GateState::Closed && self.is_drive_leaving())
        {
            tracing::debug!("sweep worker parked: the gate is paused");
            state = self
                .wake
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
        return match *state {
            GateState::Closed => Admission::Stop,
            GateState::Running | GateState::Paused => Admission::Proceed,
        };
    }
}

/// Methods of the default gate.
impl Default for SweepGate {
    /// What:
    /// `default` builds a running gate.
    /// Why:
    /// clippy's `new_without_default`.
    fn default() -> Self {
        return SweepGate::new();
    }
}

/// Unit tests in `sweep_gate_tests.rs`,
///  pulled in at this point.
#[cfg(test)]
#[path = "sweep_gate_tests.rs"]
mod tests;
