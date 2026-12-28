//! Where the keyboard is when a message that holds it goes.
//!
//! What:
//! window tests with real key presses:
//! a message is reached with Tab,
//! then it is dismissed,
//! acted on,
//! replaced or left to its time.
//! Why:
//! Slint keeps no focused element when the focused one is destroyed,
//! and then no key reaches the window,
//! which only a window test shows.

use i_slint_backend_testing::{
    AccessibleLiveness,
    AccessibleRole,
    ElementHandle,
};
use slint::ComponentHandle;
use slint::platform::WindowEvent;

use crate::AppWindow;
use crate::ui_test_support::{
    chord,
    focus_label,
    focused_accessible,
    fresh_window_at,
    load_library,
    settle,
    tap,
};

/// A window with the library shown and the messages' callbacks wired as the application wires them.
fn window() -> AppWindow {
    let (app, _host) = fresh_window_at(1280.0, 800.0);
    crate::ui_overlays::wire_messages(&app);
    load_library(&app);
    return app;
}

/// Presses Tab until the control called `label` holds the keyboard,
/// and returns the name of the element it was reached from.
fn tab_to(
    app: &AppWindow,
    label: &str,
) -> String {
    let mut before: String = focus_label(app);
    for _ in 0..60 {
        tap(app, "Tab");
        let now: String = focus_label(app);
        if now == label {
            return before;
        }
        before = now;
    }
    panic!("Tab never reached {label}");
}

/// Lets the keyboard be given back,
/// which takes turns of the event loop.
fn turns() {
    for _ in 0..4 {
        settle();
    }
}

/// Whether a shortcut still reaches the window:
/// the Search page opens.
fn a_shortcut_works(app: &AppWindow) -> bool {
    chord(app, &["Ctrl"], "f");
    return app.get_route() == crate::ui_screen_view::Route::Search.to_int();
}

/// What:
/// the text of a message is marked as one to be read when it appears.
/// Why:
/// the message goes by itself,
/// and Orca said nothing of an ordinary text that came and went.
#[test]
fn a_screen_reader_is_told_of_a_message_when_it_comes() {
    let app = window();
    crate::ui_overlays::show_notice(&app, "Copied");
    settle();
    let texts: Vec<ElementHandle> =
        ElementHandle::find_by_accessible_label(&app, "Copied").collect();
    assert_eq!(texts.len(), 1, "one text says the message");
    assert_eq!(
        texts[0].accessible_live_region(),
        Some(AccessibleLiveness::Polite)
    );
}

/// What:
/// Tab reaches both buttons of a message,
/// and each is what a screen reader is given as the focused element.
/// Why:
/// the message goes by itself after a few seconds,
/// so a person who does not see it has to hear that the keyboard is on Undo.
#[test]
fn both_buttons_of_a_message_are_named_when_the_keyboard_reaches_them() {
    let app = window();
    crate::ui_overlays::show_undo(
        &app,
        "Moved to trash",
        std::path::PathBuf::from("/nonexistent-library/a"),
    );
    settle();
    let _came_from: String = tab_to(&app, "feedback-action");
    assert_eq!(
        focused_accessible(&app),
        (AccessibleRole::Button, Some("Undo".to_owned()))
    );
    tap(&app, "Tab");
    assert_eq!(focus_label(&app), "feedback-dismiss");
    assert_eq!(
        focused_accessible(&app),
        (AccessibleRole::Button, Some("Dismiss".to_owned()))
    );
}

#[test]
fn dismissing_a_message_from_the_keyboard_returns_the_keyboard_to_where_it_was() {
    let app = window();
    crate::ui_overlays::show_error(&app, "Something failed");
    settle();
    let came_from: String = tab_to(&app, "feedback-dismiss");
    tap(&app, "Enter");
    turns();
    assert_eq!(focus_label(&app), came_from);
    assert!(a_shortcut_works(&app));
}

#[test]
fn a_message_reached_backwards_from_nowhere_hands_the_keyboard_to_the_pages_first_stop() {
    let app = window();
    crate::ui_overlays::show_notice(&app, "Copied");
    settle();
    chord(&app, &["Shift"], "Backtab");
    assert_eq!(focus_label(&app), "feedback-dismiss");
    tap(&app, "Enter");
    turns();
    assert_eq!(focus_label(&app), "open-pill");
}

#[test]
fn a_message_that_holds_the_keyboard_does_not_go_by_itself_even_behind_another_window() {
    let app = window();
    crate::ui_overlays::show_error(&app, "Something failed");
    settle();
    let came_from: String = tab_to(&app, "feedback-dismiss");
    assert_eq!(
        crate::ui_overlays::first_message_expires_in_ms(),
        None,
        "a held error has no time to run out"
    );
    app.window()
        .dispatch_event(WindowEvent::WindowActiveChanged(false));
    turns();
    assert_eq!(crate::ui_overlays::first_message_expires_in_ms(), None);
    app.window()
        .dispatch_event(WindowEvent::WindowActiveChanged(true));
    turns();
    assert_eq!(focus_label(&app), "feedback-dismiss");
    // Leaving it starts its time again.
    chord(&app, &["Shift"], "Backtab");
    turns();
    assert_eq!(focus_label(&app), came_from);
    assert!(crate::ui_overlays::first_message_expires_in_ms().is_some());
}

#[test]
fn a_message_that_goes_above_the_held_one_leaves_the_keyboard_on_its_message() {
    let app = window();
    crate::ui_overlays::show_notice(&app, "Above");
    crate::ui_overlays::show_error(&app, "Below");
    settle();
    let _came_from: String = tab_to(&app, "feedback-dismiss");
    tap(&app, "Tab");
    turns();
    assert_eq!(focus_label(&app), "feedback-dismiss");
    let held: slint::SharedString = app.global::<crate::Focus>().get_message_id();
    assert!(held.starts_with("error"), "{held}");
    // The notice's time runs out while the keyboard is on the error below it.
    app.invoke_feedback_dismiss("notice-1".into());
    turns();
    assert_eq!(app.global::<crate::Focus>().get_message_id(), held);
    assert_eq!(focus_label(&app), "feedback-dismiss");
    assert!(a_shortcut_works(&app));
}

#[test]
fn a_message_replaced_by_one_without_its_control_hands_the_keyboard_back() {
    let app = window();
    crate::ui_overlays::show_undo(
        &app,
        "Moved to trash",
        std::path::PathBuf::from("/nonexistent-library/a"),
    );
    settle();
    let came_from: String = tab_to(&app, "feedback-action");
    // A newer Undo keeps the card and its action, and the keyboard with them.
    crate::ui_overlays::show_undo(
        &app,
        "Moved another to trash",
        std::path::PathBuf::from("/nonexistent-library/b"),
    );
    turns();
    assert_eq!(focus_label(&app), "feedback-action");
    // Its action destroys the card.
    tap(&app, "Enter");
    turns();
    assert_eq!(focus_label(&app), came_from);
    assert!(a_shortcut_works(&app));
}
