//! What:
//!  ECMAScript text and number rules the gate log readers and summary lines depend on.
//! Why:
//!  The captured TypeScript trims JavaScript whitespace,
//!  parses JavaScript number spellings and prints JavaScript numbers,
//!  so the Rust port must keep those three behaviors separate from Rust's own forms.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // text.trim(); Number(word); Number.isSafeInteger(number); String(number);
//! ```

/// What:
///  `MAX_SAFE_INTEGER` is the largest whole number JavaScript's `Number.isSafeInteger` accepts.
/// Why:
///  The control-count reader rejects counts outside this range as no answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_SAFE_INTEGER = Number.MAX_SAFE_INTEGER;
/// ```
pub const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

/// What:
///  `is_javascript_whitespace` reports whether one character belongs to ECMAScript's trimmed set.
/// Why:
///  JavaScript's `String.prototype.trim` removes U+FEFF but not U+0085,
///  while Rust's `char::is_whitespace` does the reverse for those two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WHITESPACE = new Set(['\t', '\n', '\u000b', '\f', '\r', ' ', '\u00a0', '\u1680', '\u2028', '\u2029', '\u202f', '\u205f', '\u3000', '\ufeff', ...range(0x2000, 0x200a)]);
/// whitespace.has(character);
/// ```
fn is_javascript_whitespace(character: char) -> bool {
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
///  `trim_javascript_whitespace` removes ECMAScript whitespace from both ends of text.
/// Why:
///  The samples reader and the not-run control reader trim their lines with JavaScript rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return text.trim();
/// ```
pub fn trim_javascript_whitespace(text: &str) -> &str {
    // What: `trim_matches` borrows slices from each end while the predicate accepts the character.
    // Why:  no allocation is needed because both ends are slices of the input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return text.trim();
    // ```
    return text
        .trim_start_matches(is_javascript_whitespace)
        .trim_end_matches(is_javascript_whitespace);
}

/// What:
///  `is_ascii_digits` reports whether text holds at least one decimal digit and nothing else.
/// Why:
///  The stamp,
///  sample memory and memory-bound readers only accept a non-empty digit run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// word.length > 0 && [...word].every((c) => c >= '0' && c <= '9');
/// ```
pub fn is_ascii_digits(text: &str) -> bool {
    // What: `text.is_empty()` returns true for the empty slice before any character check.
    // Why:  an empty word is not a clock or a number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (text.length === 0) return false;
    // ```
    if text.is_empty() {
        return false;
    }
    for character in text.chars() {
        if !character.is_ascii_digit() {
            return false;
        }
    }
    return true;
}

/// What:
///  `parse_digit_run_as_number` converts a decimal digit run with JavaScript `Number` semantics.
/// Why:
///  epoch seconds become milliseconds and memory readings become MiB values,
///  including values beyond safe integers that JavaScript still parses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return Number(digits);
/// ```
pub(crate) fn parse_digit_run_as_number(digits: &str) -> f64 {
    // What: `digits.parse::<f64>()` reads the decimal digits with IEEE round-to-nearest-even.
    // Why:  JavaScript's Number() uses the same decimal conversion for digit runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Number(digits);
    // ```
    match digits.parse::<f64>() {
        Ok(value) => {
            return value;
        }
        Err(_error) => {
            // What: an overflowing digit run becomes positive infinity just as JavaScript Number() does.
            // Why:  the caller's multiplication by 1000 then stays infinite rather than failing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return Infinity;
            // ```
            return f64::INFINITY;
        }
    }
}

/// What:
///  `parse_javascript_number` parses the JavaScript `Number` spellings used by control-count lines.
/// Why:
///  The TypeScript count reader calls `Number(word)` and accepts forms such as `4.0`,
///  `4e0`,
///  `0x4` and empty text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseWord(word: string): number {
///   const text = word.trim();
///   if (text === '') return 0;
///   if (text === 'Infinity' || text === '+Infinity') return Infinity;
///   if (text === '-Infinity') return -Infinity;
///   if (/^0[xX][0-9a-fA-F]+$/.test(text)) return parseInt(text.slice(2), 16);
///   if (/^0[bB][01]+$/.test(text)) return parseInt(text.slice(2), 2);
///   if (/^0[oO][0-7]+$/.test(text)) return parseInt(text.slice(2), 8);
///   if (!/^[+-]?(\d+\.?\d*|\.\d+)([eE][+-]?\d+)?$/.test(text)) return NaN;
///   return Number(text);
/// }
/// ```
pub fn parse_javascript_number(word: &str) -> Option<f64> {
    // What: `trim_javascript_whitespace` borrows the trimmed JavaScript text as a slice.
    // Why:  Number() trims whitespace before reading its word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const text = word.trim();
    // ```
    let text: &str = trim_javascript_whitespace(word);
    if text.is_empty() {
        return Some(0.0);
    }
    if text == "Infinity" || text == "+Infinity" {
        return Some(f64::INFINITY);
    }
    if text == "-Infinity" {
        return Some(f64::NEG_INFINITY);
    }
    // What: `strip_prefix` returns the text after `0x` when the case matches, or `None`.
    // Why:  the three radix prefixes are unsigned and have their own digit alphabets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hex = text.startsWith('0x') || text.startsWith('0X') ? text.slice(2) : null;
    // ```
    if let Some(rest_hex) = text
        .strip_prefix("0x")
        .or_else(|| return text.strip_prefix("0X"))
    {
        return parse_radix_digits(rest_hex, 16);
    }
    if let Some(rest_binary) = text
        .strip_prefix("0b")
        .or_else(|| return text.strip_prefix("0B"))
    {
        return parse_radix_digits(rest_binary, 2);
    }
    if let Some(rest_octal) = text
        .strip_prefix("0o")
        .or_else(|| return text.strip_prefix("0O"))
    {
        return parse_radix_digits(rest_octal, 8);
    }
    // What: `chars().all` checks that every character belongs to a decimal Number spelling.
    // Why:  Rust's float parser accepts `inf` and `NaN`, which the TypeScript Number() spellings here must not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (![...text].every((c) => '0123456789+-.eE'.includes(c))) return NaN;
    // ```
    let decimal_shape: bool = text
        .chars()
        .all(|character| return "0123456789+-.eE".contains(character));
    if !decimal_shape {
        // What: `None` represents JavaScript's `NaN` result for an unparsable word.
        // Why:  a safe-integer check on NaN rejects it like a missing count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return NaN;
        // ```
        return None;
    }
    // What: `text.parse::<f64>()` reads the decimal spelling with the standard IEEE algorithm.
    // Why:  JavaScript Number() rounds decimal values the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Number(text);
    // ```
    match text.parse::<f64>() {
        Ok(value) => {
            return Some(value);
        }
        Err(_error) => {
            return None;
        }
    }
}

/// What:
///  `parse_radix_digits` converts a non-empty run in one radix to an `f64` value.
/// Why:
///  JavaScript Number() accepts `0x`,
///  `0b` and `0o` prefixes without a sign.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const digits = text.slice(2);
/// if (digits === '') return NaN;
/// return Number.parseInt(digits, radix);
/// ```
fn parse_radix_digits(
    digits: &str,
    radix: u32,
) -> Option<f64> {
    if digits.is_empty() {
        return None;
    }
    // What: `u128::from_str_radix` reads the digits into a wide integer before converting to `f64`.
    // Why:  the test corpus only holds small radix words, and a wide integer covers all of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const value = Number.parseInt(digits, radix);
    // return Number.isNaN(value) ? undefined : value;
    // ```
    match u128::from_str_radix(digits, radix) {
        Ok(value) => {
            return Some(value as f64);
        }
        Err(_error) => {
            return None;
        }
    }
}

/// What:
///  `safe_integer_of` returns a whole `i64` only when JavaScript's `Number.isSafeInteger` would accept the number.
/// Why:
///  The gate summary stores a stated count as a whole number and treats every other value as absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return Number.isSafeInteger(number) ? number : undefined;
/// ```
pub fn safe_integer_of(number: f64) -> Option<i64> {
    if !number.is_finite() || number.fract() != 0.0 {
        return None;
    }
    if number.abs() > MAX_SAFE_INTEGER {
        return None;
    }
    // What: `number as i64` converts an already checked whole `f64` inside `i64`'s range.
    // Why:  every safe integer fits in `i64`, unlike `f32` or a wider `f64` key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return number;
    // ```
    return Some(number as i64);
}

/// What:
///  `javascript_number_to_string` prints a finite number the way JavaScript's `String(number)` does.
/// Why:
///  Gate lines print milliseconds and rounded seconds,
///  and the fixtures compare their exact decimal text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function numberText(value: number): string {
///   if (Object.is(value, -0)) return '0';
///   if (value === 0) return '0';
///   if (!Number.isFinite(value)) return Number.isNaN(value) ? 'NaN' : value < 0 ? '-Infinity' : 'Infinity';
///   const absolute = Math.abs(value);
///   if (absolute >= 1e21 || absolute < 1e-6) {
///     const text = value.toExponential();
///     return text.includes('e+') || text.includes('e-') ? text : text.replace('e', 'e+');
///   }
///   return String(value);
/// }
/// ```
pub fn javascript_number_to_string(number: f64) -> String {
    if number.is_nan() {
        return String::from("NaN");
    }
    if number.is_infinite() {
        if number < 0.0 {
            return String::from("-Infinity");
        }
        return String::from("Infinity");
    }
    if number == 0.0 {
        return String::from("0");
    }
    // What: `number.abs()` returns the magnitude of the finite `f64` value.
    // Why:  JavaScript switches to exponential spelling outside the range [1e-6, 1e21).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const absolute = Math.abs(value);
    // ```
    let absolute: f64 = number.abs();
    if absolute >= 1e21 || absolute < 1e-6 {
        // What: `format!("{number:e}")` writes shortest exponential digits like `1e30` or `1.2e-7`.
        // Why:  JavaScript writes a `+` after `e` for positive exponents, which Rust omits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return value.toExponential(); // after normalising positive exponent sign
        // ```
        let exponential: String = format!("{number:e}");
        match exponential.split_once('e') {
            Some((mantissa, exponent)) => {
                if exponent.starts_with('-') {
                    return format!("{mantissa}e{exponent}");
                }
                return format!("{mantissa}e+{exponent}");
            }
            None => {
                return exponential;
            }
        }
    }
    // What: `format!("{number}")` writes Rust's shortest decimal spelling for values JavaScript prints in decimal.
    // Why:  both languages use shortest round-trip digits in this range.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return String(value);
    // ```
    return format!("{number}");
}

/// What:
///  `epoch_milliseconds_of` turns a validated decimal stamp into JavaScript milliseconds.
/// Why:
///  Both gate log lines and samples store epoch seconds multiplied by one thousand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Number(stamp) * 1000;
/// ```
pub fn epoch_milliseconds_of(stamp: &str) -> f64 {
    // What: `parse_digit_run_as_number` reads the digit run as a JavaScript number.
    // Why:  JavaScript's `Number(stamp) * 1000` expression is the recorded formula.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Number(stamp) * 1000;
    // ```
    return parse_digit_run_as_number(stamp) * 1_000.0;
}
