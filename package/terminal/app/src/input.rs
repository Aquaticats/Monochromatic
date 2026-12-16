//! Keyboard input encoding for terminal PTY writes.

/// What:
///      `const ...: &str` declares borrowed string constants for Slint-sent special-key names.
///  Sibling `String` would allocate at runtime.
/// Why:
///       Keeping names in one place prevents the Slint callback and tests from disagreeing about non-printable keys.
const KEY_BACKSPACE: &str = "Backspace";
/// What:
///      `const KEY_TAB: &str = "Tab"`.
///  A borrowed compile-time string constant (`&str`,
///  a view into bytes baked into the binary;
///  the sibling `String` would heap-allocate at runtime) holding Slint's event name for the Tab key.
/// Why:
///       `encode_terminal_key` matches the incoming Slint key-event name
///           against this constant to emit the Tab byte (`\t`) for the PTY;
///           one named literal keeps the callback and the tests in agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_TAB = "Tab";
/// ```
const KEY_TAB: &str = "Tab";
/// What:
///      `const KEY_RETURN: &str = "Return"`.
///  A borrowed compile-time string constant (`&str`,
///  a view into bytes baked into the binary;
///           the sibling `String` would heap-allocate at runtime) holding
///           Slint's event name for the Return (Enter) key.
/// Why:
///       `encode_terminal_key` matches the incoming Slint key-event name
///           against this constant to emit the carriage-return byte (`\r`) for the PTY;
///  one named literal keeps the callback and tests aligned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_RETURN = "Return";
/// ```
const KEY_RETURN: &str = "Return";
/// What:
///      `const KEY_ESCAPE: &str = "Escape"`.
///  A borrowed compile-time string constant (`&str`,
///  a view into bytes baked into the binary;
///           the sibling `String` would heap-allocate at runtime) holding Slint's event name for the Escape key.
/// Why:
///       `encode_terminal_key` matches the incoming Slint key-event name
///           against this constant to emit the ESC byte (`\x1b`) for the PTY;
///           one named literal keeps the callback and the tests in agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_ESCAPE = "Escape";
/// ```
const KEY_ESCAPE: &str = "Escape";
/// What:
///      `const KEY_BACKTAB: &str = "Backtab"`.
///  A borrowed compile-time string constant (`&str`,
///  a view into bytes baked into the binary;
///           the sibling `String` would heap-allocate at runtime) holding Slint's event name for Backtab (Shift+Tab).
/// Why:
///       `encode_terminal_key` matches the incoming Slint key-event name
///           against this constant to emit the Backtab escape sequence
///           (`\x1b[Z`) for the PTY;
///  one named literal keeps the callback and tests in agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_BACKTAB = "Backtab";
/// ```
const KEY_BACKTAB: &str = "Backtab";
/// What:
///      `const KEY_DELETE: &str = "Delete"`.
///  A borrowed compile-time string constant (`&str`,
///  a view into bytes baked into the binary;
///           the sibling `String` would heap-allocate at runtime) holding
///           Slint's event name for the forward-Delete key.
/// Why:
///       `encode_terminal_key` matches the incoming Slint key-event name
///           against this constant to emit the Delete escape sequence
///           (`\x1b[3~`) for the PTY;
///  one named literal keeps the callback and tests in agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_DELETE = "Delete";
/// ```
const KEY_DELETE: &str = "Delete";
/// What:
///      `const KEY_INSERT: &str = "Insert"`.
///  A borrowed compile-time string constant (`&str`,
///  a view into bytes baked into the binary;
///           the sibling `String` would heap-allocate at runtime) holding Slint's event name for the Insert key.
/// Why:
///       `encode_terminal_key` matches the incoming Slint key-event name
///           against this constant to emit the Insert escape sequence
///           (`\x1b[2~`) for the PTY;
///  one named literal keeps the callback and tests in agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_INSERT = "Insert";
/// ```
const KEY_INSERT: &str = "Insert";
/// What:
///      `const KEY_UP_ARROW: &str = "UpArrow"`.
///  A borrowed compile-time string constant (`&str`,
///  a view into bytes baked into the binary;
///           the sibling `String` would heap-allocate at runtime) holding Slint's event name for the Up-arrow key.
/// Why:
///       `encode_terminal_key` matches the incoming Slint key-event name
///           against this constant to emit the cursor-up escape sequence
///           (`\x1b[A`) for the PTY;
///  one named literal keeps the callback and tests in agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_UP_ARROW = "UpArrow";
/// ```
const KEY_UP_ARROW: &str = "UpArrow";
/// What:
///      `const KEY_DOWN_ARROW: &str = "DownArrow"`.
///  A borrowed compile-time string constant (`&str`,
///  a view into bytes baked into the binary;
///  the sibling `String` would heap-allocate at runtime) holding Slint's event name for the Down-arrow key.
/// Why:
///       `encode_terminal_key` matches the incoming Slint key-event name
///           against this constant to emit the cursor-down escape sequence
///           (`\x1b[B`) for the PTY;
///  one named literal keeps the callback and tests in agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_DOWN_ARROW = "DownArrow";
/// ```
const KEY_DOWN_ARROW: &str = "DownArrow";
/// What:
///      `const KEY_LEFT_ARROW: &str = "LeftArrow"`.
///  A borrowed compile-time string constant (`&str`,
///  a view into bytes baked into the binary;
///  the sibling `String` would heap-allocate at runtime) holding Slint's event name for the Left-arrow key.
/// Why:
///       `encode_terminal_key` matches the incoming Slint key-event name
///           against this constant to emit the cursor-left escape sequence
///           (`\x1b[D`) for the PTY;
///  one named literal keeps the callback and tests in agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_LEFT_ARROW = "LeftArrow";
/// ```
const KEY_LEFT_ARROW: &str = "LeftArrow";
/// What:
///      `const KEY_RIGHT_ARROW: &str = "RightArrow"`.
///  A borrowed compile-time string constant (`&str`,
///  a view into bytes baked into the binary;
///  the sibling `String` would heap-allocate at runtime) holding Slint's event name for the Right-arrow key.
/// Why:
///       `encode_terminal_key` matches the incoming Slint key-event name
///           against this constant to emit the cursor-right escape sequence
///           (`\x1b[C`) for the PTY;
///  one named literal keeps the callback and tests in agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_RIGHT_ARROW = "RightArrow";
/// ```
const KEY_RIGHT_ARROW: &str = "RightArrow";
/// What:
///      `const KEY_HOME: &str = "Home"`.
///  A borrowed compile-time string constant (`&str`,
///  a view into bytes baked into the binary;
///  the sibling `String` would heap-allocate at runtime) holding Slint's event name for the Home key.
/// Why:
///       `encode_terminal_key` matches the incoming Slint key-event name
///           against this constant to emit the cursor-home escape sequence
///           (`\x1b[H`) for the PTY;
///  one named literal keeps the callback and tests in agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_HOME = "Home";
/// ```
const KEY_HOME: &str = "Home";
/// What:
///      `const KEY_END: &str = "End"`.
///  A borrowed compile-time string constant (`&str`,
///  a view into bytes baked into the binary;
///  the sibling `String` would heap-allocate at runtime) holding Slint's event name for the End key.
/// Why:
///       `encode_terminal_key` matches the incoming Slint key-event name
///           against this constant to emit the cursor-end escape sequence
///           (`\x1b[F`) for the PTY;
///  one named literal keeps the callback and tests in agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_END = "End";
/// ```
const KEY_END: &str = "End";
/// What:
///      `const KEY_PAGE_UP: &str = "PageUp"`.
///  A borrowed compile-time string constant (`&str`,
///  a view into bytes baked into the binary;
///           the sibling `String` would heap-allocate at runtime) holding Slint's event name for the Page Up key.
/// Why:
///       `encode_terminal_key` matches the incoming Slint key-event name
///           against this constant to emit the Page Up escape sequence
///           (`\x1b[5~`) for the PTY;
///  one named literal keeps the callback and tests in agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_PAGE_UP = "PageUp";
/// ```
const KEY_PAGE_UP: &str = "PageUp";
/// What:
///      `const KEY_PAGE_DOWN: &str = "PageDown"`.
///  A borrowed compile-time string constant (`&str`,
///  a view into bytes baked into the binary;
///           the sibling `String` would heap-allocate at runtime) holding Slint's event name for the Page Down key.
/// Why:
///       `encode_terminal_key` matches the incoming Slint key-event name
///           against this constant to emit the Page Down escape sequence
///           (`\x1b[6~`) for the PTY;
///  one named literal keeps the callback and tests in agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_PAGE_DOWN = "PageDown";
/// ```
const KEY_PAGE_DOWN: &str = "PageDown";
/// What:
///      `const KEY_F1: &str = "F1"`.
///  A borrowed compile-time string constant (`&str`,
///  a view into bytes baked into the binary;
///  the sibling `String` would heap-allocate at runtime) holding Slint's event name for the F1 function key.
/// Why:
///       `encode_terminal_key` matches the incoming Slint key-event name
///           against this constant to emit the F1 escape sequence (`\x1bOP`) for the PTY;
///  one named literal keeps the callback and tests in agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_F1 = "F1";
/// ```
const KEY_F1: &str = "F1";
/// What:
///      `const KEY_F2: &str = "F2"`.
///  A borrowed compile-time string constant (`&str`,
///  a view into bytes baked into the binary;
///  the sibling `String` would heap-allocate at runtime) holding Slint's event name for the F2 function key.
/// Why:
///       `encode_terminal_key` matches the incoming Slint key-event name
///           against this constant to emit the F2 escape sequence (`\x1bOQ`) for the PTY;
///  one named literal keeps the callback and tests in agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_F2 = "F2";
/// ```
const KEY_F2: &str = "F2";
/// What:
///      `const KEY_F3: &str = "F3"`.
///  A borrowed compile-time string constant (`&str`,
///  a view into bytes baked into the binary;
///  the sibling `String` would heap-allocate at runtime) holding Slint's event name for the F3 function key.
/// Why:
///       `encode_terminal_key` matches the incoming Slint key-event name
///           against this constant to emit the F3 escape sequence (`\x1bOR`) for the PTY;
///  one named literal keeps the callback and tests in agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_F3 = "F3";
/// ```
const KEY_F3: &str = "F3";
/// What:
///      `const KEY_F4: &str = "F4"`.
///  A borrowed compile-time string constant (`&str`,
///  a view into bytes baked into the binary;
///  the sibling `String` would heap-allocate at runtime) holding Slint's event name for the F4 function key.
/// Why:
///       `encode_terminal_key` matches the incoming Slint key-event name
///           against this constant to emit the F4 escape sequence (`\x1bOS`) for the PTY;
///  one named literal keeps the callback and tests in agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_F4 = "F4";
/// ```
const KEY_F4: &str = "F4";
/// What:
///      `const KEY_F5: &str = "F5"`.
///  A borrowed compile-time string constant (`&str`,
///  a view into bytes baked into the binary;
///  the sibling `String` would heap-allocate at runtime) holding Slint's event name for the F5 function key.
/// Why:
///       `encode_terminal_key` matches the incoming Slint key-event name
///           against this constant to emit the F5 escape sequence (`\x1b[15~`) for the PTY;
///  one named literal keeps the callback and tests in agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_F5 = "F5";
/// ```
const KEY_F5: &str = "F5";
/// What:
///      `const KEY_F6: &str = "F6"`.
///  A borrowed compile-time string constant (`&str`,
///  a view into bytes baked into the binary;
///  the sibling `String` would heap-allocate at runtime) holding Slint's event name for the F6 function key.
/// Why:
///       `encode_terminal_key` matches the incoming Slint key-event name
///           against this constant to emit the F6 escape sequence (`\x1b[17~`) for the PTY;
///  one named literal keeps the callback and tests in agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_F6 = "F6";
/// ```
const KEY_F6: &str = "F6";
/// What:
///      `const KEY_F7: &str = "F7"`.
///  A borrowed compile-time string constant (`&str`,
///  a view into bytes baked into the binary;
///  the sibling `String` would heap-allocate at runtime) holding Slint's event name for the F7 function key.
/// Why:
///       `encode_terminal_key` matches the incoming Slint key-event name
///           against this constant to emit the F7 escape sequence (`\x1b[18~`) for the PTY;
///  one named literal keeps the callback and tests in agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_F7 = "F7";
/// ```
const KEY_F7: &str = "F7";
/// What:
///      `const KEY_F8: &str = "F8"`.
///  A borrowed compile-time string constant (`&str`,
///  a view into bytes baked into the binary;
///  the sibling `String` would heap-allocate at runtime) holding Slint's event name for the F8 function key.
/// Why:
///       `encode_terminal_key` matches the incoming Slint key-event name
///           against this constant to emit the F8 escape sequence (`\x1b[19~`) for the PTY;
///  one named literal keeps the callback and tests in agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_F8 = "F8";
/// ```
const KEY_F8: &str = "F8";
/// What:
///      `const KEY_F9: &str = "F9"`.
///  A borrowed compile-time string constant (`&str`,
///  a view into bytes baked into the binary;
///  the sibling `String` would heap-allocate at runtime) holding Slint's event name for the F9 function key.
/// Why:
///       `encode_terminal_key` matches the incoming Slint key-event name
///           against this constant to emit the F9 escape sequence (`\x1b[20~`) for the PTY;
///  one named literal keeps the callback and tests in agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_F9 = "F9";
/// ```
const KEY_F9: &str = "F9";
/// What:
///      `const KEY_F10: &str = "F10"`.
///  A borrowed compile-time string constant (`&str`,
///  a view into bytes baked into the binary;
///  the sibling `String` would heap-allocate at runtime) holding Slint's event name for the F10 function key.
/// Why:
///       `encode_terminal_key` matches the incoming Slint key-event name
///           against this constant to emit the F10 escape sequence (`\x1b[21~`) for the PTY;
///  one named literal keeps the callback and tests in agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_F10 = "F10";
/// ```
const KEY_F10: &str = "F10";
/// What:
///      `const KEY_F11: &str = "F11"`.
///  A borrowed compile-time string constant (`&str`,
///  a view into bytes baked into the binary;
///  the sibling `String` would heap-allocate at runtime) holding Slint's event name for the F11 function key.
/// Why:
///       `encode_terminal_key` matches the incoming Slint key-event name
///           against this constant to emit the F11 escape sequence (`\x1b[23~`) for the PTY;
///  one named literal keeps the callback and tests in agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_F11 = "F11";
/// ```
const KEY_F11: &str = "F11";
/// What:
///      `const KEY_F12: &str = "F12"`.
///  A borrowed compile-time string constant (`&str`,
///  a view into bytes baked into the binary;
///  the sibling `String` would heap-allocate at runtime) holding Slint's event name for the F12 function key.
/// Why:
///       `encode_terminal_key` matches the incoming Slint key-event name
///           against this constant to emit the F12 escape sequence (`\x1b[24~`) for the PTY;
///  one named literal keeps the callback and tests in agreement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEY_F12 = "F12";
/// ```
const KEY_F12: &str = "F12";

