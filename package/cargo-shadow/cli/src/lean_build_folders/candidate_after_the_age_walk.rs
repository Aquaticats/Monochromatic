//! What:
//! A place where one control may act between the last walk of a folder and the last reading of its ledger.
//! `thread_local!` gives every thread a value of its own,
//! `RefCell` lets that value be changed through a shared name,
//! `Option` is "a function or nothing",
//! and `Box<dyn FnOnce()>` is any function that is called at most once.
//! Why:
//! The stamp of a build that starts during the walk has to arrive at exactly that moment in a test.
//! It exists in test builds only.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! let hook: (() => void) | undefined
//! ```

/// What:
/// `RefCell` is a box whose content can be swapped while the box itself is only borrowed.
/// Why:
/// The stored function is put in and taken out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain mutable variable.
/// ```
use std::cell::RefCell;

thread_local! {
    /// The function the next walk on this thread is followed by.
    static HOOK: RefCell<Option<Box<dyn FnOnce()>>> = const { RefCell::new(None) };
}

/// Puts `action` after the next walk on this thread.
pub(in super::super) fn set(action: impl FnOnce() + 'static) {
    HOOK.with(|hook| return *hook.borrow_mut() = Some(Box::new(action)));
}

/// Runs and forgets the stored function,
/// when there is one.
pub(super) fn run() {
    let action: Option<Box<dyn FnOnce()>> = HOOK.with(|hook| return hook.borrow_mut().take());
    if let Some(found) = action {
        found();
    }
}
