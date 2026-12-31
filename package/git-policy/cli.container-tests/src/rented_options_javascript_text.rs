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
    let value: f64 = monochromatic_javascript_text::parse_javascript_number(word);
    if value.is_nan() {
        return None;
    }
    return Some(value);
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
