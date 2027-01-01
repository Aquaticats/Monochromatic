//! Window tests of the folded folder button opening and closing the folder names from the keyboard.
//!
//! What:
//! real Return and Space key presses on the folder button open the folder picker with the keyboard in its names and
//! close it with the keyboard back on the button,
//! while pointer presses leave the keyboard where they did before.
//! Why:
//! the button used to leave the keyboard on the window's key scope,
//! where the list keys did nothing until Escape.

/// What:
/// `Focus` reads the focus zone and ring state the tests check.
/// Why:
/// a keyboard press on the button must show the ring on the element that holds focus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Focus } from "./ui/focus.slint";
/// ```
use crate::Focus;
/// What:
/// `read_state` reads the screen state the window projects.
/// Why:
/// the folder ring lives in the screen state as well as in the window's properties.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readState } from "./ui_screen";
/// ```
use crate::ui_screen::read_state;
/// What:
/// `advance` runs the window's timers one frame at a time.
/// Why:
/// the picker focuses its newly built list one frame after it opens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { advance } from "./ui_test_support";
/// ```
use crate::ui_test_support::{
    advance,
    focus_label,
    fresh_window_at,
    load_library,
    settle,
    tap,
};
/// What:
/// `ElementHandle` finds the folder trigger's pointer target.
/// Why:
/// the pointer test clicks the same element a person clicks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { screen } from "@testing-library/dom";
/// ```
use i_slint_backend_testing::ElementHandle;
/// What:
/// `PointerEventButton` and `WindowEvent` dispatch a pointer press and release to the window.
/// Why:
/// the pointer behavior must go through the window's own input handling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PointerEventButton = "left";
/// type WindowEvent = { kind: "pointerPressed"; position: Point; button: PointerEventButton } | { kind: "pointerReleased"; position: Point; button: PointerEventButton };
/// ```
use slint::platform::{
    PointerEventButton,
    WindowEvent,
};
/// What:
/// `ComponentHandle` and `LogicalPosition` read and click the window.
/// Why:
/// tests dispatch events at the trigger's center in window coordinates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LogicalPosition = { x: number; y: number };
/// ```
use slint::{
    ComponentHandle,
    LogicalPosition,
};

/// What:
/// `folded_window` builds the narrow player window with the test library loaded.
/// Why:
/// the folder button lives in the folded layout's top row.
fn folded_window() -> crate::AppWindow {
    let (app, _host) = fresh_window_at(443.0, 900.0);
    load_library(&app);
    return app;
}

/// What:
/// `tab_to_folder_button` tabs until the folder trigger holds the keyboard.
/// Why:
/// the tests open the picker from the button with a real key press,
/// not a direct callback.
fn tab_to_folder_button(app: &crate::AppWindow) {
    for _ in 0..16 {
        tap(app, "Tab");
        if focus_label(app) == "folder-trigger" {
            return;
        }
    }
    panic!(
        "Tab never reached folder-trigger, last {}",
        focus_label(app)
    );
}

/// What:
/// `tap_trigger_center` sends a left click at the center of the folder trigger's pointer target.
/// Why:
/// the pointer path must be the one a person's click takes through the window.
fn tap_trigger_center(app: &crate::AppWindow) {
    let trigger = ElementHandle::find_by_element_id(app, "CoverTopRow::trigger-touch")
        .next()
        .expect("the folder trigger's pointer target exists");
    let corner = trigger.absolute_position();
    let size = trigger.size();
    let position = LogicalPosition::new(corner.x + size.width / 2.0, corner.y + size.height / 2.0);
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position,
    });
    app.window().dispatch_event(WindowEvent::PointerPressed {
        position,
        button: PointerEventButton::Left,
    });
    app.window().dispatch_event(WindowEvent::PointerReleased {
        position,
        button: PointerEventButton::Left,
    });
    settle();
}

/// What:
/// `open_with_key` focuses the folder button and presses `key` to open the names.
/// Why:
/// the opening tests share the same setup for Return and Space.
fn open_with_key(
    app: &crate::AppWindow,
    key: &str,
) {
    tab_to_folder_button(app);
    tap(app, key);
    advance(32);
}

/// What:
/// `close_with_key` tabs back to the folder button and presses `key` to close the names.
/// Why:
/// the closing tests share the same setup for Return and Space.
fn close_with_key(
    app: &crate::AppWindow,
    key: &str,
) {
    tab_to_folder_button(app);
    tap(app, key);
    advance(32);
}

/// Return on the folder button opens the names and puts the keyboard and ring on the shown folder.
#[test]
fn return_on_the_folder_button_opens_the_names_with_the_ring_on_the_shown_folder() {
    let app = folded_window();
    let shown = app.get_folder_title().to_string();
    assert!(!shown.is_empty(), "the folded header shows a folder");
    open_with_key(&app, "Enter");
    assert!(app.get_picker_open(), "Return opened the folder names");
    assert_eq!(
        focus_label(&app),
        "folder-list",
        "the keyboard is in the folder names"
    );
    assert_eq!(
        app.global::<Focus>().get_zone(),
        1,
        "the focus zone is the folder list"
    );
    assert_eq!(
        read_state(|state| return state.ring_folder.clone()),
        Some(shown),
        "the ring starts on the shown folder's name"
    );
    tap(&app, "Down");
    assert_eq!(
        read_state(|state| return state.ring_folder.clone()),
        Some("Beck".to_owned()),
        "Down moves the ring"
    );
    tap(&app, "Down");
    assert_eq!(
        read_state(|state| return state.ring_folder.clone()),
        Some("Cher".to_owned()),
        "a second Down moves it again"
    );
    tap(&app, "Up");
    assert_eq!(
        read_state(|state| return state.ring_folder.clone()),
        Some("Beck".to_owned()),
        "Up moves it back"
    );
}

