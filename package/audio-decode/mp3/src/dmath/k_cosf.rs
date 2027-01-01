/* origin: FreeBSD /usr/src/lib/msun/src/k_cosf.c */
/*
 * Conversion to float by Ian Lance Taylor, Cygnus Support, ian@cygnus.com.
 * Debugged and optimized by Bruce D. Evans.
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
//!     The single-precision short-interval cosine kernel `k_cosf(x)`:
//!     it approximates `cos(x)` for an angle `x` reduced to `[-pi/4, pi/4]`
//!     with an even polynomial evaluated in `f64` and narrowed to `f32` at the end.
//! Why:
//!     The test-only `cosf` calls it;
//!     evaluating the polynomial in double precision keeps the narrowed `f32` answer accurate,
//!     and the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`) covers it.
//!     No release decoder code calls this kernel.
//!     A worked example in numbers:
//!     `k_cosf(0.5)` is about `0.87758255f`,
//!     the `f32` nearest to `cos(0.5)`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function kCosf(x: number): number;
//! ```

/// What:
///     `C0: f64` is the `x^2` coefficient of the single-precision cosine polynomial,
///     about `-1/2`;
///     it is a 64-bit float (`f64`,
///     siblings `f32` and `f128`) even though the result is `f32`,
///     because the polynomial is evaluated in double precision.
/// Why:
///     Keeping the `-0.5` term in `f64` lets the sum `1 + z*C0` keep the low bits that the final `f32` rounding needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const C0 = -0.499999997251031003120;
/// ```
const C0: f64 = -0.499999997251031003120; /* -0x1ffffffd0c5e81.0p-54 */
/// What:
///     `C1: f64` is the `x^4` coefficient of the single-precision cosine polynomial,
///     about `1/24`;
///     stored as `f64` (siblings `f32`,
///     `f128`) for the double evaluation.
/// Why:
///     It is the first correction after `-x^2/2` in the approximation with error below `2^-34.1`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const C1 = 0.0416666233237390631894;
/// ```
const C1: f64 = 0.0416666233237390631894; /*  0x155553e1053a42.0p-57 */
/// What:
///     `C2: f64` is the `x^6` coefficient of the single-precision cosine polynomial,
///     about `-1/720`;
///     stored as `f64` (siblings `f32`,
///     `f128`) for the double evaluation.
/// Why:
///     It is the next correction term and is paired with `C3` inside the high-order group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const C2 = -0.00138867637746099294692;
/// ```
const C2: f64 = -0.00138867637746099294692; /* -0x16c087e80f1e27.0p-62 */
/// What:
///     `C3: f64` is the `x^8` coefficient of the single-precision cosine polynomial,
///     about `1/40320`;
///     stored as `f64` (siblings `f32`,
///     `f128`) for the double evaluation.
/// Why:
///     It is the final correction term that reaches the recorded `2^-34.1` error bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const C3 = 0.0000243904487962774090654;
/// ```
const C3: f64 = 0.0000243904487962774090654; /*  0x199342e0ee5069.0p-68 */

/// What:
///     `k_cosf(x)` returns the cosine of a reduced angle `x` in `[-pi/4, pi/4]` as an `f32`
///     (32-bit float;
///     its sibling `f64` version is `k_cos`),
///     evaluating the even polynomial in `f64` and narrowing once.
/// Why:
///     The test-only `cosf` calls it after reducing its argument;
///     no decoder path uses it,
///     and the pinned-bits test keeps its output identical to the original library.
///     A worked example:
///     `k_cosf(0.5)` computes `z = 0.25`,
///     `w = 0.0625`,
///     `r = C2 + 0.25*C3`,
///     then rounds `((1 + 0.25*C0) + 0.0625*C1) + (0.0625*0.25)*r` to `0.87758255f32`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function kCosf(x: number): number {
///   const z = x * x;
///   const w = z * z;
///   const r = C2 + z * C3;
///   return Math.fround((((1.0 + z * C0) + w * C1) + (w * z) * r));
/// }
/// ```
pub(crate) fn k_cosf(x: f64) -> f32 {
    // What:     `z` is `x * x`, `w` is `z * z` (`x^4`), and `r` is `C2 + z * C3`.
    // Why:      The same Horner grouping as the double kernel, with single-precision
    //           coefficients evaluated in `f64`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const z = x * x;
    // const w = z * z;
    // const r = C2 + z * C3;
    // ```
    let z = x * x;
    let w = z * z;
    let r = C2 + z * C3;
    // What:     The tail expression adds the `C0`, `C1` and high-order terms and narrows to
    //           `f32` once with `as f32`.
    // Why:      Rounding once at the end gives the recorded single-precision accuracy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.fround((((1.0 + z * C0) + w * C1) + (w * z) * r));
    // ```
    return (((1.0 + z * C0) + w * C1) + (w * z) * r) as f32;
}
