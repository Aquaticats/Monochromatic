//! Window tests of the Volume slider row in Settings (D194):
//! its place and geometry in the Playback group,
//! its text and speaker icon at 100%,
//! 40% and 0%,
//! the pointer drag that is heard while it moves and saved when it ends,
//! the left end that counts as 0% from a finger's width before it,
//! the keyboard steps on the ringed row,
//! the wheel that scrolls the page instead,
//! and the slider's screen-reader name and percentage.

use std::cell::RefCell;

use i_slint_backend_testing::{
    AccessibleRole,
    ElementHandle,
};
use music_player::settings_layout::{
    ICON_DIAMETER,
    ICON_X_FROM_EDGE,
    ROW_GAP,
    ROW_HEIGHT,
    SIDE_MARGIN,
    TITLE_X_FROM_EDGE,
};
use slint::platform::{
    PointerEventButton,
    WindowEvent,
};
use slint::{
    ComponentHandle,
    LogicalPosition,
};

use crate::AppWindow;
use crate::ui_screen::{
    project,
    read_state,
    update_state,
};
use crate::ui_settings::open_settings;
use crate::ui_test_support::{
    advance,
    fresh_window_at,
    settle,
    tap,
};

/// Height of the test window,
/// tall enough for the whole Settings list.
const WINDOW_HEIGHT: f32 = 900.0;
/// Single-column Settings width.
const NARROW_WIDTH: f32 = 443.0;
/// Width of one finger that still counts as the left end.
const FINGER_WIDTH: f32 = 48.0;

thread_local! {
    /// What:
    /// the percentages the slider asked to save on this test thread.
    /// Why:
    /// the production saver writes the session file,
    /// which a test must not touch.
    static SAVED: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    /// What:
    /// the percentages the slider handed to the engine on this test thread.
    /// Why:
    /// the tests read what the sound path would have received while the slider moved.
    static APPLIED: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Records one saved whole percentage.
fn record_save(percent: u8) -> std::io::Result<()> {
    SAVED.with(|saved| saved.borrow_mut().push(percent));
    return Ok(());
}

/// Records one percentage sent to the engine.
fn record_apply(percent: u8) {
    APPLIED.with(|applied| applied.borrow_mut().push(percent));
}

/// Reads the saved percentages of this test.
fn saved_values() -> Vec<u8> {
    return SAVED.with(|saved| return saved.borrow().clone());
}

/// Reads the applied percentages of this test.
fn applied_values() -> Vec<u8> {
    return APPLIED.with(|applied| return applied.borrow().clone());
}

/// Builds a window with the library and Settings open and the volume savers recording.
fn open_settings_at(
    width: f32,
    height: f32,
) -> AppWindow {
    let (app, _host) = fresh_window_at(width, height);
    SAVED.with(|saved| saved.borrow_mut().clear());
    APPLIED.with(|applied| applied.borrow_mut().clear());
    crate::ui_app_volume::replace_saver(record_save);
    crate::ui_app_volume::set_applier(record_apply);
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

/// Gives an element's window position and size as `(x, y, width, height)`.
fn box_of(element: &ElementHandle) -> (f32, f32, f32, f32) {
    let position = element.absolute_position();
    let size = element.size();
    return (position.x, position.y, size.width, size.height);
}

/// Gives the slider's accessible touch area:
/// the Slider labelled Volume.
fn slider_touch(app: &AppWindow) -> ElementHandle {
    let mut found: Vec<ElementHandle> = ElementHandle::find_by_accessible_label(app, "Volume")
        .filter(|element| return element.accessible_role() == Some(AccessibleRole::Slider))
        .collect();
    assert_eq!(found.len(), 1, "exactly one Volume slider");
    return found.remove(0);
}

/// Gives the slider's drawn track box:
/// its left edge and width are the track's.
fn slider_track(app: &AppWindow) -> (f32, f32, f32, f32) {
    return box_of(&only(app, "SettingsPage::volume-slider"));
}

/// Presses the left pointer at `x`,
/// `y` and releases it there.
fn click_at(
    app: &AppWindow,
    x: f32,
    y: f32,
) {
    let position = LogicalPosition::new(x, y);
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

/// Presses the left pointer at `x`,
/// `y` and holds it there.
fn press_at(
    app: &AppWindow,
    x: f32,
    y: f32,
) {
    let position = LogicalPosition::new(x, y);
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position,
    });
    app.window().dispatch_event(WindowEvent::PointerPressed {
        position,
        button: PointerEventButton::Left,
    });
    settle();
}

/// Moves the held pointer to `x`,
/// `y`.
fn move_to(
    app: &AppWindow,
    x: f32,
    y: f32,
) {
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position: LogicalPosition::new(x, y),
    });
    settle();
}

