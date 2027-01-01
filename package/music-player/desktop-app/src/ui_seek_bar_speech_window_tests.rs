//! Window tests of what a screen reader is given on the seek bar (D197).
//!
//! What:
//! the tests land the keyboard on the seek bar,
//! read the accessible role,
//! name,
//! value and description that Slint hands AccessKit for the focused item,
//! and then move the bar with its own keys and let a song play.
//! Why:
//! Orca said only "Track position slider" and no time,
//! and a playing song must not make the focused slider speak every second;
//! only the focused item's own accessibility answers what the screen reader hears.

use i_slint_backend_testing::AccessibleRole;
use i_slint_core::accessibility::AccessibleStringProperty;
use i_slint_core::window::WindowInner;
use music_player::command::Update;
use slint::ComponentHandle;

use crate::AppWindow;
use crate::ui_test_support::{
    advance,
    focus_label,
    fresh_window_at,
    load_library,
    settle,
    tap,
};

/// What:
/// the accessible answers of the one item that holds keyboard focus,
/// after Slint's delegate focus resolves a radio group to its chosen option.
/// Why:
/// these are the properties the AccessKit adapter reads for the focused node,
/// so a test of them fails whenever the screen reader would hear something else.
/// Each optional field is absent when the item gives that property no value.
struct FocusedItem {
    role: AccessibleRole,
    label: Option<String>,
    value: Option<String>,
    description: Option<String>,
    minimum: Option<f64>,
    maximum: Option<f64>,
}

/// What:
/// `focused_item` resolves the focus item to the accessible item AccessKit reports for it.
/// Why:
/// `focused_accessible` in `ui_test_support` reads only the role and name;
/// the tests here also need the value,
/// description and numeric bounds the slider hands over.
fn focused_item(app: &AppWindow) -> FocusedItem {
    let window = app.window();
    let inner = WindowInner::from_pub(window);
    let focus_name = app.global::<crate::Focus>().get_label().to_string();
    let Some(focused) = inner.focus_item.borrow().upgrade() else {
        panic!("no focused item while the focus label is {focus_name:?}");
    };
    let mut focus = i_slint_core::accessibility::nearest_accessible_item(focused);
    if let Some(position) = i_slint_core::accessibility::accessible_focus_delegate_position(&focus)
    {
        let delegate = i_slint_core::accessibility::accessible_descendents(&focus).nth(position);
        if let Some(delegated) = delegate {
            focus = delegated;
        }
    }
    let label = focus
        .accessible_string_property(AccessibleStringProperty::Label)
        .map(|text| return text.to_string());
    let value = focus
        .accessible_string_property(AccessibleStringProperty::Value)
        .map(|text| return text.to_string());
    let description = focus
        .accessible_string_property(AccessibleStringProperty::Description)
        .map(|text| return text.to_string());
    let minimum = focus
        .accessible_string_property(AccessibleStringProperty::ValueMinimum)
        .and_then(|text| return text.parse::<f64>().ok());
    let maximum = focus
        .accessible_string_property(AccessibleStringProperty::ValueMaximum)
        .and_then(|text| return text.parse::<f64>().ok());
    return FocusedItem {
        role: focus.accessible_role(),
        label,
        value,
        description,
        minimum,
        maximum,
    };
}

/// What:
/// `tab_to_seek` presses Tab until the seek bar holds the keyboard.
/// Why:
/// the deck's focus order is fixed,
/// and every test starts from a fresh window whose keyboard is at the start.
fn tab_to_seek(app: &AppWindow) {
    for _ in 0..32 {
        tap(app, "Tab");
        if focus_label(app) == "seek" {
            return;
        }
    }
    panic!("Tab never reached the seek bar, last {}", focus_label(app));
}

/// What:
/// `apply_position` sends a position update the way the engine's updates do.
/// Why:
/// the bar and its time follow the engine's updates,
/// and the tests move the song without running an engine.
fn apply_position(
    app: &AppWindow,
    seconds: f64,
) {
    crate::ui_screen::apply_update(app, &Update::Position(seconds));
    settle();
}

