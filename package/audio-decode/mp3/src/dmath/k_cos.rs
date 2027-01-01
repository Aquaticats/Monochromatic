// origin: FreeBSD /usr/src/lib/msun/src/k_cos.c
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
//!     The short-interval cosine kernel `k_cos(x, y)`:
//!     it approximates `cos(x + y)` for an angle `x` already reduced to `[-pi/4, pi/4]`,
//!     with `y` the low tail of the angle.
//! Why:
//!     `cos` and `sin` reduce any angle by multiples of `pi/2` and then call this polynomial,
//!     whose multiplies and adds round the same on every computer.
//!     That keeps the decoder's twiddle tables identical across machines,
//!     so a song decodes to the same samples everywhere.
//!     A worked example in numbers:
//!     `k_cos(1.0, 0.0)` computes `z = 1`,
//!     `hz = 0.5`,
//!     `w = 0.5` and returns about `0.5403023058681398`,
//!     matching `cos(1 radian)` to the last bit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function kCos(x: number, y: number): number;
//! ```

/// What:
///     `C1: f64` is the `x^4` coefficient of the degree-14 even cosine polynomial,
///     about `1/24`.
///     The type `f64` (64-bit float;
///     sibling `f32`,
///     32-bit) matches the caller's double precision and keeps all 53 fraction bits.
/// Why:
///     The polynomial `1 - x^2/2 + C1*x^4 + ... + C6*x^14` approximates `cos(x)` on `[-pi/4, pi/4]` to within `2^-58`;
///     this is the first correction after `-x^2/2`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const C1 = 4.16666666666666019037e-02;
/// ```
const C1: f64 = 4.16666666666666019037e-02; /* 0x3FA55555, 0x5555554C */
/// What:
///     `C2: f64` is the `x^6` coefficient of the cosine polynomial,
///     about `-1/720`.
///     The type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     It is the second of the six correction terms needed for the `2^-58` bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const C2 = -1.38888888888741095749e-03;
/// ```
const C2: f64 = -1.38888888888741095749e-03; /* 0xBF56C16C, 0x16C15177 */
/// What:
///     `C3: f64` is the `x^8` coefficient of the cosine polynomial,
///     about `1/40320`.
///     The type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     The third correction term of the even series.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const C3 = 2.48015872894767294178e-05;
/// ```
const C3: f64 = 2.48015872894767294178e-05; /* 0x3EFA01A0, 0x19CB1590 */
/// What:
///     `C4: f64` is the `x^10` coefficient of the cosine polynomial,
///     about `-1/3628800`.
///     The type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     The fourth correction term;
///     it multiplies `z_squared * z_squared` (`x^8`) in the code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const C4 = -2.75573143513906633035e-07;
/// ```
const C4: f64 = -2.75573143513906633035e-07; /* 0xBE927E4F, 0x809C52AD */
/// What:
///     `C5: f64` is the `x^12` coefficient of the cosine polynomial,
///     about `1/479001600`.
///     The type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     The fifth correction term;
///     it is paired with `C6` inside the high-order group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const C5 = 2.08757232129817482790e-09;
/// ```
const C5: f64 = 2.08757232129817482790e-09; /* 0x3E21EE9E, 0xBDB4B1C4 */
/// What:
///     `C6: f64` is the `x^14` coefficient of the cosine polynomial,
///     about `-1/87178291200`.
///     The type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     The last term makes the even polynomial match `cos` within the recorded error bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const C6 = -1.13596475577881948265e-11;
/// ```
const C6: f64 = -1.13596475577881948265e-11; /* 0xBDA8FAE9, 0xBE8838D4 */

