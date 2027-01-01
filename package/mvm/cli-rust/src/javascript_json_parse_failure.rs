//! What:
//!     Holds the JSON failure shape and renders Node's `JSON.parse` messages.
//! Why:
//!     The scanner reports where it failed and this module builds V8's exact sentence with line,
//!     column and surrounding snippet.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function failureMessage(units: number[], failure: Failure): string
//! ```

/// Why the scanner rejected the text,
/// before the message is rendered.
/// What:
///     `End` is an input that stops inside a token or before a value,
///     `Token` names the index of an unexpected character,
///     and `Positional` holds a message prefix and the index it names.
///     Its sibling is the finished message string,
/// which needs the whole text for its snippet or line.
/// Why:
///     Line,
///     column and the surrounding snippet are only known once scanning stops,
///     so the scanner reports the failure shape and the main function renders it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Failure = { kind: 'end' } | { kind: 'token'; position: number } | { kind: 'positional'; prefix: string; position: number };
/// ```
pub(crate) enum Failure {
    /// Input ended where a token or value was needed.
    End,
    /// A character at this index cannot appear there.
    Token {
        /// The UTF-16 index of the unexpected character.
        position: usize,
    },
    /// A fixed sentence followed by a position,
    /// line and column.
    Positional {
        /// The fixed sentence before the position.
        message: &'static str,
        /// The UTF-16 index the sentence names.
        position: usize,
    },
}

/// Tell whether one UTF-16 code unit is a JSON whitespace character.
/// What:
///     `fn is_json_whitespace(unit: u16) -> bool` accepts only space,
///     tab,
///     line feed and carriage return.
///     Its sibling JavaScript's `String.prototype.trim` also trims Unicode spaces,
/// which JSON does not.
/// Why:
///     V8's JSON grammar skips only these four code units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isJsonWhitespace = (unit: number) => unit === 0x20 || unit === 0x09 || unit === 0x0a || unit === 0x0d;
/// ```
fn is_json_whitespace(unit: u16) -> bool {
    // What: this comparison accepts one of the four JSON whitespace code units.
    // Why:  every other character starts a token or is an error.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return unit === 0x20 || unit === 0x09 || unit === 0x0a || unit === 0x0d;
    // ```
    return unit == 0x20 || unit == 0x09 || unit == 0x0a || unit == 0x0d;
}

/// Tell whether one UTF-16 code unit is a hexadecimal digit.
/// What:
///     `pub(crate) fn is_hex_digit(unit: u16) -> bool` accepts 0 to 9,
///     a to f and A to F.
///     Its sibling `is_decimal_digit` accepts only decimal digits.
/// Why:
///     A `\u` escape needs four hexadecimal digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isHexDigit = (unit: number) => (unit >= 0x30 && unit <= 0x39) || (unit >= 0x41 && unit <= 0x46) || (unit >= 0x61 && unit <= 0x66);
/// ```
pub(crate) fn is_hex_digit(unit: u16) -> bool {
    return (0x30..=0x39).contains(&unit)
        || (0x41..=0x46).contains(&unit)
        || (0x61..=0x66).contains(&unit);
}

/// Tell whether one UTF-16 code unit is a decimal digit.
/// What:
///     `pub(crate) fn is_decimal_digit(unit: u16) -> bool` accepts 0 to 9.
///     Its sibling `is_hex_digit` accepts six more letters.
/// Why:
///     Number parts and leading zeros are decimal digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isDecimalDigit = (unit: number) => unit >= 0x30 && unit <= 0x39;
/// ```
pub(crate) fn is_decimal_digit(unit: u16) -> bool {
    return (0x30..=0x39).contains(&unit);
}

/// Skip JSON whitespace from one index.
/// What:
///     `pub(crate) fn skip_whitespace(units: &[u16], cursor: usize) -> usize` answers the first index that is not JSON whitespace,
///     or the text's length.
///     Its sibling `is_json_whitespace` tests one code unit.
/// Why:
///     Every grammar state starts after whitespace is skipped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const skipWhitespace = (units: number[], cursor: number) => { while (cursor < units.length && isJsonWhitespace(units[cursor])) cursor += 1; return cursor; };
/// ```
pub(crate) fn skip_whitespace(
    units: &[u16],
    cursor: usize,
) -> usize {
    // What: the index that advances over JSON whitespace.
    // Why:  the caller receives where the next token starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let index = cursor;
    // ```
    let mut index: usize = cursor;
    while index < units.len() && is_json_whitespace(units[index]) {
        index += 1;
    }
    return index;
}

