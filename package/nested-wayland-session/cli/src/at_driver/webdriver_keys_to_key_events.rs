//! Turning AT Driver `pressKeys` raw key code points into nested-seat key events.
//!
//! The AT Driver draft borrows WebDriver's raw key strings:
//! a single Unicode code point,
//! with the private-use `U+E000` to `U+E05D` block naming non-character keys.
//! Keys depress in list order and release in reverse list order;
//! a shifted character depresses the left Shift key first when Shift is not already held.

/// The compositor's key injector,
/// which also routes keys through Orca's keyboard monitor.
use crate::input::send_key;
/// The key-name lookup shared with the `key` command.
use crate::key_name;
/// The US-layout character-to-key table shared with the `type` command.
use crate::keymap::char_to_key;
/// Error text helpers that build their message only on failure.
use crate::lazy_error_text::option_or_text;
/// The live compositor state holding the nested seat.
use crate::state::Compositor;
/// Error handling with context.
use anyhow::{
    Result,
    bail,
};
/// Smithay's key press and release state enum.
use smithay::backend::input::KeyState;

/// Evdev code of the left Shift key.
///
/// What:
///      `const LEFT_SHIFT_EVDEV: u32 = 42;`.
///  `u32` matches the evdev codes the input layer takes (siblings `u16` and `i32`).
/// Why:
///      Shifted characters need left Shift held around their key press.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LEFT_SHIFT_EVDEV = 42;
/// ```
const LEFT_SHIFT_EVDEV: u32 = 42;

/// Evdev code of the right Shift key.
///
/// What:
///      `const RIGHT_SHIFT_EVDEV: u32 = 54;`.
/// Why:
///      An explicit right Shift already holds Shift for the following shifted characters.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RIGHT_SHIFT_EVDEV = 54;
/// ```
const RIGHT_SHIFT_EVDEV: u32 = 54;

/// One raw key resolved to an evdev code and its Shift requirement.
///
/// What:
///      `struct KeyPress { evdev: u32, requires_shift: bool }`.
/// Why:
///      Non-character keys never need Shift while shifted US-layout characters do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeyPress = { evdev: number; requiresShift: boolean };
/// ```
struct KeyPress {
    /// Linux evdev key code.
    evdev: u32,
    /// Whether the key needs Shift held to produce the requested character.
    requires_shift: bool,
}

/// The press and release evdev events one `pressKeys` intent sends.
///
/// What:
///      `pub struct KeySequence { pub presses: Vec<u32>, pub releases: Vec<u32> }`.
/// Why:
///      The session layer sends all presses in order and then all releases in reverse order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type KeySequence = { presses: number[]; releases: number[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeySequence {
    /// Evdev codes to press in order,
    /// including synthetic Shift presses.
    pub presses: Vec<u32>,
    /// Evdev codes to release in the draft's reverse order.
    pub releases: Vec<u32>,
}

/// Resolves a named key through the shared key-name table.
///
/// What:
///      `fn named_key(name: &str) -> Result<KeyPress, String>`.
/// Why:
///      The private-use WebDriver keys map onto kernel key names the `key` command already knows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namedKey = (name: string): KeyPress => ({ evdev: resolve(name), requiresShift: false });
/// ```
fn named_key(name: &str) -> Result<KeyPress, String> {
    let code = option_or_text(
        key_name::resolve(name),
        format_args!("the key table has no entry for WebDriver key {name}"),
    )?;
    return Ok(KeyPress {
        evdev: code,
        requires_shift: false,
    });
}

