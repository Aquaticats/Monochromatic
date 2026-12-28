//! What:
//! The signs that PowerShell takes for quotes,
//! and the shapes in a line that make the whole line run as it was typed.
//! Why:
//! The reader of a line and the writer of a value have to agree on the quotes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const SINGLE_QUOTES = ["'", '\u2018', '\u2019', '\u201a', '\u201b'];
//! export function isLeftAsTyped(text: string): boolean;
//! ```

/// What:
/// The signs that begin and end a text between single quotes.
/// Why:
/// PowerShell takes the typographic ones exactly like the plain one,
/// so a value with `’` in it would end there,
/// and what follows would run.
/// Two of them in a row stand for one that belongs to the text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const SINGLE_QUOTES = ["'", '\u2018', '\u2019', '\u201a', '\u201b'];
/// ```
pub const SINGLE_QUOTES: [char; 5] = ['\'', '\u{2018}', '\u{2019}', '\u{201a}', '\u{201b}'];

/// What:
/// The typographic signs among all quotes of PowerShell,
/// single and double.
/// Why:
/// The reader looks at bytes and knows only the plain quotes,
/// so it cannot say where a text with one of these ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TYPOGRAPHIC_QUOTES = ['\u2018', '\u2019', '\u201a', '\u201b', '\u201c', '\u201d', '\u201e'];
/// ```
const TYPOGRAPHIC_QUOTES: [char; 7] = [
    '\u{2018}', '\u{2019}', '\u{201a}', '\u{201b}', '\u{201c}', '\u{201d}', '\u{201e}',
];

/// What:
/// What a line may hold that no rule acts on:
/// arguments after `--%`,
/// here-strings,
/// block comments and hash literals.
/// Why:
/// Each of them has rules of its own for where it ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHAPES = ['--%', "@'", '@"', '<#', '@{'];
/// ```
const SHAPES: [&str; 5] = ["--%", "@'", "@\"", "<#", "@{"];

/// What:
/// Whether a line runs as it was typed because of a sign or shape in it.
/// Why:
/// A rule that acts on a line it read wrongly could run the wrong command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const isLeftAsTyped = (text: string): boolean =>
///   SHAPES.some((shape) => text.includes(shape)) || TYPOGRAPHIC_QUOTES.some((quote) => text.includes(quote));
/// ```
pub fn is_left_as_typed(text: &str) -> bool {
    return SHAPES.iter().any(|shape| return text.contains(shape))
        || text.contains(TYPOGRAPHIC_QUOTES);
}
