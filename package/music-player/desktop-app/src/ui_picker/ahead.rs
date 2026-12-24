//! Making a large list ready while the picker is closed.
//!
//! What:
//! a new list starts a rest of the window,
//! and when it runs out the list is made on the other thread.
//! Why:
//! a large list takes a tenth of a second and more to measure,
//! which a person who opens the picker would see as an empty pane.

/// The list the timer waits to make.
use std::cell::RefCell;

/// Gives the window handle its weak form.
use slint::ComponentHandle;

/// The window the list is made for.
use crate::AppWindow;

/// What the picker holds and how it makes a list.
use super::{
    INLINE_FOLDERS,
    PENDING,
    PickerBuilt,
    build,
    held_list,
    wanted_now,
};

/// How long the window rests after a new list before it is made,
/// so a list that is replaced at once is never made.
/// A choice,
/// not a measurement:
/// long enough for lists that follow each other,
/// short against the time until a person opens the picker.
const REST: std::time::Duration = std::time::Duration::from_millis(500);

thread_local! {
    /// The list the rest timer is waiting to make.
    static RESTING_FOR: RefCell<Option<PickerBuilt>> = const { RefCell::new(None) };
    /// Runs out when the window has rested after a new list.
    static RESTING: &'static slint::Timer = Box::leak(Box::new(slint::Timer::default()));
}

/// This thread's rest timer.
fn resting() -> &'static slint::Timer {
    return RESTING.with(Clone::clone);
}

/// Forgets a list that was waiting for the window to rest.
pub(super) fn stop_resting() {
    RESTING_FOR.set(None);
    resting().stop();
}

/// Which list the other thread is making.
fn list_being_made(pending: &super::Pending) -> Option<PickerBuilt> {
    let (making, _receive) = pending.as_ref()?;
    return Some(making.clone());
}

/// Whether this list is already waiting for the rest to end,
/// or already being made.
fn is_on_its_way(wanted: &PickerBuilt) -> bool {
    let waiting: bool = match RESTING_FOR.with_borrow(Clone::clone) {
        Some(list) => list == *wanted,
        None => false,
    };
    if waiting {
        return true;
    }
    return match PENDING.with_borrow(list_being_made) {
        Some(list) => list == *wanted,
        None => false,
    };
}

/// Starts the rest after which a large list is made with the picker closed.
/// A list already on its way keeps its time;
/// another list starts the rest again,
/// so a list that is replaced meanwhile is never made.
/// A small list is made when the picker opens,
/// in the same frame.
pub(super) fn make_ahead(app: &AppWindow) {
    let (wanted, built): (PickerBuilt, bool) = wanted_now();
    let (_pages, _names, folders) = held_list();
    if built || folders <= INLINE_FOLDERS {
        stop_resting();
        return;
    }
    if is_on_its_way(&wanted) {
        return;
    }
    RESTING_FOR.set(Some(wanted));
    let window = app.as_weak();
    resting().start(slint::TimerMode::SingleShot, REST, move || {
        if let Some(shown) = window.upgrade() {
            make_rested(&shown);
        }
    });
}

/// Makes the held list once the window has rested.
/// While another list is still being made this does nothing,
/// and that one's arrival starts the rest again.
fn make_rested(app: &AppWindow) {
    RESTING_FOR.set(None);
    let (wanted, built): (PickerBuilt, bool) = wanted_now();
    if !built {
        build(app, wanted);
    }
}