/// What:
///      `pub fn encode_terminal_key(...) -> Option<Vec<u8>>` converts one Slint key event into bytes for a PTY.
///  `Option` is Rust's `value | null`;
///  `Vec<u8>` is a growable byte array.
/// Why:
///       The UI should not know terminal escape sequences or control-byte math.
pub fn encode_terminal_key(
    key_text: &str,
    control: bool,
    alt: bool,
    shift: bool,
) -> Option<Vec<u8>> {
    // What:     `if let Some(encoded) = encode_named_key(...)` checks whether the
    //           Slint event names a special key and encodes it with its modifiers.
    // Why:      Named keys use modifier-aware escape sequences rather than text.
    if let Some(encoded) = encode_named_key(key_text, control, alt, shift) {
        // What:     `return Some(encoded)` hands the named-key bytes to the caller.
        // Why:      The named-key path already encodes every modifier it accepts.
        return Some(encoded);
    }
    // What:     `let encoded = encode_unprefixed_key(...) ?` handles control and
    //           printable text; `?` returns `None` when neither accepts the key.
    // Why:      Modifier-only or unknown events should not write text to the shell.
    let encoded = encode_unprefixed_key(key_text, control)?;
    // What:     `if alt { ... } else { ... }` optionally prefixes ESC for
    //           Alt-modified text or control bytes.
    // Why:      Many terminal programs treat Alt+x as ESC followed by x.
    if alt {
        // What:     `Vec::with_capacity(encoded.len() + 1)` allocates a byte vector
        //           with room for ESC plus the encoded key.
        // Why:      Avoid reallocating while prefixing the Alt escape byte.
        let mut prefixed = Vec::with_capacity(encoded.len() + 1);
        // What:     `prefixed.push(0x1b)` appends ASCII ESC.
        // Why:      ESC is the conventional terminal Alt prefix.
        prefixed.push(0x1b);
        // What:     `prefixed.extend(encoded)` moves all encoded bytes into the new vector.
        // Why:      Preserve the original key sequence after the Alt prefix.
        prefixed.extend(encoded);
        // What:     `Some(prefixed)` returns the present prefixed byte vector.
        // Why:      The caller should write these bytes to the PTY.
        return Some(prefixed);
    } else {
        // What:     `Some(encoded)` returns the present unmodified byte vector.
        // Why:      No Alt prefix is needed.
        return Some(encoded);
    }
}

