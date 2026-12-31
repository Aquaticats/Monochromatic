/* origin: FreeBSD /usr/src/lib/msun/src/k_sinf.c */
/*
 * Conversion to float by Ian Lance Taylor, Cygnus Support, ian@cygnus.com.
 * Optimized by Bruce D. Evans.
 */
/*
 * ====================================================
 * Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
 *
 * Developed at SunPro, a Sun Microsystems, Inc. business.
 * Permission to use, copy, modify, and distribute this
 * software is freely granted, provided that this notice
 * is preserved.
 * ====================================================
 */
//! What:
//!     The single-precision short-interval sine kernel `k_sinf(x)`:
//!     it approximates `sin(x)` for an angle `x` reduced to `[-pi/4, pi/4]`
//!     by evaluating a degree-13 style odd polynomial in `f64` and narrowing the result to `f32` once at the end.
//! Why:
//!     The single-precision `sinf` calls it;
//!     the double-precision evaluation before rounding
//!     keeps the `f32` answer correctly rounded at the edge of the interval.
//!     No release decoder code calls this kernel:
//!     it exists for the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`)
//!     that hashes the complete original maths library.
//!     A worked example in numbers:
//!     `k_sinf(0.5)` is about `0.47942555f` (the `f32` nearest to `sin(0.5)`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function kSinf(x: number): number;
//! ```

/// What:
///     `S1: f64` is the `x^3` coefficient of the single-precision sine polynomial,
///     about `-1/6`;
///     it is stored as a 64-bit float (`f64`,
///     siblings `f32` and `f128`) although the result is `f32`,
///     because the polynomial is evaluated in double precision
///     before narrowing.
/// Why:
///     Keeping the coefficients and intermediate products in `f64` makes the final `f32`
///     rounding accurate to the recorded `2^-37.5` error bound on the interval.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const S1 = -0.166666666416265235595;
/// ```
const S1: f64 = -0.166666666416265235595; /* -0x15555554cbac77.0p-55 */
/// What:
///     `S2: f64` is the `x^5` coefficient of the single-precision sine polynomial,
///     about `1/120`;
///     stored as `f64` (siblings `f32`,
///     `f128`) for the double-precision evaluation before narrowing.
/// Why:
///     It is the second correction term of the odd approximation with error below `2^-37.5`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const S2 = 0.0083333293858894631756;
/// ```
const S2: f64 = 0.0083333293858894631756; /*  0x111110896efbb2.0p-59 */
/// What:
///     `S3: f64` is the `x^7` coefficient of the single-precision sine polynomial,
///     about `-1/5040`;
///     stored as `f64` (siblings `f32`,
///     `f128`) for the double evaluation.
/// Why:
///     It is the third correction term of the small-interval approximation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const S3 = -0.000198393348360966317347;
/// ```
const S3: f64 = -0.000198393348360966317347; /* -0x1a00f9e2cae774.0p-65 */
/// What:
///     `S4: f64` is the `x^9` coefficient of the single-precision sine polynomial,
///     about `1/362880`;
///     stored as `f64` (siblings `f32`,
///     `f128`) for the double evaluation.
/// Why:
///     It is the last term of the approximation and sets the recorded `2^-37.5` error bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const S4 = 0.0000027183114939898219064;
/// ```
const S4: f64 = 0.0000027183114939898219064; /*  0x16cd878c3b46a7.0p-71 */

/// What:
///     `k_sinf(x)` returns the sine of a reduced angle `x` in `[-pi/4, pi/4]` as an `f32`
///     (32-bit float;
///     its sibling `f64` version is `k_sin`),
///     evaluating the odd polynomial in `f64` and narrowing once.
/// Why:
///     The test-only `sinf` calls it after reducing its argument;
///     no decoder code path uses it,
///     and the pinned-bits test keeps its output identical to the original library.
///     A worked example:
///     `k_sinf(0.5)` computes `z = 0.25`,
///     `w = 0.0625`,
///     `r = S3 + 0.25*S4`,
///     `s = 0.125`,
///     then rounds `(0.5 + 0.125*(S1 + 0.25*S2)) + 0.125*0.0625*r` to `0.47942555f32`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kSinf(x: number): number {
///   const z = x * x;
///   const w = z * z;
///   const r = S3 + z * S4;
///   const s = z * x;
///   return Math.fround(((x + s * (S1 + z * S2)) + s * w * r));
/// }
/// ```
pub(crate) fn k_sinf(x: f64) -> f32 {
    // What:     `z` is `x * x`; `w` is `z * z` (`x^4`); `r` is the high-order pair
    //           `S3 + z * S4`; `s` is `z * x` (`x^3`).
    // Why:      This is the same Horner grouping as the double kernel, with the single
    //           precision coefficients.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const z = x * x;
    // const w = z * z;
    // const r = S3 + z * S4;
    // const s = z * x;
    // ```
    let z = x * x;
    let w = z * z;
    let r = S3 + z * S4;
    let s = z * x;
    // What:     The tail expression adds the odd terms and narrows the result to `f32`
    //           with `as f32`, which rounds once to the nearest single-precision float.
    // Why:      Rounding only at the end preserves the accuracy of the double-precision
    //           intermediate terms before storing the `f32` result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.fround(((x + s * (S1 + z * S2)) + s * w * r));
    // ```
    return ((x + s * (S1 + z * S2)) + s * w * r) as f32;
}