/// What:
/// `assert_seek_time` checks that the focused seek bar gives its name and the time.
/// Why:
/// every step of the keyboard and playback checks the same two accessible answers.
fn assert_seek_time(
    app: &AppWindow,
    expected_time: &str,
) {
    let item = focused_item(app);
    assert_eq!(item.role, AccessibleRole::Slider);
    assert_eq!(item.label.as_deref(), Some("Track position"));
    assert_eq!(
        item.value.as_deref(),
        Some(expected_time),
        "the slider's accessible value"
    );
    // Only on Linux does the value not reach the screen reader as words, so only there the description repeats it.
    let expected_description = if cfg!(target_os = "linux") {
        expected_time
    } else {
        ""
    };
    assert_eq!(
        item.description.as_deref().unwrap_or_default(),
        expected_description,
        "the slider's accessible description"
    );
    assert_eq!(item.minimum, Some(0.0), "the slider's minimum");
    assert_eq!(item.maximum, Some(200.0), "the slider's maximum");
}

/// Longer than the pause the bar makes before it gives a new time (`withheld-time` in `ui/seek_row.slint`).
const PAST_THE_PAUSE_MS: u64 = 200;

/// What:
/// `assert_time_comes_after_a_pause` checks that the description is empty right after the time jumped,
/// and that the new time follows it.
/// Why:
/// Orca keeps silent about a description that is nearly the same as the one before,
/// and it says one that follows an empty one.
fn assert_time_comes_after_a_pause(
    app: &AppWindow,
    expected_time: &str,
) {
    let item = focused_item(app);
    assert_eq!(
        item.value.as_deref(),
        Some(expected_time),
        "the value is new at once"
    );
    assert_eq!(
        item.description.as_deref().unwrap_or_default(),
        "",
        "the description is empty first"
    );
    advance(PAST_THE_PAUSE_MS);
    assert_seek_time(app, expected_time);
}

/// What:
/// `a_held_seek_key_gives_one_time_at_its_end` repeats Right the way a held key does.
/// Why:
/// a person who holds the key wants to hear where it stopped,
/// and not every place on the way.
#[test]
fn a_held_seek_key_gives_one_time_at_its_end() {
    let (app, _host) = fresh_window_at(850.0, 900.0);
    load_library(&app);
    tab_to_seek(&app);
    for step in 1..=6_u32 {
        tap(&app, "Right");
        apply_position(&app, f64::from(step).mul_add(5.0, 100.0));
        // A keyboard repeats a held key about thirty times a second.
        advance(33);
        assert_eq!(
            focused_item(&app).description.unwrap_or_default(),
            "",
            "nothing is said on the way, step {step}"
        );
    }
    advance(PAST_THE_PAUSE_MS);
    assert_seek_time(&app, "2:10 of 3:20");
}

/// What:
/// `slint_hands_accesskit_a_named_slider_with_the_time_in_the_song` checks what Slint hands
/// AccessKit for the focused seek bar.
/// Why:
/// Orca reads the role,
/// name and description of a slider whose value is not a number;
/// the test asks the focused item itself so a name left elsewhere cannot pass.
#[test]
fn slint_hands_accesskit_a_named_slider_with_the_time_in_the_song() {
    let (app, _host) = fresh_window_at(850.0, 900.0);
    load_library(&app);
    apply_position(&app, 3.0);
    tab_to_seek(&app);
    assert_eq!(focus_label(&app), "seek");
    assert_seek_time(&app, "0:03 of 3:20");
}

/// What:
/// `a_song_whose_length_is_not_known_yet_speaks_only_its_elapsed_time`
/// checks the focused seek bar while a restored song stands at its place
/// and the engine has not reported a length.
/// Why:
/// a screen reader must hear the same as the eye sees:
/// the elapsed time,
/// with no invented total beside it.
#[test]
fn a_song_whose_length_is_not_known_yet_speaks_only_its_elapsed_time() {
    let (app, _host) = fresh_window_at(850.0, 900.0);
    load_library(&app);
    crate::ui_screen::apply_update(
        &app,
        &Update::NowPlaying {
            index: Some(1),
            name: "Abba/02 Fernando.mp3".into(),
            duration: 0.0,
        },
    );
    apply_position(&app, 36.0);
    tab_to_seek(&app);
    let item = focused_item(&app);
    assert_eq!(item.role, AccessibleRole::Slider);
    assert_eq!(item.label.as_deref(), Some("Track position"));
    assert_eq!(
        item.value.as_deref(),
        Some("0:36"),
        "no invented total is spoken"
    );
    let expected_description = if cfg!(target_os = "linux") {
        "0:36"
    } else {
        ""
    };
    assert_eq!(
        item.description.as_deref().unwrap_or_default(),
        expected_description,
        "the slider's accessible description"
    );
    assert_eq!(item.minimum, Some(0.0), "the slider's minimum");
    assert_eq!(item.maximum, Some(0.0), "no length is known yet");
}

