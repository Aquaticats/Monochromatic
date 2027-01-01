//! Key presses,
//! releases and chords sent to a window the way the platform backend does.
//!
//! What:
//! `key_text` names the text a platform backend reports for a key or a character,
//! `key_down` and `key_up` send one key event,
//! `tap` presses and releases one key,
//! and `chord` holds the modifiers around a key tap.
//! Why:
//! every shortcut is tested through the window's own key scope and callbacks,
//! so the tests share one way to send the events the platform backend sends.

/// Imports the key and window event types that tests dispatch.
use slint::platform::{
    Key,
    WindowEvent,
};
/// Imports the component handle and shared string that build and read events.
use slint::{
    ComponentHandle,
    SharedString,
};

/// Imports the window under test.
use crate::AppWindow;

/// Imports the settling that runs Slint's pending handlers after an event.
use super::clock::settle;

/// What:
/// `key_text` gives the text a platform backend would report for a named key or a character.
/// Why:
/// Slint reports special keys as private characters.
fn key_text(key: &str) -> SharedString {
    return match key {
        "Up" => Key::UpArrow.into(),
        "Down" => Key::DownArrow.into(),
        "Left" => Key::LeftArrow.into(),
        "Right" => Key::RightArrow.into(),
        "Home" => Key::Home.into(),
        "End" => Key::End.into(),
        "PageUp" => Key::PageUp.into(),
        "PageDown" => Key::PageDown.into(),
        "Enter" => Key::Return.into(),
        "Escape" => Key::Escape.into(),
        "Delete" => Key::Delete.into(),
        "Backspace" => Key::Backspace.into(),
        "Tab" => Key::Tab.into(),
        "Backtab" => Key::Backtab.into(),
        "F5" => Key::F5.into(),
        "F10" => Key::F10.into(),
        "Menu" => Key::Menu.into(),
        "Ctrl" => Key::Control.into(),
        "Shift" => Key::Shift.into(),
        "Alt" => Key::Alt.into(),
        "Meta" => Key::Meta.into(),
        other => other.into(),
    };
}

/// What:
/// `key_down` sends one key press.
pub(crate) fn key_down(
    app: &AppWindow,
    key: &str,
) {
    app.window().dispatch_event(WindowEvent::KeyPressed {
        text: key_text(key),
    });
    settle();
}

/// What:
/// `key_up` sends one key release.
pub(crate) fn key_up(
    app: &AppWindow,
    key: &str,
) {
    app.window().dispatch_event(WindowEvent::KeyReleased {
        text: key_text(key),
    });
    settle();
}

/// What:
/// `tap` presses and releases one key.
pub(crate) fn tap(
    app: &AppWindow,
    key: &str,
) {
    key_down(app, key);
    key_up(app, key);
}

/// What:
/// `chord` holds the modifiers,
/// taps the key,
/// and releases the modifiers,
/// as a person does.
/// Why:
/// Slint tracks the modifiers from the modifier key events,
/// so a chord must press them first.
pub(crate) fn chord(
    app: &AppWindow,
    modifiers: &[&str],
    key: &str,
) {
    for modifier in modifiers {
        key_down(app, modifier);
    }
    tap(app, key);
    for modifier in modifiers.iter().rev() {
        key_up(app, modifier);
    }
}
