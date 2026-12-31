//! What:
//! Checks the hidden characters that become angle-bracket code names,
//! and that already visible names and empty text stay as they are.
//! Why:
//! A terminal hides or reverses these characters,
//! so each must show its exact code without the terminal obeying it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/hidden_characters_become_visible_names.test.ts
//! ```

use monochromatic_empty_home as _;

/// Import the visible-name function under test.
/// What:
/// `visible` replaces characters a terminal would obey or hide with visible names.
/// Why:
/// These tests check the code-name arm and the unchanged cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { visible } from '../src/making_text_safe_for_a_shell_and_a_terminal/visible_text_for_a_terminal.ts';
/// ```
use async_prompt::making_text_safe_for_a_shell_and_a_terminal::visible_text_for_a_terminal::visible;

/// What:
/// The invisible characters a terminal would obey,
/// hide or draw like another one,
/// with both ends of every listed range included.
/// `&[char]` is a borrowed fixed list of Unicode characters in the program's data (sibling:
/// `Vec<char>`,
/// which owns a growable list;
/// `[char; N]`,
/// which fixes a length at compile time).
/// Why:
/// Iterating this list checks every hidden range in the implementation,
/// so a dropped range fails a test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INVISIBLE_CHARACTERS: readonly string[] = ['\u0080', '\u00a0', ...];
/// ```
const INVISIBLE_CHARACTERS: &[char] = &[
    '\u{80}',
    '\u{a0}',
    '\u{ad}',
    '\u{34f}',
    '\u{61c}',
    '\u{115f}',
    '\u{1160}',
    '\u{1680}',
    '\u{17b4}',
    '\u{17b5}',
    '\u{180b}',
    '\u{180f}',
    '\u{2000}',
    '\u{200f}',
    '\u{2028}',
    '\u{202f}',
    '\u{205f}',
    '\u{206f}',
    '\u{2800}',
    '\u{3000}',
    '\u{3164}',
    '\u{fe00}',
    '\u{fe0f}',
    '\u{feff}',
    '\u{ffa0}',
    '\u{fffc}',
    '\u{e0000}',
    '\u{e007f}',
    '\u{e0100}',
    '\u{e01ef}',
];

/// Every hidden formatting character is replaced by its code in angle brackets.
#[test]
fn invisible_characters_are_named_by_their_codes() {
    // What:
    // `INVISIBLE_CHARACTERS` is the fixed list of hidden characters covering every range.
    // Why:
    // The loop checks that none is left to act on the terminal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const character of INVISIBLE_CHARACTERS) { ... }
    // ```
    for character in INVISIBLE_CHARACTERS {
        // What:
        // `*character` dereferences the borrowed `&char` to read the `char` it points at.
        // Why:
        // `as u32` needs the character value to format its code.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const code = character.codePointAt(0)!;
        // ```
        let code: u32 = *character as u32;
        // What:
        // `format!` puts the character between two letters.
        // Why:
        // Checking surrounding text proves only the character is replaced.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const input = `a${character}b`;
        // ```
        let input: String = format!("a{character}b");
        // What:
        // `format!` builds the expected name from the same code the implementation formats.
        // `{code:04X}` writes uppercase hexadecimal padded to four digits.
        // Why:
        // The name shows the exact code point, with more digits when the code needs them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const expected = `a<U+${code.toString(16).toUpperCase().padStart(4, '0')}>b`;
        // ```
        let expected: String = format!("a<U+{code:04X}>b");
        // What:
        // `&input` lends the built text to `visible`.
        // Why:
        // The assertion compares the whole surrounding text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(visible(input)).toBe(expected);
        // ```
        assert_eq!(visible(&input), expected, "character U+{code:04X}");
    }
}

/// Text that already holds visible names is not escaped a second time.
#[test]
fn already_visible_names_are_left_alone() {
    // What:
    // `&str` holds the visible spellings `^[` and `<U+202E>`.
    // Why:
    // Running the function on text that already came through it must not double the names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const alreadyVisible = 'a^[b<U+202E>c';
    // ```
    let already_visible: &str = "a^[b<U+202E>c";
    // What:
    // The expected text is the input itself.
    // Why:
    // Caret, brackets,
    // angle brackets and hex digits are ordinary printable characters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(visible(alreadyVisible)).toBe(alreadyVisible);
    // ```
    assert_eq!(visible(already_visible), already_visible);
}

/// An empty text stays empty.
#[test]
fn empty_text_stays_empty() {
    // What:
    // `""` is an empty borrowed text.
    // Why:
    // A segment with no value must keep no characters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(visible('')).toBe('');
    // ```
    assert_eq!(visible(""), "");
}
