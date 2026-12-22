//! What:
//!  The JavaScript `Number(text)` and `Number.isSafeInteger(value)` rules the trace miner uses.
//! Why:
//!  Git output and command line flags are read into numbers exactly as the TypeScript reference does,
//!  including whitespace,
//!  empty text,
//!  hexadecimal,
//!  binary and octal literals,
//!  and the largest exactly represented integer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const value = Number(text);
//! const valid = Number.isSafeInteger(value);
//! ```

/// What:
///  The largest integer a JavaScript `Number` can represent exactly (`Number.MAX_SAFE_INTEGER`,
///  2^53 - 1).
/// Why:
///  `Number.isSafeInteger` rejects every larger magnitude,
///  and the trace fixtures pin that limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_SAFE_INTEGER = Number.MAX_SAFE_INTEGER;
/// ```
pub const MAX_SAFE_INTEGER: i64 = 9_007_199_254_740_991;

/// What:
///  Trim the characters JavaScript treats as whitespace at both ends of a numeric string,
///  including the byte order mark that Rust's `char::is_whitespace` omits.
/// Why:
///  `Number(' 1 ')`,
///  `Number('')` and `Number('\u{feff}1')` are accepted by JavaScript and by the reference parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function trimJavaScriptWhitespace(text: string): string { return text.trim(); }
/// ```
fn trim_javascript_whitespace(text: &str) -> &str {
    return text.trim_matches(is_javascript_whitespace);
}

/// What:
///  Report whether a character is whitespace in JavaScript's numeric string trimming.
/// Why:
///  `trim_matches` takes a named predicate so no closure is passed to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isJavaScriptWhitespace(c: string): boolean { return /\s/.test(c) || c === '\uFEFF'; }
/// ```
fn is_javascript_whitespace(character: char) -> bool {
    return character.is_whitespace() || character == '\u{feff}';
}

/// What:
///  Read an unsigned JavaScript integer literal in base 2,
///  8 or 16 into a `f64` (a double-precision float,
///  the only number type JavaScript has).
/// Why:
///  `Number('0x10')` is 16 while `Number('-0x10')` is not a number,
///  so the caller checks the prefix before any sign is handled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseRadixLiteral(digits: string, radix: number): number | undefined;
/// ```
fn parse_radix_literal(
    digits: &str,
    radix: u32,
) -> Option<f64> {
    if digits.is_empty() {
        return None;
    }
    let mut value: f64 = 0.0;
    for character in digits.chars() {
        let digit: u32 = character.to_digit(radix)?;
        value = value * f64::from(radix) + f64::from(digit);
    }
    return Some(value);
}

/// What:
///  Check that text is one decimal number literal with an optional sign and exponent,
///  without whitespace or underscores.
/// Why:
///  `f64::from_str` accepts `inf` and `NaN` spellings the decimal grammar must reject before parsing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isDecimalLiteral(text: string): boolean { return /^[+-]?(\d+(\.\d*)?|\.\d+)([eE][+-]?\d+)?$/.test(text); }
/// ```
fn is_decimal_literal(text: &str) -> bool {
    let mut characters = text.chars().peekable();
    if matches!(characters.peek(), Some('+') | Some('-')) {
        let _ = characters.next();
    }
    let mut digits_before: usize = 0;
    while let Some(character) = characters.peek() {
        if !character.is_ascii_digit() {
            break;
        }
        let _ = characters.next();
        digits_before += 1;
    }
    let mut digits_after: usize = 0;
    if matches!(characters.peek(), Some('.')) {
        let _ = characters.next();
        while let Some(character) = characters.peek() {
            if !character.is_ascii_digit() {
                break;
            }
            let _ = characters.next();
            digits_after += 1;
        }
    }
    if digits_before == 0 && digits_after == 0 {
        return false;
    }
    if matches!(characters.peek(), Some('e') | Some('E')) {
        let _ = characters.next();
        if matches!(characters.peek(), Some('+') | Some('-')) {
            let _ = characters.next();
        }
        let mut exponent_digits: usize = 0;
        while let Some(character) = characters.peek() {
            if !character.is_ascii_digit() {
                break;
            }
            let _ = characters.next();
            exponent_digits += 1;
        }
        if exponent_digits == 0 {
            return false;
        }
    }
    return characters.peek().is_none();
}

