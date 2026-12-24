//! Window tests of the Permissions row of Settings and its page (D152):
//! the row and its hit area,
//! opening by pointer and by keyboard,
//! the way back with the keyboard on the row,
//! a page that holds its title and nothing else,
//! and a change between the narrow and the wide form.

use i_slint_backend_testing::{
    AccessibleRole,
    ElementHandle,
};
use slint::platform::{
    PointerEventButton,
    WindowEvent,
};
use slint::{
    ComponentHandle,
    LogicalPosition,
};

use crate::ui_settings::open_settings;
use crate::ui_test_support::{
    advance,
    focus_label,
    fresh_window_at,
    load_library,
    settle,
    tap,
};
use crate::{
    AppWindow,
    ui_screen_view::Route,
};

/// A window narrower than the Settings breakpoint,
/// where each Settings page fills the window.
const NARROW_WIDTH: f32 = 443.0;
/// A window that shows the Settings list and a page side by side.
const WIDE_WIDTH: f32 = 900.0;
/// Tall enough for the whole Settings list,
/// so the element search finds its last rows.
const WINDOW_HEIGHT: f32 = 1800.0;
/// Height of the header of a Settings page,
/// below which the Permissions page draws nothing.
const HEADER_HEIGHT: f32 = 64.0;
/// The smallest side a hit area may have.
const TARGET_SIZE: f32 = 48.0;

/// Builds a window at `width` with a library and opens Settings on it.
fn settings_at(width: f32) -> AppWindow {
    let (app, _host) = fresh_window_at(width, WINDOW_HEIGHT);
    load_library(&app);
    open_settings(&app);
    settle();
    return app;
}

/// Gives the only element with the qualified id `id`.
fn only(
    app: &AppWindow,
    id: &str,
) -> ElementHandle {
    let mut found: Vec<ElementHandle> = ElementHandle::find_by_element_id(app, id).collect();
    assert_eq!(found.len(), 1, "exactly one {id}, found {}", found.len());
    return found.remove(0);
}

/// Presses and releases the left pointer button at the middle of `element`.
fn click(
    app: &AppWindow,
    element: &ElementHandle,
) {
    let position = element.absolute_position();
    let size = element.size();
    let center = LogicalPosition::new(position.x + size.width / 2.0, position.y + size.height / 2.0);
    app.window()
        .dispatch_event(WindowEvent::PointerMoved {
            position: center,
        });
    app.window()
        .dispatch_event(WindowEvent::PointerPressed {
            position: center,
            button: PointerEventButton::Left,
        });
    app.window()
        .dispatch_event(WindowEvent::PointerReleased {
            position: center,
            button: PointerEventButton::Left,
        });
    settle();
    advance(160);
}

/// Sends a key and lets the page it opens appear.
fn press(
    app: &AppWindow,
    key: &str,
) {
    tap(app, key);
    settle();
    advance(160);
}

/// Runs Escape the way the window's key scope does.
fn escape(app: &AppWindow) {
    assert!(
        app.invoke_key_pressed("\u{1b}".into(), false, false, false, false, false, false),
        "Escape was used"
    );
    settle();
    advance(160);
}

/// Moves the keyboard from the top of the list to the Permissions row:
/// End is Licenses,
/// the row above it is Permissions.
fn walk_to_the_row(app: &AppWindow) {
    tap(app, "End");
    tap(app, "Up");
}

/// The list names the row the keyboard position is on,
/// which the runs of the real window ask for instead of counting key presses.
#[test]
fn the_list_names_the_row_under_the_keyboard() {
    let app = settings_at(NARROW_WIDTH);
    press(&app, "Home");
    let mut names: Vec<String> = vec![settings_row(&app)];
    loop {
        press(&app, "Down");
        let name = settings_row(&app);
        if names.last() == Some(&name) {
            break;
        }
        names.push(name);
    }
    assert_eq!(
        names,
        [
            "template-0",
            "template-1",
            "auto-play",
            "invert-theme",
            "text-size",
            "memory",
            "permissions",
            "licenses"
        ]
    );
}

