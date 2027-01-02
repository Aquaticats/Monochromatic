//! What:
//!     Checks which texts of a variable are a limit.
//! Why:
//!     A wrong value must keep the caller's limit instead of ending every call at once or never.

/// The reader under test.
use super::milliseconds_of_text;

/// A limit no text in these checks names.
const FALLBACK: u64 = 7;

/// A number above zero is the limit,
/// cut toward zero.
#[test]
fn a_number_above_zero_is_the_limit() {
    for text in ["2000", " 2000 ", "2000.9", "2e3"] {
        assert_eq!(milliseconds_of_text(text, FALLBACK), 2_000, "text {text:?}");
    }
}

/// Everything else keeps the caller's limit.
#[test]
fn anything_else_keeps_the_callers_limit() {
    for text in ["", " ", "0", "0.9", "-5", "NaN", "inf", "two", "20s"] {
        assert_eq!(
            milliseconds_of_text(text, FALLBACK),
            FALLBACK,
            "text {text:?}"
        );
    }
}