/// Resolves one WebDriver raw key code point.
///
/// What:
///      `fn resolve_webdriver_key(key: char) -> Result<KeyPress, String>`.
///  Private-use codes follow the WebDriver keyboard-actions table;
///  every other character uses the US-layout map.
/// Why:
///      The AT Driver draft says each raw key has the same meaning as in WebDriver's keyboard actions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveWebdriverKey(key: string): KeyPress { ... }
/// ```
fn resolve_webdriver_key(key: char) -> Result<KeyPress, String> {
    match key {
        '\u{e000}' => {
            return Err("WebDriver key U+E000 Unidentified is not a pressable key".to_string());
        }
        '\u{e001}' => return named_key("cancel"),
        '\u{e002}' => return named_key("help"),
        '\u{e003}' => return named_key("backspace"),
        '\u{e004}' => return named_key("tab"),
        '\u{e005}' => return named_key("clear"),
        '\u{e006}' => return named_key("return"),
        '\u{e007}' => return named_key("kpenter"),
        '\u{e008}' => return named_key("shift"),
        '\u{e009}' => return named_key("control"),
        '\u{e00a}' => return named_key("alt"),
        '\u{e00b}' => return named_key("pause"),
        '\u{e00c}' => return named_key("escape"),
        '\u{e00d}' => return named_key("space"),
        '\u{e00e}' => return named_key("pageup"),
        '\u{e00f}' => return named_key("pagedown"),
        '\u{e010}' => return named_key("end"),
        '\u{e011}' => return named_key("home"),
        '\u{e012}' => return named_key("arrowleft"),
        '\u{e013}' => return named_key("arrowup"),
        '\u{e014}' => return named_key("arrowright"),
        '\u{e015}' => return named_key("arrowdown"),
        '\u{e016}' => return named_key("insert"),
        '\u{e017}' => return named_key("delete"),
        '\u{e018}' => return character_key(';'),
        '\u{e019}' => return character_key('='),
        '\u{e01a}' => return named_key("kp0"),
        '\u{e01b}' => return named_key("kp1"),
        '\u{e01c}' => return named_key("kp2"),
        '\u{e01d}' => return named_key("kp3"),
        '\u{e01e}' => return named_key("kp4"),
        '\u{e01f}' => return named_key("kp5"),
        '\u{e020}' => return named_key("kp6"),
        '\u{e021}' => return named_key("kp7"),
        '\u{e022}' => return named_key("kp8"),
        '\u{e023}' => return named_key("kp9"),
        '\u{e024}' => return named_key("kpasterisk"),
        '\u{e025}' => return named_key("kpadd"),
        '\u{e026}' => return named_key("kpcomma"),
        '\u{e027}' => return named_key("kpsubtract"),
        '\u{e028}' => return named_key("kpdecimal"),
        '\u{e029}' => return named_key("kpdivide"),
        '\u{e031}' => return named_key("f1"),
        '\u{e032}' => return named_key("f2"),
        '\u{e033}' => return named_key("f3"),
        '\u{e034}' => return named_key("f4"),
        '\u{e035}' => return named_key("f5"),
        '\u{e036}' => return named_key("f6"),
        '\u{e037}' => return named_key("f7"),
        '\u{e038}' => return named_key("f8"),
        '\u{e039}' => return named_key("f9"),
        '\u{e03a}' => return named_key("f10"),
        '\u{e03b}' => return named_key("f11"),
        '\u{e03c}' => return named_key("f12"),
        '\u{e03d}' => return named_key("meta"),
        '\u{e040}' => return named_key("zenkakuhankaku"),
        '\u{e050}' => return named_key("rshift"),
        '\u{e051}' => return named_key("rctrl"),
        '\u{e052}' => return named_key("ralt"),
        '\u{e053}' => return named_key("rmeta"),
        '\u{e054}' => return named_key("pageup"),
        '\u{e055}' => return named_key("pagedown"),
        '\u{e056}' => return named_key("end"),
        '\u{e057}' => return named_key("home"),
        '\u{e058}' => return named_key("arrowleft"),
        '\u{e059}' => return named_key("arrowup"),
        '\u{e05a}' => return named_key("arrowright"),
        '\u{e05b}' => return named_key("arrowdown"),
        '\u{e05c}' => return named_key("insert"),
        '\u{e05d}' => return named_key("delete"),
        other if (0xe000..=0xf8ff).contains(&u32::from(other)) => {
            return Err(format!(
                "WebDriver private-use key U+{:04X} is not in the WebDriver key table",
                u32::from(other)
            ));
        }
        other => return character_key(other),
    }
}

