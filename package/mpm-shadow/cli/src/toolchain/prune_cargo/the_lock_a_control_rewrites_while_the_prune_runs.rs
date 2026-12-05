//! What:
//! The one rewrite of a known lock that a control makes while a prune runs,
//! in the window between the read the plan was made from and the deletion.
//! Why:
//! A lock that gains a row inside that window is the state issue 6381 is about,
//! and no fixture can pose it from outside the pass:
//! the pass reads the locks and deletes the version directories in one call,
//! and the only program it starts in between is `git`,
//! whose answer a fixture already gives.
//! So a control names the write the state is made of,
//! and the read taken again before a deletion makes it before it opens any lock.
//! Tests in one binary may run at the same time,
//! so the write belongs to the test thread that armed it and to no other.
//! A caller imports from `prune_cargo` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-lock-a-control-rewrites-while-the-prune-runs.ts
//! export function theLockAControlRewritesWhileThePruneRuns(rewrite: () => void): { [Symbol.dispose](): void };
//! export function theRewriteAControlArmed(): (() => void) | undefined;
//! ```

/// What:
/// The rewrite this test thread's next read of the known locks makes before it opens a lock,
/// or nothing when no control armed one.
/// Why:
/// The write has to happen after the read the plan was made from and before the read taken again at a deletion site,
/// and a hook the deletion site runs first is the only moment in the pass that is certainly inside that window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theRewriteAControlArmed: (() => void) | undefined = undefined;
/// ```
#[cfg(test)]
thread_local! {
    // The rewrite of the test thread reading now, when a control armed one.
    static THE_REWRITE_A_CONTROL_ARMED: std::cell::RefCell<Option<Box<dyn Fn()>>> =
        const { std::cell::RefCell::new(None) };
}

/// What:
/// Puts this test thread under `rewrite` until the guard drops.
/// Why:
/// A control that rewrites a lock has to put the hook back even when an assertion fails,
/// so the next test on the same thread arms nothing by accident.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLockAControlRewritesWhileThePruneRuns(rewrite: () => void): { [Symbol.dispose](): void } {
///   arm(rewrite);
///   return { [Symbol.dispose]: () => disarm() };
/// }
/// ```
#[cfg(test)]
pub(in crate::toolchain) fn the_lock_a_control_rewrites_while_the_prune_runs(
    rewrite: Box<dyn Fn()>
) -> TheRewriteAControlArmedGuard {
    // What: the rewrite this thread's reads make from now on, which every read runs once.
    // Why: a control arms one rewrite for a state that is one file's content, and a second run of it writes the same
    //  bytes again, so the hook stays armed until the guard drops rather than spending itself on the first read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // THE_REWRITE_A_CONTROL_ARMED = rewrite;
    // ```
    THE_REWRITE_A_CONTROL_ARMED.with(|held| {
        *held.borrow_mut() = Some(rewrite);
    });
    // What: the handle that puts the thread back when the control ends.
    // Why: a control's assertion may fail, and the thread is reused by the next test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { [Symbol.dispose]: () => { THE_REWRITE_A_CONTROL_ARMED = undefined; } };
    // ```
    return TheRewriteAControlArmedGuard;
}

/// What:
/// The handle that clears the rewrite this test thread armed.
/// Why:
/// The next test on this thread reads the machine's own files again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheRewriteAControlArmedGuard = { [Symbol.dispose](): void };
/// ```
#[cfg(test)]
pub(in crate::toolchain) struct TheRewriteAControlArmedGuard;

/// Clears the armed rewrite when the guard leaves.
#[cfg(test)]
impl Drop for TheRewriteAControlArmedGuard {
    /// Puts this thread's reads back on the files as they are.
    fn drop(&mut self) {
        THE_REWRITE_A_CONTROL_ARMED.with(|held| {
            *held.borrow_mut() = None;
        });
    }
}

/// What:
/// Runs the rewrite a control armed for this test thread, when one is armed.
/// Why:
/// The read taken again before a deletion is the moment the state has to be posed,
/// and a real run makes no such write, so this does nothing outside the tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRewriteAControlArmedNow(): void {
///   const armed = THE_REWRITE_A_CONTROL_ARMED;
///   if (armed !== undefined) armed();
/// }
/// ```
#[cfg(test)]
pub(super) fn the_rewrite_a_control_armed_now() {
    // What: the rewrite this thread armed, run while the cell is borrowed read-only.
    // Why: the rewrite writes a file and never touches this cell, so the borrow is not in its way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const armed = THE_REWRITE_A_CONTROL_ARMED;
    // if (armed !== undefined) armed();
    // ```
    THE_REWRITE_A_CONTROL_ARMED.with(|held| {
        let armed = held.borrow();
        if let Some(rewrite) = armed.as_ref() {
            rewrite();
        }
    });
}