/// What:
///      `fn encode_unprefixed_key(...) -> Option<Vec<u8>>` tries the control encoder
///           (only while Ctrl is held),
///  then the printable-text encoder.
/// Why:
///       Named keys are handled before this helper, so only single-character
///  control and printable input reach it.
fn encode_unprefixed_key(
    key_text: &str,
    control: bool,
) -> Option<Vec<u8>> {
    if control && let Some(encoded) = encode_control_key(key_text) {
        return Some(encoded);
    }
    return encode_printable_text(key_text);
}

/// What:
///      `fn encode_control_key(...) -> Option<Vec<u8>>` handles Ctrl with one
///           printable key text,
///  including letters and the punctuation that has a C0 or DEL control meaning.
/// Why:
///       Shell shortcuts such as Ctrl+C,
///  Ctrl+Space and Ctrl+open-bracket are control bytes,
///  not text.
fn encode_control_key(key_text: &str) -> Option<Vec<u8>> {
    // What:     `let mut chars = key_text.chars()` creates a Unicode character iterator.
    // Why:      Ctrl mapping only applies to a single visible character.
    let mut chars = key_text.chars();
    // What:     `let first = chars.next()?` reads the first character or returns `None`.
    // Why:      Empty key text cannot produce a control byte.
    let first = chars.next()?;
    // What:     `if chars.next().is_some() { return None; }` rejects multi-character text.
    // Why:      Ctrl mapping for pasted or composed strings would be ambiguous.
    if chars.next().is_some() {
        return None;
    }
    // What:     `let control_byte = match first { ... }` maps one character to
    //           its control byte. `match` is a switch that returns one arm's value.
    // Why:      Letters, space, punctuation and digits with a C0 meaning must become
    //           control bytes rather than fall through to literal text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const controlByte = ctrlByte(first);
    // ```
    let control_byte = match first {
        // What:     `'a'..='z'` is an inclusive character range.
        // Why:      Ctrl+A through Ctrl+Z are bytes 1 through 26.
        'a'..='z' => first as u8 - b'a' + 1,
        // What:     `'A'..='Z'` handles shifted or uppercase letters.
        // Why:      Slint may report an uppercase letter text while Ctrl is held.
        'A'..='Z' => first as u8 - b'A' + 1,
        // What:     `' ' | '@' | '2'` ORs alternatives that send NUL.
        // Why:      Space, @ and 2 are the common ways a keyboard sends Ctrl+Space or Ctrl+@.
        ' ' | '@' | '2' => 0x00,
        // What:     `'[' | '3'` includes the open-bracket key that sends ESC.
        // Why:      Ctrl+open-bracket is the standard Escape control byte.
        '[' | '3' => 0x1b,
        // What:     `'\\' | '4'` includes backslash that sends FS.
        // Why:      Ctrl+backslash must reach the shell as 0x1c.
        '\\' | '4' => 0x1c,
        // What:     `']' | '5'` includes close-bracket that sends GS.
        // Why:      Ctrl+close-bracket must reach the shell as 0x1d.
        ']' | '5' => 0x1d,
        // What:     `'^' | '6' | '~'` ORs the caret key and its shifted sibling.
        // Why:      Ctrl+caret must reach the shell as 0x1e.
        '^' | '6' | '~' => 0x1e,
        // What:     `'_' | '7' | '/'` ORs underscore, 7 and slash.
        // Why:      Ctrl+underscore and Ctrl+slash are the standard US control byte 0x1f.
        '_' | '7' | '/' => 0x1f,
        // What:     `'?' | '8'` includes question mark and 8.
        // Why:      Ctrl+question mark sends DEL.
        '?' | '8' => 0x7f,
        // What:     `_ => return None` leaves other characters to the printable path.
        // Why:      Characters with no control meaning stay literal.
        _ => return None,
    };
    // What:     `Some(vec![control_byte])` returns a one-byte vector.
    // Why:      The caller writes this control byte to the PTY.
    return Some(vec![control_byte]);
}