/// Gives the name the Settings list holds for the row under the keyboard.
fn settings_row(app: &AppWindow) -> String {
    return app.global::<crate::Focus>().get_settings_row().to_string();
}

/// The row stands in the list between Memory and Licenses,
/// is named for a screen reader and is large enough to press.
#[test]
fn the_permissions_row_is_in_the_settings_list() {
    for width in [NARROW_WIDTH, WIDE_WIDTH] {
        let app = settings_at(width);
        let row = only(&app, "SettingsPage::permissions-touch");
        assert_eq!(row.accessible_role(), Some(AccessibleRole::Button));
        assert_eq!(row.accessible_label().as_deref(), Some("Permissions"));
        assert!(row.size().width >= TARGET_SIZE && row.size().height >= TARGET_SIZE);
        let top = row.absolute_position().y;
        assert!(only(&app, "SettingsPage::memory-touch").absolute_position().y < top);
        assert!(only(&app, "SettingsPage::licenses-touch").absolute_position().y > top);
    }
}

/// A click opens the page in both forms;
/// the narrow page has a Back large enough to press.
#[test]
fn a_click_opens_the_permissions_page() {
    for width in [NARROW_WIDTH, WIDE_WIDTH] {
        let app = settings_at(width);
        click(&app, &only(&app, "SettingsPage::permissions-touch"));
        assert_eq!(app.get_route(), Route::Permissions.to_int(), "at {width}");
        assert_eq!(ElementHandle::find_by_element_type_name(&app, "PermissionsPage").count(), 1);
        if width == WIDE_WIDTH {
            let row = only(&app, "SettingsPage::permissions-touch");
            assert_eq!(row.accessible_checked(), Some(true), "the row is selected beside its page");
            assert_eq!(focus_label(&app), "settings-list");
            assert_eq!(ElementHandle::find_by_element_id(&app, "PermissionsPage::back-touch").count(), 0);
        } else {
            let back = only(&app, "PermissionsPage::back-touch");
            assert!(back.size().width >= TARGET_SIZE && back.size().height >= TARGET_SIZE);
            assert_eq!(focus_label(&app), "permissions-back");
        }
    }
}

/// Enter and Space on the row open the page;
/// Escape and Back lead to the list with the keyboard on the row again,
/// which a second Enter shows by opening the same page.
#[test]
fn the_keyboard_opens_the_page_and_every_way_back_returns_to_the_row() {
    for open_key in ["Enter", " "] {
        let app = settings_at(NARROW_WIDTH);
        walk_to_the_row(&app);
        press(&app, open_key);
        assert_eq!(app.get_route(), Route::Permissions.to_int(), "{open_key:?} opens the page");
        assert_eq!(focus_label(&app), "permissions-back");

        escape(&app);
        assert_eq!(app.get_route(), Route::Settings.to_int(), "Escape returns to the list");
        assert_eq!(focus_label(&app), "settings-list");
        press(&app, "Enter");
        assert_eq!(app.get_route(), Route::Permissions.to_int(), "Escape left the keyboard on the row");

        press(&app, open_key);
        assert_eq!(app.get_route(), Route::Settings.to_int(), "{open_key:?} on Back returns to the list");
        press(&app, "Enter");
        assert_eq!(app.get_route(), Route::Permissions.to_int(), "Back left the keyboard on the row");

        click(&app, &only(&app, "PermissionsPage::back-touch"));
        assert_eq!(app.get_route(), Route::Settings.to_int(), "a click on Back returns to the list");
        assert_eq!(focus_label(&app), "settings-list");
        press(&app, "Enter");
        assert_eq!(app.get_route(), Route::Permissions.to_int(), "the click left the keyboard on the row");
    }
}

