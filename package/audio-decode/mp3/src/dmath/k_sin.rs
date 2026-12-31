// origin: FreeBSD /usr/src/lib/msun/src/k_sin.c
//
// ====================================================
// Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
//
// Developed at SunSoft, a Sun Microsystems, Inc. business.
// Permission to use, copy, modify, and distribute this
// software is freely granted, provided that this notice
// is preserved.
// ====================================================
//! What:
//!     The short-interval sine kernel `k_sin(x, y, iy)`:
//!     it approximates `sin(x + y)` for an angle `x` already reduced to `[-pi/4, pi/4]`,
//!     with `y` the low tail of the angle and `iy` saying whether
//!     that tail is zero.
//! Why:
//!     `sin` and `cos` first reduce any angle by multiples of `pi/2`
//!     (using `rem_pio2`),
//!     then call this small-degree polynomial,
//!     which uses only multiplies and adds that round the same on every computer.
//!     The decoder's twiddle tables need this determinism so the same song decodes to the same samples everywhere.
//!     A worked example in numbers:
//!     `k_sin(0.5, 0.0, 0)` is about `0.479425538604203`;
//!     for an angle whose reduced tail is split as `x = 0.5`,
//!     `y = 1e-16`,
//!     the second return path adds the `y` correction so the sum stays near one unit in the last place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function kSin(x: number, y: number, iy: number): number;
//! ```

/// What:
///     `S1: f64` is the first coefficient of the degree-13 odd sine polynomial,
///     the `x^3` term,
///     about `-1/6`.
///     The type `f64` (64-bit float;
///     sibling `f32`,
///     32-bit) is used because the caller
///     works in double precision and these constants must keep all 53 fraction bits.
/// Why:
///     The polynomial `x + S1*x^3 + ... + S6*x^13` approximates `sin(x)` on `[-pi/4, pi/4]` to within `2^-58`;
///     this first term is the largest correction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const S1 = -1.66666666666666324348e-01;
/// ```
const S1: f64 = -1.66666666666666324348e-01; /* 0xBFC55555, 0x55555549 */
/// What:
///     `S2: f64` is the `x^5` coefficient of the sine polynomial,
///     about `1/120`.
///     The type `f64` (siblings `f32`,
///     `f128`) matches the caller's double precision.
/// Why:
///     Together with `S1` it gives the first two terms of the Taylor series the minimax fit starts from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const S2 = 8.33333333332248946124e-03;
/// ```
const S2: f64 = 8.33333333332248946124e-03; /* 0x3F811111, 0x1110F8A6 */
/// What:
///     `S3: f64` is the `x^7` coefficient of the sine polynomial,
///     about `-1/5040`.
///     The type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     A degree-13 odd polynomial needs six correction terms;
///     this is the third.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const S3 = -1.98412698298579493134e-04;
/// ```
const S3: f64 = -1.98412698298579493134e-04; /* 0xBF2A01A0, 0x19C161D5 */
/// What:
///     `S4: f64` is the `x^9` coefficient of the sine polynomial,
///     about `1/362880`.
///     The type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     The remaining high-order terms keep the approximation below one unit in the last place on the small interval.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const S4 = 2.75573137070700676789e-06;
/// ```
const S4: f64 = 2.75573137070700676789e-06; /* 0x3EC71DE3, 0x57B1FE7D */
/// What:
///     `S5: f64` is the `x^11` coefficient of the sine polynomial,
///     about `-1/39916800`.
///     The type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     It is the next-to-last term of the degree-13 odd series.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const S5 = -2.50507602534068634195e-08;
/// ```
const S5: f64 = -2.50507602534068634195e-08; /* 0xBE5AE5E6, 0x8A2B9CEB */
/// What:
///     `S6: f64` is the `x^13` coefficient of the sine polynomial,
///     about `1/6227020800`.
///     The type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     The final term makes the degree-13 polynomial exact to the recorded `2^-58` error bound on `[-pi/4, pi/4]`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const S6 = 1.58969099521155010221e-10;
/// ```
const S6: f64 = 1.58969099521155010221e-10; /* 0x3DE5D93A, 0x5ACFD57C */

