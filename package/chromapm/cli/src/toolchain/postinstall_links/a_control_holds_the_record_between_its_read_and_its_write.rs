//! What:
//! The one instant of a read-merge-write of the record of postinstall links,
//! between the read and the write,
//! which a control can hold for a while.
//! Why:
//! Two runs that each add a link both read the record as it was,
//! each merge their own link,
//! and the second write drops the first's addition;
//! that is the loss the record's lock exists to prevent,
//! and it happens inside a window of two file system calls,
//! so no control can stand in it by racing (the same reason
//! `sync/a_control_holds_the_instant_between_the_two_steps` exists).
//! A control's own step runs at that instant,
//! in this thread,
//! and what it does there is what a second run would find.
//! A shipped build holds no way to stand there:
//! every read below is compiled out of a build that is not a test,
//! the shape `doc/decision/cli-git-test-only-switches-compiled-out-of-release.md` chose.
//! Nothing here is read from the environment at all,
//! so no `Environment=` line and no shell can plant it:
//! a control plants one for its own thread and one run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // a-control-holds-the-record-between-its-read-and-its-write.ts
//! function holdingTheNextRecord(howLong: number): HoldGuard;  // tests only
//! function reachedTheInstantAfterTheRecordWasRead(): void;    // nothing in a shipped build
//! ```

/// Imports the cell a control's hold lives in.
#[cfg(test)]
use std::cell::RefCell;

#[cfg(test)]
thread_local! {
    /// The step this thread's next read-merge-write of the record runs at the instant between its read and its write.
    static HELD: RefCell<Option<Box<dyn FnOnce()>>> = const { RefCell::new(None) };
}

/// What:
/// The release of a hold,
/// taken by the guard `holding_the_next_record` answers.
/// Why:
/// A control's failing assertion raises a panic,
/// which skips the line that would forget the hold,
/// and a hold left behind would hold the next read-merge-write on this thread for a while.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HoldGuard { [Symbol.dispose]() { clearTheHold(); } }
/// ```
#[cfg(test)]
#[derive(Debug)]
pub(crate) struct HoldGuard;

/// The release of a hold.
#[cfg(test)]
impl Drop for HoldGuard {
    /// What:
    /// Forgets the hold this thread planted,
    /// which is the one release a control's body must reach however it leaves.
    /// Why:
    /// The drop is the only place that runs on the way out of a panic.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// [Symbol.dispose]() { HELD.set(undefined); }
    /// ```
    fn drop(&mut self) {
        HELD.with(|cell| {
            cell.replace(None);
        });
    }
}

/// What:
/// Plants the step `acts` for the next read-merge-write of this thread,
/// and answers the guard that forgets it when the control's body leaves,
/// however it leaves.
/// Why:
/// A control asks for the instant it means and nothing else,
/// the thread is where its own run goes through that write,
/// and the guard means a failed assertion cannot hold another test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdingTheNextRecord(acts: () => void): HoldGuard {
///   HELD.set(acts);
///   return new HoldGuard();
/// }
/// ```
#[cfg(test)]
pub(crate) fn holding_the_next_record(acts: Box<dyn FnOnce()>) -> HoldGuard {
    HELD.with(|cell| {
        cell.replace(Some(acts));
    });
    return HoldGuard;
}

/// What:
/// Runs the step a control planted when there is one,
/// which is the instant a second run's read would slip into.
/// Why:
/// The step stands between the read and the write,
/// so a control shows what a second run finds there,
/// the record's lock included.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reachedTheInstantAfterTheRecordWasRead(): void { const held = HELD.get(); HELD.set(undefined); held?.(); }
/// ```
#[cfg(test)]
pub(super) fn reached_the_instant_after_the_record_was_read() {
    let held: Option<Box<dyn FnOnce()>> = HELD.with(|cell| {
        return cell.replace(None);
    });
    if let Some(acts) = held {
        acts();
    }
}

/// The same instant in a shipped build:
/// nothing waits there.
#[cfg(not(test))]
pub(super) fn reached_the_instant_after_the_record_was_read() {}
