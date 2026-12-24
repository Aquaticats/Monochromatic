//! What:
//!  The ECMAScript string-to-number conversion used for `--seconds-per-target`.
//! Why:
//!  The TypeScript option parser applies `Number(text)`,
//!  which accepts leading and trailing whitespace,
//!  hexadecimal,
//!  binary and octal spellings,
//!  an exponent and a trailing decimal point.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Number(text);
//! ```

/// What:
///  `trim_javascript_whitespace` removes the code points `String.prototype.trim` removes.
/// Why:
///  `Number(' 5 ')` is accepted and `Number('\u{200b}5')` is not,
///  and the option parser must reject or accept the same spellings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trimJavascriptWhitespace(text: string): string {
///   return text.trim();
/// }
/// ```
fn trim_javascript_whitespace(text: &str) -> &str {
    // What: `is_space` matches the ECMAScript WhiteSpace and LineTerminator set.
    // Why:  Rust's `trim` uses a slightly different set than JavaScript's trim.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const isSpace = (c: string) => /[\t-\r \u00a0\u1680\u2000-\u200a\u2028\u2029\u202f\u205f\u3000\ufeff]/.test(c);
    // ```
    /// What:
    ///  answer whether `character` is one of the code points ECMAScript's `String.prototype.trim` removes
    ///  (space,
    ///  tab,
    ///  line breaks,
    ///  no-break and the Unicode spacing separators,
    ///  and the byte-order mark).
    /// Why:
    ///  Rust's own `char::is_whitespace` differs from JavaScript's set,
    ///  and `Number(' 5 ')` accepts while `Number('\u{200b}5')` refuses.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// /[\t-\r \u00a0\u1680\u2000-\u200a\u2028\u2029\u202f\u205f\u3000\ufeff]/.test(character);
    /// ```
    fn is_space(character: char) -> bool {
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
    // What: `start` is the first byte of the trimmed slice.
    // Why:  Leading whitespace and line terminators are skipped before parsing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let start = 0;
    // ```
    let mut start: usize = 0;
    for (index, character) in text.char_indices() {
        if is_space(character) {
            start = index + character.len_utf8();
        } else {
            break;
        }
    }
    // What: `end` is one byte past the last kept character.
    // Why:  Trailing whitespace is skipped without splitting a character.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let end = text.length;
    // ```
    let mut end: usize = text.len();
    for (index, character) in text.char_indices().rev() {
        if index < start {
            break;
        }
        if is_space(character) {
            end = index;
        } else {
            break;
        }
    }
    return &text[start..end];
}

/// What:
///  `all_digits_in_base` checks that a non-empty text holds only digits of one base.
/// Why:
///  A radix prefix follows only its own allowed digits,
///  and no sign or underscore is accepted there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allDigitsInBase(text: string, radix: number): boolean {
///   return text.length > 0 && [...text].every((c) => '0123456789abcdef'.slice(0, radix).includes(c.toLowerCase()));
/// }
/// ```
fn all_digits_in_base(
    text: &str,
    radix: u32,
) -> bool {
    if text.is_empty() {
        return false;
    }
    for character in text.chars() {
        if character.to_digit(radix).is_none() {
            return false;
        }
    }
    return true;
}

/// What:
///  `radix_value` parses an unsigned radix literal,
///  reporting infinity on overflow.
/// Why:
///  JavaScript turns a literal too large for a float into `Infinity`,
///  which the seconds bounds then reject.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function radixValue(digits: string, radix: number): number {
///   return Number.parseInt(digits, radix);
/// }
/// ```
fn radix_value(
    digits: &str,
    radix: u32,
) -> f64 {
    // What: `parsed` is the integer value when it fits 128 bits.
    // Why:  The accepted seconds range is tiny, so a larger value is already out of bounds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsed = Number.parseInt(digits, radix);
    // ```
    match u128::from_str_radix(digits, radix) {
        Ok(parsed) => {
            return parsed as f64;
        }
        Err(_) => {
            return f64::INFINITY;
        }
    }
}

/// What:
///  `decimal_grammar_is_valid` checks a decimal number without its sign.
/// Why:
///  Rust's float parser accepts words such as `inf`,
///  while JavaScript's `Number` accepts only the decimal grammar described here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decimalGrammarIsValid(text: string): boolean {
///   return /^(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?$/.test(text);
/// }
/// ```
fn decimal_grammar_is_valid(text: &str) -> bool {
    // What: `bytes` exposes the ASCII digits and punctuation one byte at a time.
    // Why:  The decimal grammar is entirely ASCII.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = [...text].map((c) => c.charCodeAt(0));
    // ```
    let bytes: &[u8] = text.as_bytes();
    // What: `at` is the index of the next byte to inspect.
    // Why:  A single pass checks the integer, fraction and exponent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let at = 0;
    // ```
    let mut at: usize = 0;
    // What: `integer_digits` counts whole-number digits before a decimal point.
    // Why:  At least one digit must appear before or after the point.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let integerDigits = 0;
    // ```
    let mut integer_digits: usize = 0;
    while at < bytes.len() && bytes[at].is_ascii_digit() {
        at += 1;
        integer_digits += 1;
    }
    // What: `fraction_digits` counts digits after a decimal point when present.
    // Why:  `1.` is valid and `.` alone is not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let fractionDigits = 0;
    // ```
    let mut fraction_digits: usize = 0;
    if at < bytes.len() && bytes[at] == b'.' {
        at += 1;
        while at < bytes.len() && bytes[at].is_ascii_digit() {
            at += 1;
            fraction_digits += 1;
        }
    }
    if integer_digits == 0 && fraction_digits == 0 {
        return false;
    }
    if at < bytes.len() && (bytes[at] == b'e' || bytes[at] == b'E') {
        at += 1;
        if at < bytes.len() && (bytes[at] == b'+' || bytes[at] == b'-') {
            at += 1;
        }
        // What: `exponent_digits` counts digits after the exponent marker.
        // Why:  An exponent with no digits is not a number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let exponentDigits = 0;
        // ```
        let mut exponent_digits: usize = 0;
        while at < bytes.len() && bytes[at].is_ascii_digit() {
            at += 1;
            exponent_digits += 1;
        }
        if exponent_digits == 0 {
            return false;
        }
    }
    return at == bytes.len();
}

/// What:
///  `javascript_number_to_f64` converts text the way `Number(text)` does,
///  returning `None` for `NaN`.
/// Why:
///  The option parser checks whole-number bounds after this conversion,
///  so invalid spellings and `NaN` share one rejection path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function javascriptNumberToF64(text: string): number | undefined {
///   const value = Number(text);
///   return Number.isNaN(value) ? undefined : value;
/// }
/// ```
pub(crate) fn javascript_number_to_f64(text: &str) -> Option<f64> {
    // What: `trimmed` is the text without JavaScript whitespace at either end.
    // Why:  The numeric grammar ignores surrounding whitespace.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = trimJavascriptWhitespace(text);
    // ```
    let trimmed: &str = trim_javascript_whitespace(text);
    if trimmed.is_empty() {
        return Some(0.0);
    }
    // What: `negative` records a leading minus and `unsigned` drops the sign.
    // Why:  A sign is allowed for decimal and Infinity literals but not radix literals.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let negative = false;
    // let unsigned = trimmed;
    // if (unsigned.startsWith('-') || unsigned.startsWith('+')) { negative = unsigned.startsWith('-'); unsigned = unsigned.slice(1); }
    // ```
    let mut negative: bool = false;
    let mut unsigned: &str = trimmed;
    if let Some(rest) = unsigned.strip_prefix('-') {
        negative = true;
        unsigned = rest;
    } else if let Some(rest) = unsigned.strip_prefix('+') {
        unsigned = rest;
    }
    // What: `sign` is the floating-point multiplier for the parsed magnitude.
    // Why:  Multiplying at the end keeps `-0` and infinities signed like JavaScript.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sign = negative ? -1 : 1;
    // ```
    let sign: f64 = if negative { -1.0 } else { 1.0 };
    if unsigned == "Infinity" {
        return Some(sign * f64::INFINITY);
    }
    if unsigned == "NaN" || unsigned.is_empty() {
        return None;
    }
    // What: Check for the three unsigned radix prefixes.
    // Why:  `Number('0x10')` is 16 while `Number('-0x10')` is NaN.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const prefixed = unsigned.startsWith('0x') || unsigned.startsWith('0X') || unsigned.startsWith('0b') || unsigned.startsWith('0B') || unsigned.startsWith('0o') || unsigned.startsWith('0O');
    // ```
    let prefixed_lower: String = unsigned.to_ascii_lowercase();
    if prefixed_lower.starts_with("0x")
        || prefixed_lower.starts_with("0b")
        || prefixed_lower.starts_with("0o")
    {
        if negative || trimmed.starts_with('+') {
            return None;
        }
        // What: `radix` is the base named by the first two characters.
        // Why:  `from_str_radix` takes the base as a number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const radix = unsigned[1].toLowerCase() === 'x' ? 16 : unsigned[1].toLowerCase() === 'b' ? 2 : 8;
        // ```
        let radix: u32 = if prefixed_lower.starts_with("0x") {
            16
        } else if prefixed_lower.starts_with("0b") {
            2
        } else {
            8
        };
        // What: `digits` is the text after the two-character radix prefix.
        // Why:  Only the digit run is passed to the base parser.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const digits = unsigned.slice(2);
        // ```
        let digits: &str = &unsigned[2..];
        if !all_digits_in_base(digits, radix) {
            return None;
        }
        return Some(radix_value(digits, radix));
    }
    if !decimal_grammar_is_valid(unsigned) {
        return None;
    }
    // What: `magnitude` is Rust's parse of a grammar-validated decimal literal.
    // Why:  Rust's float parser rounds the same binary64 values for these spellings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const magnitude = Number(unsigned);
    // ```
    let Ok(magnitude) = unsigned.parse::<f64>() else {
        return None;
    };
    return Some(sign * magnitude);
}
