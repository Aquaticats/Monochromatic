/* origin: FreeBSD /usr/src/lib/msun/src/s_atanf.c */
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
//!     The single-precision arctangent `atanf(x)`:
//!     reduce `|x|` into a small interval around zero with one of four subtractions,
//!     evaluate a degree-9 odd polynomial and add back the matching constant
//!     (split into a high part and a low correction).
//! Why:
//!     No release decoder code calls it;
//!     it exists for the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`)
//!     that hashes the complete `libm` library.
//!     A worked example in numbers:
//!     `atanf(1.0)` is `pi/4`,
//!     about `0.7853982f`,
//!     `atanf(0.5)` is about `0.4636476f`,
//!     and `atanf(1e9)` is just below `pi/2`,
//!     about `1.5707963f`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function atanf(x: number): number;
//! ```

/// Import the single-precision absolute value used in the reduction.
/// What:
///     `fabsf` is the parent module's function clearing the sign bit of an `f32`;
///     its sibling `fabs` is the double-precision version.
/// Why:
///     The arctangent is odd (`atan(-x) = -atan(x)`),
/// so the function works on `|x|`
///     and applies the sign at the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { fabsf } from './mod.ts';
/// ```
use super::fabsf;

/// What:
///     `ATAN_HI: [f32; 4]` is the high part of the four arctangent constants `atan(0.5)`,
///     `atan(1.0)`,
///     `atan(1.5)` and `atan(inf) = pi/2`,
///     stored as `f32` (32-bit floats;
///     siblings `f64`,
///     `f128` hold more precision but the result is `f32`).
///     The four-entry table is indexed by the reduction region number 0..3.
/// Why:
///     After reducing `x` into `[-7/16, 7/16]`,
///     the result is `atan(reduced) + ATAN_HI[id]`
///     plus the low correction;
///     splitting each constant into high and low parts keeps the final sum correctly rounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ATAN_HI = [4.6364760399e-01, 7.8539812565e-01, 9.8279368877e-01, 1.5707962513e+00];
/// ```
const ATAN_HI: [f32; 4] = [
    4.6364760399e-01, /* atan(0.5)hi 0x3eed6338 */
    7.8539812565e-01, /* atan(1.0)hi 0x3f490fda */
    9.8279368877e-01, /* atan(1.5)hi 0x3f7b985e */
    1.5707962513e+00, /* atan(inf)hi 0x3fc90fda */
];

/// What:
///     `ATAN_LO: [f32; 4]` is the low correction part of the same four arctangent constants,
///     stored as `f32` (siblings `f64`,
///     `f128`) and indexed by region 0..3.
/// Why:
///     Adding `ATAN_HI[id] + (x - x*(s1+s2) - ATAN_LO[id]...)` recovers the bits lost when
///     the constant was rounded to `f32`;
///     together the pair approximates the constant to double precision before the final narrowing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ATAN_LO = [5.0121582440e-09, 3.7748947079e-08, 3.4473217170e-08, 7.5497894159e-08];
/// ```
const ATAN_LO: [f32; 4] = [
    5.0121582440e-09, /* atan(0.5)lo 0x31ac3769 */
    3.7748947079e-08, /* atan(1.0)lo 0x33222168 */
    3.4473217170e-08, /* atan(1.5)lo 0x33140fb4 */
    7.5497894159e-08, /* atan(inf)lo 0x33a22168 */
];

/// What:
///     `A_T: [f32; 5]` is the table of five polynomial coefficients for `atan(t)` on
///     the reduced interval `|t| <= 7/16`:
///     the odd series `t - t^3*(A_T[0] + z*A_T[1] + ... )` shortened to degree 9.
///     Each is `f32` (32-bit float;
///     siblings `f64`,
///     `f128`) and the fixed 5-entry array matches the five terms split into even and odd groups.
/// Why:
///     The Remez fit gives the smallest maximum error for a single-precision arctangent;
///     the coefficients are evaluated with `z = x*x` and `w = z*z`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const A_T = [3.3333328366e-01, -1.9999158382e-01, 1.4253635705e-01, -1.0648017377e-01, 6.1687607318e-02];
/// ```
const A_T: [f32; 5] = [
    3.3333328366e-01,
    -1.9999158382e-01,
    1.4253635705e-01,
    -1.0648017377e-01,
    6.1687607318e-02,
];

