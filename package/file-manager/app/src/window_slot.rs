//! One-window activation slot for the GTK application.
//!
//! Stores the open top-level window and the strip controller keeping its pane state alive.
//! A second activation presents that window instead of building another one.
//! Closing the window drops the controller.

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
pub struct WindowSlot<T> {
    /// The open window and its controller when present.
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
    pub fn new() -> Self {
        return Self {
            current: RefCell::new(None),
        };
    }

    /// What:
    ///  present the open window through `present`,
    ///  returning whether one was open.
    /// Why:
    ///  a repeated activation must raise the existing window instead of minting a
    ///  second controller that is never removed.
    pub fn present_open(
        &self,
        present: fn(&T),
    ) -> bool {
        let current = self.current.borrow();
        let Some(existing) = current.as_ref() else {
            return false;
        };
        present(existing);
        return true;
    }

    /// What:
    ///  store the newly built window and its controller.
    /// Why:
    ///  the window must own the controller so closing it drops the strip state.
    pub fn store(
        &self,
        value: T,
    ) {
        let _ = self.current.borrow_mut().replace(value);
    }

    /// What:
    ///  forget the closed window so its controller drops.
    /// Why:
    ///  a closed window's strip widgets and thumbnail thread must not live for the process lifetime.
    pub fn close(&self) {
        let _ = self.current.borrow_mut().take();
    }
}

/// What:
///  default-construct an empty activation slot.
/// Why:
///  clippy asks for `Default` beside `new`,
///  and callers may default-construct the slot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new WindowSlot();
/// ```
impl<T> Default for WindowSlot<T> {
    /// What:
    ///  return an empty slot through `new`.
    /// Why:
    ///  both constructors share the same empty initial state.
    fn default() -> Self {
        return Self::new();
    }
}

/// Unit tests for the single-window activation slot.
#[cfg(test)]
#[path = "window_slot_tests.rs"]
mod tests;