/// Space on the folder button opens the names and puts the keyboard and ring on the shown folder.
#[test]
fn space_on_the_folder_button_opens_the_names_with_the_ring_on_the_shown_folder() {
    let app = folded_window();
    let shown = app.get_folder_title().to_string();
    open_with_key(&app, " ");
    assert!(app.get_picker_open(), "Space opened the folder names");
    assert_eq!(
        focus_label(&app),
        "folder-list",
        "the keyboard is in the folder names"
    );
    assert_eq!(
        read_state(|state| return state.ring_folder.clone()),
        Some(shown),
        "the ring starts on the shown folder's name"
    );
    tap(&app, "Down");
    assert_eq!(
        read_state(|state| return state.ring_folder.clone()),
        Some("Beck".to_owned()),
        "Down moves the ring"
    );
}

/// Return on the folder button while the names are open closes them and keeps the keyboard on the button.
#[test]
fn return_on_the_folder_button_closes_the_names_and_keeps_the_keyboard_on_the_button() {
    let app = folded_window();
    open_with_key(&app, "Enter");
    assert_eq!(focus_label(&app), "folder-list");
    close_with_key(&app, "Enter");
    assert!(
        !app.get_picker_open(),
        "Return on the button closed the folder names"
    );
    assert_eq!(
        focus_label(&app),
        "folder-trigger",
        "the keyboard stays on the folder button"
    );
    assert_eq!(
        app.global::<Focus>().get_zone(),
        6,
        "the focus zone is the button"
    );
    assert!(
        app.global::<Focus>().get_ring_visible(),
        "a keyboard close keeps the ring visible"
    );
}

/// Space on the folder button while the names are open closes them and keeps the keyboard on the button.
#[test]
fn space_on_the_folder_button_closes_the_names_and_keeps_the_keyboard_on_the_button() {
    let app = folded_window();
    open_with_key(&app, " ");
    assert_eq!(focus_label(&app), "folder-list");
    close_with_key(&app, " ");
    assert!(
        !app.get_picker_open(),
        "Space on the button closed the folder names"
    );
    assert_eq!(
        focus_label(&app),
        "folder-trigger",
        "the keyboard stays on the folder button"
    );
}

/// Escape after opening with Return closes the names and puts the keyboard in the track list as before.
#[test]
fn escape_after_opening_with_return_closes_the_names_and_focuses_the_track_list() {
    let app = folded_window();
    open_with_key(&app, "Enter");
    tap(&app, "Escape");
    advance(32);
    assert!(!app.get_picker_open(), "Escape closed the folder names");
    assert_eq!(
        focus_label(&app),
        "track-list",
        "Escape leaves the keyboard in the track list it uncovers"
    );
}

/// Choosing a folder after opening with Return closes the names and puts the keyboard in the track list as before.
#[test]
fn choosing_a_folder_after_opening_with_return_closes_the_names_and_focuses_the_track_list() {
    let app = folded_window();
    open_with_key(&app, "Enter");
    tap(&app, "b");
    tap(&app, "Enter");
    advance(32);
    assert!(
        !app.get_picker_open(),
        "choosing a folder closed the folder names"
    );
    assert_eq!(
        focus_label(&app),
        "track-list",
        "choosing a folder leaves the keyboard in the track list it uncovers"
    );
}

/// A pointer press on the folder button opens and closes the names with no ring,
/// as before.
#[test]
fn pointer_presses_on_the_folder_button_leave_the_keyboard_and_ring_as_before() {
    let app = folded_window();
    assert!(!app.get_picker_open(), "the picker starts closed");
    tap_trigger_center(&app);
    advance(32);
    assert!(
        app.get_picker_open(),
        "a pointer press opens the folder names"
    );
    assert!(
        !app.global::<Focus>().get_ring_visible(),
        "a pointer press leaves no ring"
    );
    assert_eq!(
        focus_label(&app),
        "",
        "a pointer press leaves the keyboard on the key scope"
    );
    assert_eq!(
        read_state(|state| return state.ring_folder.clone()),
        None,
        "no folder ring starts from a pointer press"
    );
    tap_trigger_center(&app);
    advance(32);
    assert!(
        !app.get_picker_open(),
        "a second pointer press closes the folder names"
    );
    assert!(
        !app.global::<Focus>().get_ring_visible(),
        "closing by pointer leaves no ring"
    );
    assert_eq!(
        focus_label(&app),
        "",
        "closing by pointer leaves the keyboard on the key scope"
    );
}

/// On an empty library Return and Space on the folder button open nothing and keep the keyboard on the button.
#[test]
fn an_empty_library_keeps_the_picker_closed_and_the_keyboard_on_the_button() {
    let (app, _host) = fresh_window_at(443.0, 900.0);
    tab_to_folder_button(&app);
    for key in ["Enter", " "] {
        tap(&app, key);
        advance(32);
        assert!(
            !app.get_picker_open(),
            "{key} on the folder button opens nothing with an empty library"
        );
        assert_eq!(
            focus_label(&app),
            "folder-trigger",
            "{key} keeps the keyboard on the folder button"
        );
    }
}
