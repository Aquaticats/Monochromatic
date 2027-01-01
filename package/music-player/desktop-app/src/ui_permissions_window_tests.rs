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

use monochromatic_desktop_notification::notice::Permission;
use music_player::notification_permission::{
    PermissionSystem,
    PermissionWatch,
    SystemSettings,
};

use crate::ui_permissions::{
    status_words,
    wire_notification_permission,
};
use crate::ui_settings::open_settings;
use crate::ui_test_support::{
    advance,
    focus_label,
    focused_accessible,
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
    let center = LogicalPosition::new(
        position.x + size.width / 2.0,
        position.y + size.height / 2.0,
    );
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position: center,
    });
    app.window().dispatch_event(WindowEvent::PointerPressed {
        position: center,
        button: PointerEventButton::Left,
    });
    app.window().dispatch_event(WindowEvent::PointerReleased {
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
            "volume",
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
        assert!(
            only(&app, "SettingsPage::memory-touch")
                .absolute_position()
                .y
                < top
        );
        assert!(
            only(&app, "SettingsPage::licenses-touch")
                .absolute_position()
                .y
                > top
        );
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
        assert_eq!(
            ElementHandle::find_by_element_type_name(&app, "PermissionsPage").count(),
            1
        );
        if width == WIDE_WIDTH {
            let row = only(&app, "SettingsPage::permissions-touch");
            assert_eq!(
                row.accessible_description().as_deref(),
                Some("Current page. What the player may access"),
                "the row says it is the open page beside its page"
            );
            assert_eq!(focus_label(&app), "settings-list");
            assert_eq!(
                ElementHandle::find_by_element_id(&app, "PermissionsPage::back-touch").count(),
                0
            );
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
        assert_eq!(
            app.get_route(),
            Route::Permissions.to_int(),
            "{open_key:?} opens the page"
        );
        assert_eq!(focus_label(&app), "permissions-back");

        escape(&app);
        assert_eq!(
            app.get_route(),
            Route::Settings.to_int(),
            "Escape returns to the list"
        );
        assert_eq!(focus_label(&app), "settings-list");
        press(&app, "Enter");
        assert_eq!(
            app.get_route(),
            Route::Permissions.to_int(),
            "Escape left the keyboard on the row"
        );

        press(&app, open_key);
        assert_eq!(
            app.get_route(),
            Route::Settings.to_int(),
            "{open_key:?} on Back returns to the list"
        );
        press(&app, "Enter");
        assert_eq!(
            app.get_route(),
            Route::Permissions.to_int(),
            "Back left the keyboard on the row"
        );

        click(&app, &only(&app, "PermissionsPage::back-touch"));
        assert_eq!(
            app.get_route(),
            Route::Settings.to_int(),
            "a click on Back returns to the list"
        );
        assert_eq!(focus_label(&app), "settings-list");
        press(&app, "Enter");
        assert_eq!(
            app.get_route(),
            Route::Permissions.to_int(),
            "the click left the keyboard on the row"
        );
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
    assert_eq!(
        app.get_route(),
        Route::Player.to_int(),
        "Escape closes wide Settings"
    );

    let again = settings_at(WIDE_WIDTH);
    click(&again, &only(&again, "SettingsPage::permissions-touch"));
    click(&again, &only(&again, "SettingsPage::back-touch"));
    assert_eq!(
        again.get_route(),
        Route::Player.to_int(),
        "Back closes wide Settings"
    );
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
    assert_ne!(
        focus_label(&app),
        "settings-list",
        "the Licenses page holds the keyboard"
    );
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
    app.window().dispatch_event(WindowEvent::Resized {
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

/// A played system:
/// the answer it gives,
/// and what was done to it.
struct PlayedSystem {
    answer: Permission,
    done: std::sync::mpsc::Sender<&'static str>,
}

impl SystemSettings for PlayedSystem {
    fn permission(&mut self) -> Permission {
        let _ = self.done.send("read");
        return self.answer;
    }

    fn asked_before(&mut self) -> bool {
        return false;
    }

    fn remember_asked(&mut self) {}

    fn ask_permission(&mut self) -> Permission {
        let _ = self.done.send("ask");
        return Permission::Allowed;
    }

    fn open_settings(&mut self) {
        let _ = self.done.send("open");
    }
}

/// Waits for the next thing done to the played system.
fn next(done: &std::sync::mpsc::Receiver<&'static str>) -> &'static str {
    return done
        .recv_timeout(monochromatic_waiting_in_tests::A_HANG)
        .expect("something was done");
}

/// The Permissions page of a played system,
/// opened,
/// with what was done to the system.
fn played_page(
    width: f32,
    system: PermissionSystem,
    answer: Permission,
) -> (
    AppWindow,
    PermissionWatch,
    std::sync::mpsc::Receiver<&'static str>,
) {
    let (sender, done) = std::sync::mpsc::channel();
    let app = settings_at(width);
    let watch = wire_notification_permission(
        &app,
        Some(system),
        move || {
            return PlayedSystem {
                answer,
                done: sender,
            };
        },
        || {},
    )
    .expect("this system has a row");
    // The read at startup.
    assert_eq!(next(&done), "read");
    click(&app, &only(&app, "SettingsPage::permissions-touch"));
    // The page read the permission again as it appeared.
    assert_eq!(next(&done), "read");
    return (app, watch, done);
}

/// Linux shows no row:
/// the page is as it was.
#[test]
fn a_system_without_the_permission_has_no_row() {
    let app = settings_at(NARROW_WIDTH);
    let watch = wire_notification_permission(
        &app,
        None,
        || {
            return PlayedSystem {
                answer: Permission::NothingToAsk,
                done: std::sync::mpsc::channel().0,
            };
        },
        || {},
    );
    assert!(watch.is_none());
    click(&app, &only(&app, "SettingsPage::permissions-touch"));
    assert_eq!(
        ElementHandle::find_by_element_id(&app, "PermissionsPage::notifications-touch").count(),
        0
    );
}

/// macOS and Windows show the row,
/// with the long sentence in a wide window,
/// the short one in a narrow one,
/// and the word for each answer.
#[test]
fn the_row_says_what_it_is_for_and_whether_it_is_allowed() {
    for system in [PermissionSystem::MacOs, PermissionSystem::Windows] {
        for (width, sentence) in [
            (360.0, "For measuring and problems. Optional."),
            (
                WIDE_WIDTH,
                "Tell you about measuring and about problems, such as a missing folder or a file that can't be played. The player works without them.",
            ),
        ] {
            let (app, watch, _done) = played_page(width, system, Permission::Refused);
            let row = only(&app, "PermissionsPage::notifications-touch");
            let stop = only(&app, "PermissionsPage::notifications-stop");
            assert!(row.size().height >= TARGET_SIZE);
            assert!(row.absolute_position().x + row.size().width <= width);
            for (answer, word) in [
                (Permission::Allowed, "Allowed"),
                (Permission::Refused, "Not allowed"),
                (Permission::NotAsked, "Not allowed"),
                (Permission::NothingToAsk, "Not known yet"),
            ] {
                app.set_notifications_status(status_words(answer).into());
                settle();
                assert_eq!(
                    stop.accessible_description().as_deref(),
                    Some(format!("{sentence} {word}").as_str())
                );
            }
            watch.shutdown();
        }
    }
}

/// A press by pointer asks on macOS while not asked,
/// and opens the settings otherwise.
#[test]
fn pressing_the_row_asks_or_opens_the_settings() {
    for (system, answer, expected) in [
        (PermissionSystem::MacOs, Permission::NotAsked, "ask"),
        (PermissionSystem::MacOs, Permission::Allowed, "open"),
        (PermissionSystem::MacOs, Permission::Refused, "open"),
        (PermissionSystem::Windows, Permission::Allowed, "open"),
        (PermissionSystem::Windows, Permission::Refused, "open"),
    ] {
        let (app, watch, done) = played_page(NARROW_WIDTH, system, answer);
        click(&app, &only(&app, "PermissionsPage::notifications-touch"));
        assert_eq!(
            next(&done),
            "read",
            "{system:?} {answer:?}: the press reads first"
        );
        assert_eq!(next(&done), expected, "{system:?} {answer:?}");
        watch.shutdown();
    }
}

/// The keyboard reaches the row from Back,
/// and Enter and Space press it.
#[test]
fn the_keyboard_presses_the_row() {
    let (app, watch, done) =
        played_page(NARROW_WIDTH, PermissionSystem::Windows, Permission::Allowed);
    press(&app, "Tab");
    assert_eq!(focus_label(&app), "permissions-notifications");
    assert_eq!(
        focused_accessible(&app),
        (AccessibleRole::Button, Some("Notifications".to_owned())),
        "the focused notification row gives its role and name"
    );
    for key in ["\n", " "] {
        press(&app, key);
        assert_eq!(next(&done), "read");
        assert_eq!(next(&done), "open");
    }
    watch.shutdown();
}

/// A made-up lying fold across the whole window width at `centre_y`,
/// `height` logical pixels tall.
fn lying_fold(
    centre_y: f32,
    height: f32,
    width: f32,
) -> music_player::fold::FoldAnswer {
    return music_player::fold::FoldAnswer::Fold(music_player::fold::Fold {
        bounds: music_player::fold::FoldBounds {
            left: 0.0,
            top: centre_y - height / 2.0,
            right: width,
            bottom: centre_y + height / 2.0,
        },
        orientation: music_player::fold::FoldOrientation::Lying,
        separating: true,
        occlusion: music_player::fold::FoldOcclusion::Hides,
    });
}

/// Gives every visible text of the page as `(x, y, width, height)` in window pixels.
fn page_text_boxes(
    app: &AppWindow,
) -> Vec<(f32, f32, f32, f32)> {
    let page = only_page(app);
    return page
        .query_descendants()
        .match_inherits("Text")
        .find_all()
        .into_iter()
        .filter_map(|element| {
            let position = element.absolute_position();
            let size = element.size();
            if size.width <= 0.0
                || size.height <= 0.0
                || element.computed_opacity() <= 0.05
            {
                None
            } else {
                Some((position.x, position.y, size.width, size.height))
            }
        })
        .collect();
}

/// A lying fold across the page moves the notification row's text below its band at every width and text size,
/// leaving no text of the page on the band.
#[test]
fn a_lying_fold_moves_the_notification_row_off_its_band_at_every_width_and_text_size() {
    const WINDOW_HEIGHT: f32 = 1200.0;
    for width in [NARROW_WIDTH, WIDE_WIDTH, 1100.0] {
        for scale in [1.0_f32, 2.0_f32] {
            let (app, _host) = fresh_window_at(width, WINDOW_HEIGHT);
            load_library(&app);
            open_settings(&app);
            settle();
            app.set_notifications_row(true);
            app.set_notifications_status("Allowed".into());
            click(&app, &only(&app, "SettingsPage::permissions-touch"));
            crate::ui_text_scale::set_text_scale(&app, scale);
            settle();
            advance(200);
            let before = page_text_boxes(&app);
            let row_text = before
                .iter()
                .find(|(_x, y, _width, _height)| return *y > HEADER_HEIGHT)
                .copied()
                .expect("the notification row's text is drawn");
            let centre = row_text.1 + row_text.3 / 2.0;
            let fold = lying_fold(centre, 40.0, width);
            let band = music_player::fold::lying_band(&fold, width, WINDOW_HEIGHT)
                .expect("the lying fold crosses the window");
            crate::ui_fold::apply_answer(&app, &fold);
            settle();
            advance(200);
            let after = page_text_boxes(&app);
            for (x, y, text_width, text_height) in &after {
                let top = *y;
                let bottom = *y + *text_height;
                let touches = bottom > band.0 + 0.5 && top < band.1 - 0.5;
                assert!(
                    !touches,
                    "at {width} px and {scale} scale a text box at x {x}, y {top}..{bottom} (width {text_width}) sits on the lying fold band {band:?}"
                );
            }
            assert!(
                after
                    .iter()
                    .any(|(_x, y, _width, _height)| return *y >= band.1 - 0.5),
                "at {width} px and {scale} scale the crossed row moved below the band {band:?}"
            );
        }
    }
}
