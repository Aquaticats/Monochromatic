//! What the window says while the system's question about notifications waits for an answer (D170),
//! and when that question is put by itself.
//!
//! The message is a row of the feedback overlay that the queue does not hold:
//! it has no action,
//! it goes with the answer,
//! with the next press in the window,
//! or after `SHOWN_AT_MOST`.
//! The question is put at the first measuring of the run that finds the window open;
//! the watch in `notification_permission` decides whether the person is asked at all.

/// Imports the cells that hold this thread's state.
use std::cell::{
    Cell,
    RefCell,
};
/// Imports lengths of time and moments.
use std::time::{
    Duration,
    Instant,
};

/// Imports the one press the window hears about from the system.
use i_slint_backend_winit::winit;
/// Imports the handle of the watch and the sentence.
use music_player::notification_permission::{
    NOTIFICATION_REASON,
    PermissionWatch,
};
/// Imports the handle's component trait,
/// which gives `window()`.
use slint::ComponentHandle;

/// Imports the window and the row type it draws.
use crate::{
    AppWindow,
    FeedbackItem,
};

/// The id the window reports a press on the row's dismiss control with.
pub(crate) const REASON_ID: &str = "notification-reason";

/// How long the message stays when nothing else ends it.
/// macOS does not say how long its request waits:
/// Apple's documentation and the framework's header name no time,
/// and a banner that slid into the notification center can be answered much later.
/// So this is the longest the player keeps any message a person reads (`visible_time_ms`).
pub(crate) const SHOWN_AT_MOST: Duration = Duration::from_secs(15);

thread_local! {
    /// `RefCell<Option<..>>` is a changeable slot that may be empty:
    /// the watch,
    /// on a system that asks.
    static WATCH: RefCell<Option<PermissionWatch>> = const { RefCell::new(None) };
    /// `Cell<bool>` is a changeable flag:
    /// this run already told the watch that it measures.
    static TOLD: Cell<bool> = const { Cell::new(false) };
    /// Measuring began while the window was minimized,
    /// so the question waits for the window.
    static HELD: Cell<bool> = const { Cell::new(false) };
    /// When the shown message ends by itself;
    /// `None` while none is shown.
    static SHOWN_UNTIL: Cell<Option<Instant>> = const { Cell::new(None) };
}

/// Keep the watch for the first measuring.
/// `Some(watch)` puts a value into the empty slot.
pub(crate) fn wire(watch: PermissionWatch) {
    WATCH.set(Some(watch));
    TOLD.set(false);
    HELD.set(false);
    SHOWN_UNTIL.set(None);
}

/// The player reported how far measuring is;
/// the first report with work left puts the question,
/// at once or when the window is next open.
/// `&AppWindow` lends the window.
pub(crate) fn measuring(
    window: &AppWindow,
    done: usize,
    total: usize,
) {
    if done >= total || TOLD.get() {
        return;
    }
    TOLD.set(true);
    if window.window().is_minimized() {
        HELD.set(true);
        return;
    }
    tell_the_watch();
}

/// The window came to the front:
/// a question that waited for it is put now.
pub(crate) fn window_came(window: &AppWindow) {
    if HELD.get() && !window.window().is_minimized() {
        HELD.set(false);
        tell_the_watch();
    }
}

/// `with_borrow` reads the slot and hands it to the function named.
fn tell_the_watch() {
    WATCH.with_borrow(report_measuring);
}

/// Report to the watch in the slot;
/// `if let Some` runs where there is one.
fn report_measuring(slot: &Option<PermissionWatch>) {
    if let Some(watch) = slot {
        watch.measuring();
    }
}

/// When a message shown now ends by itself.
fn end_from_now() -> Instant {
    return Instant::now() + SHOWN_AT_MOST;
}

/// The watch says a question started (`true`) or was answered (`false`).
pub(crate) fn asking(
    window: &AppWindow,
    waiting: bool,
) {
    // `then(..)` gives the value only when the flag is true, else nothing.
    SHOWN_UNTIL.set(waiting.then(end_from_now));
    crate::ui_overlays::project(window);
}

/// Take the message away,
/// if one is shown.
pub(crate) fn take_away(window: &AppWindow) {
    if SHOWN_UNTIL.take().is_some() {
        crate::ui_overlays::project(window);
    }
}

/// The overlay's timer:
/// `now` is past the end of a shown message.
pub(crate) fn expire(
    window: &AppWindow,
    now: Instant,
) {
    // `matches!(.. if ..)` is true when there is a moment and it passed the test.
    if matches!(SHOWN_UNTIL.get(), Some(until) if now >= until) {
        take_away(window);
    }
}

/// The row to draw,
/// while a message is shown.
/// `Option<FeedbackItem>` is "a row or nothing".
pub(crate) fn item() -> Option<FeedbackItem> {
    SHOWN_UNTIL.get()?;
    return Some(FeedbackItem {
        id: REASON_ID.into(),
        text: NOTIFICATION_REASON.into(),
        // The Undo and notice pill's look.
        kind: 1,
        action_label: "".into(),
        dismissible: true,
    });
}

/// Whether a window event is a press:
/// a mouse button,
/// a key or a finger going down.
/// `matches!` is true when the value has one of the shapes listed.
pub(crate) fn is_press(event: &winit::event::WindowEvent) -> bool {
    /// The shapes of the events that are a press.
    use winit::event::{
        ElementState,
        KeyEvent,
        Touch,
        TouchPhase,
        WindowEvent,
    };
    return matches!(
        event,
        WindowEvent::MouseInput {
            state: ElementState::Pressed,
            ..
        } | WindowEvent::KeyboardInput {
            event: KeyEvent {
                state: ElementState::Pressed,
                repeat: false,
                ..
            },
            is_synthetic: false,
            ..
        } | WindowEvent::Touch(Touch {
            phase: TouchPhase::Started,
            ..
        })
    );
}

/// Tests with a played system.
#[cfg(test)]
#[path = "ui_notification_reason_tests.rs"]
mod tests;