/// Beside the list,
/// Escape and the list's Back close Settings,
/// as for the other pages.
#[test]
fn escape_and_back_close_wide_settings_from_the_permissions_page() {
    let app = settings_at(WIDE_WIDTH);
    walk_to_the_row(&app);
    press(&app, "Enter");
    assert_eq!(app.get_route(), Route::Permissions.to_int());
    escape(&app);
    assert_eq!(app.get_route(), Route::Player.to_int(), "Escape closes wide Settings");

    let again = settings_at(WIDE_WIDTH);
    click(&again, &only(&again, "SettingsPage::permissions-touch"));
    click(&again, &only(&again, "SettingsPage::back-touch"));
    assert_eq!(again.get_route(), Route::Player.to_int(), "Back closes wide Settings");
}

/// The page holds its header and nothing else:
/// every element of it with something to say is the title or Back,
/// and nothing of it is drawn below the header.
#[test]
fn the_permissions_page_holds_nothing_but_its_header() {
    for width in [NARROW_WIDTH, WIDE_WIDTH] {
        let app = settings_at(width);
        click(&app, &only(&app, "SettingsPage::permissions-touch"));
        let page = only_page(&app);
        let inside = page.query_descendants().find_all();
        let mut said: Vec<String> = inside
            .iter()
            .filter_map(|element| return element.accessible_label())
            .map(|label| return label.to_string())
            .collect();
        said.sort();
        let expected: Vec<&str> = if width == WIDE_WIDTH {
            vec!["Permissions"]
        } else {
            vec!["Back", "Permissions"]
        };
        assert_eq!(said, expected, "at {width}");
        let top = page.absolute_position().y;
        for element in &inside {
            // The page's own background and clip fill it and draw nothing on it.
            if element.id().is_none_or(|id| return id.is_empty()) && element.size() == page.size() {
                continue;
            }
            let bottom = element.absolute_position().y + element.size().height - top;
            assert!(
                bottom <= HEADER_HEIGHT,
                "{:?} {:?} reaches {bottom} px, below the header",
                element.type_name(),
                element.id()
            );
        }
    }
}

/// Gives the mounted Permissions page.
fn only_page(app: &AppWindow) -> ElementHandle {
    return ElementHandle::find_by_element_type_name(app, "PermissionsPage")
        .next()
        .expect("the Permissions page");
}

/// An assistive technology activates the row without the list holding the keyboard:
/// beside the list the page has nothing to focus,
/// so the list takes it from the page being left.
#[test]
fn the_list_takes_the_keyboard_when_the_row_is_activated_from_another_page() {
    let app = settings_at(WIDE_WIDTH);
    click(&app, &only(&app, "SettingsPage::licenses-touch"));
    assert_ne!(focus_label(&app), "settings-list", "the Licenses page holds the keyboard");
    only(&app, "SettingsPage::permissions-touch").invoke_accessible_default_action();
    settle();
    advance(160);
    assert_eq!(app.get_route(), Route::Permissions.to_int());
    assert_eq!(focus_label(&app), "settings-list");
    escape(&app);
    assert_eq!(app.get_route(), Route::Player.to_int());
}

/// Narrowing the window while the page is open keeps the page and gives the keyboard to its Back.
#[test]
fn narrowing_the_window_on_the_page_leaves_the_keyboard_on_back() {
    let app = settings_at(WIDE_WIDTH);
    click(&app, &only(&app, "SettingsPage::permissions-touch"));
    app.window()
        .dispatch_event(WindowEvent::Resized {
            size: slint::LogicalSize::new(NARROW_WIDTH, WINDOW_HEIGHT),
        });
    settle();
    advance(160);
    assert_eq!(app.get_route(), Route::Permissions.to_int());
    assert_eq!(focus_label(&app), "permissions-back");
    escape(&app);
    assert_eq!(app.get_route(), Route::Settings.to_int());
    assert_eq!(focus_label(&app), "settings-list");
}