/// What:
///     `atanf(x)` returns the arctangent of `x` in radians as an `f32`
///     (32-bit float;
///     siblings `f64`,
///     `f128`),
///     in the range `[-pi/2, pi/2]`.
///     It takes `|x|`,
///     reduces it to one of four regions,
///     evaluates the degree-9 polynomial and adds the region's constant with sign restored.
/// Why:
///     No decoder path calls it;
///     the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`) hashes its output against libm 0.2.16.
///     A worked example:
///     `atanf(0.5)` takes the first region (`|x| < 0.4375` after no reduction) and evaluates `0.5 - 0.5*(s1 + s2)`,
///     about `0.4636476f`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function atanf(x: number): number {
///   if (NaN) return x;
///   if (|x| >= 2**26) return sign * (pi/2 + 2**-120);
///   if (|x| < 0.4375) return x - x*(s1 + s2);
///   reduce |x| to one of four regions and add ATAN_HI[id] + low correction;
/// }
/// ```
pub(crate) fn atanf(mut x: f32) -> f32 {
    // What:     `x1p_120` is the `f32` value `2^-120` as raw bits, a tiny positive
    //           constant added to `pi/2` in the large-argument branch to mark the result
    //           inexact.
    // Why:      For `|x| >= 2^26`, `atan(x) = pi/2` to single precision; adding a tiny
    //           constant matches the reference's rounding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const x1p_120 = Math.fround(2 ** -120);
    // ```
    let x1p_120 = f32::from_bits(0x03800000); // 0x1p-120 === 2 ^ (-120)

    // What:     `z` will hold the squared reduced value; `ix` is the raw 32-bit pattern
    //           of `x` (sign included at first) and `sign` its top bit as a bool.
    // Why:      The reduction branches use the magnitude bits and restore the sign at the
    //           end; `z` is declared up front to mirror the C code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let z: number;
    // let ix = float32Bits(x);
    // const sign = (ix >>> 31) !== 0;
    // ```
    let z: f32;

    let mut ix = x.to_bits();
    let sign = (ix >> 31) != 0;
    // What:     Clearing the sign bit leaves the magnitude word used for every threshold
    //           test below.
    // Why:      `atanf` is odd, so all comparisons are on `|x|`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ix &= 0x7fffffff;
    // ```
    ix &= 0x7fffffff;

    // What:     `0x4c800000` is the `f32` bits of `2^26`; for `|x| >= 2^26` the function
    //           returns `pi/2` (plus the tiny `x1p_120`) with the sign of `x`, unless `x`
    //           is NaN (returned as-is).
    // Why:      `atan(x)` has saturated to `pi/2` at single precision well before `2^26`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ix >= 0x4c800000) {
    //   if (Number.isNaN(x)) return x;
    //   const z = ATAN_HI[3] + x1p_120;
    //   return sign ? -z : z;
    // }
    // ```
    if ix >= 0x4c800000 {
        /* if |x| >= 2**26 */
        // What:     `x.is_nan()` returns true for any NaN payload and `atanf` returns it.
        // Why:      NaN stays NaN.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (Number.isNaN(x)) return x;
        // ```
        if x.is_nan() {
            return x;
        }
        // What:     `z` is `ATAN_HI[3] + x1p_120` (the `f32` closest to pi/2 plus the tiny
        //           inexact marker).
        // Why:      The large-angle result is `±pi/2` with the reference's last-bit choice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // z = ATAN_HI[3] + x1p_120;
        // ```
        z = i!(ATAN_HI, 3) + x1p_120;
        // What:     The tail `if` returns `-z` for a negative `x` and `z` for positive.
        // Why:      Restores the odd symmetry of arctangent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return sign ? -z : z;
        // ```
        return if sign { -z } else { z };
    }
    // What:     `id` is the region number: `-1` for small `|x| < 0.4375` (no reduction),
    //           or 0..3 after reducing into `[-7/16, 7/16]` around 1.0, 1.5 or infinity.
    //           The branches assign `id` and rewrite `x` as the reduced value in one
    //           expression (`let id = if ... { ... } else { ... };`).
    // Why:      The polynomial only converges quickly on the small interval; each region
    //           uses an identity to bring `x` there and remembers the constant to add back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let id: number;
    // if (|x| < 0.4375) { if (|x| < 2**-12) return x; id = -1; }
    // else { x = |x|; if (|x| < 1.1875) { ... id = 0 or 1; } else if (|x| < 2.4375) { ... id = 2; } else { x = -1/x; id = 3; } }
    // ```
    let id = if ix < 0x3ee00000 {
        /* |x| < 0.4375 */
        // What:     `0x39800000` is the `f32` bits of `2^-12`; below it `atan(x) = x` to
        //           single precision. A subnormal `x` (`ix < 0x00800000`) forces `x * x`
        //           through `force_eval!` to raise underflow, then `x` is returned.
        // Why:      Tiny angles need no polynomial and keep their exact sign.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (|x| < 2**-12) { if (|x| < 2**-126) blackBox(x * x); return x; }
        // ```
        if ix < 0x39800000 {
            /* |x| < 2**-12 */
            // What:     A subnormal `ix < 0x00800000` forces `x * x` to raise underflow.
            // Why:      Matches the reference's floating-point flag behavior.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (ix < 0x00800000) blackBox(x * x);
            // ```
            if ix < 0x00800000 {
                /* raise underflow for subnormal x */
                force_eval!(x * x);
            }
            // What:     Returns `x` unchanged (sign bit still on `x`; note `ix` was masked
            //           but `x` was not).
            // Why:      At this scale `atan(x) = x` exactly in `f32`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return x;
            // ```
            return x;
        }
        // What:     `-1` marks the no-reduction case, so the polynomial branch below returns
        //           `x - x*(s1+s2)` without adding a constant.
        // Why:      The reduced value is `x` itself and the constant is zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // -1
        // ```
        -1
    } else {
        // What:     `x = fabsf(x)` makes the reduction work on `|x|` (the sign is applied at
        //           the end from `sign`).
        // Why:      The identity tables below assume positive input.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // x = Math.abs(x);
        // ```
        x = fabsf(x);
        // What:     `0x3f980000` is the `f32` bits of `1.1875`; below it, two sub-regions
        //           reduce around 0.5 and 1.0: `|x| < 11/16` uses `(2x-1)/(2+x)` with
        //           `id = 0`, otherwise `(x-1)/(x+1)` with `id = 1`.
        // Why:      Each identity maps a range into `[-7/16, 7/16]` where the polynomial is
        //           accurate, with the matching arctangent constant in `ATAN_HI[id]`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (|x| < 1.1875) {
        //   if (|x| < 0.6875) { x = (2*x - 1)/(2 + x); id = 0; }
        //   else { x = (x - 1)/(x + 1); id = 1; }
        // }
        // ```
        if ix < 0x3f980000 {
            /* |x| < 1.1875 */
            // What:     `0x3f300000` is the `f32` bits of `11/16 = 0.6875`; below it
            //           `x = (2*x - 1)/(2 + x)` reduces the `[7/16, 11/16)` range around
            //           `atan(0.5)` and returns region `0`.
            // Why:      The two-angle identity for tangent brings this range into the
            //           polynomial's interval.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (|x| < 0.6875) { x = (2*x - 1)/(2 + x); 0 }
            // ```
            if ix < 0x3f300000 {
                /*  7/16 <= |x| < 11/16 */
                // What:     Replaces `x` with `(2*x - 1)/(2 + x)` for the `atan(0.5)` identity.
                // Why:      Maps the range around 0.5 into `[-7/16, 7/16]`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // x = (2 * x - 1) / (2 + x);
                // ```
                x = (2. * x - 1.) / (2. + x);
                // What:     Region number `0` for `atan(0.5)`.
                // Why:      The polynomial result gets `ATAN_HI[0]` added back.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // 0
                // ```
                0
            } else {
                // What:     Replaces `x` with `(x - 1)/(x + 1)` for the `atan(1.0)` identity
                //           and returns region `1`.
                // Why:      Maps the `[11/16, 19/16)` range into the polynomial interval.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // x = (x - 1) / (x + 1); 1
                // ```
                /* 11/16 <= |x| < 19/16 */
                x = (x - 1.) / (x + 1.);
                1
            }
        } else if ix < 0x401c0000 {
            // What:     `0x401c0000` is the `f32` bits of `2.4375`; below it the identity
            //           `(x - 1.5)/(1 + 1.5*x)` around `atan(1.5)` reduces the range and
            //           returns region `2`.
            // Why:      Brings the `[1.1875, 2.4375)` range into the polynomial interval.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // x = (x - 1.5) / (1 + 1.5*x); 2
            // ```
            x = (x - 1.5) / (1. + 1.5 * x);
            // What:     Region number `2` for `atan(1.5)`.
            // Why:      The polynomial result gets `ATAN_HI[2]` added back.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // 2
            // ```
            2
        } else {
            // What:     For `|x|` from `2.4375` up to `2^26`, the identity `atan(x) = pi/2 -
            //           atan(1/x)` is encoded as `x = -1 / x` and region `3`.
            // Why:      The reciprocal lands in the small interval and the `ATAN_HI[3]`
            //           constant supplies `pi/2`, with the sign negation carried by `-1/x`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // x = -1 / x; 3
            // ```
            x = -1. / x;
            // What:     Region number `3` for `atan(inf) = pi/2`.
            // Why:      The polynomial result gets `ATAN_HI[3]` added back.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // 3
            // ```
            3
        }
    };
    // What:     `z` is `x * x` (the square of the reduced value) and `w` is `z * z`.
    // Why:      The polynomial's even/odd grouping needs these powers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // z = x * x;
    // const w = z * z;
    // ```
    z = x * x;
    let w = z * z;
    // What:     `s1` groups the even-indexed coefficients `A_T[0] + w*(A_T[2] + w*A_T[4])`
    //           times `z`; `s2` groups the odd-indexed `w*(A_T[1] + w*A_T[3])`.
    // Why:      Splitting the degree-9 odd polynomial this way evaluates it with fewer
    //           dependent multiplies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const s1 = z * (A_T[0] + w * (A_T[2] + w * A_T[4]));
    // const s2 = w * (A_T[1] + w * A_T[3]);
    // ```
    let s1 = z * (i!(A_T, 0) + w * (i!(A_T, 2) + w * i!(A_T, 4)));
    let s2 = w * (i!(A_T, 1) + w * i!(A_T, 3));
    // What:     When `id < 0` (the no-reduction case), the function returns
    //           `x - x * (s1 + s2)` directly.
    // Why:      That is the polynomial for `atan(x)` with no constant offset.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (id < 0) return x - x * (s1 + s2);
    // ```
    if id < 0 {
        return x - x * (s1 + s2);
    }
    // What:     `index` is the region number narrowed to `usize` (the unsigned index type,
    //           siblings `u32`, `u16`) for indexing the constant tables.
    // Why:      `id` is non-negative here (0..3) and Rust array indexing wants `usize`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const index = id;
    // ```
    let index = id as usize;
    // What:     `result` combines the polynomial with the region constant:
    //           `ATAN_HI[index] - ((x * (s1+s2) - ATAN_LO[index]) - x)`.
    // Why:      `((x*(s1+s2) - ATAN_LO) - x)` keeps the high and low parts of the
    //           subtraction accurate before subtracting from the high constant.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = ATAN_HI[index] - ((x * (s1 + s2) - ATAN_LO[index]) - x);
    // ```
    let result = i!(ATAN_HI, index) - ((x * (s1 + s2) - i!(ATAN_LO, index)) - x);
    // What:     The tail `if` returns `-result` for a negative original `x` and `result`
    //           otherwise.
    // Why:      Restores the odd symmetry after working on `|x|`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (sign) return -result; else return result;
    // ```
    if sign { return -result } else { return result }
}
