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
    SIDE_MARGIN,
    TITLE_X_FROM_EDGE,
    row_height,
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
/// First part of the slider that counts as 0%:
/// a quarter touch target,
/// 12 px.
const LEFT_END: f32 = 12.0;
/// A page that scrolls hands a press on after a tenth of a second,
/// because the finger could begin to scroll
/// (`FORWARD_DELAY` in `items/flickable.rs` of `i-slint-core`).
const SLINT_HANDS_A_PRESS_ON_AFTER_MS: u64 = 100;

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
    return box_of(&only(app, "SettingsVolumeRow::volume-slider"));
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
/// `y` and holds it there until the slider has the press.
fn press_at(
    app: &AppWindow,
    x: f32,
    y: f32,
) {
    let position = LogicalPosition::new(x, y);
    app.window().dispatch_event(WindowEvent::PointerMoved {
        position,
    });
    settle();
    app.window().dispatch_event(WindowEvent::PointerPressed {
        position,
        button: PointerEventButton::Left,
    });
    advance(SLINT_HANDS_A_PRESS_ON_AFTER_MS);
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

/// Checks the text the Volume row shows and that the drawn percentage adds no accessible text of its own.
fn volume_text(app: &AppWindow) -> String {
    let shown = only(app, "SettingsVolumeRow::volume-percent-text");
    assert_eq!(
        shown.accessible_role(),
        Some(AccessibleRole::None),
        "the drawn percentage adds no accessible text"
    );
    assert_eq!(
        shown.accessible_label(),
        None,
        "the slider speaks the percentage"
    );
    return app.get_app_volume_text().to_string();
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
    assert_eq!(switch_h, row_height(1.0), "Auto-play keeps its 72 px row");
    assert_eq!(
        volume_h, 114.0,
        "the Volume row has two lines and the slider, 114 px tall"
    );
    assert_eq!(volume_x, SIDE_MARGIN, "16 px from the window edge");
    let (icon_x, icon_y, icon_w, icon_h) = box_of(&only(&app, "SettingsVolumeRow::volume-icon"));
    assert_eq!((icon_w, icon_h), (ICON_DIAMETER, ICON_DIAMETER));
    assert_eq!(icon_x, ICON_X_FROM_EDGE);
    assert_eq!(
        icon_y,
        volume_y + 16.0,
        "icon circle at the neighbour's distance"
    );
    let (title_x, _, _, _) = box_of(&only(&app, "SettingsVolumeRow::volume-title"));
    assert_eq!(title_x, TITLE_X_FROM_EDGE);
    let (track_x, track_y, track_w, track_h) = slider_track(&app);
    assert_eq!(track_x, TITLE_X_FROM_EDGE, "under the text column");
    assert_eq!(
        track_x + track_w,
        volume_x + volume_w - SIDE_MARGIN,
        "to the row's right margin"
    );
    assert!(track_h >= 48.0, "the target is at least 48 high");
    assert_eq!(track_y, volume_y + 58.0, "slider below the two text lines");
    assert_eq!(
        track_y + track_h,
        volume_y + volume_h - 8.0,
        "the row ends 8 px below the slider"
    );
}

#[test]
fn the_slider_is_named_volume_with_its_percentage_and_text() {
    let app = open_settings_at(NARROW_WIDTH, WINDOW_HEIGHT);
    let slider = slider_touch(&app);
    assert_eq!(slider.accessible_role(), Some(AccessibleRole::Slider));
    assert_eq!(slider.accessible_label().as_deref(), Some("Volume"));
    assert_eq!(slider.accessible_value().as_deref(), Some("100"));
    assert_eq!(slider.accessible_value_minimum(), Some(0.0));
    assert_eq!(slider.accessible_value_maximum(), Some(100.0));
    assert_eq!(slider.accessible_value_step(), Some(5.0));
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
    press_at(&app, x + LEFT_END + (width - LEFT_END) * 0.4, middle);
    assert_eq!(applied_values(), [40], "the slider is heard at the press");
    assert!(saved_values().is_empty(), "nothing is saved while held");
    move_to(&app, x + LEFT_END + (width - LEFT_END) * 0.8, middle);
    move_to(&app, x + LEFT_END + (width - LEFT_END) * 0.2, middle);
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
    release_at(&app, x + LEFT_END + (width - LEFT_END) * 0.2, middle);
    assert_eq!(saved_values(), [20], "the drag's end saves once");
    assert_eq!(app.get_app_volume_percent(), 20);
    assert_eq!(
        read_state(|state| return state.app_volume_percent),
        Some(20)
    );
}

#[test]
fn the_left_end_and_a_drag_short_of_it_are_zero_the_icon_is_not_the_slider() {
    let app = open_settings_at(NARROW_WIDTH, WINDOW_HEIGHT);
    let (x, y, width, height) = slider_track(&app);
    let middle = y + height / 2.0;
    let (icon_x, icon_y, icon_w, icon_h) = box_of(&only(&app, "SettingsVolumeRow::volume-icon"));
    click_at(&app, icon_x + icon_w / 2.0, icon_y + icon_h / 2.0);
    assert_eq!(
        app.get_app_volume_percent(),
        100,
        "a click on the icon leaves the volume alone"
    );
    assert!(applied_values().is_empty());
    press_at(&app, x + LEFT_END + (width - LEFT_END) * 0.5, middle);
    move_to(&app, x + 4.0, middle);
    release_at(&app, x + 4.0, middle);
    assert_eq!(app.get_app_volume_percent(), 0);
    assert_eq!(volume_text(&app), "0%, silent");
    assert_eq!(slider_touch(&app).accessible_value().as_deref(), Some("0"));
    click_at(&app, x + LEFT_END + (width - LEFT_END) * 0.4, middle);
    assert_eq!(app.get_app_volume_percent(), 40);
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
    tap(&app, "PageDown");
    assert_eq!(app.get_app_volume_percent(), 0, "Page Down stops at 0");
    tap(&app, "PageUp");
    assert_eq!(app.get_app_volume_percent(), 10, "Page Up adds ten percent");
    tap(&app, "PageDown");
    assert_eq!(
        app.get_app_volume_percent(),
        0,
        "Page Down takes ten percent"
    );
    tap(&app, "End");
    assert_eq!(app.get_app_volume_percent(), 100);
    tap(&app, "PageUp");
    assert_eq!(app.get_app_volume_percent(), 100, "Page Up stops at 100");
    tap(&app, "PageDown");
    assert_eq!(app.get_app_volume_percent(), 90);
    tap(&app, "PageUp");
    assert_eq!(app.get_app_volume_percent(), 100);
    assert_eq!(
        applied_values(),
        [95, 100, 0, 10, 0, 100, 90, 100],
        "each key change reaches the engine"
    );
    assert_eq!(saved_values(), [95, 100, 0, 10, 0, 100, 90, 100]);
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
    let app = open_settings_at(NARROW_WIDTH, 600.0);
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
fn the_accessibility_actions_set_increment_and_decrement_the_percentage() {
    let app = open_settings_at(NARROW_WIDTH, WINDOW_HEIGHT);
    slider_touch(&app).invoke_accessible_decrement_action();
    settle();
    assert_eq!(app.get_app_volume_percent(), 95);
    assert_eq!(saved_values(), [95], "decrement commits at once");
    slider_touch(&app).invoke_accessible_increment_action();
    settle();
    assert_eq!(app.get_app_volume_percent(), 100);
    slider_touch(&app).set_accessible_value("40");
    settle();
    assert_eq!(app.get_app_volume_percent(), 40);
    assert_eq!(slider_touch(&app).accessible_value().as_deref(), Some("40"));
    assert_eq!(saved_values(), [95, 100, 40]);
    assert_eq!(applied_values(), [95, 100, 40]);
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
    assert_eq!(slider_touch(&app).accessible_value().as_deref(), Some("40"));
}

/// The page shows on both sides of the handle,
/// and nothing of the unfilled part is left at 100%,
/// where a rest of it would say that the volume can go higher.
#[test]
fn the_handle_stands_in_a_gap_and_a_full_volume_leaves_nothing_unfilled() {
    /// Free width on each side of the handle,
    /// the one of the seek bar.
    const GAP: f32 = 6.0;
    let app = open_settings_at(NARROW_WIDTH, WINDOW_HEIGHT);
    let part = |name: &str| return box_of(&only(&app, &format!("SettingsVolumeSlider::{name}")));
    let (_, _, unfilled_at_full, _) = part("unfilled");
    assert_eq!(unfilled_at_full, 0.0, "nothing is left at 100%");

    for percent in [0, 40] {
        app.set_app_volume_percent(percent);
        settle();
        let (track_x, _, track_w, _) = slider_track(&app);
        let (filled_x, _, filled_w, _) = part("filled");
        let (handle_x, _, handle_w, _) = part("handle");
        let (unfilled_x, _, unfilled_w, _) = part("unfilled");
        assert_eq!(filled_x, track_x, "{percent}%: from the left end");
        assert!(
            filled_w == 0.0 || (handle_x - (filled_x + filled_w) - GAP).abs() < 0.01,
            "{percent}%: a gap before the handle"
        );
        assert!(
            (unfilled_x - (handle_x + handle_w) - GAP).abs() < 0.01,
            "{percent}%: a gap behind the handle"
        );
        assert!(
            (unfilled_x + unfilled_w - (track_x + track_w)).abs() < 0.01,
            "{percent}%: to the right end"
        );
    }
}
