/* origin: FreeBSD /usr/src/lib/msun/src/e_powf.c */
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
//!     The single-precision power `powf(x, y) = x^y`:
//!     it splits `log2(x)` and `y * log2(x)` into extra-precision parts and evaluates
//!     `2^n * e^(y' ln 2)` with fixed single-precision operations.
//! Why:
//!     No release decoder code calls it;
//!     it exists for the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`)
//!     that hashes the complete original maths library.
//!     A worked example in numbers:
//!     `powf(2.0, 4.0/3.0)` is about `2.5198421f` (level 2's requantized amplitude),
//!     and `powf(8.0, 4.0/3.0)` is `16.0f`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function powf(x: number, y: number): number;
//! ```

/// Import the three-way comparison enum used for the `y = ±inf` table.
/// What:
///     `Ordering` is Rust's enum with the three values `Less`,
/// `Equal` and `Greater`,
///     returned by `cmp`;
/// it is a standard-library type (no sibling in another crate).
/// Why:
///     `match ix.cmp(&0x3f800000)` selects the infinite-exponent result by comparing
///     `x`'s magnitude with 1.0 in the standard's table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: (a < b) ? 'Less' : (a > b) ? 'Greater' : 'Equal'
/// ```
use core::cmp::Ordering;

/// Import the single-precision absolute-value helper.
/// What:
///     `fabsf` is the parent module's function returning `|x|` for an `f32` by clearing the sign bit;
/// its sibling `fabs` is the double-precision version.
/// Why:
///     The power algorithm works on the magnitude `ax = |x|` and handles sign separately.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { fabsf } from './mod.ts';
/// ```
use super::fabsf;
/// Import the single-precision exponent scaler for the final `2^n` step.
/// What:
///     `scalbnf` returns `x * 2^n` for an `f32` and `i32` exponent safely near the limits;
///     its sibling `scalbn` is the double-precision production version.
/// Why:
///     After the polynomial computes the small exponential,
/// `powf` scales it by the integer exponent `n`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { scalbnf } from './mod.ts';
/// ```
use super::scalbnf;
/// Import the exact hardware square root for the `y = 0.5` fast path.
/// What:
///     `sqrtf` is the parent module's `f32::sqrt` wrapper,
/// correctly rounded on every IEEE 754 target;
/// its sibling `sqrt` is the double-precision version.
/// Why:
///     `powf(x, 0.5)` for positive `x` returns `sqrtf(x)` to match the reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { sqrtf } from './mod.ts';
/// ```
use super::sqrtf;