// kernel cos function on [-pi/4, pi/4], pi/4 ~ 0.785398164
// Input x is assumed to be bounded by ~pi/4 in magnitude.
// Input y is the tail of x.
//
// Algorithm
//      1. Since cos(-x) = cos(x), we need only to consider positive x.
//      2. if x < 2^-27 (hx<0x3e400000 0), return 1 with inexact if x!=0.
//      3. cos(x) is approximated by a polynomial of degree 14 on
//         [0,pi/4]
//                                       4            14
//              cos(x) ~ 1 - x*x/2 + C1*x + ... + C6*x
//         where the remez error is
//
//      |              2     4     6     8     10    12     14 |     -58
//      |cos(x)-(1-.5*x +C1*x +C2*x +C3*x +C4*x +C5*x  +C6*x  )| <= 2
//      |                                                      |
//
//                     4     6     8     10    12     14
//      4. let r = C1*x +C2*x +C3*x +C4*x +C5*x  +C6*x  , then
//             cos(x) ~ 1 - x*x/2 + r
//         since cos(x+y) ~ cos(x) - sin(x)*y
//                        ~ cos(x) - x*y,
//         a correction term is necessary in cos(x) and hence
//              cos(x+y) = 1 - (x*x/2 - (r - x*y))
//         For better accuracy, rearrange to
//              cos(x+y) ~ w + (tmp + (r-x*y))
//         where w = 1 - x*x/2 and tmp is a tiny correction term
//         (1 - x*x/2 == w + tmp exactly in infinite precision).
//         The exactness of w + tmp in infinite precision depends on w
//         and tmp having the same precision as x.  If they have extra
//         precision due to compiler bugs, then the extra precision is
//         only good provided it is retained in all terms of the final
//         expression for cos().  Retention happens in all cases tested
//         under FreeBSD, so don't pessimize things by forcibly clipping
//         any extra precision in w.

/// What:
///     `k_cos(x, y)` evaluates `cos(x + y)` for a reduced angle `x` in `[-pi/4, pi/4]`,
///     where `y` is a small tail part of the angle.
///     It returns `f64` (64-bit float;
///     its sibling `f32` lives in the test-only `k_cosf.rs`).
/// Why:
///     `cos` and `sin` call it after `rem_pio2`;
///     the polynomial's error stays below `2^-58`,
///     so the final result is nearly rounded on every target.
///     A worked example:
///     `k_cos(1.0, 0.0)` computes `z = 1`,
///     `hz = 0.5`,
///     `w = 0.5` and returns `w + (((1 - w) - hz) + (z * r - x * y))`,
///     about `0.5403023058681398`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kCos(x: number, y: number): number {
///   const z = x * x;
///   const zSquared = z * z;
///   const r = z * (C1 + z * (C2 + z * C3)) + zSquared * zSquared * (C4 + z * (C5 + z * C6));
///   const hz = 0.5 * z;
///   const w = 1.0 - hz;
///   return w + (((1.0 - w) - hz) + (z * r - x * y));
/// }
/// ```
pub(crate) fn k_cos(
    x: f64,
    y: f64,
) -> f64 {
    // What:     `z` is `x * x`, the square of the reduced angle, reused in every term.
    // Why:      Horner evaluation of the even polynomial needs it once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const z = x * x;
    // ```
    let z = x * x;
    // What:     `z_squared` is `z * z` (`x^4`), the factor that pulls out the
    //           `C4..C6` high-order correction.
    // Why:      Splitting the polynomial into two groups keeps round-off balanced.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const zSquared = z * z;
    // ```
    let z_squared = z * z;
    // What:     `r` is `z*(C1 + z*(C2 + z*C3)) + z_squared^2*(C4 + z*(C5 + z*C6))`
    //           in Horner form: the correction to `1 - x^2/2`.
    // Why:      `cos(x) ≈ 1 - x^2/2 + r`, and `r` also carries the `x*y` tail correction
    //           in the final expression.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const r = z * (C1 + z * (C2 + z * C3)) + zSquared * zSquared * (C4 + z * (C5 + z * C6));
    // ```
    let r = z * (C1 + z * (C2 + z * C3)) + z_squared * z_squared * (C4 + z * (C5 + z * C6));
    // What:     `hz` is half of `z`, the `x^2/2` to subtract from 1.
    // Why:      Naming it lets `w` and its exact correction below share the value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hz = 0.5 * z;
    // ```
    let hz = 0.5 * z;
    // What:     `w` is `1 - x^2/2` rounded once.
    // Why:      The original library splits `1 - x^2/2` into `w + ((1 - w) - hz)` so the
    //           exact mathematical value is recovered in the final expression.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const w = 1.0 - hz;
    // ```
    let w = 1.0 - hz;
    // What:     The tail expression returns `w + (((1 - w) - hz) + (z*r - x*y))`:
    //           `(1 - w) - hz` is the rounding loss of `w`, added back with the polynomial
    //           correction `z*r` and the angle-tail term `-x*y`.
    // Why:      Without the `(1 - w) - hz` correction the result could be off by a bit
    //           for angles where `w` rounds away part of `x^2/2`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return w + (((1.0 - w) - hz) + (z * r - x * y));
    // ```
    return w + (((1.0 - w) - hz) + (z * r - x * y));
}
