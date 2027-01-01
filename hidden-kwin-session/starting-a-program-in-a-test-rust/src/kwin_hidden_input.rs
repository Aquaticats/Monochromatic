//! Relations of a hidden KWin session with the pointer and chords:
//! how a test clicks at a place on the session's screen and holds modifiers while tapping one key.
//!
//! The fake input requests themselves are in `kwin_fake_input.rs`;
//! this file adds the methods on [`HiddenKwin`] that a test calls.

/// A mouse button sent through the fake input protocol.
/// What:
///     `PointerButton` of this crate.
/// Why:
///     `HiddenKwin::click` accepts one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PointerButton } from './kwin_fake_input.ts';
/// ```
use crate::kwin_fake_input::PointerButton;
/// The click at an absolute position.
/// What:
///     `send_click` of this crate.
/// Why:
///     `HiddenKwin::click` forwards to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sendClick } from './kwin_fake_input.ts';
/// ```
use crate::kwin_fake_input::send_click;
/// The modifier-held key press.
/// What:
///     `send_keysym_chord` of this crate.
/// Why:
///     `HiddenKwin::press_keysym_chord` forwards to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sendKeysymChord } from './kwin_fake_input.ts';
/// ```
use crate::kwin_fake_input::send_keysym_chord;
/// Keys sent as keysyms.
/// What:
///     `send_keysyms` of this crate.
/// Why:
///     `HiddenKwin::type_text` and `HiddenKwin::press_keysym` forward to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sendKeysyms } from './kwin_fake_input.ts';
/// ```
use crate::kwin_fake_input::send_keysyms;
/// The hidden KWin session.
/// What:
///     `HiddenKwin` of this crate.
/// Why:
///     The pointer and chord methods are on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HiddenKwin } from './kwin_for_a_test.ts';
/// ```
use crate::kwin_for_a_test::HiddenKwin;

/// Methods of a hidden KWin session that click and hold modifiers.
/// What:
///     `impl HiddenKwin` adds the pointer click and modifier-held keys to the session.
/// Why:
///     A test opens a menu by right click and closes it by a left click outside,
///     and sends a chord such as Shift+F10.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HiddenKwin { click(x: number, y: number, button: PointerButton): void; pressKeysymChord(held: number[], keysym: number): void; }
/// ```
impl HiddenKwin {
    /// What:
    ///     Types ASCII `text` through KWin's fake input protocol into the focused program.
    /// Why:
    ///     A test types Pinyin into a text field without a keyboard or a screen.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// typeText(text: string): void
    /// ```
    pub fn type_text(
        &self,
        text: &str,
    ) {
        let keysyms: Vec<u32> = text
            .chars()
            .map(|character| return character as u32)
            .collect();
        send_keysyms(
            &self.runtime().join(crate::kwin_for_a_test::DISPLAY),
            &keysyms,
        );
    }

    /// What:
    ///     Presses and releases one X11 keysym in the session,
    ///     such as `0x20` for space.
    /// Why:
    ///     A test commits a candidate or sends a key that is not text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pressKeysym(keysym: number): void
    /// ```
    pub fn press_keysym(
        &self,
        keysym: u32,
    ) {
        send_keysyms(
            &self.runtime().join(crate::kwin_for_a_test::DISPLAY),
            &[keysym],
        );
    }

    /// What:
    ///     Holds the keysyms in `held` down in order,
    ///     taps `keysym`,
    ///     and releases the modifiers in reverse order.
    /// Why:
    ///     A keyboard shortcut such as Shift+F10 needs the modifier held during the key press.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pressKeysymChord(held: number[], keysym: number): void
    /// ```
    pub fn press_keysym_chord(
        &self,
        held: &[u32],
        keysym: u32,
    ) {
        send_keysym_chord(
            &self.runtime().join(crate::kwin_for_a_test::DISPLAY),
            held,
            keysym,
        );
    }

    /// What:
    ///     Moves the pointer to `(x, y)` in the session's logical pixels and clicks `button` there.
    /// Why:
    ///     A test opens a menu with a right click and clicks outside it with the left button.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// click(x: number, y: number, button: PointerButton): void
    /// ```
    pub fn click(
        &self,
        x: f64,
        y: f64,
        button: PointerButton,
    ) {
        send_click(
            &self.runtime().join(crate::kwin_for_a_test::DISPLAY),
            x,
            y,
            button,
        );
    }
}
