/* origin: FreeBSD /usr/src/lib/msun/src/e_exp.c */
/*
 * ====================================================
 * Copyright (C) 2004 by Sun Microsystems, Inc. All rights reserved.
 *
 * Permission to use, copy, modify, and distribute this
 * software is freely granted, provided that this notice
 * is preserved.
 * ====================================================
 */
/* exp(x)
 * Returns the exponential of x.
 *
 * Method
 *   1. Argument reduction:
 *      Reduce x to an r so that |r| <= 0.5*ln2 ~ 0.34658.
 *      Given x, find r and integer k such that
 *
 *               x = k*ln2 + r,  |r| <= 0.5*ln2.
 *
 *      Here r will be represented as r = hi-lo for better
 *      accuracy.
 *
 *   2. Approximation of exp(r) by a special rational function on
 *      the interval [0,0.34658]:
 *      Write
 *          R(r**2) = r*(exp(r)+1)/(exp(r)-1) = 2 + r*r/6 - r**4/360 + ...
 *      We use a special Remez algorithm on [0,0.34658] to generate
 *      a polynomial of degree 5 to approximate R. The maximum error
 *      of this polynomial approximation is bounded by 2**-59. In
 *      other words,
 *          R(z) ~ 2.0 + P1*z + P2*z**2 + P3*z**3 + P4*z**4 + P5*z**5
 *      (where z=r*r, and the values of P1 to P5 are listed below)
 *      and
 *          |                  5          |     -59
 *          | 2.0+P1*z+...+P5*z   -  R(z) | <= 2
 *          |                             |
 *      The computation of exp(r) thus becomes
 *                              2*r
 *              exp(r) = 1 + ----------
 *                            R(r) - r
 *                                 r*c(r)
 *                     = 1 + r + ----------- (for better accuracy)
 *                                2 - c(r)
 *      where
 *                              2       4             10
 *              c(r) = r - (P1*r  + P2*r  + ... + P5*r   ).
 *
 *   3. Scale back to obtain exp(x):
 *      From step 1, we have
 *         exp(x) = 2^k * exp(r)
 *
 * Special cases:
 *      exp(INF) is INF, exp(NaN) is NaN;
 *      exp(-INF) is 0, and
 *      for finite argument, only exp(0)=1 is exact.
 *
 * Accuracy:
 *      according to an error analysis, the error is always less than
 *      1 ulp (unit in the last place).
 *
 * Misc. info.
 *      For IEEE double
 *          if x >  709.782712893383973096 then exp(x) overflows
 *          if x < -745.133219101941108420 then exp(x) underflows
 */
//! What:
//!     The double-precision exponential `exp(x) = e^x`:
//!     reduce `x` to `k * ln 2 + r`,
//!     evaluate a degree-5 rational approximation on `r`,
//!     then scale by `2^k`.
//! Why:
//!     The decoder never calls `exp`;
//!     it exists because the upstream `libm` library included it and the pinned-bits test
//!     `dmath::tests::every_function_gives_the_pinned_bits` hashes it.
//!     It uses the same fixed IEEE 754 operations as the rest of `dmath`,
//!     so the pinned-bits test gets the same last bit on every machine.
//!     A worked example in numbers:
//!     `exp(0.0)` is exactly `1.0`,
//!     `exp(1.0)` is about `2.718281828459045`,
//!     and `exp(0.5)` is about `1.6487212707001282`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function exp(x: number): number;
//! ```

/// Import the exponent scaler that multiplies a result by `2^k` safely.
/// What:
///     `scalbn` is the parent module's function `scalbn(x, k)` returning `x * 2^k`
///     for a 64-bit float and a 32-bit integer exponent,
/// splitting the scaling near the type's limits.
/// Its sibling `scalbnf` is the 32-bit test-only version.
/// Why:
///     After `exp` reduces `x` to `r` plus integer `k`,
/// it must multiply the small exponential by `2^k`;
/// forming `2^k` directly would overflow for large `k`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { scalbn } from './mod.ts';
/// ```
use super::scalbn;