// kernel sin function on ~[-pi/4, pi/4] (except on -0), pi/4 ~ 0.7854
// Input x is assumed to be bounded by ~pi/4 in magnitude.
// Input y is the tail of x.
// Input iy indicates whether y is 0. (if iy=0, y assume to be 0).
//
// Algorithm
//      1. Since sin(-x) = -sin(x), we need only to consider positive x.
//      2. Callers must return sin(-0) = -0 without calling here since our
//         odd polynomial is not evaluated in a way that preserves -0.
//         Callers may do the optimization sin(x) ~ x for tiny x.
//      3. sin(x) is approximated by a polynomial of degree 13 on
//         [0,pi/4]
//                               3            13
//              sin(x) ~ x + S1*x + ... + S6*x
//         where
//
//      |sin(x)         2     4     6     8     10     12  |     -58
//      |----- - (1+S1*x +S2*x +S3*x +S4*x +S5*x  +S6*x   )| <= 2
//      |  x                                               |
//
//      4. sin(x+y) = sin(x) + sin'(x')*y
//                  ~ sin(x) + (1-x*x/2)*y
//         For better accuracy, let
//                   3      2      2      2      2
//              r = x *(S2+x *(S3+x *(S4+x *(S5+x *S6))))
//         then                   3    2
//              sin(x) = x + (S1*x + (x *(r-y/2)+y))

/// What:
///     `k_sin(x, y, iy)` evaluates `sin(x + y)` for a reduced angle `x` in `[-pi/4, pi/4]`:
///     `y` is a small tail part of the angle,
///     and `iy` is 0 when `y` is known to be zero
///     (taking a shorter branch) or nonzero to include the tail correction.
///     It returns `f64` (64-bit float;
///     its sibling `f32` is only used by the single-precision kernels in tests).
/// Why:
///     `sin` and `cos` call it after `rem_pio2` has reduced a large angle;
///     the polynomial has error below `2^-58` on that interval,
///     so the final result is nearly rounded.
///     A worked example:
///     `k_sin(0.5, 0.0, 0)` computes `z = 0.25`,
///     `v = 0.125`,
///     and returns `0.5 + 0.125 * (S1 + 0.25 * r)`,
///     about `0.479425538604203`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kSin(x: number, y: number, iy: number): number {
///   const z = x * x;
///   const w = z * z;
///   const r = S2 + z * (S3 + z * S4) + z * w * (S5 + z * S6);
///   const v = z * x;
///   if (iy === 0) return x + v * (S1 + z * r);
///   return x - ((z * (0.5 * y - v * r) - y) - v * S1);
/// }
/// ```
pub(crate) fn k_sin(
    x: f64,
    y: f64,
    iy: i32,
) -> f64 {
    // What:     `z` is `x * x` (the square of the reduced angle), reused by every
    //           polynomial term; its type is inferred as `f64`.
    // Why:      Horner evaluation of the odd polynomial needs the square once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const z = x * x;
    // ```
    let z = x * x;
    // What:     `w` is `z * z` (`x^4`), used for the high terms so the polynomial stays
    //           balanced in round-off.
    // Why:      Grouping `z*w*(S5 + z*S6)` keeps the small coefficients from losing
    //           precision when added to `S2`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const w = z * z;
    // ```
    let w = z * z;
    // What:     `r` evaluates the tail polynomial `S2 + z*(S3 + z*S4) + z*w*(S5 + z*S6)`
    //           by Horner's rule; it holds the part of `sin(x)/x - 1` after `S1*z`.
    // Why:      Separating `r` lets the correction tail `y` enter through `v * r` without
    //           recomputing the polynomial.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const r = S2 + z * (S3 + z * S4) + z * w * (S5 + z * S6);
    // ```
    let r = S2 + z * (S3 + z * S4) + z * w * (S5 + z * S6);
    // What:     `v` is `z * x` (`x^3`), the common factor of every correction term.
    // Why:      `sin(x) = x + v * (S1 + z*r)` uses `v` once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const v = z * x;
    // ```
    let v = z * x;
    // What:     `iy == 0` selects the no-tail formula; otherwise the second return folds
    //           in `y` as a first-order derivative correction `sin(x+y) ≈ sin(x) + cos(x)*y`.
    // Why:      When `rem_pio2` produces a nonzero tail `y`, the tail must be added to keep
    //           the low bits of the original angle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (iy === 0) return x + v * (S1 + z * r);
    // else return x - ((z * (0.5 * y - v * r) - y) - v * S1);
    // ```
    if iy == 0 {
        // What:     The `iy == 0` tail expression returns `x + v * (S1 + z * r)`,
        //           the polynomial `x + S1*x^3 + ... + S6*x^13`.
        // Why:      This is the plain `|x| <= pi/4` path where no tail exists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return x + v * (S1 + z * r);
        // ```
        return x + v * (S1 + z * r);
    } else {
        // What:     The `else` tail expression returns the tail-corrected formula
        //           `x - ((z * (0.5*y - v*r) - y) - v*S1)`.
        // Why:      Expanding `sin(x+y)` to first order in `y` adds `(1 - x^2/2)*y`, and
        //           this regrouping keeps that correction accurate when `y` is tiny.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return x - ((z * (0.5 * y - v * r) - y) - v * S1);
        // ```
        return x - ((z * (0.5 * y - v * r) - y) - v * S1);
    }
}
