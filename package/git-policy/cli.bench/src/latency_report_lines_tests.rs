//! What:
//!  Controls for the human report lines and the JavaScript one-decimal formatter.
//! Why:
//!  They pin binary rounding ties,
//!  negative zero wording and the large finite fallback.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect((1.25).toFixed(1)).toBe('1.3'); expect((0.35).toFixed(1)).toBe('0.3');
//! ```

/// The formatting helpers and line builders under control.
use super::{
    formatted,
    to_fixed_one,
};

/// One-decimal formatting matches JavaScript for exact binary ties and fractional values.
#[test]
fn to_fixed_one_matches_javascript_ties_and_fractions() {
    assert_eq!(to_fixed_one(0.0), "0.0");
    assert_eq!(to_fixed_one(1.25), "1.3");
    assert_eq!(to_fixed_one(2.35), "2.4");
    assert_eq!(to_fixed_one(1.15), "1.1");
    assert_eq!(to_fixed_one(1.05), "1.1");
    assert_eq!(to_fixed_one(0.35), "0.3");
    assert_eq!(to_fixed_one(0.25), "0.3");
    assert_eq!(to_fixed_one(0.099_999_999_999_999_87), "0.1");
    assert_eq!(to_fixed_one(-0.0), "0.0");
    assert_eq!(to_fixed_one(-0.04), "-0.0");
    assert_eq!(to_fixed_one(-1.25), "-1.3");
    assert_eq!(formatted(2.5), "2.5 ms");
}

/// Non-finite values and very large finite values keep JavaScript's spelled forms.
#[test]
fn to_fixed_one_handles_non_finite_and_huge_values() {
    assert_eq!(to_fixed_one(f64::NAN), "NaN");
    assert_eq!(to_fixed_one(f64::INFINITY), "Infinity");
    assert_eq!(to_fixed_one(f64::NEG_INFINITY), "-Infinity");
    assert_eq!(to_fixed_one(1e21), "1e+21");
    assert_eq!(to_fixed_one(-1.5e21), "-1.5e+21");
}
