//! What:
//! The one instant of a retirement,
//! between the judgement of the launcher and the question it asks the lock on disk,
//! which a control can stand in.
//! Why:
//! The owner's answer of 2026-11-15 is "read again before each deletion",
//! and a control has to show that a run which publishes a lock declaring the name in that instant keeps the launcher:
//! nothing else can put a declaration there (the launcher lock keeps every other run of this tool out of the folder),
//! so no test can reach the instant by racing.
//! A shipped build holds no way to stand there:
//! every read below is compiled out of a build that is not a test,
//! the shape `doc/decision/cli-git-test-only-switches-compiled-out-of-release.md` chose.
//! Nothing here is read from the environment at all,
//! so no `Environment=` line and no shell can plant it:
//! a control plants one for its own thread and one removal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // a-control-holds-the-instant-before-the-lock-is-asked.ts
//! function holdingTheNextRemoval(acts: () => void): HoldGuard;  // tests only
//! function reachedTheInstantBeforeTheLockIsAsked(scope: Scope): void;  // nothing in a shipped build
//! ```

/// Imports the cell a control's hold lives in.
#[cfg(test)]
use std::cell::RefCell;

/// Imports the scope of the tree the run retires in,
/// which a control's own step writes this scope's lock with.
use super::super::scope::Scope;

#[cfg(test)]
thread_local! {
    /// The step this thread's next retirement runs before it asks the lock on disk.
    static HELD: RefCell<Option<Box<dyn FnOnce(&Scope)>>> = const { RefCell::new(None) };
}

/// What:
/// The release of a hold,
/// taken by the guard `holding_the_next_removal` answers.
/// Why:
/// A control's failing assertion raises a panic,
/// which skips the line that would forget the hold,
/// and a hold left behind would run its step in the next removal on this thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HoldGuard { [Symbol.dispose]() { HELD.set(undefined); } }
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
/// Plants the step `acts` for the next retirement of this thread,
/// and answers the guard that forgets it when the control's body leaves,
/// however it leaves.
/// Why:
/// A control asks for the instant it means and nothing else,
/// the thread is where its own removal goes through that question,
/// and the guard means a failed assertion cannot plant a step in another test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function holdingTheNextRemoval(acts: (scope: Scope) => void): HoldGuard {
///   HELD.set(acts);
///   return new HoldGuard();
/// }
/// ```
#[cfg(test)]
pub(crate) fn holding_the_next_removal(acts: Box<dyn FnOnce(&Scope)>) -> HoldGuard {
    HELD.with(|cell| {
        cell.replace(Some(acts));
    });
    return HoldGuard;
}

/// What:
/// Runs the step a control planted when there is one,
/// which is the instant between the judgement and the lock's own read.
/// Why:
/// The step stands there so a control can publish a lock declaring the name and show what the removal does with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reachedTheInstantBeforeTheLockIsAsked(scope: Scope): void { const held = HELD.get(); HELD.set(undefined); held?.(scope); }
/// ```
#[cfg(test)]
pub(super) fn reached_the_instant_before_the_lock_is_asked(scope: &Scope) {
    let held: Option<Box<dyn FnOnce(&Scope)>> = HELD.with(|cell| {
        return cell.replace(None);
    });
    if let Some(acts) = held {
        acts(scope);
    }
}

/// The same instant in a shipped build:
/// nothing else happens there.
#[cfg(not(test))]
pub(super) fn reached_the_instant_before_the_lock_is_asked(_scope: &Scope) {}