/// What:
///     `BP` is `[1.0, 1.5]`:
///     the two base offsets used to reduce `x` into `[sqrt(2)/2, sqrt(2)]`.
///     Each is `f32` (32-bit float;
///     siblings `f64`,
///     `f128`) matching this single-precision algorithm;
///     the 2-element array is indexed by the interval.
/// Why:
///     Choosing the nearer offset keeps the ratio `s = (x-bp)/(x+bp)` small so the log polynomial converges quickly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BP = [1.0, 1.5];
/// ```
const BP: [f32; 2] = [1.0, 1.5];
/// What:
///     `DP_H` is the high part of `log2(BP[k])` in the single-precision split:
///     `0.0` for 1.0 and about `0.58496` for 1.5.
///     Its type `f32` (siblings `f64`,
///     `f128`) keeps the single-precision split.
/// Why:
///     The reduction writes `log2(ax) = n + DP_H[k] + z_h + z_l`;
///     keeping the base offset's high part separate preserves its low bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DP_H = [0.0, 5.84960938e-01];
/// ```
const DP_H: [f32; 2] = [0.0, 5.84960938e-01]; /* 0x3f15c000 */
/// What:
///     `DP_L` is the low tail of `log2(BP[k])`:
///     `0.0` for 1.0 and about `1.5632e-6` for 1.5.
///     Its type `f32` (siblings `f64`,
///     `f128`) keeps the single-precision split.
/// Why:
///     Adding `DP_L[k]` to `z_l` recovers the bits of `log2(1.5)` lost in the high part.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DP_L = [0.0, 1.56322085e-06];
/// ```
const DP_L: [f32; 2] = [0.0, 1.56322085e-06]; /* 0x35d1cfdc */
/// What:
///     `TWO24` is `2^24 = 16777216.0`,
///     the scale used to lift a subnormal `x` into the normal range.
///     Its type `f32` (siblings `f64`,
///     `f128`) is the single-precision `2^24`.
/// Why:
///     Multiplying a subnormal by `2^24` exposes its exponent and the code subtracts 24 from `n`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TWO24 = 2 ** 24;
/// ```
const TWO24: f32 = 16777216.0; /* 0x4b800000 */
/// What:
///     `HUGE` is `1.0e30`,
///     an overflowing multiplier whose square gives infinity.
///     Its type `f32` (siblings `f64`,
///     `f128`) overflows to infinity when squared.
/// Why:
///     `powf` returns `HUGE * HUGE` for overflow with the right sign.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HUGE = 1.0e30;
/// ```
const HUGE: f32 = 1.0e30;
/// What:
///     `TINY` is `1.0e-30`,
///     an underflowing multiplier whose square gives zero.
///     Its type `f32` (siblings `f64`,
///     `f128`) underflows to zero when squared.
/// Why:
///     `powf` returns `TINY * TINY` for underflow with the right sign.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TINY = 1.0e-30;
/// ```
const TINY: f32 = 1.0e-30;
/// What:
///     `L1` is the first coefficient of the single-precision log polynomial,
///     about `0.6`.
///     Its type `f32` (siblings `f64`,
///     `f128`) keeps the single-precision fit.
/// Why:
///     It starts the six-term polynomial evaluated on `s = (x-bp)/(x+bp)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const L1 = 6.0000002384e-01;
/// ```
const L1: f32 = 6.0000002384e-01; /* 0x3f19999a */
/// What:
///     `L2` is the second log polynomial coefficient,
///     about `3/7`.
///     Its type `f32` (siblings `f64`,
///     `f128`) keeps the single-precision fit.
/// Why:
///     It is the `s^2` term of the polynomial.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const L2 = 4.2857143283e-01;
/// ```
const L2: f32 = 4.2857143283e-01; /* 0x3edb6db7 */
/// What:
///     `L3` is the third log polynomial coefficient,
///     about `1/3`.
///     Its type `f32` (siblings `f64`,
///     `f128`) keeps the single-precision fit.
/// Why:
///     It is the `s^3` term of the polynomial.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const L3 = 3.3333334327e-01;
/// ```
const L3: f32 = 3.3333334327e-01; /* 0x3eaaaaab */
/// What:
///     `L4` is the fourth log polynomial coefficient,
///     about `3/11`.
///     Its type `f32` (siblings `f64`,
///     `f128`) keeps the single-precision fit.
/// Why:
///     It is the `s^4` term of the polynomial.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const L4 = 2.7272811532e-01;
/// ```
const L4: f32 = 2.7272811532e-01; /* 0x3e8ba305 */
/// What:
///     `L5` is the fifth log polynomial coefficient,
///     about `3/13`.
///     Its type `f32` (siblings `f64`,
///     `f128`) keeps the single-precision fit.
/// Why:
///     It is the `s^5` term of the polynomial.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const L5 = 2.3066075146e-01;
/// ```
const L5: f32 = 2.3066075146e-01; /* 0x3e6c3255 */
/// What:
///     `L6` is the sixth and last log polynomial coefficient,
///     about `3/15`.
///     Its type `f32` (siblings `f64`,
///     `f128`) keeps the single-precision fit.
/// Why:
///     It completes the six-term polynomial to the recorded single-precision accuracy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const L6 = 2.0697501302e-01;
/// ```
const L6: f32 = 2.0697501302e-01; /* 0x3e53f142 */
/// What:
///     `P1` is the first coefficient of the single-precision rational exponential correction,
///     about `1/6`.
///     Its type `f32` (siblings `f64`,
///     `f128`) keeps the single-precision fit.
/// Why:
///     The final `2^(n+y')` step uses it in the rational form for `e^z`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const P1 = 1.6666667163e-01;
/// ```
const P1: f32 = 1.6666667163e-01; /* 0x3e2aaaab */
/// What:
///     `P2` is the second exponential correction coefficient,
///     about `-1/360`.
///     Its type `f32` (siblings `f64`,
///     `f128`) keeps the single-precision fit.
/// Why:
///     It is the `z^2` term of the rational exponential polynomial.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const P2 = -2.7777778450e-03;
/// ```
const P2: f32 = -2.7777778450e-03; /* 0xbb360b61 */
/// What:
///     `P3` is the third exponential coefficient,
///     about `1/15120`.
///     Its type `f32` (siblings `f64`,
///     `f128`) keeps the single-precision fit.
/// Why:
///     It is the `z^3` term of the rational exponential polynomial.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const P3 = 6.6137559770e-05;
/// ```
const P3: f32 = 6.6137559770e-05; /* 0x388ab355 */
/// What:
///     `P4` is the fourth exponential coefficient,
///     about `-1/604800`.
///     Its type `f32` (siblings `f64`,
///     `f128`) keeps the single-precision fit.
/// Why:
///     It is the `z^4` term of the rational exponential polynomial.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const P4 = -1.6533901999e-06;
/// ```
const P4: f32 = -1.6533901999e-06; /* 0xb5ddea0e */
/// What:
///     `P5` is the fifth and last exponential coefficient,
///     about `1/24192000`.
///     Its type `f32` (siblings `f64`,
///     `f128`) keeps the single-precision fit.
/// Why:
///     It completes the degree-5 polynomial for the final `e^z` step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const P5 = 4.1381369442e-08;
/// ```
const P5: f32 = 4.1381369442e-08; /* 0x3331bb4c */
/// What:
///     `LG2` is `ln(2)` rounded to `f32` (about `0.69314718`).
///     Its type `f32` (siblings `f64`,
///     `f128`) keeps full single precision.
/// Why:
///     The final step forms `e^(y' ln2)` by splitting `ln 2` into `LG2_H + LG2_L` and multiplying by this full value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LG2 = Math.fround(Math.LN2);
/// ```
const LG2: f32 = 6.9314718246e-01; /* 0x3f317218 */
/// What:
///     `LG2_H` is the high 16-bit part of `ln(2)` (about `0.69314575`),
///     so the product with a small `y'` stays exact before adding `LG2_L`.
///     Its type `f32` (siblings `f64`,
///     `f128`) keeps the split.
/// Why:
///     It holds the leading bits of the exponent multiplication.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LG2_H = 6.93145752e-01;
/// ```
const LG2_H: f32 = 6.93145752e-01; /* 0x3f317200 */
/// What:
///     `LG2_L` is the low tail `ln(2) - LG2_H` (about `1.4286e-6`).
///     Its type `f32` (siblings `f64`,
///     `f128`) keeps the tail's precision.
/// Why:
///     Adding `t * LG2_L` recovers the low bits lost when `LG2_H` was truncated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LG2_L = 1.42860654e-06;
/// ```
const LG2_L: f32 = 1.42860654e-06; /* 0x35bfbe8c */
/// What:
///     `OVT` is `-(128 - log2(overflow + 0.5ulp))`,
///     about `4.2996e-8`,
///     the boundary offset used in `z`'s overflow/underflow check.
///     Its type `f32` (siblings `f64`,
///     `f128`) matches the `z` arithmetic.
/// Why:
///     `p_l + OVT > z - p_h` decides the exact single-precision overflow boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OVT = 4.2995665694e-08;
/// ```
const OVT: f32 = 4.2995665694e-08; /* -(128-log2(ovfl+.5ulp)) */
/// What:
///     `CP` is `2 / (3 * ln 2)`,
///     about `0.9617967`,
///     combining the log polynomial's factor 3/2 with base 2.
///     Its type `f32` (siblings `f64`,
///     `f128`) keeps single precision.
/// Why:
///     `z_h = CP_H * p_h` and `z_l = CP_L*p_h + p_l*CP + DP_L[k]` form `log2(ax)` in two parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CP = 9.6179670095e-01;
/// ```
const CP: f32 = 9.6179670095e-01; /* 0x3f76384f =2/(3ln2) */
/// What:
///     `CP_H` is the high 12-bit part of `CP` (about `0.96191406`).
///     Its type `f32` (siblings `f64`,
///     `f128`) keeps the split.
/// Why:
///     Multiplying the clean `p_h` by `CP_H` is exact,
///     and `CP_L` carries the tail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CP_H = 9.6191406250e-01;
/// ```
const CP_H: f32 = 9.6191406250e-01; /* 0x3f764000 =12b cp */
/// What:
///     `CP_L` is the low tail `CP - CP_H` (about `-1.1737e-4`).
///     Its type `f32` (siblings `f64`,
///     `f128`) keeps the tail's precision.
/// Why:
///     It recovers the low bits of `log2(ax)` in the two-part product.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CP_L = -1.1736857402e-04;
/// ```
const CP_L: f32 = -1.1736857402e-04; /* 0xb8f623c6 =tail of cp_h */
/// What:
///     `IVLN2` is `1 / ln 2` (about `1.442695`),
///     the direct scale from natural log to base 2.
///     Its type `f32` (siblings `f64`,
///     `f128`) keeps single precision.
/// Why:
///     The huge-exponent branch multiplies its short-series `log(x)` by `IVLN2`
///     (split into `IVLN2_H` and `IVLN2_L`) to get `log2(x)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IVLN2 = 1 / Math.LN2;
/// ```
const IVLN2: f32 = 1.4426950216e+00;
/// What:
///     `IVLN2_H` is the high 12-bit part of `IVLN2` (about `1.442688`).
///     Its type `f32` (siblings `f64`,
///     `f128`) keeps the split.
/// Why:
///     `t * IVLN2_H` is exact for the small huge-branch `t = ax - 1`,
///     and `IVLN2_L` is the tail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IVLN2_H = 1.4426879883e+00;
/// ```
const IVLN2_H: f32 = 1.4426879883e+00;
/// What:
///     `IVLN2_L` is the low tail `IVLN2 - IVLN2_H` (about `7.0526e-6`).
///     Its type `f32` (siblings `f64`,
///     `f128`) keeps the tail's precision.
/// Why:
///     Adding `t * IVLN2_L` recovers the low bits of the huge-branch `log2(x)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IVLN2_L = 7.0526075433e-06;
/// ```
const IVLN2_L: f32 = 7.0526075433e-06;

