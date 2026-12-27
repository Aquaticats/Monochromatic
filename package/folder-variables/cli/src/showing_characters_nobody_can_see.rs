//! What:
//! Makes the characters nobody can see visible in a line the program prints.
//! Why:
//! A project's file can hold control characters and direction signs,
//! and printing them as they are would let a downloaded project drive the terminal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function shownForATerminal(text: string): string
//! ```

/// What:
/// Whether a character is one nobody can see or one that drives the display:
/// a control character,
/// a line or paragraph separator,
/// or a direction sign.
/// Why:
/// Those are the characters that move the cursor,
/// end the line or reverse the reading order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const unseen = (character: string): boolean => character.isControl() || ['\u200b','\u200c','\u200d','\u200e','\u200f','\u061c','\u2060','\ufeFF','\u00ad'].includes(character) || (character >= '\u202a' && character <= '\u202e') || (character >= '\u2066' && character <= '\u2069') || character === '\u2028' || character === '\u2029';
/// ```
pub fn is_unseen(character: char) -> bool {
    return character.is_control()
        || matches!(
            character,
            '\u{00ad}'
                | '\u{061c}'
                | '\u{180e}'
                | '\u{200b}'
                | '\u{200c}'
                | '\u{200d}'
                | '\u{200e}'
                | '\u{200f}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{2060}'
                | '\u{2061}'
                | '\u{2062}'
                | '\u{2063}'
                | '\u{2064}'
                | '\u{feff}'
        )
        || ('\u{202a}'..='\u{202e}').contains(&character)
        || ('\u{2066}'..='\u{2069}').contains(&character);
}

/// What:
/// One character as a printed line spells it.
/// Why:
/// A line break,
/// a carriage return and a tab keep their short names,
/// and every other unseen character is shown as its code point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const shownCharacter = (character: string) => character === '\n' ? '\\n' : character === '\r' ? '\\r' : character === '\t' ? '\\t' : unseen(character) ? `\\u{${character.codePointAt(0)!.toString(16)}}` : character;
/// ```
pub fn shown_character(character: char) -> String {
    return match character {
        '\n' => String::from("\\n"),
        '\r' => String::from("\\r"),
        '\t' => String::from("\\t"),
        other if is_unseen(other) => format!("\\u{{{:x}}}", u32::from(other)),
        other => other.to_string(),
    };
}

/// What:
/// A text with every unseen character spelled out.
/// Why:
/// Every message that holds text from either file passes through here before it is printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shownForATerminal(text: string): string {
///   let shown = '';
///   for (const character of text) shown += shownCharacter(character);
///   return shown;
/// }
/// ```
pub fn shown_for_a_terminal(text: &str) -> String {
    let mut shown: String = String::new();
    for character in text.chars() {
        shown.push_str(shown_character(character).as_str());
    }
    return shown;
}