/// What:
///      `fn modifier_parameter(...) -> usize` turns the three held modifiers into
///           the xterm modifier parameter (one more than the bit mask).
/// Why:
///       xterm's modified key sequences number Shift as 1, Alt as 2 and Ctrl as 4,
///  then add one for the parameter.
fn modifier_parameter(control: bool, alt: bool, shift: bool) -> usize {
    // What:     `let mut parameter = 1usize` starts at the xterm base value.
    // Why:      An unmodified parameter would be 1; each held modifier adds its bit.
    let mut parameter = 1usize;
    // What:     `if shift { parameter += 1; }` adds Shift's bit.
    // Why:      xterm encodes Shift as bit 1.
    if shift {
        parameter += 1;
    }
    // What:     `if alt { parameter += 2; }` adds Alt's bit.
    // Why:      xterm encodes Alt as bit 2.
    if alt {
        parameter += 2;
    }
    // What:     `if control { parameter += 4; }` adds Ctrl's bit.
    // Why:      xterm encodes Ctrl as bit 4.
    if control {
        parameter += 4;
    }
    // What:     `return parameter` hands the computed value to the sequence builder.
    // Why:      Callers format it between semicolons in the escape sequence.
    return parameter;
}

/// What:
///      `fn encode_modified_function_key(...) -> Option<Vec<u8>>` encodes the
///           arrow, editing and function keys whose xterm sequence carries a modifier.
/// Why:
///       Ctrl+Left and Shift+Up must reach the shell as distinct sequences.
fn encode_modified_function_key(
    key_text: &str,
    control: bool,
    alt: bool,
    shift: bool,
) -> Option<Vec<u8>> {
    // What:     `let modified = control || alt || shift;` records whether any
    //           modifier beyond the key's own meaning is held.
    // Why:      With no modifiers the plain sequence is cheaper and unchanged.
    let modified = control || alt || shift;
    // What:     `let parameter = modifier_parameter(...)` computes the xterm code.
    // Why:      Every modified sequence below uses the same parameter.
    let parameter = modifier_parameter(control, alt, shift);
    // What:     `match key_text { ... }` selects the sequence shape for this key.
    // Why:      Arrow and Home/End use a final letter while Insert and F-keys use `~`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sequence = modifiedSequence(keyText, parameter, modified);
    // ```
    let bytes: Vec<u8> = match key_text {
        // What:     `KEY_UP_ARROW if modified` matches the arrow only with modifiers.
        // Why:      Plain arrows keep the existing short sequence.
        KEY_UP_ARROW if modified => format!("\x1b[1;{parameter}A").into_bytes(),
        KEY_UP_ARROW => b"\x1b[A".to_vec(),
        KEY_DOWN_ARROW if modified => format!("\x1b[1;{parameter}B").into_bytes(),
        KEY_DOWN_ARROW => b"\x1b[B".to_vec(),
        KEY_RIGHT_ARROW if modified => format!("\x1b[1;{parameter}C").into_bytes(),
        KEY_RIGHT_ARROW => b"\x1b[C".to_vec(),
        KEY_LEFT_ARROW if modified => format!("\x1b[1;{parameter}D").into_bytes(),
        KEY_LEFT_ARROW => b"\x1b[D".to_vec(),
        KEY_HOME if modified => format!("\x1b[1;{parameter}H").into_bytes(),
        KEY_HOME => b"\x1b[H".to_vec(),
        KEY_END if modified => format!("\x1b[1;{parameter}F").into_bytes(),
        KEY_END => b"\x1b[F".to_vec(),
        KEY_INSERT if modified => format!("\x1b[2;{parameter}~").into_bytes(),
        KEY_INSERT => b"\x1b[2~".to_vec(),
        KEY_DELETE if modified => format!("\x1b[3;{parameter}~").into_bytes(),
        KEY_DELETE => b"\x1b[3~".to_vec(),
        KEY_PAGE_UP if modified => format!("\x1b[5;{parameter}~").into_bytes(),
        KEY_PAGE_UP => b"\x1b[5~".to_vec(),
        KEY_PAGE_DOWN if modified => format!("\x1b[6;{parameter}~").into_bytes(),
        KEY_PAGE_DOWN => b"\x1b[6~".to_vec(),
        KEY_F1 if modified => format!("\x1b[1;{parameter}P").into_bytes(),
        KEY_F1 => b"\x1bOP".to_vec(),
        KEY_F2 if modified => format!("\x1b[1;{parameter}Q").into_bytes(),
        KEY_F2 => b"\x1bOQ".to_vec(),
        KEY_F3 if modified => format!("\x1b[1;{parameter}R").into_bytes(),
        KEY_F3 => b"\x1bOR".to_vec(),
        KEY_F4 if modified => format!("\x1b[1;{parameter}S").into_bytes(),
        KEY_F4 => b"\x1bOS".to_vec(),
        KEY_F5 if modified => format!("\x1b[15;{parameter}~").into_bytes(),
        KEY_F5 => b"\x1b[15~".to_vec(),
        KEY_F6 if modified => format!("\x1b[17;{parameter}~").into_bytes(),
        KEY_F6 => b"\x1b[17~".to_vec(),
        KEY_F7 if modified => format!("\x1b[18;{parameter}~").into_bytes(),
        KEY_F7 => b"\x1b[18~".to_vec(),
        KEY_F8 if modified => format!("\x1b[19;{parameter}~").into_bytes(),
        KEY_F8 => b"\x1b[19~".to_vec(),
        KEY_F9 if modified => format!("\x1b[20;{parameter}~").into_bytes(),
        KEY_F9 => b"\x1b[20~".to_vec(),
        KEY_F10 if modified => format!("\x1b[21;{parameter}~").into_bytes(),
        KEY_F10 => b"\x1b[21~".to_vec(),
        KEY_F11 if modified => format!("\x1b[23;{parameter}~").into_bytes(),
        KEY_F11 => b"\x1b[23~".to_vec(),
        KEY_F12 if modified => format!("\x1b[24;{parameter}~").into_bytes(),
        KEY_F12 => b"\x1b[24~".to_vec(),
        _ => return None,
    };
    // What:     `return Some(bytes)` wraps the chosen sequence for the caller.
    // Why:      `None` tells the caller this key is not in the function-key table.
    return Some(bytes);
}

