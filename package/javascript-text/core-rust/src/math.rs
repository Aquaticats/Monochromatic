//! What:
//!  JavaScript `Math.min` and `Math.max`.
//! Why:
//!  Rust's `f64::min` and `f64::max` return the other operand when one is NaN,
//!  and treat signed zeroes differently from ECMAScript;
//!  a size or count computed from a
//!  ported expression must keep JavaScript's answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! Math.min(left, right); Math.max(left, right);
//! ```

/// What:
///  Compute JavaScript `Math.min(left, right)`.
/// Why:
///  ECMAScript `Math.min` propagates NaN and treats negative zero as less than positive zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Math.min(left, right);
/// ```
pub fn javascript_min(
    left: f64,
    right: f64,
) -> f64 {
    if left.is_nan() || right.is_nan() {
        return f64::NAN;
    }
    if left == 0.0 && right == 0.0 && (left.is_sign_negative() || right.is_sign_negative()) {
        return -0.0;
    }
    if left < right {
        return left;
    }
    return right;
}

/// What:
///  Compute JavaScript `Math.max(left, right)`.
/// Why:
///  ECMAScript `Math.max` propagates NaN and treats positive zero as greater than negative zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Math.max(left, right);
/// ```
pub fn javascript_max(
    left: f64,
    right: f64,
) -> f64 {
    if left.is_nan() || right.is_nan() {
        return f64::NAN;
    }
    if left == 0.0 && right == 0.0 && (left.is_sign_positive() || right.is_sign_positive()) {
        return 0.0;
    }
    if left > right {
        return left;
    }
    return right;
}
