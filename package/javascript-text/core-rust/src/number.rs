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
    let _ = text;
    todo!("the implementation lands after the red test run");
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
    let _ = value;
    todo!("the implementation lands after the red test run");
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
    let _ = value;
    todo!("the implementation lands after the red test run");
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
    let _ = text;
    todo!("the implementation lands after the red test run");
}
