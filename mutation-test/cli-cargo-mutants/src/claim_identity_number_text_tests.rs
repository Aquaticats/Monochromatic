//! What:
//!  Unit controls for JavaScript number and digit interpretations.
//! Why:
//!  Captured TypeScript cases exercise strict digit names and permissive `Number` spellings.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(numberFromDigits('12')).toBe(12);
//! ```

/// Import the number text helpers under test.
use super::{
    MAX_SAFE_INTEGER,
    is_js_integer,
    is_safe_js_integer,
    js_number_to_text,
    number_from_digits,
    parse_js_number,
    positive_js_integer_from_text,
    positive_js_integer_to_u64,
    positive_safe_integer_from_text,
};

/// Strict digit names accept canonical safe integers including zero.
#[test]
fn digit_names_require_canonical_safe_spellings() {
    assert_eq!(number_from_digits("0"), Some(0));
    assert_eq!(number_from_digits("12"), Some(12));
    assert_eq!(
        number_from_digits("9007199254740991"),
        Some(MAX_SAFE_INTEGER)
    );
    assert_eq!(number_from_digits(""), None);
    assert_eq!(number_from_digits("01"), None);
    assert_eq!(number_from_digits("-1"), None);
    assert_eq!(number_from_digits("+1"), None);
    assert_eq!(number_from_digits("1 "), None);
    assert_eq!(number_from_digits("abc"), None);
    assert_eq!(number_from_digits("9007199254740992"), None);
    assert_eq!(number_from_digits("٧"), None);
}

/// JavaScript number text accepts empty,
///  whitespace,
///  signed,
///  fractional,
///  exponent and radix forms and rejects malformed spellings.
#[test]
fn parses_javascript_number_forms() {
    assert_eq!(parse_js_number(""), 0.0);
    assert_eq!(parse_js_number(" \t\n"), 0.0);
    assert_eq!(parse_js_number(" 42 "), 42.0);
    assert_eq!(parse_js_number("+5"), 5.0);
    assert_eq!(parse_js_number("5.0"), 5.0);
    assert_eq!(parse_js_number(".5"), 0.5);
    assert_eq!(parse_js_number("5."), 5.0);
    assert_eq!(parse_js_number("1e2"), 100.0);
    assert_eq!(parse_js_number("2.4e2"), 240.0);
    assert_eq!(parse_js_number("0x10"), 16.0);
    assert_eq!(parse_js_number("0b101"), 5.0);
    assert_eq!(parse_js_number("0o10"), 8.0);
    assert_eq!(parse_js_number("\u{feff}5\u{feff}"), 5.0);
    assert!(parse_js_number("not-a-number").is_nan());
    assert!(parse_js_number("1_0").is_nan());
    assert!(parse_js_number("1e").is_nan());
    assert!(parse_js_number(".").is_nan());
    assert_eq!(parse_js_number("Infinity"), f64::INFINITY);
    assert_eq!(parse_js_number("-Infinity"), f64::NEG_INFINITY);
}

/// Integer tests separate whole finite values from unsafe values.
#[test]
fn classifies_integer_and_safe_integer_values() {
    assert!(is_js_integer(240.0));
    assert!(is_js_integer(0.0));
    assert!(is_js_integer(1e20));
    assert!(is_js_integer(1.5) == false);
    assert!(is_js_integer(f64::INFINITY) == false);
    assert!(is_js_integer(f64::NAN) == false);
    assert!(is_safe_js_integer(MAX_SAFE_INTEGER as f64));
    assert!(is_safe_js_integer(9007199254740992.0) == false);
}

/// Positive readers reject zero,
/// negatives,
/// fractions and infinities.
#[test]
fn reads_positive_values_for_process_ids_and_limits() {
    assert_eq!(positive_safe_integer_from_text("77"), Some(77));
    assert_eq!(positive_safe_integer_from_text("007"), Some(7));
    assert_eq!(positive_safe_integer_from_text("7.0"), Some(7));
    assert_eq!(positive_safe_integer_from_text("0x10"), Some(16));
    assert_eq!(positive_safe_integer_from_text("0\n"), None);
    assert_eq!(positive_safe_integer_from_text("-5"), None);
    assert_eq!(positive_safe_integer_from_text("9007199254740992"), None);
    assert_eq!(positive_js_integer_from_text("240"), Some(240.0));
    assert_eq!(positive_js_integer_from_text("1e20"), Some(1e20));
    assert_eq!(positive_js_integer_from_text("0"), None);
    assert_eq!(positive_js_integer_from_text("1.5"), None);
    assert_eq!(positive_js_integer_to_u64(64.0), Some(64));
    assert_eq!(positive_js_integer_to_u64(0.0), None);
    assert_eq!(positive_js_integer_to_u64(1e20), None);
}

/// Number rendering follows JavaScript decimal and exponent spellings.
#[test]
fn renders_javascript_number_text() {
    assert_eq!(js_number_to_text(240.0), "240");
    assert_eq!(js_number_to_text(-0.0), "0");
    assert_eq!(js_number_to_text(5.5), "5.5");
    assert_eq!(js_number_to_text(1e20), "100000000000000000000");
    assert_eq!(js_number_to_text(1e21), "1e+21");
    assert_eq!(js_number_to_text(1e-7), "1e-7");
    assert_eq!(js_number_to_text(f64::NAN), "NaN");
    assert_eq!(js_number_to_text(f64::INFINITY), "Infinity");
    assert_eq!(js_number_to_text(f64::NEG_INFINITY), "-Infinity");
}
