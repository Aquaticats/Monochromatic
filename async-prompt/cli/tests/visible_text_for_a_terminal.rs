//! What:
//! Checks that characters a terminal would obey or hide become visible names.
//! Why:
//! A branch or folder name is untrusted text,
//! and a terminal must show its characters instead of obeying them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/visible_text_for_a_terminal.test.ts
//! ```

use monochromatic_empty_home as _;

/// Import the visible-name function under test.
/// What:
/// `visible` is the function in this package that replaces characters a terminal would obey or hide
/// with visible names.
/// Why:
/// The tests call it with hostile text and compare the exact names it returns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { visible } from '../src/making_text_safe_for_a_shell_and_a_terminal/visible_text_for_a_terminal.ts';
/// ```
use async_prompt::making_text_safe_for_a_shell_and_a_terminal::visible_text_for_a_terminal::visible;

/// Ordinary text,
/// including characters just outside the hidden ranges,
/// stays as written.
#[test]
fn ordinary_text_is_shown_as_written() {
    // What:
    // `&str` is borrowed text in the program's data (sibling: `String`, owned and growable).
    // Why:
    // The test names the input once and lends it to `visible`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text: string = 'branch main 100% ~\u{a1}\u{2027}\u{2030} caf\u{e9} \u{4f60}\u{597d}';
    // ```
    let text: &str = "branch main 100% ~\u{a1}\u{2027}\u{2030} caf\u{e9} \u{4f60}\u{597d}";
    // What:
    // `visible(text)` returns an owned `String`; `format!` compares it as text in the failure message.
    // Why:
    // Every character here is drawn as itself, so the result must equal the input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(visible(text)).toBe(text);
    // ```
    assert_eq!(visible(text), text);
}

/// Every ASCII control character from NUL to Unit Separator gets a caret name.
#[test]
fn every_ascii_control_character_gets_its_caret_name() {
    // What:
    // `u32::from('@')` is the code point 64 of `@`,
    // the offset from a control character's code to the letter a terminal shows after `^`.
    // Why:
    // The expected name derives from the input code instead of repeating a table of numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const CARET_NAME_OFFSET = '@'.codePointAt(0)!;
    // ```
    let caret_name_offset: u32 = u32::from('@');
    // What:
    // `0x00..=0x1f` is the range of all ASCII control code points,
    // named here so neither end is a magic number in the loop.
    // `u32` is the code point type (siblings: `u8`, `usize`).
    // Why:
    // Every control character must take the caret arm of the match.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstControl = 0x00; const lastControl = 0x1f;
    // for (let code = firstControl; code <= lastControl; code++) { ... }
    // ```
    let first_control: u32 = 0x00;
    let last_control: u32 = 0x1f;
    for code in first_control..=last_control {
        // What:
        // `char::from_u32(code)` returns `Option<char>` (present or nothing);
        // `.expect(...)` takes the present character and stops the test if it is absent.
        // Why:
        // Each code in this range is a valid character.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const character = String.fromCodePoint(code);
        // ```
        let character: char = char::from_u32(code).expect("ASCII control code is a character");
        // What:
        // `character.to_string()` makes an owned one-character `String` from the `char`.
        // Why:
        // `visible` takes `&str`, so the character is lent as text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const input = character;
        // ```
        let input: String = character.to_string();
        // What:
        // The named character is `caret_name_offset` code points after the control's code.
        // Why:
        // That relation is the implementation rule, derived from the input code.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const named = String.fromCodePoint(code + CARET_NAME_OFFSET);
        // ```
        let named: char =
            char::from_u32(code + caret_name_offset).expect("caret name is a character");
        // What:
        // `format!` builds the expected text from the rule.
        // Why:
        // The assertion compares against that derived value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const expected = `^${named}`;
        // ```
        let expected: String = format!("^{named}");
        // What:
        // `&input` lends the owned text to `visible` without moving it.
        // Why:
        // The assertion checks the exact visible name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(visible(input)).toBe(expected);
        // ```
        assert_eq!(visible(&input), expected, "code U+{code:04X}");
    }
}

/// The hostile characters a branch name or tool output can carry become caret names.
#[test]
fn newline_carriage_return_tab_and_escape_are_named() {
    // What:
    // `&str` holds the hostile text with a newline,
    // a carriage return,
    // a tab and the Escape character.
    // Why:
    // These are the terminal-acting characters other pieces pass through this function.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hostile = 'line one\nline two\rmore\ttabbed\x1b[2J';
    // ```
    let hostile: &str = "line one\nline two\rmore\ttabbed\x1b[2J";
    // What:
    // The expected text spells each control as a caret and its letter.
    // Why:
    // No raw control character may remain in the prompt text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(visible(hostile)).toBe('line one^Jline two^Mmore^Itabbed^[[2J');
    // ```
    assert_eq!(visible(hostile), "line one^Jline two^Mmore^Itabbed^[[2J");
}

/// The delete character gets the `^?` name.
#[test]
fn delete_character_is_named() {
    // What:
    // `"\u{7f}"` is the one-character text holding delete.
    // Why:
    // A terminal treats delete as an editing key rather than showing it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(visible('\u007f')).toBe('^?');
    // ```
    assert_eq!(visible("\u{7f}"), "^?");
}
