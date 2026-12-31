//! What:
//!  The `Number(text)` conversion and the safe-integer predicates beside it.
//! Why:
//!  JavaScript reads numbers from text with its own whitespace,
//!  decimal grammar,
//!  radix prefixes and infinity spellings:
//!  `Number("\uFEFF1\uFEFF")` is 1,
//!  `Number("inf")` is NaN,
//!  `Number("0b1")` is 1,
//!  and `Number("\u0085 1 \u0085")` is NaN.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! Number(text); Number.isInteger(value); Number.isSafeInteger(value);
//! ```

use crate::whitespace::trim_javascript;

/// What:
///  The largest integer JavaScript's `Number` holds exactly (2^53 - 1).
/// Why:
///  `Number.isSafeInteger` rejects every larger magnitude.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number.MAX_SAFE_INTEGER;
/// ```
pub const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

/// What:
///  Convert text exactly as JavaScript's `Number(text)` does.
/// Why:
///  Every number a ported TypeScript program reads from a line,
///  an option or an environment variable follows this conversion,
///  including NaN for text that is not a JavaScript number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number(text);
/// ```
pub fn parse_javascript_number(text: &str) -> f64 {
    let trimmed: &str = trim_javascript(text);
    if trimmed.is_empty() {
        return 0.0;
    }
    if trimmed == "Infinity" || trimmed == "+Infinity" {
        return f64::INFINITY;
    }
    if trimmed == "-Infinity" {
        return f64::NEG_INFINITY;
    }
    // `NaN` and every other word fall through to NaN at the end.
    if let Some(digits) = strip_radix_prefix(trimmed, "0x", "0X") {
        return parse_radix_digits(digits, 16);
    }
    if let Some(digits) = strip_radix_prefix(trimmed, "0b", "0B") {
        return parse_radix_digits(digits, 2);
    }
    if let Some(digits) = strip_radix_prefix(trimmed, "0o", "0O") {
        return parse_radix_digits(digits, 8);
    }
    if !is_decimal_spelling(trimmed) {
        return f64::NAN;
    }
    let mut normalized: String = match trimmed.strip_prefix('+') {
        Some(rest) => rest.to_string(),
        None => trimmed.to_string(),
    };
    let sign_length: usize = if normalized.starts_with('-') { 1 } else { 0 };
    if normalized.as_bytes().get(sign_length) == Some(&b'.') {
        normalized.insert(sign_length, '0');
    }
    if let Some(dot) = normalized.find('.') {
        let after_dot: usize = dot + 1;
        if after_dot == normalized.len()
            || matches!(normalized.as_bytes().get(after_dot), Some(b'e' | b'E'))
        {
            normalized.insert(after_dot, '0');
        }
    }
    match normalized.parse::<f64>() {
        Ok(value) => return value,
        Err(_error) => return f64::NAN,
    }
}

/// What:
///  Strip one of two case spellings of a radix prefix,
///  or nothing when the text has neither.
/// Why:
///  `Number` reads a radix literal only without a sign,
///  in either prefix case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.startsWith(lower) ? text.slice(2) : text.startsWith(upper) ? text.slice(2) : undefined;
/// ```
fn strip_radix_prefix<'text>(
    text: &'text str,
    lower: &str,
    upper: &str,
) -> Option<&'text str> {
    if let Some(rest) = text.strip_prefix(lower) {
        return Some(rest);
    }
    return text.strip_prefix(upper);
}

/// What:
///  Convert a non-empty run of digits in one radix into a double.
/// Why:
///  JavaScript's `Number("0b1")`,
///  `Number("0o10")` and `Number("0x10")` read the digits in base two,
///  eight or sixteen,
///  and a value too large for a double becomes Infinity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let value = 0; for (const c of digits) { const d = parseInt(c, radix); if (Number.isNaN(d)) return NaN; value = value * radix + d; } return value;
/// ```
fn parse_radix_digits(
    digits: &str,
    radix: u32,
) -> f64 {
    if digits.is_empty() {
        return f64::NAN;
    }
    let mut value: f64 = 0.0;
    for character in digits.chars() {
        let Some(digit) = character.to_digit(radix) else {
            return f64::NAN;
        };
        value = value * f64::from(radix) + f64::from(digit);
    }
    return value;
}

/// What:
///  Whether text is exactly JavaScript's decimal number spelling.
/// Why:
///  Rust's float parser accepts `inf` and `NaN`,
///  which JavaScript's decimal grammar refuses before Infinity is read separately.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /^[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?$/.test(text);
/// ```
fn is_decimal_spelling(text: &str) -> bool {
    let bytes: &[u8] = text.as_bytes();
    let mut index: usize = 0;
    if index < bytes.len() && (bytes[index] == b'+' || bytes[index] == b'-') {
        index += 1;
    }
    let mut digits: usize = 0;
    while index < bytes.len() && bytes[index].is_ascii_digit() {
        index += 1;
        digits += 1;
    }
    if index < bytes.len() && bytes[index] == b'.' {
        index += 1;
        while index < bytes.len() && bytes[index].is_ascii_digit() {
            index += 1;
            digits += 1;
        }
    }
    if digits == 0 {
        return false;
    }
    if index < bytes.len() && (bytes[index] == b'e' || bytes[index] == b'E') {
        index += 1;
        if index < bytes.len() && (bytes[index] == b'+' || bytes[index] == b'-') {
            index += 1;
        }
        let exponent_start: usize = index;
        while index < bytes.len() && bytes[index].is_ascii_digit() {
            index += 1;
        }
        if index == exponent_start {
            return false;
        }
    }
    return index == bytes.len();
}

/// What:
///  Whether JavaScript `Number.isInteger(value)` accepts a number.
/// Why:
///  A whole count or process bound is read through this check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number.isInteger(value);
/// ```
pub fn is_integer(value: f64) -> bool {
    return value.is_finite() && value.fract() == 0.0;
}

/// What:
///  Whether JavaScript `Number.isSafeInteger(value)` accepts a number.
/// Why:
///  Process ids and claim generations must round-trip through JavaScript exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number.isSafeInteger(value);
/// ```
pub fn is_safe_integer(value: f64) -> bool {
    return is_integer(value) && value.abs() <= MAX_SAFE_INTEGER;
}

/// What:
///  Read text as a positive JavaScript safe integer.
/// Why:
///  A captured process id is accepted only when it is whole,
///  positive and inside the safe range.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value = Number(text);
/// return Number.isSafeInteger(value) && value > 0 ? value : undefined;
/// ```
pub fn positive_safe_integer(text: &str) -> Option<u64> {
    let value: f64 = parse_javascript_number(text);
    if !is_safe_integer(value) || value <= 0.0 {
        return None;
    }
    return Some(value as u64);
}