/// Find the line and column of one index in UTF-16 units.
/// What:
///     `fn line_and_column(units: &[u16], position: usize) -> (usize, usize)` counts line breaks before the index and
///     answers one-based line and column numbers.
///     Its sibling is the string index itself,
/// which V8's sentence prints first.
/// Why:
///     V8's fixed sentences name both the index and its line and column.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lineAndColumn = (units: number[], position: number) => { let line = 1; let start = 0; for (let i = 0; i < position; i += 1) if (units[i] === 13 || units[i] === 10) { if (units[i] === 13 && units[i + 1] === 10) i += 1; line += 1; start = i + 1; } return [line, position - start + 1]; };
/// ```
fn line_and_column(
    units: &[u16],
    position: usize,
) -> (usize, usize) {
    // What: the one-based line number.
    // Why:  the sentence names the line the failing index lies on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let line = 1;
    // ```
    let mut line: usize = 1;
    // What: the index where the current line starts.
    // Why:  the column is the distance from this index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let lineStart = 0;
    // ```
    let mut line_start: usize = 0;
    let end: usize = position.min(units.len());
    let mut index: usize = 0;
    while index < end {
        if units[index] == 0x0D || units[index] == 0x0A {
            if units[index] == 0x0D && index + 1 < end && units[index + 1] == 0x0A {
                index += 1;
            }
            line += 1;
            line_start = index + 1;
        }
        index += 1;
    }
    // What: the pair of numbers the sentence inserts.
    // Why:  the caller formats both in V8's order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [line, position - lineStart + 1];
    // ```
    return (line, position - line_start + 1);
}

/// Render one failure into V8's message text.
/// What:
///     `pub(crate) fn failure_message(units: &[u16], failure: Failure) -> String` builds the three message shapes:
///     plain end of input,
///     a position with line and column,
///     and an unexpected token with its surrounding snippet.
///     Its sibling is the scanner,
/// which reports the failure shape.
/// Why:
///     Node prints exactly these words after the `SyntaxError` prefix's message part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function failureMessage(units, failure): string { ... }
/// ```
pub(crate) fn failure_message(
    units: &[u16],
    failure: Failure,
) -> String {
    return match failure {
        // What: the fixed sentence for input that stops early.
        // Why:  V8 adds no position to this one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 'Unexpected end of JSON input';
        // ```
        Failure::End => String::from("Unexpected end of JSON input"),
        Failure::Positional {
            message: prefix,
            position,
        } => {
            // What: the one-based line and column of the reported index.
            // Why:  the fixed sentence prints both after the index.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [line, column] = lineAndColumn(units, position);
            // ```
            let (line, column) = line_and_column(units, position);
            format!("{prefix} at position {position} (line {line} column {column})")
        }
        Failure::Token {
            position,
        } => {
            // What: the length of the whole source in UTF-16 code units.
            // Why:  V8 shows the whole source when it is at most twenty units long.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const length = units.length;
            // ```
            let length: usize = units.len();
            // What: the start and end indexes of the quoted snippet.
            // Why:  a long source keeps ten units on each side of the failing character.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const start = length <= 20 ? 0 : Math.max(0, position - 10);
            // const end = length <= 20 ? length : Math.min(length, position + 10);
            // ```
            let (start, end): (usize, usize) = if length <= 20 {
                (0, length)
            } else {
                (position.saturating_sub(10), (position + 10).min(length))
            };
            // What: the ellipsis before the snippet when text stands before it.
            // Why:  the reader learns the snippet is not the whole source.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const before = start > 0 ? '...' : '';
            // ```
            let before: &str = if start > 0 { "..." } else { "" };
            // What: the ellipsis after the snippet when text stands after it.
            // Why:  the reader learns the snippet is not the whole source.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const after = end < length ? '...' : '';
            // ```
            let after: &str = if end < length { "..." } else { "" };
            // What: the failing character as text.
            // Why:  V8 names the character it could not read.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const token = String.fromCharCode(units[position]);
            // ```
            let token: String = String::from_utf16_lossy(&units[position..position + 1]);
            // What: the quoted source around the failing character.
            // Why:  V8 quotes it beside the token.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const snippet = String.fromCharCode(...units.slice(start, end));
            // ```
            let snippet: String = String::from_utf16_lossy(&units[start..end]);
            format!("Unexpected token '{token}', {before}\"{snippet}\"{after} is not valid JSON")
        }
    };
}
