//! What:
//!  JavaScript-compatible trimming for text the installation helpers read.
//! Why:
//!  The captured TypeScript uses `String.prototype.trim` for timing lines,
//!  lock text emptiness and Git output,
//!  and its whitespace set differs from Rust's `str::trim` on code points such as U+0085 and U+FEFF.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! text.trim();
//! ```

/// What:
///  Tell whether one Unicode scalar is whitespace under ECMAScript `String.prototype.trim`.
/// Why:
///  The captured next-line character U+0085 must stay in a timing line,
///  while the byte order mark U+FEFF must trim away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // ECMAScript WhiteSpace and LineTerminator code points.
/// ```
fn is_javascript_whitespace(character: char) -> bool {
    // What:
    //  `matches!` tests the character against the ECMAScript WhiteSpace and LineTerminator list.
    // Why:
    //  That list is exact: it includes U+FEFF and excludes U+0085.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return /\s/u.test(character) // adjusted to the ECMAScript trim set.
    // ```
    return matches!(
        character,
        '\u{0009}'
            | '\u{000A}'
            | '\u{000B}'
            | '\u{000C}'
            | '\u{000D}'
            | '\u{0020}'
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    );
}

/// What:
///  `javascript_trimmed` returns the slice of `text` without leading or trailing ECMAScript whitespace.
/// Why:
///  The timing record filter,
///  lock emptiness check and Git output trim need one shared definition that matches the captured TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function javascriptTrimmed(text: string): string { return text.trim(); }
/// ```
pub fn javascript_trimmed(text: &str) -> &str {
    // What:
    //  `start_byte` is the byte offset of the first non-whitespace scalar,
    //  initialized to the text's length so an all-whitespace input stays empty.
    // Why:
    //  Trimming by byte offsets keeps the result as a borrowed slice of the input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let startByte = text.length;
    // ```
    let mut start_byte: usize = text.len();
    // What:
    //  `for` iterates the borrowed text's characters with their byte offsets.
    // Why:
    //  The first non-whitespace character marks where the trimmed slice begins.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [index, character] of [...text].entries()) { ... }
    // ```
    for (index, character) in text.char_indices() {
        // What: `!is_javascript_whitespace(character)` means this scalar is kept.
        // Why:  The first kept scalar fixes the slice start.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!isJavascriptWhitespace(character)) { startByte = index; break; }
        // ```
        if !is_javascript_whitespace(character) {
            start_byte = index;
            break;
        }
    }
    // What:
    //  `start_byte == text.len()` means every scalar was whitespace.
    // Why:
    //  The empty string is the only trimmed result for such input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (startByte === text.length) return '';
    // ```
    if start_byte == text.len() {
        // What: `""` is an empty borrowed string literal.
        // Why:  An all-whitespace input trims to no characters.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return '';
        // ```
        return "";
    }
    // What:
    //  `end_byte` is the byte offset just after the last non-whitespace scalar.
    // Why:
    //  A reverse scan finds where the kept slice ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let endByte = startByte;
    // ```
    let mut end_byte: usize = start_byte;
    // What:
    //  `.rev()` walks character offsets from the end toward the start.
    // Why:
    //  The last kept scalar fixes the slice end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [index, character] of [...text].entries().reverse()) { ... }
    // ```
    for (index, character) in text.char_indices().rev() {
        // What: A non-whitespace scalar here is the last kept character.
        // Why:  Its byte length gives the exclusive slice end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!isJavascriptWhitespace(character)) {
        //   endByte = index + character.length; break;
        // }
        // ```
        if !is_javascript_whitespace(character) {
            end_byte = index + character.len_utf8();
            break;
        }
    }
    // What:
    //  `text[start_byte..end_byte]` borrows the kept middle of the original text.
    // Why:
    //  The trimmed result keeps the original characters and needs no allocation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text.slice(startByte, endByte);
    // ```
    return &text[start_byte..end_byte];
}
