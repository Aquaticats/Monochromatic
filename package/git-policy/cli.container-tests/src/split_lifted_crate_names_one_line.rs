//! What:
//!  One text folded into one line with every whitespace run as one space.
//! Why:
//!  A lifted libraries parse refusal prints another program's words after
//!  a one-line sentence,
//!  and V8 writes a JSON parse error across a line break when its context is long.
//!  The shared `the-crate-split-rounds-left-lines.ts` helper is not ported yet,
//!  so this is the typed integration point for that behavior.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! oneLine({ text })
//! ```

/// Whether one character is whitespace the fold collapses.
fn is_fold_whitespace(character: char) -> bool {
    return matches!(
        character,
        ' ' | '\t' | '\n' | '\r' | '\u{000C}' | '\u{000B}'
    );
}

/// What:
///  Fold every run of whitespace into one space and trim both ends.
/// Why:
///  A refusal line must stay one line while keeping the parser's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function oneLine({ text }): string {
///   const words = [];
///   let open = -1;
///   for (let index = 0; index < text.length; index += 1) {
///     if (!WHITESPACE.has(text.charAt(index))) { if (open === -1) open = index; continue; }
///     if (open === -1) continue;
///     words.push(text.slice(open, index));
///     open = -1;
///   }
///   if (open !== -1) words.push(text.slice(open));
///   return words.join(' ');
/// }
/// ```
pub fn one_line(text: &str) -> String {
    // The words found so far.
    let mut words: Vec<&str> = Vec::new();
    // Where the word being read began, and None between words.
    let mut open_at: Option<usize> = None;
    for (index, character) in text.char_indices() {
        if !is_fold_whitespace(character) {
            if open_at.is_none() {
                open_at = Some(index);
            }
            continue;
        }
        if let Some(begin) = open_at {
            words.push(&text[begin..index]);
            open_at = None;
        }
    }
    if let Some(begin) = open_at {
        words.push(&text[begin..]);
    }
    return words.join(" ");
}
