//! End-to-end test of `--screen-reader orca` with a real Slint client.
//!
//! The session hosts `slint-viewer` running the small picker fixture adapted from the browser-selector app.
//! The test waits for Orca to speak the window title and the focused button,
//! then presses `Tab` through the session and checks that the next and first buttons
//! are spoken and exposed as focused.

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
const WINDOW_TITLE: &str = "Browser Selector";

/// The button focused when the fixture opens.
const FIRST_CONTROL: &str = "Firefox";

/// The button reached by the first `Tab`.
const SECOND_CONTROL: &str = "Chromium";

/// A real Orca speaks a Slint picker's title and focused button,
/// and `Tab` moves focus by speech.
#[test]
fn a_real_orca_speaks_a_slint_picker_and_its_focus_moves() -> Result<()> {
    let fixture = fixture_path("slint_browser_picker.slint");
    let mut session = start("slint-picker", "slint-viewer", &fixture)?;
    session.wait_for_ping()?;
    let title = encode_text(WINDOW_TITLE);
    let first = encode_text(&format!("{FIRST_CONTROL} button"));
    let second = encode_text(&format!("{SECOND_CONTROL} button"));
    // What: Reads recorded speech from sequence zero until the title and first button appear.
    // Why: The initial activation and focus announcements may arrive as separate utterances.
    session.read_speech_until(0, |text| text.contains("words%20nobody%20speaks"))?;
    let (title_transcript, after_title) = session.read_speech_until(0, |text| {
        return text.contains(&title) && text.contains(&first);
    })?;
    assert!(
        title_transcript.contains(&title),
        "the Slint window title was not spoken: {title_transcript}"
    );
    assert!(
        title_transcript.contains(&first),
        "the focused Slint button was not spoken: {title_transcript}"
    );
    let focused = session.wait_for_focused_button(FIRST_CONTROL)?;
    assert!(
        focused.contains("role=push%20button"),
        "the focused Slint control is not a push button: {focused}"
    );
    session.press_key("tab")?;
    let (_second_transcript, after_second) = session.read_speech_until(after_title, |text| {
        return text.contains(&second);
    })?;
    session.wait_for_focused_button(SECOND_CONTROL)?;
    session.press_key("tab")?;
    session.read_speech_until(after_second, |text| {
        return text.contains(&first);
    })?;
    session.wait_for_focused_button(FIRST_CONTROL)?;
    session.finish()?;
    return Ok(());
}