/// Resolves a produceable character through the US-layout table.
///
/// What:
///      `fn character_key(character: char) -> Result<KeyPress, String>`.
/// Why:
///      Letters,
///  digits,
///  punctuation,
///  and Tab or Return map to their layout keys and Shift flag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const characterKey = (character: string): KeyPress => {
///   const entry = charToKey(character); if (!entry) throw new Error(...);
///   return { evdev: entry[0], requiresShift: entry[1] };
/// };
/// ```
fn character_key(character: char) -> Result<KeyPress, String> {
    let (evdev, requires_shift) = option_or_text(
        char_to_key(character),
        format_args!(
            "key U+{:04X} is not on the US keyboard layout",
            u32::from(character)
        ),
    )?;
    return Ok(KeyPress {
        evdev,
        requires_shift,
    });
}

/// Plans the press and release event codes for one `pressKeys` intent.
///
/// What:
///      `pub fn plan_press_keys(keys: &[char]) -> Result<KeySequence, String>`.
///  Presses follow the input order;
///  releases are the reverse order with each synthetic Shift released right after its character.
/// Why:
///      The draft defines the press and release order,
///  and a shifted character must have Shift down before its key and up after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planPressKeys(keys: string[]): KeySequence { ... }
/// ```
pub fn plan_press_keys(keys: &[char]) -> Result<KeySequence, String> {
    let mut presses: Vec<u32> = Vec::new();
    let mut release_order: Vec<(u32, bool)> = Vec::new();
    let mut shift_held = false;
    for key in keys {
        let press = resolve_webdriver_key(*key)?;
        if press.evdev == LEFT_SHIFT_EVDEV || press.evdev == RIGHT_SHIFT_EVDEV {
            presses.push(press.evdev);
            release_order.push((press.evdev, false));
            shift_held = true;
            continue;
        }
        let mut auto_shift = false;
        if press.requires_shift && !shift_held {
            presses.push(LEFT_SHIFT_EVDEV);
            auto_shift = true;
            shift_held = true;
        }
        presses.push(press.evdev);
        release_order.push((press.evdev, auto_shift));
    }
    let mut releases: Vec<u32> = Vec::new();
    let mut index = release_order.len();
    while index > 0 {
        index -= 1;
        let (evdev, auto_shift) = release_order[index];
        releases.push(evdev);
        if auto_shift {
            releases.push(LEFT_SHIFT_EVDEV);
        }
    }
    return Ok(KeySequence {
        presses,
        releases,
    });
}

/// Sends one planned key sequence through the nested seat.
///
/// What:
///      `pub fn apply_key_sequence(state: &mut Compositor, sequence: &KeySequence) -> Result<()>`.
/// Why:
///      `send_key` routes each event through Orca's keyboard monitor and then the focused app.
///
/// # Errors
///
/// Fails when the nested seat has no keyboard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyKeySequence(state: Compositor, sequence: KeySequence): void {
///   for (const code of sequence.presses) sendKey(state, code, "pressed");
///   for (const code of sequence.releases) sendKey(state, code, "released");
/// }
/// ```
pub fn apply_key_sequence(
    state: &mut Compositor,
    sequence: &KeySequence,
) -> Result<()> {
    if state.seat.get_keyboard().is_none() {
        bail!("the nested seat has no keyboard");
    }
    for evdev in &sequence.presses {
        send_key(state, *evdev, KeyState::Pressed);
    }
    for evdev in &sequence.releases {
        send_key(state, *evdev, KeyState::Released);
    }
    return Ok(());
}

/// Unit tests for WebDriver key mapping and ordering.
#[cfg(test)]
#[path = "webdriver_keys_to_key_events_tests.rs"]
mod tests;