/// What:
///      `fn encode_named_key(...) -> Option<Vec<u8>>` maps Slint special-key names
///           to terminal byte sequences, incorporating Ctrl, Alt and Shift.
/// Why:
///       Arrows and editing keys are escape sequences,
///  not printable text.
fn encode_named_key(
    key_text: &str,
    control: bool,
    alt: bool,
    shift: bool,
) -> Option<Vec<u8>> {
    // What:     `if let Some(encoded) = encode_modified_function_key(...)` tries the
    //           arrow, editing and function keys first.
    // Why:      Those keys share one xterm modifier format.
    if let Some(encoded) = encode_modified_function_key(key_text, control, alt, shift) {
        // What:     `return Some(encoded)` returns the encoded function key.
        // Why:      No other table needs to be consulted.
        return Some(encoded);
    }
    // What:     `let modified = control || alt || shift` checks for any modifier.
    // Why:      Backspace, Tab, Return, Escape and Backtab change only with modifiers.
    let modified = control || alt || shift;
    // What:     `let parameter = modifier_parameter(...)` computes the xterm code.
    // Why:      The CSI 27 sequences below name the held modifiers with it.
    let parameter = modifier_parameter(control, alt, shift);
    // What:     `let bytes: Vec<u8> = if ...` selects the encoding for the remaining keys.
    // Why:      These keys have xterm's own rules rather than a single modifier form.
    let bytes: Vec<u8> = if key_text == KEY_BACKSPACE {
        if control {
            if alt {
                b"\x1b\x08".to_vec()
            } else {
                b"\x08".to_vec()
            }
        } else if alt {
            b"\x1b\x7f".to_vec()
        } else {
            b"\x7f".to_vec()
        }
    } else if key_text == KEY_TAB {
        if control {
            format!("\x1b[27;{parameter};9~").into_bytes()
        } else if alt && shift {
            format!("\x1b[27;{parameter};9~").into_bytes()
        } else if alt {
            b"\x1b\t".to_vec()
        } else if shift {
            b"\x1b[Z".to_vec()
        } else {
            b"\t".to_vec()
        }
    } else if key_text == KEY_RETURN {
        if control || (alt && shift) {
            format!("\x1b[27;{parameter};13~").into_bytes()
        } else if shift {
            b"\x1b[27;2;13~".to_vec()
        } else if alt {
            b"\x1b\r".to_vec()
        } else {
            b"\r".to_vec()
        }
    } else if key_text == KEY_ESCAPE {
        if modified && !(alt && !control && !shift) {
            format!("\x1b[27;{parameter};27~").into_bytes()
        } else if alt {
            b"\x1b\x1b".to_vec()
        } else {
            b"\x1b".to_vec()
        }
    } else if key_text == KEY_BACKTAB {
        if control || alt {
            format!("\x1b[27;{};9~", modifier_parameter(control, alt, true)).into_bytes()
        } else {
            b"\x1b[Z".to_vec()
        }
    } else {
        return None;
    };
    // What:     `return Some(bytes)` wraps the chosen sequence for the caller.
    // Why:      The key name was recognized and encoded.
    return Some(bytes);
}