/// What:
///     `HALF: [f64; 2]` is the pair `[0.5, -0.5]` selected by the sign bit of `x`
///     so `INVLN2 * x` rounds to the nearest integer (`k`).
///     Each element is `f64` (64-bit float;
///     siblings `f32`,
///     `f128`) because the calculation is double precision,
///     and the fixed two-element array is indexed by sign.
/// Why:
///     Adding `+0.5` to a positive value or `-0.5` to a negative one before truncating gives round-to-nearest `k`,
///     keeping `|r| <= 0.5*ln2`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HALF = [0.5, -0.5];
/// ```
const HALF: [f64; 2] = [0.5, -0.5];
/// What:
///     `LN2HI: f64` is the high 33-bit part of `ln(2)` (about `0.6931471803691238`),
///     chosen so `k * LN2HI` is exact for small integer `k`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the split precision.
/// Why:
///     Reducing with `x - k*LN2HI - k*LN2LO` in two parts keeps the low bits of the
///     remainder `r` the polynomial needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LN2HI = 6.93147180369123816490e-01;
/// ```
const LN2HI: f64 = 6.93147180369123816490e-01; /* 0x3fe62e42, 0xfee00000 */
/// What:
///     `LN2LO: f64` is the low tail `ln(2) - LN2HI` (about `1.9082e-10`).
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the tail's own precision.
/// Why:
///     The reduction subtracts `k * LN2LO` too,
///     so the remainder is accurate to double precision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LN2LO = 1.90821492927058770002e-10;
/// ```
const LN2LO: f64 = 1.90821492927058770002e-10; /* 0x3dea39ef, 0x35793c76 */
/// What:
///     `INVLN2: f64` is `1 / ln(2)` (about `1.4426950408889634`),
///     turning `x` into a count of powers of two.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps full double precision.
/// Why:
///     `k = trunc(x * INVLN2 ± 0.5)` picks the nearest integer reduction step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INVLN2 = 1.44269504088896338700e+00;
/// ```
const INVLN2: f64 = 1.44269504088896338700e+00; /* 0x3ff71547, 0x652b82fe */
/// What:
///     `P1: f64` is the first coefficient of the degree-5 polynomial for `R(z) = r*(e^r+1)/(e^r-1)`,
///     about `1/6`.
///     Its type `f64` (siblings `f32`,
///     `f128`) matches the double-precision rational fit.
/// Why:
///     The rational form turns `e^r` into `1 + r + r*c(r)/(2 - c(r))`;
///     `P1` starts the correction polynomial `c(r)` whose error is bounded by `2^-59`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const P1 = 1.66666666666666019037e-01;
/// ```
const P1: f64 = 1.66666666666666019037e-01; /* 0x3FC55555, 0x5555553E */
/// What:
///     `P2: f64` is the second coefficient of that polynomial,
///     about `-1/360`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     It is the `z^2` correction inside `c(r)`,
///     where `z = r*r`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const P2 = -2.77777777770155933842e-03;
/// ```
const P2: f64 = -2.77777777770155933842e-03; /* 0xBF66C16C, 0x16BEBD93 */
/// What:
///     `P3: f64` is the third coefficient,
///     about `1/15120`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     It is the `z^3` term that keeps the rational approximation within `2^-59`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const P3 = 6.61375632143793436117e-05;
/// ```
const P3: f64 = 6.61375632143793436117e-05; /* 0x3F11566A, 0xAF25DE2C */
/// What:
///     `P4: f64` is the fourth coefficient,
///     about `-1/604800`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     It is the `z^4` correction in the Remez polynomial for `R`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const P4 = -1.65339022054652515390e-06;
/// ```
const P4: f64 = -1.65339022054652515390e-06; /* 0xBEBBBD41, 0xC5D26BF1 */
/// What:
///     `P5: f64` is the fifth and last coefficient,
///     about `1/24192000`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     It completes the degree-5 polynomial holding the error below one ulp.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const P5 = 4.13813679705723846039e-08;
/// ```
const P5: f64 = 4.13813679705723846039e-08; /* 0x3E663769, 0x72BEA4D0 */

