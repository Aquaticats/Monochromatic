//! What:
//!  Tests for JavaScript `Math.min` and `Math.max`.
//! Why:
//!  They pin the NaN and signed-zero answers a real Node run gave.

use crate::math::{
    javascript_max,
    javascript_min,
};

#[test]
fn math_min_and_max_match_node_on_nan_and_zeroes() {
    // Node.js v26.15.1: Math.min(NaN, 1) and Math.max(NaN, 1) are NaN;
    // Object.is(Math.min(-0, 0), -0) and Object.is(Math.max(-0, 0), 0) are true.
    assert!(javascript_min(f64::NAN, 1.0).is_nan());
    assert!(javascript_min(1.0, f64::NAN).is_nan());
    assert!(javascript_max(f64::NAN, 1.0).is_nan());
    assert!(javascript_max(1.0, f64::NAN).is_nan());
    assert_eq!(javascript_min(1.0, 2.0), 1.0);
    assert_eq!(javascript_min(2.0, 1.0), 1.0);
    assert_eq!(javascript_max(1.0, 2.0), 2.0);
    assert_eq!(javascript_max(2.0, 1.0), 2.0);
    assert_eq!(javascript_min(f64::NEG_INFINITY, 1.0), f64::NEG_INFINITY);
    assert_eq!(javascript_max(f64::INFINITY, 1.0), f64::INFINITY);
    let min_negative_zero: f64 = javascript_min(-0.0, 0.0);
    assert!(min_negative_zero == 0.0 && min_negative_zero.is_sign_negative());
    let min_negative_zero_swapped: f64 = javascript_min(0.0, -0.0);
    assert!(min_negative_zero_swapped == 0.0 && min_negative_zero_swapped.is_sign_negative());
    let max_positive_zero: f64 = javascript_max(-0.0, 0.0);
    assert!(max_positive_zero == 0.0 && max_positive_zero.is_sign_positive());
    let max_positive_zero_swapped: f64 = javascript_max(0.0, -0.0);
    assert!(max_positive_zero_swapped == 0.0 && max_positive_zero_swapped.is_sign_positive());
    let max_both_negative: f64 = javascript_max(-0.0, -0.0);
    assert!(max_both_negative == 0.0 && max_both_negative.is_sign_negative());
    let min_both_negative: f64 = javascript_min(-0.0, -0.0);
    assert!(min_both_negative == 0.0 && min_both_negative.is_sign_negative());
}