/// What:
///  Convert text exactly as JavaScript's `Number(text)` does,
///  returning `None` for `NaN` and `Some` of an infinity for `Infinity` spellings.
/// Why:
///  Every numeric field of the trace miner is read through `Number`,
///  and the JSON and count rules decide what happens to non-finite results.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function jsNumber(text: string): number { return Number(text); }
/// ```
pub fn js_number(text: &str) -> Option<f64> {
    let trimmed: &str = trim_javascript_whitespace(text);
    if trimmed.is_empty() {
        return Some(0.0);
    }
    if trimmed == "Infinity" || trimmed == "+Infinity" {
        return Some(f64::INFINITY);
    }
    if trimmed == "-Infinity" {
        return Some(f64::NEG_INFINITY);
    }
    let hex: Option<&str> = match trimmed.strip_prefix("0x") {
        Some(digits) => Some(digits),
        None => trimmed.strip_prefix("0X"),
    };
    if let Some(digits) = hex {
        return parse_radix_literal(digits, 16);
    }
    let binary: Option<&str> = match trimmed.strip_prefix("0b") {
        Some(digits) => Some(digits),
        None => trimmed.strip_prefix("0B"),
    };
    if let Some(digits) = binary {
        return parse_radix_literal(digits, 2);
    }
    let octal: Option<&str> = match trimmed.strip_prefix("0o") {
        Some(digits) => Some(digits),
        None => trimmed.strip_prefix("0O"),
    };
    if let Some(digits) = octal {
        return parse_radix_literal(digits, 8);
    }
    if !is_decimal_literal(trimmed) {
        return None;
    }
    let Ok(value) = trimmed.parse::<f64>() else {
        return None;
    };
    return Some(value);
}

/// What:
///  Apply JavaScript's `Number.isSafeInteger(value)` check and return the signed integer value.
/// Why:
///  Git counts and object sizes are safe integers in the reference,
///  and Rust must reject fractions,
///  infinities and values beyond `MAX_SAFE_INTEGER` before converting to an integer type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function safeIntegerFromNumber(value: number): number | undefined;
/// ```
pub fn safe_integer_from_number(value: f64) -> Option<i64> {
    if !value.is_finite() || value.fract() != 0.0 {
        return None;
    }
    let limit: f64 = MAX_SAFE_INTEGER as f64;
    if value < -limit || value > limit {
        return None;
    }
    return Some(value as i64);
}

/// What:
///  Read text as a safe integer through the JavaScript `Number` rules.
/// Why:
///  The count parsers and the `--limit` option share one conversion so both reject the same text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function safeInteger(text: string): number | undefined;
/// ```
pub fn safe_integer_from_text(text: &str) -> Option<i64> {
    let value: f64 = js_number(text)?;
    return safe_integer_from_number(value);
}

/// What:
///  Read text as a non-negative safe integer.
/// Why:
///  Both numstat line counts and blob byte sizes must be safe integers,
///  and line counts and trace counts reject negative values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function countFromText(text: string): number | undefined;
/// ```
pub fn count_from_text(text: &str) -> Option<u64> {
    let value: i64 = safe_integer_from_text(text)?;
    if value < 0 {
        return None;
    }
    return Some(value as u64);
}

/// What:
///  Tests for `commit_shape_js_number`.
/// Why:
///  Each branch of the JavaScript number grammar and safe-integer rule is checked here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // commit_shape_js_number.unit.test.ts
/// ```
#[cfg(test)]
#[path = "commit_shape_js_number_tests.rs"]
mod tests;
