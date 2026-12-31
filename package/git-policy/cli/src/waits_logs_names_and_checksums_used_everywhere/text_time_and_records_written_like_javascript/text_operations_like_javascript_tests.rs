//! Controls for the decimal attempt helper.

use super::*;

/// Only an all-digit text of a positive safe integer is a number;
/// leading zeros read as `Number` reads them.
#[test]
fn a_decimal_attempt_is_a_positive_safe_integer() {
    assert_eq!(decimal_attempt("1"), Some(1));
    assert_eq!(decimal_attempt("0007"), Some(7));
    assert_eq!(
        decimal_attempt("9007199254740991"),
        Some(9_007_199_254_740_991)
    );
    assert_eq!(decimal_attempt("9007199254740992"), None);
    assert_eq!(decimal_attempt("0"), None);
    assert_eq!(decimal_attempt(""), None);
    assert_eq!(decimal_attempt("-1"), None);
    assert_eq!(decimal_attempt("1a"), None);
    assert_eq!(decimal_attempt("99999999999999999999"), None);
}