/// What:
///     `powf(x, y)` returns `x` raised to the power `y` as an `f32`
///     (32-bit float;
///     siblings `f64`,
///     `f128`).
///     It handles the special values first,
///     then splits `log2(x)` and `y*log2(x)` into extra-precision parts and evaluates
///     `2^n * e^(y' ln 2)` with the single-precision rational polynomial.
/// Why:
///     No release decoder path calls it;
///     the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`) hashes its output against libm 0.2.16.
///     A worked example:
///     `powf(2.0, 4.0/3.0)` splits `log2(2) = 1`,
///     `y' = 1/3` and returns about `2.5198421f`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function powf(x: number, y: number): number {
///   handle x**0, 1**y, NaN/Inf and y = ±1, ±2, 0.5 special cases;
///   if (x < 0) determine y integer parity;
///   if (|y| > 2^27) huge-exponent branch;
///   else reduce ax into [sqrt(2)/2, sqrt(2)] and compute log2(ax) in two parts;
///   multiply by y; check overflow/underflow; compute 2^(n+y'); scale;
/// }
/// ```
pub(crate) fn powf(
    x: f32,
    y: f32,
) -> f32 {
    // What:     The local variables mirror the C declarations: `z`, `ax`, `z_h`, `z_l`,
    //           `p_h`, `p_l`, `y1`, `t1`, `t2`, `r`, `s`, `sn`, `t`, `u`, `v`, `w` are `f32`
    //           (single-precision floats, siblings `f64`, `f128`); `i`, `j`, `k`, `yisint`,
    //           `n`, `hx`, `hy`, `ix`, `iy`, `is` are `i32` bit words/counters.
    // Why:      Each variable is explained where it is assigned; the declarations keep the
    //           original evaluation order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let z, ax, z_h, z_l, p_h, p_l, y1, t1, t2, r, s, sn, t, u, v, w;
    // let i, j, k, yisint, n, hx, hy, ix, iy, is;
    // ```
    let mut z: f32;
    let mut ax: f32;
    let z_h: f32;
    let z_l: f32;
    let mut p_h: f32;
    let mut p_l: f32;
    let y1: f32;
    let mut t1: f32;
    let t2: f32;
    let mut r: f32;
    let s: f32;
    let mut sn: f32;
    let mut t: f32;
    let mut u: f32;
    let mut v: f32;
    let mut w: f32;
    let i: i32;
    let mut j: i32;
    let mut k: i32;
    let mut yisint: i32;
    let mut n: i32;
    let hx: i32;
    let hy: i32;
    let mut ix: i32;
    let iy: i32;
    let mut is: i32;

    // What:     `hx`/`hy` are the raw `f32` bit patterns of `x`/`y` as signed `i32`;
    //           `ix`/`iy` are their magnitudes with the sign bit masked off.
    // Why:      The special-case tests work on the sign, exponent and mantissa words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // hx = float32Bits(x) | 0; hy = float32Bits(y) | 0;
    // ix = hx & 0x7fffffff; iy = hy & 0x7fffffff;
    // ```
    hx = x.to_bits() as i32;
    hy = y.to_bits() as i32;

    ix = hx & 0x7fffffff;
    iy = hy & 0x7fffffff;

    // What:     `iy == 0` tests for `y == 0`; returns `1.0` even for a NaN base.
    // Why:      The standard defines `x**0 = 1` for every `x`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (iy === 0) return 1.0;
    // ```
    /* x**0 = 1, even if x is NaN */
    if iy == 0 {
        return 1.0;
    }

    // What:     `hx == 0x3f800000` tests for `x == 1.0`; returns `1.0` even for NaN `y`.
    // Why:      `1**y = 1` for every `y`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (hx === 0x3f800000) return 1.0;
    // ```
    /* 1**y = 1, even if y is NaN */
    if hx == 0x3f800000 {
        return 1.0;
    }

    // What:     `ix > 0x7f800000 || iy > 0x7f800000` detects a NaN operand (exponent all
    //           ones and nonzero mantissa); returns `x + y` (a NaN).
    // Why:      Any NaN operand must produce NaN.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isNaN(x) || isNaN(y)) return x + y;
    // ```
    /* NaN if either arg is NaN */
    if ix > 0x7f800000 || iy > 0x7f800000 {
        return x + y;
    }

    // What:     `yisint` records `y`'s integer status: 0 non-integer, 1 odd integer,
    //           2 even integer. For negative `x`, `|y| >= 2^24` (`0x4b800000`) is an even
    //           integer, and otherwise the mantissa is shifted by `k = exponent` to test
    //           integrality and parity.
    // Why:      Negative bases need to know whether the result is real and its sign.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // yisint = 0;
    // if (x < 0) {
    //   if (|y| >= 2**24) yisint = 2;
    //   else if (|y| >= 1) { k = exp(y); j = iy >>> (23 - k); if ((j << (23 - k)) === iy) yisint = 2 - (j & 1); }
    // }
    // ```
    /* determine if y is an odd int when x < 0
     * yisint = 0       ... y is not an integer
     * yisint = 1       ... y is an odd int
     * yisint = 2       ... y is an even int
     */
    yisint = 0;
    if hx < 0 {
        // What:     `|y| >= 2^24` (`0x4b800000`) means every representable float is an
        //           even integer, so `yisint = 2` directly.
        // Why:      There are no fraction bits above 2^24 in an `f32`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (iy >= 0x4b800000) yisint = 2;
        // ```
        if iy >= 0x4b800000 {
            yisint = 2; /* even integer y */
        } else if iy >= 0x3f800000 {
            // What:     `k` is the exponent of `y`; `j = iy >> (23 - k)` shifts the high word
            //           to the integer bits; shifting back tests for zero fraction and sets
            //           `yisint = 2 - (j & 1)` (odd/even).
            // Why:      This detects integer exponents between 1 and 2^24.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // k = (iy >>> 23) - 0x7f; j = iy >>> (23 - k);
            // if ((j << (23 - k)) === iy) yisint = 2 - (j & 1);
            // ```
            k = (iy >> 23) - 0x7f; /* exponent */
            j = iy >> (23 - k);
            if (j << (23 - k)) == iy {
                yisint = 2 - (j & 1);
            }
        }
    }

    // What:     `iy == 0x7f800000` is `y = ±inf`; the `match ix.cmp(&0x3f800000)` compares
    //           `|x|` with 1.0: equal gives 1, greater gives `y` or 0, less gives 0 or `-y`.
    // Why:      The standard's infinite-exponent table has exact limits for these cases.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (y === ±Infinity) return |x| === 1 ? 1 : |x| > 1 ? (hy >= 0 ? y : 0) : (hy >= 0 ? 0 : -y);
    // ```
    /* special value of y */
    if iy == 0x7f800000 {
        /* y is +-inf */
        match ix.cmp(&0x3f800000) {
            /* (-1)**+-inf is 1 */
            Ordering::Equal => return 1.0,
            /* (|x|>1)**+-inf = inf,0 */
            Ordering::Greater => return if hy >= 0 { y } else { 0.0 },
            /* (|x|<1)**+-inf = 0,inf */
            Ordering::Less => return if hy >= 0 { 0.0 } else { -y },
        }
    }
    // What:     `iy == 0x3f800000` is `y = ±1`; returns `x` for +1 and `1/x` for -1.
    // Why:      Exact identity, no polynomial needed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (iy === 0x3f800000) return hy >= 0 ? x : 1.0 / x;
    // ```
    if iy == 0x3f800000 {
        /* y is +-1 */
        return if hy >= 0 { x } else { 1.0 / x };
    }

    // What:     `hy == 0x40000000` is `y = 2`; returns `x * x`.
    // Why:      One correctly rounded multiply.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (hy === 0x40000000) return x * x;
    // ```
    if hy == 0x40000000 {
        /* y is 2 */
        return x * x;
    }

    // What:     `hy == 0x3f000000` is `y = 0.5`; for non-negative `x` returns `sqrtf(x)`.
    // Why:      The hardware square root is correctly rounded and matches the path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (hy === 0x3f000000 && hx >= 0) return sqrtf(x);
    // ```
    if hy == 0x3f000000
       /* y is  0.5 */
       && hx >= 0
    {
        /* x >= +0 */
        return sqrtf(x);
    }

    // What:     `ax = fabsf(x)` is the magnitude of `x`.
    // Why:      The logarithm/reduction works on magnitude; the sign is handled by `hx`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ax = Math.abs(x);
    // ```
    ax = fabsf(x);
    // What:     For `lx`-equivalent zero-fraction bases `x = ±0, ±inf, ±1`
    //           (`ix == 0x7f800000`, `0`, or `0x3f800000`), compute `z = |x|` (inverted for
    //           negative `y`), then for negative `x` return NaN for non-integer `y` or `-z` for
    //           an odd integer.
    // Why:      These bases have exact rules that bypass the logarithm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ix === 0x7f800000 || ix === 0 || ix === 0x3f800000) {
    //   z = ax; if (hy < 0) z = 1/z;
    //   if (hx < 0) { if (y non-int) z = NaN; else if (odd) z = -z; }
    //   return z;
    // }
    // ```
    /* special value of x */
    if ix == 0x7f800000 || ix == 0 || ix == 0x3f800000 {
        /* x is +-0,+-inf,+-1 */
        z = ax;
        if hy < 0 {
            /* z = (1/|x|) */
            z = 1.0 / z;
        }

        if hx < 0 {
            if ((ix - 0x3f800000) | yisint) == 0 {
                z = (z - z) / (z - z); /* (-1)**non-int is NaN */
            } else if yisint == 1 {
                z = -z; /* (x<0)**odd = -(|x|**odd) */
            }
        }
        return z;
    }

    // What:     `sn` starts at `+1` and becomes `-1` for a negative base with odd integer
    //           exponent; a negative base with non-integer exponent returns NaN.
    // Why:      Carries the result sign separately from the magnitude logarithm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // sn = 1.0;
    // if (hx < 0) { if (yisint === 0) return NaN; if (yisint === 1) sn = -1.0; }
    // ```
    sn = 1.0; /* sign of result */
    if hx < 0 {
        if yisint == 0 {
            /* (x<0)**(non-int) is NaN */
            return (x - x) / (x - x);
        }

        if yisint == 1 {
            /* (x<0)**(odd int) */
            sn = -1.0;
        }
    }

    // What:     `iy > 0x4d000000` means `|y| > 2^27`; for `x` outside the tiny window
    //           `[1 - 2^-20, 1 + 2^-20]` this is immediate overflow or underflow in the
    //           direction set by `hy`. Inside the window, `t = ax - 1` has 20 trailing zeros
    //           and a short series computes `log2(ax)` in two parts.
    // Why:      For huge exponents the normal logarithm reduction loses bits;
    //           the small `t` branch keeps enough precision.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (|y| > 2**27) {
    //   if (|x - 1| > 2**-20) return overflow/underflow;
    //   const t = ax - 1; ... t1, t2 = log2(ax) in two parts;
    // }
    // ```
    /* |y| is HUGE */
    if iy > 0x4d000000 {
        /* if |y| > 2**27 */
        // What:     `ix < 0x3f7ffff8` is `x < 1 - 2^-20`; returns signed infinity or zero by
        //           `hy`'s sign.
        // Why:      Huge negative exponents of bases below 1 overflow or underflow.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (ix < 0x3f7ffff8) return hy < 0 ? sn*Infinity : sn*0;
        // ```
        /* over/underflow if x is not close to one */
        if ix < 0x3f7ffff8 {
            return if hy < 0 {
                sn * HUGE * HUGE
            } else {
                sn * TINY * TINY
            };
        }

        // What:     `ix > 0x3f800007` is `x > 1 + 2^-20`; returns signed infinity or zero
        //           in the opposite direction.
        // Why:      Huge positive exponents of bases above 1 overflow, negative ones underflow.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (ix > 0x3f800007) return hy > 0 ? sn*Infinity : sn*0;
        // ```
        if ix > 0x3f800007 {
            return if hy > 0 {
                sn * HUGE * HUGE
            } else {
                sn * TINY * TINY
            };
        }

        // What:     `t = ax - 1` has 20 trailing zeros; `w` is the short cubic/quartic tail,
        //           `u` and `v` split `t * IVLN2` into high and low, and `t1`/`t2` store the
        //           two-part `log2(ax)`.
        // Why:      The trailing zeros make the short series exact enough for the huge branch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // t = ax - 1; w = (t*t)*(0.5 - t*(0.333333333333 - t*0.25));
        // u = IVLN2_H * t; v = t * IVLN2_L - w * IVLN2;
        // t1 = round12(u + v); t2 = v - (t1 - u);
        // ```
        /* now |1-x| is TINY <= 2**-20, suffice to compute
        log(x) by x-x^2/2+x^3/3-x^4/4 */
        t = ax - 1.; /* t has 20 trailing zeros */
        w = (t * t) * (0.5 - t * (0.333333333333 - t * 0.25));
        u = IVLN2_H * t; /* IVLN2_H has 16 sig. bits */
        v = t * IVLN2_L - w * IVLN2;
        t1 = u + v;
        is = t1.to_bits() as i32;
        t1 = f32::from_bits(is as u32 & 0xfffff000);
        t2 = v - (t1 - u);
    } else {
        // What:     The normal branch declares `s2`, `s_h`, `s_l`, `t_h`, `t_l` as `f32`
        //           (siblings `f64`, `f128`) intermediates for the two-part `log2(ax)`;
        //           `n` counts the power-of-two exponent of `ax`.
        // Why:      The reduction computes `log2(ax)` in extra precision before multiplying by
        //           `y`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let s2, s_h, s_l, t_h, t_l; let n = 0;
        // ```
        let mut s2: f32;
        let mut s_h: f32;
        let s_l: f32;
        let mut t_h: f32;
        let mut t_l: f32;

        n = 0;
        // What:     For a subnormal `ax` (`ix < 0x00800000`), multiply by `TWO24` (`2^24`),
        //           subtract 24 from `n`, and reload `ix` from the scaled value.
        // Why:      Normalizing the subnormal exposes its exponent for the reduction.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (ix < 0x00800000) { ax *= TWO24; n -= 24; ix = float32Bits(ax); }
        // ```
        /* take care subnormal number */
        if ix < 0x00800000 {
            ax *= TWO24;
            n -= 24;
            ix = ax.to_bits() as i32;
        }
        // What:     `n += (ix >> 23) - 0x7f` extracts the exponent; `j` is the fraction bits;
        //           `ix = j | 0x3f800000` normalizes `ax` into `[1, 2)`.
        // Why:      The reduction stores the exponent separately and works near 1.0/1.5.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // n += (ix >>> 23) - 0x7f; j = ix & 0x007fffff; ix = j | 0x3f800000;
        // ```
        n += ((ix) >> 23) - 0x7f;
        j = ix & 0x007fffff;
        // What:     `k` chooses the base offset: `j <= 0x1cc471` picks 1.0, `j < 0x5db3d7`
        //           picks 1.5, and the top range re-centers at 1.0 with `n += 1` and
        //           `ix -= 0x00800000`.
        // Why:      The nearer of 1.0 and 1.5 keeps `|(x-bp)/(x+bp)| <= 0.1716`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (j <= 0x1cc471) k = 0;
        // else if (j < 0x5db3d7) k = 1;
        // else { k = 0; n += 1; ix -= 0x00800000; }
        // ```
        /* determine interval */
        ix = j | 0x3f800000; /* normalize ix */
        if j <= 0x1cc471 {
            /* |x|<sqrt(3/2) */
            k = 0;
        } else if j < 0x5db3d7 {
            /* |x|<sqrt(3)   */
            k = 1;
        } else {
            /* |x|>=sqrt(3) */
            k = 0;
            n += 1;
            ix -= 0x00800000;
        }
        // What:     `ax = f32::from_bits(ix as u32)` writes the normalized bits back as `ax`.
        // Why:      This is the value the polynomial approximation starts from.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ax = fromBits32(ix);
        // ```
        ax = f32::from_bits(ix as u32);

        // What:     `u = ax - bp[k]`, `v = 1/(ax + bp[k])`, `s = u*v` computes
        //           `s = (x - bp)/(x + bp)`; `s_h` is `s` rounded to a 12-bit-clean mantissa.
        // Why:      `log(x/bp) = 2 atanh(s) ≈ 2s + ...`; the split keeps extra precision.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // u = ax - BP[k]; v = 1/(ax + BP[k]); s = u*v; s_h = round12(s);
        // ```
        /* compute s = s_h+s_l = (x-1)/(x+1) or (x-1.5)/(x+1.5) */
        u = ax - i!(BP, k as usize); /* bp[0]=1.0, bp[1]=1.5 */
        v = 1.0 / (ax + i!(BP, k as usize));
        s = u * v;
        s_h = s;
        is = s_h.to_bits() as i32;
        s_h = f32::from_bits(is as u32 & 0xfffff000);
        // What:     `t_h` builds the high part of `ax + bp[k]` from `ix` and `k`;
        //           `t_l` is its tail and `s_l` the low part of `s`.
        // Why:      This keeps `s = (ax-bp)/(ax+bp)` in two parts (`s_h + s_l`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // t_h = fromBits32((((ix >>> 1) & 0xfffff000) | 0x20000000) + 0x00400000 + (k << 21));
        // t_l = ax - (t_h - BP[k]); s_l = v * ((u - s_h*t_h) - s_h*t_l);
        // ```
        /* t_h=ax+bp[k] High */
        is = (((ix as u32 >> 1) & 0xfffff000) | 0x20000000) as i32;
        t_h = f32::from_bits(is as u32 + 0x00400000 + ((k as u32) << 21));
        t_l = ax - (t_h - i!(BP, k as usize));
        s_l = v * ((u - s_h * t_h) - s_h * t_l);
        // What:     `s2 = s*s`, `r` evaluates the six-term polynomial plus the low-order
        //           `s_l*(s_h+s)`, `s2 = s_h*s_h`, `t_h` is `round12(3 + s2 + r)` and
        //           `t_l = r - ((t_h - 3) - s2)`.
        // Why:      This computes `log(ax)` in a high part and a tail.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // s2 = s*s; r = s2*s2*(L1 + s2*(L2 + ...)) + s_l*(s_h+s);
        // s2 = s_h*s_h; t_h = round12(3 + s2 + r); t_l = r - ((t_h - 3) - s2);
        // ```
        /* compute log(ax) */
        s2 = s * s;
        r = s2 * s2 * (L1 + s2 * (L2 + s2 * (L3 + s2 * (L4 + s2 * (L5 + s2 * L6)))));
        r += s_l * (s_h + s);
        s2 = s_h * s_h;
        t_h = 3.0 + s2 + r;
        is = t_h.to_bits() as i32;
        t_h = f32::from_bits(is as u32 & 0xfffff000);
        t_l = r - ((t_h - 3.0) - s2);
        // What:     `u = s_h*t_h` and `v = s_l*t_h + t_l*s` multiply the two-part `s` by the
        //           two-part rounded value.
        // Why:      This forms `log(ax)` in two parts before scaling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // u = s_h * t_h; v = s_l * t_h + t_l * s;
        // ```
        /* u+v = s*(1+...) */
        u = s_h * t_h;
        v = s_l * t_h + t_l * s;
        // What:     `p_h = round12(u + v)` and `p_l = v - (p_h - u)` split the scaled log.
        // Why:      The polynomial result needs two parts before multiplying by `2/(3 ln2)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // p_h = round12(u + v); p_l = v - (p_h - u);
        // ```
        /* 2/(3log2)*(s+...) */
        p_h = u + v;
        is = p_h.to_bits() as i32;
        p_h = f32::from_bits(is as u32 & 0xfffff000);
        p_l = v - (p_h - u);
        z_h = CP_H * p_h; /* cp_h+cp_l = 2/(3*log2) */
        z_l = CP_L * p_h + p_l * CP + i!(DP_L, k as usize);
        // What:     `t = n as f32`; `t1 = round12((z_h + z_l) + DP_H[k] + t)` and
        //           `t2 = z_l - (((t1 - t) - DP_H[k]) - z_h)` complete the two-part
        //           `log2(ax) = n + DP_H[k] + z_h + z_l`.
        // Why:      The ordered subtraction keeps exponent and table-offset bits separate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // t = n; t1 = round12((z_h + z_l) + DP_H[k] + t);
        // t2 = z_l - (((t1 - t) - DP_H[k]) - z_h);
        // ```
        /* log2(ax) = (s+..)*2/(3*log2) = n + dp_h + z_h + z_l */
        t = n as f32;
        t1 = ((z_h + z_l) + i!(DP_H, k as usize)) + t;
        is = t1.to_bits() as i32;
        t1 = f32::from_bits(is as u32 & 0xfffff000);
        t2 = z_l - (((t1 - t) - i!(DP_H, k as usize)) - z_h);
    };

    // What:     `y1` is `y` rounded to a 12-bit-clean mantissa; `p_l = (y - y1)*t1 + y*t2`,
    //           `p_h = y1*t1`, and `z = p_l + p_h` multiply `y` by the two-part `log2(x)`.
    // Why:      `y * log2(x)` must keep the low bits of both factors.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // y1 = round12(y); p_l = (y - y1) * t1 + y * t2; p_h = y1 * t1; z = p_l + p_h;
    // ```
    /* split up y into y1+y2 and compute (y1+y2)*(t1+t2) */
    is = y.to_bits() as i32;
    y1 = f32::from_bits(is as u32 & 0xfffff000);
    p_l = (y - y1) * t1 + y * t2;
    p_h = y1 * t1;
    z = p_l + p_h;
    j = z.to_bits() as i32;
    // What:     `0x43000000` is `128.0f`: `z > 128` overflows, `z == 128` with tail
    //           `p_l + OVT > z - p_h` also overflows. `0x43160000` magnitude is `150.0f`:
    //           `z < -150` underflows, and `z == -150` with `p_l <= z - p_h` also underflows.
    // Why:      `2^z` over/underflows at these single-precision exponent limits; the tail
    //           checks settle the boundary cases.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (j > 0x43000000) return sn*Infinity;
    // else if (j === 0x43000000) { if (p_l + OVT > z - p_h) return sn*Infinity; }
    // else if ((j & 0x7fffffff) > 0x43160000) return sn*0;
    // else if (j === 0xc3160000 && p_l <= z - p_h) return sn*0;
    // ```
    if j > 0x43000000 {
        /* if z > 128 */
        return sn * HUGE * HUGE; /* overflow */
    } else if j == 0x43000000 {
        /* if z == 128 */
        if p_l + OVT > z - p_h {
            return sn * HUGE * HUGE; /* overflow */
        }
    } else if (j & 0x7fffffff) > 0x43160000 {
        /* z < -150 */
        // `j` is negative, so `j & 0x7fffffff` is its magnitude bits, compared against 150.
        return sn * TINY * TINY; /* underflow */
    } else if j as u32 == 0xc3160000
              /* z == -150 */
              && p_l <= z - p_h
    {
        return sn * TINY * TINY; /* underflow */
    }

    // What:     `i = |j|`, `k` the binary exponent of `|z|`; when `|z| > 0.5`
    //           (`i > 0x3f000000`) the next block rounds `z` to an integer `n` and subtracts
    //           its high part `t` from `p_h`.
    // Why:      The rational exponential needs a small fractional exponent and the integer
    //           power of two goes into `n`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // i = j & 0x7fffffff; k = (i >>> 23) - 0x7f; n = 0;
    // if (i > 0x3f000000) { /* round z to n */ }
    // ```
    /*
     * compute 2**(p_h+p_l)
     */
    i = j & 0x7fffffff;
    k = (i >> 23) - 0x7f;
    n = 0;
    // What:     `0x3f000000` is `0.5f`; above it the code rounds `z` to an integer `n`
    //           and keeps the fractional part in `p_h`/`p_l`.
    // Why:      The polynomial below needs `|fraction| <= 0.5`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (i > 0x3f000000) { n = j + (0x00800000 >>> (k + 1)); ... }
    // ```
    if i > 0x3f000000 {
        /* if |z| > 0.5, set n = [z+0.5] */
        n = j + (0x00800000 >> (k + 1));
        k = ((n & 0x7fffffff) >> 23) - 0x7f; /* new k for n */
        t = f32::from_bits(n as u32 & !(0x007fffff >> k));
        n = ((n & 0x007fffff) | 0x00800000) >> (23 - k);
        if j < 0 {
            n = -n;
        }
        p_h -= t;
    }
    // What:     `t` is `p_l + p_h` rounded to a 16-bit-clean mantissa (`& 0xffff8000`);
    //           `u = t*LG2_H`, `v = (p_l - (t - p_h))*LG2 + t*LG2_L`, `z = u + v`,
    //           `w = v - (z - u)` split the reduced exponent's product with `ln 2`.
    // Why:      The rational exponential uses the high part `z` and tail `w`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // t = p_l + p_h; t = round16(t); u = t * LG2_H;
    // v = (p_l - (t - p_h)) * LG2 + t * LG2_L; z = u + v; w = v - (z - u);
    // ```
    t = p_l + p_h;
    is = t.to_bits() as i32;
    t = f32::from_bits(is as u32 & 0xffff8000);
    u = t * LG2_H;
    v = (p_l - (t - p_h)) * LG2 + t * LG2_L;
    z = u + v;
    w = v - (z - u);
    // What:     `t = z*z`; `t1` evaluates the degree-5 rational polynomial
    //           `z - t*(P1 + t*(P2 + t*(P3 + t*(P4 + t*P5))))`;
    //           `r = (z*t1)/(t1 - 2) - (w + z*w)`; `z = 1 - (r - z)` evaluates
    //           `e^(fraction * ln2)`.
    // Why:      This is the same rational form as `exp` in single precision.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // t = z*z; t1 = z - t*(P1 + t*(P2 + t*(P3 + t*(P4 + t*P5))));
    // r = (z*t1)/(t1 - 2.0) - (w + z*w); z = 1.0 - (r - z);
    // ```
    t = z * z;
    t1 = z - t * (P1 + t * (P2 + t * (P3 + t * (P4 + t * P5))));
    r = (z * t1) / (t1 - 2.0) - (w + z * w);
    z = 1.0 - (r - z);
    // What:     `j` is the raw bits of `z`; `j += n << 23` adds `n` to its exponent field.
    //           If the resulting exponent `j >> 23` is `<= 0`, the result is subnormal and
    //           `scalbnf(z, n)` rescales; otherwise `z` is rebuilt from the modified bits.
    // Why:      Adding `n` to the exponent field multiplies by `2^n` exactly for normal
    //           results; `scalbnf` handles the subnormal case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // j = float32Bits(z); j += n << 23;
    // if ((j >>> 23) <= 0) z = scalbnf(z, n); else z = fromBits32(j);
    // ```
    j = z.to_bits() as i32;
    j += n << 23;
    if (j >> 23) <= 0 {
        /* subnormal output */
        z = scalbnf(z, n);
    } else {
        z = f32::from_bits(j as u32);
    }
    // What:     The tail expression returns `sn * z`: the magnitude times the sign from
    //           the negative-base parity rule.
    // Why:      This is the final single-precision `x^y` value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return sn * z;
    // ```
    return sn * z;
}
