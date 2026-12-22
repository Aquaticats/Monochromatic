//! What:
//!  JavaScript number and digit-text interpretations shared by the claim identity modules.
//! Why:
//!  The TypeScript code uses `Number(text)` for process status ids,
//!  control group limits and environment settings,
//!  and `numberFromDigits` for canonical safe-integer names.
//!  Keeping one implementation prevents the modules from disagreeing on torn text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! Number(text); Number.isInteger(value); Number.isSafeInteger(value); String(value);
//! ```

/// What:
///  Largest integer JavaScript can hold exactly.
/// Why:
///  Claim process ids and generations reject larger values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number.MAX_SAFE_INTEGER;
/// ```
pub const MAX_SAFE_INTEGER: u64 = 9_007_199_254_740_991;

/// What:
///  Largest magnitude JavaScript prints as a decimal integer rather than exponent text.
/// Why:
///  `processLimitMessage` and error sentences use `String(number)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 1e21;
/// ```
const DECIMAL_INTEGER_LIMIT: f64 = 1e21;

/// What:
///  Smallest magnitude JavaScript prints as a decimal fraction.
/// Why:
///  Smaller non-zero values switch to exponent text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 1e-6;
/// ```
const DECIMAL_FRACTION_LIMIT: f64 = 1e-6;

/// What:
///  Whether one byte is an ASCII decimal digit.
/// Why:
///  Canonical claim generations contain only ASCII digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /[0-9]/.test(character);
/// ```
fn is_ascii_digit_byte(byte: u8) -> bool {
    return byte.is_ascii_digit();
}

/// What:
///  Whether one character is whitespace JavaScript `trim` removes.
/// Why:
///  JavaScript trims the byte order mark as well as Unicode whitespace,
///  and does not trim the next-line control.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (character.isWhitespace() && character !== '\u0085') || character === '\uFEFF';
/// ```
fn is_js_trim_whitespace(character: char) -> bool {
    return (character.is_whitespace() && character != '\u{85}') || character == '\u{feff}';
}

/// What:
///  Interprets text as the canonical spelling of a safe integer,
///  including zero.
/// Why:
///  Claim record process ids and file names use `numberFromDigits`,
///  which rejects empty text,
///  non-ASCII digits,
///  leading zeros and values above the safe limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function numberFromDigits(digits: string): number | typeof notAClaim;
/// ```
pub fn number_from_digits(digits: &str) -> Option<u64> {
    if digits.is_empty() {
        return None;
    }
    if !digits.bytes().all(is_ascii_digit_byte) {
        return None;
    }
    let parsed: u64 = match digits.parse::<u64>() {
        Ok(value) => value,
        Err(_) => return None,
    };
    if parsed > MAX_SAFE_INTEGER {
        return None;
    }
    if parsed.to_string() != digits {
        return None;
    }
    return Some(parsed);
}

/// What:
///  Parses text as JavaScript `Number(text)` does.
/// Why:
///  Torn `NSpid` lines,
///  `pids.max` files and environment values follow JavaScript numeric spellings,
///  including empty text as zero,
///  leading/trailing whitespace,
///  signed decimals,
///  exponents,
///  and hexadecimal,
///  binary or octal integers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number(text);
/// ```
pub fn parse_js_number(text: &str) -> f64 {
    let trimmed: &str = text.trim_matches(is_js_trim_whitespace);
    if trimmed.is_empty() {
        return 0.0;
    }
    if trimmed == "NaN" {
        return f64::NAN;
    }
    if trimmed == "Infinity" || trimmed == "+Infinity" {
        return f64::INFINITY;
    }
    if trimmed == "-Infinity" {
        return f64::NEG_INFINITY;
    }
    if let Some(value) = parse_radix_integer(trimmed) {
        return value;
    }
    match parse_decimal_number(trimmed) {
        Some(value) => return value,
        None => return f64::NAN,
    }
}

/// What:
///  Parses a JavaScript hexadecimal,
///  binary or octal integer literal without a sign.
/// Why:
///  `Number('0x10')` is sixteen in the TypeScript readers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /^0[xX][0-9a-fA-F]+$/.test(text);
/// ```
fn parse_radix_integer(text: &str) -> Option<f64> {
    let radix: u32 = if text.starts_with("0x") || text.starts_with("0X") {
        16
    } else if text.starts_with("0b") || text.starts_with("0B") {
        2
    } else if text.starts_with("0o") || text.starts_with("0O") {
        8
    } else {
        return None;
    };
    let digits: &str = &text[2..];
    if digits.is_empty() {
        return None;
    }
    let mut value: f64 = 0.0;
    for character in digits.chars() {
        // What: `?` returns none for a digit outside the radix.
        // Why:  a malformed radix literal is not a JavaScript number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // parseInt(digits, radix);
        // ```
        let digit: u32 = character.to_digit(radix)?;
        value = value * f64::from(radix) + f64::from(digit);
    }
    return Some(value);
}

