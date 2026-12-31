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
    let _ = (left, right);
    todo!("the implementation lands after the red test run");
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
    let _ = (left, right);
    todo!("the implementation lands after the red test run");
}
