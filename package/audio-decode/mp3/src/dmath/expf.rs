/* origin: FreeBSD /usr/src/lib/msun/src/e_expf.c */
/*
 * Conversion to float by Ian Lance Taylor, Cygnus Support, ian@cygnus.com.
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
//!     The single-precision exponential `expf(x) = e^x`:
//!     reduce `x` to `k * ln 2 + r`,
//!     evaluate a small rational approximation,
//!     then scale by `2^k`.
//! Why:
//!     No release decoder code calls it;
//!     it exists for the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`)
//!     that hashes the complete `libm` library,
//!     using only operations that round the same on every target.
//!     A worked example in numbers:
//!     `expf(0.0)` is exactly `1.0f`,
//!     `expf(1.0)` is about `2.7182817f`,
//!     and `expf(0.5)` is about `1.6487212f`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function expf(x: number): number;
//! ```

/// Import the single-precision exponent scaler that multiplies by `2^k`.
/// What:
///     `scalbnf` is the parent module's function returning `x * 2^k` for an `f32` and a 32-bit integer `k`,
/// splitting the scaling near the single-precision limits.
///     Its sibling `scalbn` is the double-precision production version.
/// Why:
///     `expf` reduces `x` to `k ln 2 + r` and must scale the small exponential by `2^k`;
///     a direct power for large `k` would overflow the `f32` exponent range.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { scalbnf } from './mod.ts';
/// ```
use super::scalbnf;

/// What:
///     `HALF: [f32; 2]` is `[0.5, -0.5]` selected by the sign bit of `x` to round `x / ln 2` to the nearest integer.
///     Each element is `f32` (32-bit float;
///     siblings `f64`,
///     `f128`) because this is the single-precision path,
///     and the two-entry array is indexed by the sign bit.
/// Why:
///     Adding the signed half before truncating gives round-to-nearest `k`,
///     keeping the reduced argument within `0.5 ln 2`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HALF = [0.5, -0.5];
/// ```
const HALF: [f32; 2] = [0.5, -0.5];
/// What:
///     `LN2_HI: f32` is the high part of `ln(2)` with low bits cleared (about `0.69314575195`),
///     so `k * LN2_HI` is exact in `f32` for small `k`.
///     Its type `f32` (siblings `f64`,
///     `f128`) matches the single-precision reduction.
/// Why:
///     Splitting `ln 2` into high and low parts keeps the reduced argument's low bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LN2_HI = 6.9314575195e-01;
/// ```
const LN2_HI: f32 = 6.9314575195e-01; /* 0x3f317200 */
/// What:
///     `LN2_LO: f32` is the low tail `ln(2) - LN2_HI` (about `1.4286e-6`).
///     Its type `f32` (siblings `f64`,
///     `f128`) matches the single-precision reduction.
/// Why:
///     Subtracting `k * LN2_LO` as well keeps the remainder accurate in `f32`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LN2_LO = 1.4286067653e-06;
/// ```
const LN2_LO: f32 = 1.4286067653e-06; /* 0x35bfbe8e */
/// What:
///     `INV_LN2: f32` is `1 / ln(2)` (about `1.442695`),
///     converting `x` into a count of powers of two.
///     Its type `f32` (siblings `f64`,
///     `f128`) matches the single-precision path.
/// Why:
///     `trunc(INV_LN2 * x ± 0.5)` picks the nearest integer reduction step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INV_LN2 = 1.4426950216e+00;
/// ```
const INV_LN2: f32 = 1.4426950216e+00; /* 0x3fb8aa3b */
/*
 * Domain [-0.34568, 0.34568], range ~[-4.278e-9, 4.447e-9]:
 * |x*(exp(x)+1)/(exp(x)-1) - p(x)| < 2**-27.74
 */
/// What:
///     `P1: f32` is the leading coefficient of the two-term rational correction
///     (about `1/6`),
///     chosen for the `[-0.34568, 0.34568]` interval with error under `2^-27.74`.
///     Its type `f32` (siblings `f64`,
///     `f128`) matches the single-precision polynomial.
/// Why:
///     The rational form uses it as the first term of `c(r)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const P1 = 1.6666625440e-1;
/// ```
const P1: f32 = 1.6666625440e-1; /*  0xaaaa8f.0p-26 */
/// What:
///     `P2: f32` is the second and last coefficient (about `-1/360`).
///     Its type `f32` (siblings `f64`,
///     `f128`) matches the single-precision polynomial.
/// Why:
///     It keeps the rational approximation accurate across the whole reduced interval.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const P2 = -2.7667332906e-3;
/// ```
const P2: f32 = -2.7667332906e-3; /* -0xb55215.0p-32 */

