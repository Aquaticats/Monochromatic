//! What:
//!  Tests for the JavaScript `Number(text)` conversion and its predicates.
//! Why:
//!  They pin the whitespace,
//!  infinity spelling,
//!  radix prefix and safe-integer answers a real Node run gave.

use crate::number::{
    MAX_SAFE_INTEGER,
    is_integer,
    is_safe_integer,
    parse_javascript_number,
    positive_safe_integer,
};

#[test]
fn number_answers_node_for_u0085_ufeff_inf_and_0b1() {
    // Node.js v26.15.1:
    // Number("\u0085 1 \u0085") is NaN;
    // Number("\uFEFF1\uFEFF") is 1;
    // Number("inf") is NaN;
    // Number("Infinity") is Infinity;
    // Number("0b1") is 1.
    assert!(parse_javascript_number("\u{0085} 1 \u{0085}").is_nan());
    assert_eq!(parse_javascript_number("\u{feff}1\u{feff}"), 1.0);
    assert!(parse_javascript_number("inf").is_nan());
    assert!(parse_javascript_number("infinity").is_nan());
    assert_eq!(parse_javascript_number("Infinity"), f64::INFINITY);
    assert_eq!(parse_javascript_number("+Infinity"), f64::INFINITY);
    assert_eq!(parse_javascript_number("-Infinity"), f64::NEG_INFINITY);
    assert_eq!(parse_javascript_number("0b1"), 1.0);
}

#[test]
fn number_accepts_the_javascript_spellings() {
    let valid: &[(&str, f64)] = &[
        ("", 0.0),
        (" ", 0.0),
        (" \t\n", 0.0),
        (" 42 ", 42.0),
        ("+5", 5.0),
        ("5.0", 5.0),
        (".5", 0.5),
        ("5.", 5.0),
        ("-.5", -0.5),
        ("1e2", 100.0),
        ("2.4e2", 240.0),
        ("0x10", 16.0),
        ("0Xff", 255.0),
        ("0b101", 5.0),
        ("0B11", 3.0),
        ("0o10", 8.0),
        ("0O17", 15.0),
        ("\u{feff}5\u{feff}", 5.0),
    ];
    for (word, wanted) in valid {
        assert_eq!(parse_javascript_number(word), *wanted, "word {word:?}");
    }
    let negative_zero: f64 = parse_javascript_number("-0");
    assert_eq!(negative_zero, 0.0);
    assert!(negative_zero.is_sign_negative());
}

#[test]
fn number_rejects_what_javascript_rejects() {
    let invalid: &[&str] = &[
        "not-a-number",
        "1_0",
        "1e",
        ".",
        "0x",
        "0b2",
        "0xzz",
        "-0x4",
        "+0b1",
        "1,2",
        "4 of",
        "NaN",
        "\u{0085}1",
        "1\u{0085}",
        "\u{200b}5",
    ];
    for word in invalid {
        assert!(parse_javascript_number(word).is_nan(), "word {word:?}");
    }
}

#[test]
fn large_radix_literals_keep_javascript_answers() {
    // A 40-hex-digit value is finite in JavaScript; 200 hex digits overflow to Infinity.
    assert_eq!(
        parse_javascript_number("0x1000000000000000000000000000000000000000"),
        9.134385233318143e46
    );
    assert_eq!(
        parse_javascript_number("0xffffffffffffffffffffffffffffffffffffffff"),
        1.461501637330903e48
    );
    let huge: String = format!("0x{}", "f".repeat(400));
    assert_eq!(parse_javascript_number(&huge), f64::INFINITY);
    assert_eq!(
        parse_javascript_number(&format!("0b{}", "1".repeat(1100))),
        f64::INFINITY
    );
}

#[test]
fn safe_integer_predicates_match_number_checks() {
    assert!(is_integer(0.0));
    assert!(is_integer(-4.0));
    assert!(!is_integer(4.5));
    assert!(!is_integer(f64::NAN));
    assert!(!is_integer(f64::INFINITY));
    assert!(is_safe_integer(MAX_SAFE_INTEGER));
    assert!(is_safe_integer(-MAX_SAFE_INTEGER));
    assert!(!is_safe_integer(MAX_SAFE_INTEGER + 1.0));
    assert!(!is_safe_integer(4.5));
    assert!(!is_safe_integer(f64::NAN));
    assert_eq!(positive_safe_integer("12"), Some(12));
    assert_eq!(positive_safe_integer("0"), None);
    assert_eq!(positive_safe_integer("-1"), None);
    assert_eq!(positive_safe_integer("1.5"), None);
    assert_eq!(positive_safe_integer("9007199254740992"), None);
    assert_eq!(positive_safe_integer("\u{feff}7\u{feff}"), Some(7));
    assert_eq!(positive_safe_integer("\u{0085}7"), None);
}

/// A number with more digits than a double keeps is rounded once,
/// to the nearer double,
/// and to the even one from the middle.
/// The answers are those of Node.js v26.15.1.
#[test]
fn radix_literals_are_rounded_once() {
    assert_eq!(
        parse_javascript_number("0x1000000000000080"),
        1_152_921_504_606_846_976.0
    );
    assert_eq!(
        parse_javascript_number("0x1000000000000081"),
        1_152_921_504_606_847_232.0
    );
    assert_eq!(
        parse_javascript_number("0x100000000000008000000000000001"),
        83_076_749_736_557_260_503_232_014_977_073_152.0
    );
    assert_eq!(
        parse_javascript_number("0b100000000000000000000000000000000000000000000000000001"),
        9_007_199_254_740_992.0
    );
    assert_eq!(parse_javascript_number("0o777"), 511.0);
}
