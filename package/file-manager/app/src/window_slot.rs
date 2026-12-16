//! One-window activation slot for the GTK application.
//!
//! Stores the open top-level window together with the strip controller that keeps its
//! pane state and thumbnail worker alive, so a second activation presents that window
//! instead of building another one, and closing the window drops the controller.

/// What:
///  imports the interior-mutability cell.
/// Why:
///  activation and close callbacks mutate the slot from GTK signal handlers.
use std::cell::RefCell;

/// What:
///  holds at most one open window and its controller.
/// Why:
///  the GApplication activate signal can fire repeatedly;
///  reusing the open window avoids unreachable controllers and repeated window state.
pub(crate) struct WindowSlot<T> {
    /// The open window and its controller, if any.
    current: RefCell<Option<T>>,
}

/// What:
///  construction,
///  activation,
///  and close lifecycle for the single window slot.
/// Why:
///  keeps the one-window policy out of the GTK callback so it can be unit-tested.
impl<T> WindowSlot<T> {
    /// What:
    ///  start with no open window.
    /// Why:
    ///  the first activation builds the first window.
    pub(crate) fn new() -> Self {
        return Self {
            current: RefCell::new(None),
        };
    }

    /// What:
    ///  present the open window when there is one,
    ///  else build and store a new one.
    /// Why:
    ///  a repeated activation must raise the existing window instead of minting a
    ///  second controller that is never removed.
    pub(crate) fn activate(
        &self,
        build: impl FnOnce() -> T,
        present: impl FnOnce(&T),
    ) {
        if let Some(existing) = self.current.borrow().as_ref() {
            present(existing);
            return;
        }
        let built = build();
        let _ = self.current.borrow_mut().replace(built);
    }

    /// What:
    ///  forget the closed window so its controller drops.
    /// Why:
    ///  a closed window's strip widgets and thumbnail thread must not live for the process lifetime.
    pub(crate) fn close(&self) {
        let _ = self.current.borrow_mut().take();
    }
}

/// Unit tests for the single-window activation slot.
#[cfg(test)]
#[path = "window_slot_tests.rs"]
mod tests;
