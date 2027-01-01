//! What:
//! Replaces every character that a terminal would obey,
//! hide or draw like another one by a visible name for it.
//! Why:
//! A folder name,
//! a branch or a tool's output is text nobody vetted:
//! a branch can hold an escape sequence or a remote-control character,
//! and the prompt must show it instead of letting the terminal obey it.
//! This follows `before-enter`'s `visible` function,
//! which the accepted design names as the precedent.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // visible_text_for_a_terminal.ts
//! export function visible(text: string): string;
//! ```

/// What:
/// `CARET_NAME_OFFSET` is the code point of `@`,
/// the number added to an ASCII control's code point to reach its caret name.
/// `u32` is the unsigned 32-bit integer type `char::from_u32` takes (siblings:
/// `u8`,
/// `usize`);
/// it matches the code point arithmetic so no cast is needed in the loop.
/// Why:
/// The caret name of a control character at code `n` is the character at code `n + CARET_NAME_OFFSET`,
/// so the relation lives in one named constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CARET_NAME_OFFSET = '@'.codePointAt(0)!;
/// ```
const CARET_NAME_OFFSET: u32 = '@' as u32;

/// What:
/// `fn visible(text: &str) -> String` returns a copy of `text`
/// where every character a terminal would obey,
/// hide or draw like another one is replaced by a visible name.
/// `&str` is a borrowed read-only view of text (sibling:
/// `String`,
/// which owns its characters);
/// it is borrowed because this function only reads it.
/// `String` is the growable owned text it returns (sibling:
/// `&str`,
/// which cannot outlive its source);
/// it owns the result because the caller keeps it past this call.
/// Why:
/// The layout counts the columns of what is shown,
/// and shell encoding runs later on the same text,
/// so both need one text in which no character acts on the terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function visible(text: string): string
/// ```
pub fn visible(text: &str) -> String {
    // What:
    // `String::with_capacity(text.len())` makes an empty owned string with room for at least
    // one byte per byte of the input.
    // Its sibling `String::new()` reserves nothing;
    // the input length is a cheap lower bound for ordinary text that passes through unchanged.
    // Why:
    // The room avoids repeated growth while most characters are copied as they are.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let out = '';
    // ```
    let mut out: String = String::with_capacity(text.len());
    // What:
    // `text.chars()` walks the text one Unicode character at a time.
    // `character` is one `char`, a Unicode scalar value (sibling: `u8`, one raw byte);
    // it is a `char` and not a `u8` because cutting inside a multi-byte character would break it.
    // Why:
    // The visible replacement is chosen per character by its code point.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const character of text) {
    // ```
    for character in text.chars() {
        // What:
        // `character as u32` converts the character to its Unicode code point,
        // an unsigned 32-bit integer (siblings: `u8`, `u16`, `usize`);
        // `u32` is what `char::from_u32` and the `{code:04X}` format require.
        // Why:
        // The name adds an offset to the code for ASCII controls and prints the code in hex for hidden characters.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const code = character.codePointAt(0)!;
        // ```
        let code: u32 = character as u32;
        // What:
        // `match character` selects the first arm whose pattern fits the character.
        // Why:
        // Controls,
        // the delete character and hidden formatting characters each get their own spelling,
        // while everything else falls through to the last arm.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (character) { ... }
        // ```
        match character {
            // What:
            // `'\u{0}'..='\u{1f}'` matches every ASCII control character from NUL to Unit Separator.
            // `out.push('^')` appends a caret,
            // `code + CARET_NAME_OFFSET` moves the code to the capital letter at that offset,
            // and `out.extend(char::from_u32(...))` appends that character, skipping the `Option`'s absent case.
            // Why:
            // A terminal names a control key with a caret and the letter 64 places on
            // (Escape is 27, and `[` is 91).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (code < 32) out += `^${String.fromCharCode(code + 64)}`;
            // ```
            '\u{0}'..='\u{1f}' => {
                // What: appends the caret that starts a named control key.
                // Why: every control name in this arm starts with it.
                out.push('^');
                // What: appends the character `CARET_NAME_OFFSET` code points after the control's code.
                // Why: that letter is the terminal's own name for the key.
                out.extend(char::from_u32(code + CARET_NAME_OFFSET));
            }
            // What:
            // `'\u{7f}'` is the single ASCII delete character.
            // `out.push_str("^?")` appends its visible name.
            // Why:
            // A terminal names delete `^?`, and it would otherwise erase the character before it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // } else if (code === 127) out += '^?';
            // ```
            '\u{7f}' => out.push_str("^?"),
            // What:
            // This arm lists characters a terminal does not draw as themselves:
            // the C1 controls,
            // soft hyphen and directional or combining marks,
            // spaces of other widths,
            // variation selectors and tags.
            // `|` means any listed range or character matches,
            // and `out.push_str(&format!("<U+{code:04X}>"))` appends the code in at least four uppercase hex digits.
            // Why:
            // These characters hide or reverse the surrounding text,
            // and the angle-bracket name shows the exact code instead of letting the terminal obey it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // } else if (HIDDEN.has(character)) out += `<U+${code.toString(16).toUpperCase().padStart(4, '0')}>`;
            // ```
            '\u{80}'..='\u{a0}'
            | '\u{ad}'
            | '\u{34f}'
            | '\u{61c}'
            | '\u{115f}'..='\u{1160}'
            | '\u{1680}'
            | '\u{17b4}'..='\u{17b5}'
            | '\u{180b}'..='\u{180f}'
            | '\u{2000}'..='\u{200f}'
            | '\u{2028}'..='\u{202f}'
            | '\u{205f}'..='\u{206f}'
            | '\u{2800}'
            | '\u{3000}'
            | '\u{3164}'
            | '\u{fe00}'..='\u{fe0f}'
            | '\u{feff}'
            | '\u{ffa0}'
            | '\u{fffc}'
            | '\u{e0000}'..='\u{e007f}'
            | '\u{e0100}'..='\u{e01ef}' => out.push_str(&format!("<U+{code:04X}>")),
            // What:
            // `_` catches every other character,
            // and `out.push(character)` appends it unchanged.
            // Why:
            // Ordinary letters,
            // digits,
            // punctuation and symbols are shown by the terminal as themselves.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // } else out += character;
            // ```
            _ => out.push(character),
        }
    }
    // What:
    // `return out;` hands the built owned text back to the caller.
    // Why:
    // The crate denies implicit returns,
    // and the caller needs the finished visible text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return out;
    // ```
    return out;
}