/// What:
///      `fn encode_printable_text(...) -> Option<Vec<u8>>` converts ordinary Slint text into UTF-8 bytes.
/// Why:
///       Printable input and paste-like key text should reach the shell unchanged.
fn encode_printable_text(key_text: &str) -> Option<Vec<u8>> {
    // What:     `if key_text.is_empty() { return None; }` rejects modifier-only events.
    // Why:      Writing nothing is different from writing an empty allocation.
    if key_text.is_empty() {
        return None;
    }
    // What:     `Some(key_text.as_bytes().to_vec())` copies UTF-8 bytes from the string.
    // Why:      PTYs transport bytes, and terminals interpret UTF-8 text bytes.
    return Some(key_text.as_bytes().to_vec());
}

/// What:
///      `#[cfg(test)] #[path = "input_tests.rs"] mod tests;`
///           declares a test-only submodule whose code lives in the sibling file `input_tests.rs`.
///  `#[cfg(test)]` gates it to test builds only;
///  `#[path = "..."]` aims the module at a flat sibling file instead of the default `input/tests.rs`
///           subdirectory lookup.
///  The file stays the `tests` CHILD of input,
///  so its `use super::*` reaches the module items
///           (including private ones) unchanged.
/// Why:
///       Keep `input.rs` to production code;
///  the tests live beside it without inflating this file or its max-lines budget
///           (sibling `*_tests.rs` files are exempt from the linter).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // input.unit.test.ts, run only by the test runner
/// ```
#[cfg(test)]
#[path = "input_tests.rs"]
mod tests;