/// Releases the held left pointer at `x`,
/// `y`.
fn release_at(
    app: &AppWindow,
    x: f32,
    y: f32,
) {
    app.window().dispatch_event(WindowEvent::PointerReleased {
        position: LogicalPosition::new(x, y),
        button: PointerEventButton::Left,
    });
    settle();
}

/// Checks the text in the Volume row's percentage element.
fn volume_text(app: &AppWindow) -> String {
    return only(app, "SettingsPage::volume-percent-text")
        .accessible_label()
        .unwrap_or_default()
        .to_string();
}

#[test]
fn the_volume_row_sits_under_auto_play_in_the_playback_group() {
    let app = open_settings_at(NARROW_WIDTH, WINDOW_HEIGHT);
    let (switch_x, switch_y, switch_w, switch_h) = box_of(&only(&app, "SettingsPage::switch-row"));
    let (volume_x, volume_y, volume_w, volume_h) = box_of(&only(&app, "SettingsPage::volume-row"));
    assert_eq!(volume_x, switch_x, "same side margin as Auto-play");
    assert_eq!(volume_w, switch_w, "same width as Auto-play");
    assert_eq!(
        volume_y,
        switch_y + switch_h + ROW_GAP,
        "the usual 2 px gap below Auto-play"
    );
    assert_eq!(switch_h, ROW_HEIGHT, "Auto-play keeps its 72 px row");
    assert_eq!(volume_h, ROW_HEIGHT, "the Volume row is 72 px tall");
    assert_eq!(volume_x, SIDE_MARGIN, "16 px from the window edge");
    let (icon_x, icon_y, icon_w, icon_h) = box_of(&only(&app, "SettingsPage::volume-icon"));
    assert_eq!((icon_w, icon_h), (ICON_DIAMETER, ICON_DIAMETER));
    assert_eq!(icon_x, ICON_X_FROM_EDGE);
    assert_eq!(icon_y, volume_y + (ROW_HEIGHT - ICON_DIAMETER) / 2.0);
    let (title_x, _, _, _) = box_of(&only(&app, "SettingsPage::volume-title"));
    assert_eq!(title_x, TITLE_X_FROM_EDGE);
    let (track_x, track_y, track_w, track_h) = slider_track(&app);
    assert_eq!(track_x, TITLE_X_FROM_EDGE, "under the text column");
    assert_eq!(
        track_x + track_w,
        volume_x + volume_w - SIDE_MARGIN,
        "to the row's right margin"
    );
    assert!(track_h >= 48.0, "the target is at least 48 high");
    assert!(
        track_y >= volume_y && track_y + track_h <= volume_y + volume_h + 0.5,
        "the slider target sits inside its 72 px row"
    );
}

#[test]
fn the_slider_is_named_volume_with_its_percentage_and_text() {
    let app = open_settings_at(NARROW_WIDTH, WINDOW_HEIGHT);
    let slider = slider_touch(&app);
    assert_eq!(slider.accessible_role(), Some(AccessibleRole::Slider));
    assert_eq!(slider.accessible_label().as_deref(), Some("Volume"));
    assert_eq!(slider.accessible_value().as_deref(), Some("100%"));
    assert_eq!(slider.accessible_value_minimum(), Some(0.0));
    assert_eq!(slider.accessible_value_maximum(), Some(100.0));
    assert_eq!(slider.accessible_value_step(), Some(1.0));
    assert!(
        slider.size().height >= 48.0,
        "the target is at least 48 high"
    );
    assert_eq!(volume_text(&app), "100%");
    assert_eq!(app.get_app_volume_percent(), 100);
    assert_eq!(app.get_app_volume_text().as_str(), "100%");
}

#[test]
fn a_pointer_drag_is_heard_while_it_moves_and_saved_only_when_it_ends() {
    let app = open_settings_at(NARROW_WIDTH, WINDOW_HEIGHT);
    let (x, y, width, height) = slider_track(&app);
    let middle = y + height / 2.0;
    press_at(&app, x + width * 0.4, middle);
    assert_eq!(applied_values(), [40], "the slider is heard at the press");
    assert!(saved_values().is_empty(), "nothing is saved while held");
    move_to(&app, x + width * 0.8, middle);
    move_to(&app, x + width * 0.2, middle);
    assert_eq!(
        applied_values(),
        [40, 80, 20],
        "every step while moving reaches the engine"
    );
    assert!(
        saved_values().is_empty(),
        "nothing is saved until the drag ends"
    );
    assert_eq!(volume_text(&app), "20%");
    release_at(&app, x + width * 0.2, middle);
    assert_eq!(saved_values(), [20], "the drag's end saves once");
    assert_eq!(app.get_app_volume_percent(), 20);
    assert_eq!(
        read_state(|state| return state.app_volume_percent),
        Some(20)
    );
}