/// What:
/// `a_playing_song_does_not_make_the_focused_seek_bar_change_every_second` checks that the
/// accessible time follows the song while the keyboard is away,
/// and stays still while it rests on the bar.
/// Why:
/// Orca speaks a focused slider when its value or description changes,
/// so a bar that updated its accessible time every second would talk over the music.
#[test]
fn a_playing_song_does_not_make_the_focused_seek_bar_change_every_second() {
    let (app, _host) = fresh_window_at(850.0, 900.0);
    load_library(&app);
    apply_position(&app, 3.0);
    apply_position(&app, 4.0);
    tab_to_seek(&app);
    assert_seek_time(&app, "0:04 of 3:20");
    for seconds in [5.0, 6.0, 7.0] {
        apply_position(&app, seconds);
        assert_seek_time(&app, "0:04 of 3:20");
    }
}

/// What:
/// `a_jump_from_elsewhere_gives_the_new_time_while_the_keyboard_rests_on_the_bar` lets another song start,
/// and lets a media key or a click move the song,
/// while the seek bar has the keyboard.
/// Why:
/// without it the bar would say the old song's time beside the new song's length.
#[test]
fn a_jump_from_elsewhere_gives_the_new_time_while_the_keyboard_rests_on_the_bar() {
    let (app, _host) = fresh_window_at(850.0, 900.0);
    load_library(&app);
    apply_position(&app, 100.0);
    tab_to_seek(&app);
    assert_seek_time(&app, "1:40 of 3:20");
    // The next song begins, and plays on without a word for each second.
    apply_position(&app, 0.0);
    assert_time_comes_after_a_pause(&app, "0:00 of 3:20");
    apply_position(&app, 1.0);
    assert_seek_time(&app, "0:00 of 3:20");
    // A click on the bar or a media key moves the song.
    apply_position(&app, 60.0);
    assert_time_comes_after_a_pause(&app, "1:00 of 3:20");
}

/// What:
/// `each_seek_key_gives_the_new_time_once_and_seeks_as_before` presses Left,
/// Right,
/// Home and End on the focused seek bar.
/// Why:
/// the keys must keep sending the same seek requests,
/// and after each one the screen reader gets the new time once,
/// not a bare count of seconds and not another change when the engine confirms.
#[test]
fn each_seek_key_gives_the_new_time_once_and_seeks_as_before() {
    let (app, host) = fresh_window_at(850.0, 900.0);
    load_library(&app);
    tab_to_seek(&app);
    assert_seek_time(&app, "1:40 of 3:20");
    for (key, expected_seek, position, expected_time) in [
        ("Left", "seek 95", 95.0, "1:35 of 3:20"),
        ("Right", "seek 100", 100.0, "1:40 of 3:20"),
        ("PageUp", "seek 120", 120.0, "2:00 of 3:20"),
        ("PageDown", "seek 100", 100.0, "1:40 of 3:20"),
        ("Home", "seek 0", 0.0, "0:00 of 3:20"),
        ("PageDown", "seek 0", 0.0, "0:00 of 3:20"),
        ("End", "seek 200", 200.0, "3:20 of 3:20"),
    ] {
        host.clear();
        tap(&app, key);
        assert_eq!(host.sent_texts(), [expected_seek], "{key}");
        assert_eq!(focus_label(&app), "seek", "{key} keeps the keyboard");
        assert_time_comes_after_a_pause(&app, expected_time);
        apply_position(&app, position);
        assert_seek_time(&app, expected_time);
    }
}
