//! End-to-end test of `--screen-reader orca` with a real Qt Quick client.
//!
//! The session hosts `qml6` running the small Qt Quick Controls fixture built from the
//! file-manager Qt app's QML shape.
//! The test waits for Orca to speak the window title,
//! then presses `Tab` through the session and checks that both buttons and the return to the first
//! are spoken and exposed as focused.

use monochromatic_empty_home as _;

/// Imports the result channel for the test.
use anyhow::Result;

/// Imports the shared real-Orca session harness.
mod real_orca_session;

/// Imports the harness helpers and the wire-text encoder used for expectations.
use crate::real_orca_session::{
    fixture_path,
    start,
};

/// Imports the percent-encoding used by control answers for speech and accessible names.
use nested_wayland_session::wire_text::encode_text;

/// The fixture's window title.
const WINDOW_TITLE: &str = "Qt Browser Picker";

/// The first button reached by `Tab`.
const FIRST_CONTROL: &str = "Firefox";

/// The second button reached by `Tab`.
const SECOND_CONTROL: &str = "Chromium";

/// A real Orca speaks a Qt Quick window's title and focused buttons,
/// and `Tab` moves focus by speech.
#[test]
fn a_real_orca_speaks_a_qt_picker_and_its_focus_moves() -> Result<()> {
    let fixture = fixture_path("qt_browser_picker.qml");
    let mut session = start("qt-picker", "qml6", &fixture)?;
    session.wait_for_ping()?;
    let title = encode_text(WINDOW_TITLE);
    let first = encode_text(&format!("{FIRST_CONTROL} button"));
    let second = encode_text(&format!("{SECOND_CONTROL} button"));
    // What: Reads recorded speech from sequence zero until the Qt window title appears.
    // Why: Qt's active-window event speaks the title before any control takes focus.
    let (title_transcript, after_title) = session.read_speech_until(0, |text| {
        return text.contains(&title);
    })?;
    assert!(
        title_transcript.contains(&title),
        "the Qt window title was not spoken: {title_transcript}"
    );
    session.press_key("tab")?;
    let (first_transcript, after_first) = session.read_speech_until(after_title, |text| {
        return text.contains(&first);
    })?;
    assert!(
        first_transcript.contains(&first),
        "the first focused Qt button was not spoken: {first_transcript}"
    );
    let focused = session.wait_for_focused_button(FIRST_CONTROL)?;
    assert!(
        focused.contains("role=push%20button"),
        "the focused Qt control is not a push button: {focused}"
    );
    session.press_key("tab")?;
    let (second_transcript, after_second) = session.read_speech_until(after_first, |text| {
        return text.contains(&second);
    })?;
    assert!(
        second_transcript.contains(&second),
        "the second focused Qt button was not spoken: {second_transcript}"
    );
    session.wait_for_focused_button(SECOND_CONTROL)?;
    session.press_key("tab")?;
    let (return_transcript, _after_return) = session.read_speech_until(after_second, |text| {
        return text.contains(&first);
    })?;
    assert!(
        return_transcript.contains(&first),
        "the return to the first Qt button was not spoken: {return_transcript}"
    );
    session.wait_for_focused_button(FIRST_CONTROL)?;
    session.finish()?;
    return Ok(());
}