/// What:
///  Validates a JavaScript decimal literal and converts it with Rust's parser.
/// Why:
///  Rust accepts the same decimal forms and rounds to the same binary64 values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [+-]?([0-9]+\.?[0-9]*|\.[0-9]+)([eE][+-]?[0-9]+)?;
/// ```
fn parse_decimal_number(text: &str) -> Option<f64> {
    let bytes: &[u8] = text.as_bytes();
    let mut index: usize = 0;
    if index < bytes.len() && (bytes[index] == b'+' || bytes[index] == b'-') {
        index += 1;
    }
    let mut before_dot: usize = 0;
    while index < bytes.len() && bytes[index].is_ascii_digit() {
        index += 1;
        before_dot += 1;
    }
    let mut after_dot: usize = 0;
    if index < bytes.len() && bytes[index] == b'.' {
        index += 1;
        while index < bytes.len() && bytes[index].is_ascii_digit() {
            index += 1;
            after_dot += 1;
        }
    }
    if before_dot == 0 && after_dot == 0 {
        return None;
    }
    if index < bytes.len() && (bytes[index] == b'e' || bytes[index] == b'E') {
        index += 1;
        if index < bytes.len() && (bytes[index] == b'+' || bytes[index] == b'-') {
            index += 1;
        }
        let mut exponent_digits: usize = 0;
        while index < bytes.len() && bytes[index].is_ascii_digit() {
            index += 1;
            exponent_digits += 1;
        }
        if exponent_digits == 0 {
            return None;
        }
    }
    if index != bytes.len() {
        return None;
    }
    return text.parse::<f64>().ok();
}

/// What:
///  Whether JavaScript `Number.isInteger` accepts a number.
/// Why:
///  Process limits and environment values must be whole and finite.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number.isInteger(value);
/// ```
pub fn is_js_integer(value: f64) -> bool {
    return value.is_finite() && value.fract() == 0.0;
}

/// What:
///  Whether JavaScript `Number.isSafeInteger` accepts a number.
/// Why:
///  Process ids and claim generations must round-trip through JavaScript exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number.isSafeInteger(value);
/// ```
pub fn is_safe_js_integer(value: f64) -> bool {
    return is_js_integer(value) && value.abs() <= MAX_SAFE_INTEGER as f64;
}

/// What:
///  Reads a positive safe process id spelling such as a status line id.
/// Why:
///  `innerPidFromStatus` accepts JavaScript number spellings and rejects zero,
///  negatives and unsafe values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number.isSafeInteger(last) && last > 0;
/// ```
pub fn positive_safe_integer_from_text(text: &str) -> Option<u64> {
    let value: f64 = parse_js_number(text);
    if !is_safe_js_integer(value) || value <= 0.0 {
        return None;
    }
    return Some(value as u64);
}

/// What:
///  Reads a positive whole JavaScript number for environment arithmetic.
/// Why:
///  The test runner variables keep JavaScript number precision,
///  so values above the safe range are still positive integers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number.isInteger(value) && value > 0;
/// ```
pub fn positive_js_integer_from_text(text: &str) -> Option<f64> {
    let value: f64 = parse_js_number(text);
    if !is_js_integer(value) || value <= 0.0 {
        return None;
    }
    return Some(value);
}

/// What:
///  Converts a positive whole number into a `u64` process limit.
/// Why:
///  A captured `pids.max` value becomes a typed count when it fits;
///  larger values have no count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number.isInteger(limit) && limit > 0;
/// ```
pub fn positive_js_integer_to_u64(value: f64) -> Option<u64> {
    if !is_js_integer(value) || value <= 0.0 || value > u64::MAX as f64 {
        return None;
    }
    return Some(value as u64);
}

/// What:
///  Renders a number as JavaScript `String(value)` does for these readers.
/// Why:
///  Error messages and `processLimitMessage` quote the number with JavaScript spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(value);
/// ```
pub fn js_number_to_text(value: f64) -> String {
    if value.is_nan() {
        return String::from("NaN");
    }
    if value == f64::INFINITY {
        return String::from("Infinity");
    }
    if value == f64::NEG_INFINITY {
        return String::from("-Infinity");
    }
    if value == 0.0 {
        return String::from("0");
    }
    let absolute: f64 = value.abs();
    if value.fract() == 0.0 && absolute < DECIMAL_INTEGER_LIMIT {
        return format!("{value:.0}");
    }
    if (DECIMAL_FRACTION_LIMIT..DECIMAL_INTEGER_LIMIT).contains(&absolute) {
        return format!("{value}");
    }
    let exponential: String = format!("{value:e}");
    let Some((mantissa, exponent_text)) = exponential.split_once('e') else {
        return exponential;
    };
    let exponent: i32 = match exponent_text.parse::<i32>() {
        Ok(found) => found,
        Err(_) => return exponential,
    };
    if exponent >= 0 {
        return format!("{mantissa}e+{exponent}");
    }
    return format!("{mantissa}e{exponent}");
}

/// Sidecar unit controls for this module.
#[cfg(test)]
#[path = "claim_identity_number_text_tests.rs"]
mod tests;
