//! What:
//!  Tests for the JavaScript number rules behind the trace miner.
//! Why:
//!  The reference TypeScript uses `Number` and `Number.isSafeInteger`,
//!  and these cases pin the accepted and rejected text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Avoid Number('') === 0 and Number('0x10') === 16 from drifting.
//! ```

use crate::commit_shape_js_number::{
    MAX_SAFE_INTEGER,
    count_from_text,
    js_number,
    safe_integer_from_number,
    safe_integer_from_text,
};

/// What:
///  Check the accepted decimal,
///  whitespace and radix spellings.
/// Why:
///  Git prints plain decimals,
///  while the filter values and rejected controls exercise more shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(Number(' 12 ')).toBe(12);
/// ```
#[test]
fn accepts_the_javascript_number_spellings() {
    assert_eq!(safe_integer_from_text("12"), Some(12));
    assert_eq!(safe_integer_from_text(" 12 "), Some(12));
    assert_eq!(safe_integer_from_text("+12"), Some(12));
    assert_eq!(safe_integer_from_text("1e2"), Some(100));
    assert_eq!(safe_integer_from_text("1.5e1"), Some(15));
    assert_eq!(safe_integer_from_text("0x10"), Some(16));
    assert_eq!(safe_integer_from_text("0X10"), Some(16));
    assert_eq!(safe_integer_from_text("0b101"), Some(5));
    assert_eq!(safe_integer_from_text("0o17"), Some(15));
    assert_eq!(safe_integer_from_text(""), Some(0));
    assert_eq!(safe_integer_from_text("  "), Some(0));
    assert_eq!(safe_integer_from_text("\u{feff}7"), Some(7));
    assert_eq!(
        safe_integer_from_text("1000000000000000.0"),
        Some(1_000_000_000_000_000)
    );
    assert_eq!(safe_integer_from_text("1."), Some(1));
    assert_eq!(safe_integer_from_text(".5"), None);
    assert_eq!(safe_integer_from_text("-0"), Some(0));
}

/// What:
///  Check that fractions,
///  garbage and values beyond the safe range are rejected.
/// Why:
///  These rejections guard the trace fixtures for non-count numstat,
///  missing sizes and unsafe limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(Number.isSafeInteger(Number('abc'))).toBe(false);
/// ```
#[test]
fn rejects_text_that_is_not_a_safe_integer() {
    assert_eq!(safe_integer_from_text("x"), None);
    assert_eq!(safe_integer_from_text("missing"), None);
    assert_eq!(safe_integer_from_text("1.5"), None);
    assert_eq!(safe_integer_from_text("0x"), None);
    assert_eq!(safe_integer_from_text("0b2"), None);
    assert_eq!(safe_integer_from_text("-0x10"), None);
    assert_eq!(safe_integer_from_text("1_000"), None);
    assert_eq!(safe_integer_from_text("NaN"), None);
    assert_eq!(safe_integer_from_text("Infinity"), None);
    assert_eq!(safe_integer_from_text("-Infinity"), None);
    assert_eq!(safe_integer_from_text("1e400"), None);
    let unsafe_limit: String = (MAX_SAFE_INTEGER + 1).to_string();
    assert_eq!(safe_integer_from_text(&unsafe_limit), None);
    let safe_limit: String = MAX_SAFE_INTEGER.to_string();
    assert_eq!(safe_integer_from_text(&safe_limit), Some(MAX_SAFE_INTEGER));
}

/// What:
///  Check the non-negative conversion used for line counts and trace counts.
/// Why:
///  The reference count parsers reject negative numbers while the blob-size reader accepts any safe integer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const count = parseCount('-1'); // throws
/// ```
#[test]
fn counts_reject_negative_safe_integers() {
    assert_eq!(count_from_text("-1"), None);
    assert_eq!(count_from_text("0"), Some(0));
    assert_eq!(count_from_text("3"), Some(3));
    assert_eq!(safe_integer_from_text("-2"), Some(-2));
    assert_eq!(safe_integer_from_number(f64::NAN), None);
    assert_eq!(js_number("NaN"), None);
    assert_eq!(js_number("Infinity"), Some(f64::INFINITY));
}