/// What:
///     `exp(x)` returns `e` raised to the power `x` as an `f64`
///     (64-bit float;
///     sibling `f32`,
///     32-bit),
///     reducing `x` to `k*ln2 + r`,
///     evaluating the rational approximation for `e^r`,
///     and scaling by `2^k`.
/// Why:
///     No decoder path calls it;
///     the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`) hashes it to keep the arithmetic identical to libm 0.2.16.
///     A worked example:
///     `exp(1.0)` picks `k = 1`,
///     `r = 1 - ln2 = 0.3068528194400547`,
///     evaluates `e^r = 1.3591409142295226`,
///     and multiplies by `2` to give `2.718281828459045`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function exp(x: number): number {
///   if (|x| > 709.78) return Infinity or 0;
///   const k = round(x * INVLN2);
///   const r = split(x - k * LN2);
///   const c = r - r*r*(P1 + r*r*(P2 + r*r*(P3 + r*r*(P4 + r*r*P5))));
///   return scalbn(1 + (r*c/(2-c) - lo + hi), k);
/// }
/// ```
pub(crate) fn exp(mut x: f64) -> f64 {
    // What:     `x1p1023` is `2^1023` and `x1p_149` is `2^-149` (the smallest
    //           subnormal), both built from exponent bit patterns.
    // Why:      `x *= x1p1023` turns an overflow input into infinity as the original
    //           signals it, and `-x1p_149 / x` forces underflow detection for tiny
    //           negative exponents.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const x1p1023 = 2 ** 1023;
    // const x1p_149 = 2 ** -149;
    // ```
    let x1p1023 = f64::from_bits(0x7fe0000000000000); // 0x1p1023 === 2 ^ 1023
    let x1p_149 = f64::from_bits(0x36a0000000000000); // 0x1p-149 === 2 ^ -149

    // What:     `hi` and `lo` hold the two parts of the reduced argument, `c` the
    //           rational correction, `xx` the reduced argument squared, `y` the result
    //           before scaling, `k` the power-of-two exponent, `sign` the sign bit and
    //           `hx` the magnitude word of `x`.
    // Why:      The declarations mirror the C variables so each is explained where it is
    //           assigned; their order preserves the reference rounding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let hi: number, lo: number, c: number, xx: number, y: number, k: number, sign: number, hx: number;
    // ```
    let hi: f64;
    let lo: f64;
    let c: f64;
    let xx: f64;
    let y: f64;
    let k: i32;
    let sign: i32;
    let mut hx: u32;

    // What:     `hx` is the high 32 bits of `x`; `sign` is its top bit (0 or 1) and
    //           `hx &= 0x7fffffff` clears the sign so the checks below see `|x|`.
    // Why:      The special-case thresholds and `k` selection use the magnitude word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let hx = highWord(x);
    // const sign = hx >>> 31;
    // hx &= 0x7fffffff;
    // ```
    hx = (x.to_bits() >> 32) as u32;
    sign = (hx >> 31) as i32;
    hx &= 0x7fffffff; /* high word of |x| */

    // What:     `0x4086232b` is the high word of `708.39...`; inside this block are the
    //           special cases: NaN is returned, positive overflow multiplies by `2^1023`,
    //           and large negative input forces underflow evaluation then returns `0.0`
    //           beyond `-745.13`.
    // Why:      These bounds keep finite inputs finite and match the standard's overflow
    //           and underflow behavior.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (hx >= 0x4086232b) {
    //   if (isNaN(x)) return x;
    //   if (x > 709.782712893...) return x * 2**1023;
    //   if (x < -708.396418532...) { /* underflow check */ }
    // }
    // ```
    /* special cases */
    if hx >= 0x4086232b {
        /* if |x| >= 708.39... */
        // What:     `x.is_nan()` returns true for any NaN payload, which `exp` returns
        //           unchanged.
        // Why:      A NaN exponent must remain NaN with its payload.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (Number.isNaN(x)) return x;
        // ```
        if x.is_nan() {
            return x;
        }
        // What:     For `x > 709.782712893383973096`, multiplying by `2^1023` yields an
        //           infinity, the standard overflow result.
        // Why:      The finite exponential cannot be represented above this bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (x > 709.782712893383973096) { x *= x1p1023; return x; }
        // ```
        if x > 709.782712893383973096 {
            /* overflow if x!=inf */
            x *= x1p1023;
            return x;
        }
        // What:     For `x < -708.396...`, `force_eval!(-x1p_149 / x)` forces the underflow
        //           operation, then the function returns exactly `0.0` when `x < -745.133...`.
        // Why:      Below that bound the true value rounds to zero; above it the normal
        //           reduction still produces the subnormal result.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (x < -708.39641853226410622) {
        //   blackBox(Math.fround(-x1p_149 / x));
        //   if (x < -745.13321910194110842) return 0.0;
        // }
        // ```
        if x < -708.39641853226410622 {
            /* underflow if x!=-inf */
            force_eval!((-x1p_149 / x) as f32);
            if x < -745.13321910194110842 {
                return 0.;
            }
        }
    }

    // What:     `0x3fd62e42` is the high word of `0.5 * ln2`; above it the argument is
    //           reduced to `hi - lo` with integer `k` (rounded with the signed `HALF`
    //           bias when `|x| >= 1.5 ln2`, otherwise `1 - 2*sign`).
    // Why:      Reduction keeps the rational approximation's input within `0.5 ln2`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (hx > 0x3fd62e42) { ... } else if (hx > 0x3e300000) { k=0; hi=x; lo=0; } else { ... }
    // ```
    /* argument reduction */
    if hx > 0x3fd62e42 {
        /* if |x| > 0.5 ln2 */
        // What:     `0x3ff0a2b2` is the high word of `1.5 * ln2`; above it `k` is
        //           `trunc(INVLN2 * x ± 0.5)`, and in the narrow band below it
        //           `k = 1 - sign - sign`.
        // Why:      The original finds the nearest integer multiple without a rounding call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (hx >= 0x3ff0a2b2) k = Math.trunc(INVLN2 * x + HALF[sign]);
        // else k = 1 - sign - sign;
        // ```
        if hx >= 0x3ff0a2b2 {
            /* if |x| >= 1.5 ln2 */
            k = (INVLN2 * x + i!(HALF, sign as usize)) as i32;
        } else {
            // What:     In `0.5 ln2 < |x| < 1.5 ln2`, `k` is `1` for positive and `-1`
            //           for negative (`1 - 0 - 0` or `1 - 1 - 1`).
            // Why:      The nearest integer multiple is ±1 throughout this band.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // k = 1 - sign - sign;
            // ```
            k = 1 - sign - sign;
        }
        // What:     `hi` is `x - k*LN2HI` and `lo` is `k*LN2LO`; `x` becomes `hi - lo`.
        // Why:      Splitting `ln2` into two parts keeps the low bits of the remainder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // hi = x - k * LN2HI;
        // lo = k * LN2LO;
        // x = hi - lo;
        // ```
        hi = x - k as f64 * LN2HI; /* k*ln2hi is exact here */
        lo = k as f64 * LN2LO;
        x = hi - lo;
    } else if hx > 0x3e300000 {
        /* if |x| > 2**-28 */
        // What:     Between `2^-28` and `0.5 ln2`, the reduction is the identity:
        //           `k = 0`, `hi = x`, `lo = 0`.
        // Why:      `x` is already small enough for the approximation and no scaling is
        //           needed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // k = 0; hi = x; lo = 0;
        // ```
        k = 0;
        hi = x;
        lo = 0.;
    } else {
        // What:     For `|x| <= 2^-28`, `force_eval!(x1p1023 + x)` raises the inexact flag
        //           and the function returns `1.0 + x`.
        // Why:      At this size `e^x = 1 + x` to double precision and the polynomial is
        //           unnecessary.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // blackBox(x1p1023 + x);
        // return 1.0 + x;
        // ```
        /* inexact if x!=0 */
        force_eval!(x1p1023 + x);
        return 1. + x;
    }

    // What:     `xx` is `x * x` and `c` evaluates
    //           `x - xx*(P1 + xx*(P2 + xx*(P3 + xx*(P4 + xx*P5))))`,
    //           the `r*c(r)` coefficient factor.
    // Why:      The rational form needs only `c` and `x` for
    //           `e^x = 1 + (x*c/(2-c) - lo + hi)`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // xx = x * x;
    // c = x - xx * (P1 + xx * (P2 + xx * (P3 + xx * (P4 + xx * P5))));
    // ```
    /* x is now in primary range */
    xx = x * x;
    c = x - xx * (P1 + xx * (P2 + xx * (P3 + xx * (P4 + xx * P5))));
    // What:     `y` is `1 + (x*c/(2-c) - lo + hi)`: the exponential of the reduced
    //           argument with the high/low tail corrections.
    // Why:      This is the rational approximation's final step with the constant term kept.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const y = 1.0 + (x * c / (2.0 - c) - lo + hi);
    // ```
    y = 1. + (x * c / (2. - c) - lo + hi);
    // What:     If `k == 0` the tail returns `y`; otherwise `scalbn(y, k)` applies
    //           the `2^k` factor.
    // Why:      The reduction wrote `x = k ln2 + r`, so `e^x = 2^k e^r`; `scalbn` applies
    //           the power of two exactly even near subnormal results.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (k === 0) return y;
    // return scalbn(y, k);
    // ```
    if k == 0 {
        return y;
    } else {
        return scalbn(y, k);
    }
}