#[test]
fn the_left_end_counts_as_zero_from_a_fingers_width_before_it() {
    let app = open_settings_at(NARROW_WIDTH, WINDOW_HEIGHT);
    let (x, y, _width, height) = slider_track(&app);
    let middle = y + height / 2.0;
    // A press inside the finger width before the track's left end, not on the track itself.
    assert!(FINGER_WIDTH > 20.0);
    click_at(&app, x - 20.0, middle);
    assert_eq!(applied_values(), [0], "a press before the left end is 0%");
    assert_eq!(saved_values(), [0], "and its release saves 0%");
    assert_eq!(app.get_app_volume_percent(), 0);
    assert_eq!(volume_text(&app), "0%, silent");
    assert_eq!(
        slider_touch(&app).accessible_value().as_deref(),
        Some("0%, silent")
    );
}

#[test]
fn the_keyboard_steps_the_ringed_row_and_up_down_still_move_between_rows() {
    let app = open_settings_at(NARROW_WIDTH, WINDOW_HEIGHT);
    tap(&app, "Down");
    tap(&app, "Down");
    tap(&app, "Down");
    assert_eq!(
        app.global::<crate::Focus>().get_settings_row().as_str(),
        "volume"
    );
    tap(&app, "Left");
    assert_eq!(app.get_app_volume_percent(), 95);
    assert_eq!(volume_text(&app), "95%");
    assert_eq!(applied_values(), [95]);
    assert_eq!(saved_values(), [95], "a key change saves at once");
    tap(&app, "Right");
    assert_eq!(app.get_app_volume_percent(), 100);
    tap(&app, "Home");
    assert_eq!(app.get_app_volume_percent(), 0);
    assert_eq!(volume_text(&app), "0%, silent");
    tap(&app, "End");
    assert_eq!(app.get_app_volume_percent(), 100);
    assert_eq!(
        applied_values(),
        [95, 100, 0, 100],
        "each key change reaches the engine"
    );
    assert_eq!(saved_values(), [95, 100, 0, 100]);
    tap(&app, "Up");
    assert_eq!(
        app.global::<crate::Focus>().get_settings_row().as_str(),
        "auto-play",
        "Up leaves the Volume row as before"
    );
    tap(&app, "Down");
    assert_eq!(
        app.global::<crate::Focus>().get_settings_row().as_str(),
        "volume"
    );
    tap(&app, "Down");
    assert_eq!(
        app.global::<crate::Focus>().get_settings_row().as_str(),
        "invert-theme",
        "Down leaves the Volume row as before"
    );
}

#[test]
fn a_wheel_over_the_slider_scrolls_the_page_and_leaves_the_volume_alone() {
    let app = open_settings_at(NARROW_WIDTH, 400.0);
    let (x, y, _width, height) = slider_track(&app);
    let before = y;
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position: LogicalPosition::new(x + 80.0, y + height / 2.0),
    });
    app.window().dispatch_event(WindowEvent::PointerScrolled {
        position: LogicalPosition::new(x + 80.0, y + height / 2.0),
        delta_x: 0.0,
        delta_y: -120.0,
    });
    advance(400);
    let (_after_x, after_y, _after_w, _after_h) = slider_track(&app);
    assert!(
        after_y < before,
        "the wheel scrolled the page upward: {before} to {after_y}"
    );
    assert_eq!(app.get_app_volume_percent(), 100, "volume unchanged");
    assert!(applied_values().is_empty(), "no change reached the engine");
    assert!(saved_values().is_empty(), "no save happened");
}

#[test]
fn a_saved_percentage_shows_at_once_in_the_window() {
    let app = open_settings_at(NARROW_WIDTH, WINDOW_HEIGHT);
    update_state(|state| {
        state.app_volume_percent = Some(40);
    });
    project(&app);
    settle();
    assert_eq!(app.get_app_volume_percent(), 40);
    assert_eq!(app.get_app_volume_text().as_str(), "40%");
    assert_eq!(volume_text(&app), "40%");
    assert_eq!(
        slider_touch(&app).accessible_value().as_deref(),
        Some("40%")
    );
}
