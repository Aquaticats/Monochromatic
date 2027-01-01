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
    let value: f64 = monochromatic_javascript_text::parse_javascript_number(text);
    if value.is_nan() {
        return None;
    }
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