/// What:
///     `expf(x)` returns `e` raised to the power `x` as an `f32`
///     (32-bit float;
///     sibling `f64`,
///     64-bit),
///     reducing `x` to `k*ln2 + r`,
///     evaluating the rational approximation,
///     and scaling by `2^k` with `scalbnf`.
/// Why:
///     No decoder path calls it;
///     the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`) hashes its output against `libm` 0.2.16.
///     A worked example:
///     `expf(1.0f)` picks `k = 1`,
///     `r = 1 - ln2 = 0.3068528f`,
///     evaluates `e^r = 1.359141f`,
///     multiplies by `2`,
///     and rounds to `2.7182817f`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expf(x: number): number {
///   if (|x| >= 88.72) return Infinity or 0;
///   const k = round(x * INV_LN2);
///   const r = (x - k*LN2_HI) - k*LN2_LO;
///   const c = r - r*r*(P1 + r*r*P2);
///   return scalbnf(1 + (r*c/(2-c) - lo + hi), k);
/// }
/// ```
pub(crate) fn expf(mut x: f32) -> f32 {
    // What:     `x1p127` is `2^127` and `x1p_126` is `2^-126` as raw single-precision
    //           bit patterns.
    // Why:      The overflow branch multiplies by `2^127` to produce infinity, and the
    //           underflow branch divides by `x` with `2^-126` to force underflow detection,
    //           matching the original library.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const x1p127 = Math.fround(2 ** 127);
    // const x1p_126 = Math.fround(2 ** -126);
    // ```
    let x1p127 = f32::from_bits(0x7f000000); // 0x1p127f === 2 ^ 127
    let x1p_126 = f32::from_bits(0x800000); // 0x1p-126f === 2 ^ -126  /*original 0x1p-149f    ??????????? */
    // What:     `hx` is the raw 32-bit pattern of `x`; `sign` its top bit (0 or 1),
    //           `hx &= 0x7fffffff` leaves the magnitude word, and `signb` is `sign != 0`
    //           as a bool.
    // Why:      The thresholds below and the `HALF[sign]` selection work on these words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let hx = float32Bits(x);
    // const sign = hx >>> 31;
    // const signb = sign !== 0;
    // hx &= 0x7fffffff;
    // ```
    let mut hx = x.to_bits();
    let sign = (hx >> 31) as i32; /* sign bit of x */
    let signb: bool = sign != 0;
    hx &= 0x7fffffff; /* high word of |x| */

    // What:     `0x42aeac50` is the `f32` bits of `87.33655`; this block handles the
    //           large-magnitude cases: NaN is returned, positive overflow multiplies by
    //           `2^127`, and negative underflow is forced with `force_eval!` then returns
    //           `0.0` below `-103.972`.
    // Why:      It keeps finite results finite and matches the original `expf` boundaries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (hx >= 0x42aeac50) {
    //   if (hx > 0x7f800000) return x;
    //   if (hx >= 0x42b17218 && !signb) return x * x1p127;
    //   if (signb) { blackBox(-x1p_126 / x); if (hx >= 0x42cff1b5) return 0; }
    // }
    // ```
    /* special cases */
    if hx >= 0x42aeac50 {
        /* if |x| >= 87.33655f or NaN */
        // What:     A bit pattern above `0x7f800000` is NaN; `x` is returned as-is.
        // Why:      NaN keeps its payload through the exponential.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (hx > 0x7f800000) return x;
        // ```
        if hx > 0x7f800000 {
            /* NaN */
            return x;
        }
        // What:     Positive values at or above `88.722839` (`0x42b17218`) multiply by
        //           `2^127`, yielding infinity.
        // Why:      `f32` cannot represent `e^x` above that bound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (hx >= 0x42b17218 && !signb) { x *= x1p127; return x; }
        // ```
        if (hx >= 0x42b17218) && (!signb) {
            /* x >= 88.722839f */
            /* overflow */
            x *= x1p127;
            return x;
        }
        // What:     For negative inputs, `force_eval!(-x1p_126 / x)` forces the underflow
        //           operation; below `-103.972084` (`0x42cff1b5`) the result rounds to `0.0`.
        // Why:      This is the `f32` underflow boundary copied from the original.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (signb) { blackBox(-x1p_126 / x); if (hx >= 0x42cff1b5) return 0; }
        // ```
        if signb {
            /* underflow */
            force_eval!(-x1p_126 / x);
            if hx >= 0x42cff1b5 {
                /* x <= -103.972084f */
                return 0.;
            }
        }
    }

    // What:     `k` is the integer power-of-two reduction; `hi` and `lo` are the two
    //           parts of the reduced argument `x - k ln 2`.
    // Why:      The polynomial below expects `|x| <= 0.5 ln 2`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let k: number, hi: number, lo: number;
    // ```
    /* argument reduction */
    let k: i32;
    let hi: f32;
    let lo: f32;
    // What:     `0x3eb17218` is the `f32` bits of `0.5 ln 2`; above it the code reduces
    //           the angle: `k = trunc(INV_LN2*x ± 0.5)` when `|x| > 1.5 ln 2`, else
    //           `1 - 2*sign`, then `hi = x - k*LN2_HI`, `lo = k*LN2_LO`, `x = hi - lo`.
    // Why:      Splitting `ln 2` keeps the low bits of the remainder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (hx > 0x3eb17218) { ... } else if (hx > 0x39000000) { k=0; hi=x; lo=0; } else { ... }
    // ```
    if hx > 0x3eb17218 {
        /* if |x| > 0.5 ln2 */
        // What:     `0x3f851592` is the `f32` bits of `1.5 ln 2`; above it the nearest `k`
        //           comes from `INV_LN2 * x ± 0.5`, else `k = 1 - 2*sign`.
        // Why:      One formula covers all larger `|x|` with round-to-nearest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (hx > 0x3f851592) k = Math.trunc(INV_LN2 * x + HALF[sign]);
        // else k = 1 - sign - sign;
        // ```
        if hx > 0x3f851592 {
            /* if |x| > 1.5 ln2 */
            k = (INV_LN2 * x + i!(HALF, sign as usize)) as i32;
        } else {
            // What:     In the band between half and one-and-a-half ln 2, `k` is `1` for
            //           positive and `-1` for negative.
            // Why:      The nearest multiple of ln 2 is ±1 there.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // k = 1 - sign - sign;
            // ```
            k = 1 - sign - sign;
        }
        // What:     `kf` widens `k` to `f32`; `hi` and `lo` split `x - k ln 2`, and `x`
        //           becomes the reduced value `hi - lo`.
        // Why:      The exact `f32` coefficients make the high subtraction exact and the
        //           low one subtracts its tail.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const kf = Math.fround(k);
        // hi = x - kf * LN2_HI;
        // lo = kf * LN2_LO;
        // x = hi - lo;
        // ```
        let kf = k as f32;
        hi = x - kf * LN2_HI; /* k*ln2hi is exact here */
        lo = kf * LN2_LO;
        x = hi - lo;
    } else if hx > 0x39000000 {
        /* |x| > 2**-14 */
        // What:     Between `2^-14` and `0.5 ln 2`, the reduction is the identity:
        //           `k = 0`, `hi = x`, `lo = 0`.
        // Why:      The input is already in the polynomial's interval.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // k = 0; hi = x; lo = 0;
        // ```
        k = 0;
        hi = x;
        lo = 0.;
    } else {
        // What:     For `|x| <= 2^-14`, `force_eval!(x1p127 + x)` raises inexact and the
        //           function returns `1.0 + x`, exact to `f32` at this scale.
        // Why:      The polynomial is unnecessary for such small angles.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // blackBox(x1p127 + x);
        // return 1.0 + x;
        // ```
        /* raise inexact */
        force_eval!(x1p127 + x);
        return 1. + x;
    }

    // What:     `xx` is the reduced argument squared, `c` the rational correction
    //           `x - xx*(P1 + xx*P2)`, and `y` the evaluated exponential
    //           `1 + (x*c/(2-c) - lo + hi)`.
    // Why:      This is the two-term rational approximation on the reduced interval.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const xx = x * x;
    // const c = x - xx * (P1 + xx * P2);
    // const y = 1 + (x * c / (2 - c) - lo + hi);
    // ```
    /* x is now in primary range */
    let xx = x * x;
    let c = x - xx * (P1 + xx * P2);
    let y = 1. + (x * c / (2. - c) - lo + hi);
    // What:     If `k == 0` return `y`; otherwise `scalbnf(y, k)` applies the `2^k` factor.
    // Why:      The reduction wrote `x = k ln 2 + r`, so `e^x = 2^k e^r`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (k === 0) return y;
    // return scalbnf(y, k);
    // ```
    if k == 0 {
        return y;
    } else {
        return scalbnf(y, k);
    }
}
