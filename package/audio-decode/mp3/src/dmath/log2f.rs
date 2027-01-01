/* origin: FreeBSD /usr/src/lib/msun/src/e_log2f.c */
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
/*
 * See comments in log2.c.
 */
//! What:
//!     The single-precision base-2 logarithm `log2f(x)`:
//!     reduce `x` to `2^k * (1 + f)`,
//!     evaluate a small polynomial for `log(1 + f)`,
//!     and add the integer exponent `k`.
//! Why:
//!     No release decoder code calls it;
//!     it exists for the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`)
//!     that hashes the complete `libm` library.
//!     A worked example in numbers:
//!     `log2f(1.0)` is exactly `0.0f`,
//!     `log2f(2.0)` is exactly `1.0f`,
//!     and `log2f(10.0)` is about `3.321928f`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function log2f(x: number): number;
//! ```

/// What:
///     `IVLN2HI: f32` is the high part of `1 / ln(2)` with low bits cleared (about `1.4428711`),
///     so the split product keeps the precision of `log(1+f) / ln 2`.
///     Its type `f32` (32-bit float;
///     siblings `f64`,
///     `f128`) matches the single-precision log2 path.
/// Why:
///     The final combination `(lo + hi) * IVLN2LO + lo * IVLN2HI + hi * IVLN2HI + k`
///     multiplies the reduced logarithm by two parts of `1/ln 2` to stay correctly rounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IVLN2HI = 1.4428710938e+00;
/// ```
const IVLN2HI: f32 = 1.4428710938e+00; /* 0x3fb8b000 */
/// What:
///     `IVLN2LO: f32` is the low tail of `1 / ln(2)` (about `-1.7605e-4`).
///     Its type `f32` (siblings `f64`,
///     `f128`) keeps the single-precision split.
/// Why:
///     Adding the low-part products before the high part preserves the last bits of the scaled logarithm.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IVLN2LO = -1.7605285393e-04;
/// ```
const IVLN2LO: f32 = -1.7605285393e-04; /* 0xb9389ad4 */
/* |(log(1+s)-log(1-s))/s - Lg(s)| < 2**-34.24 (~[-4.95e-11, 4.97e-11]). */
/// What:
///     `LG1: f32` is the first coefficient of the short polynomial for `log((1+s)/(1-s)) / s`,
///     about `2/3`.
///     Its type `f32` (siblings `f64`,
///     `f128`) matches the single-precision fit.
/// Why:
///     The identity turns `log(1+f)` into odd powers of `s`;
///     `LG1` starts the correction polynomial with error below `2^-34.24`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LG1 = 0.66666662693;
/// ```
const LG1: f32 = 0.66666662693; /* 0xaaaaaa.0p-24 */
/// What:
///     `LG2: f32` is the second coefficient,
///     about `2/5`.
///     Its type `f32` (siblings `f64`,
///     `f128`) matches the single-precision fit.
/// Why:
///     It is the `s^2` term of the grouped polynomial.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LG2 = 0.40000972152;
/// ```
const LG2: f32 = 0.40000972152; /* 0xccce13.0p-25 */
/// What:
///     `LG3: f32` is the third coefficient,
///     about `2/7`.
///     Its type `f32` (siblings `f64`,
///     `f128`) matches the single-precision fit.
/// Why:
///     It is the `s^3` term of the polynomial.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LG3 = 0.28498786688;
/// ```
const LG3: f32 = 0.28498786688; /* 0x91e9ee.0p-25 */
/// What:
///     `LG4: f32` is the fourth and last coefficient,
///     about `2/9`.
///     Its type `f32` (siblings `f64`,
///     `f128`) matches the single-precision fit.
/// Why:
///     It completes the polynomial so the base-2 logarithm stays within the recorded error bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LG4 = 0.24279078841;
/// ```
const LG4: f32 = 0.24279078841; /* 0xf89e26.0p-26 */

/// What:
///     `log2f(x)` returns the base-2 logarithm of `x` as an `f32`
///     (32-bit float;
///     siblings `f64`,
///     `f128`).
///     It scales subnormals,
///     reduces `x` to `2^k * (1 + f)`,
///     evaluates the small polynomial for `ln(1+f) / ln 2`,
///     and adds `k`.
/// Why:
///     No decoder path calls it;
///     the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`) hashes its output against libm 0.2.16.
///     A worked example:
///     `log2f(2.0f)` reduces to `k = 1`,
///     `f = 0`,
///     so the polynomial is zero and the result is exactly `1.0f`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function log2f(x: number): number {
///   if (x <= 0 or NaN) return special case;
///   scale subnormal by 2^25; reduce to 2^k * (1 + f);
///   const s = f / (2 + f); const z = s*s;
///   return (lo + hi) * IVLN2LO + lo * IVLN2HI + hi * IVLN2HI + k;
/// }
/// ```
pub(crate) fn log2f(mut x: f32) -> f32 {
    // What:     `x1p25f` is `2^25` as a raw `f32` bit pattern, used to lift a subnormal
    //           input into the normal range.
    // Why:      A subnormal has too few leading bits for the exponent reduction; scaling it
    //           up by `2^25` and subtracting 25 from `k` restores the correct logarithm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const x1p25f = Math.fround(2 ** 25);
    // ```
    let x1p25f = f32::from_bits(0x4c000000); // 0x1p25f === 2 ^ 25

    // What:     `ui` is the raw 32-bit pattern of `x`, `hfsq` is `f*f/2`, `f` the reduced
    //           fraction, `s = f/(2+f)`, `z = s*s`, `w = z*z`, `r` the polynomial result,
    //           `t1`/`t2` its even/odd groups, `hi`/`lo` the split of `f - hfsq`,
    //           `ix` the sign-cleared exponent word, `k` the integer exponent.
    // Why:      These mirror the C declarations so each is explained at its assignment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let ui, hfsq, f, s, z, r, w, t1, t2, hi, lo, ix, k;
    // ```
    let mut ui: u32 = x.to_bits();
    let hfsq: f32;
    let f: f32;
    let s: f32;
    let z: f32;
    let r: f32;
    let w: f32;
    let t1: f32;
    let t2: f32;
    let mut hi: f32;
    let lo: f32;
    let mut ix: u32;
    let mut k: i32;

    // What:     `ix` starts as the raw pattern of `x` (magnitude and sign) and `k = 0`.
    // Why:      The branches below test `ix` for small/negative values, zero and infinity,
    //           then count the exponent into `k`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ix = ui; k = 0;
    // ```
    ix = ui;
    k = 0;
    // What:     `ix < 0x00800000` (subnormal magnitude) or the sign bit set enters the
    //           special block: zero gives `-inf` via `-1/(x*x)`, negative gives NaN via
    //           `(x-x)/0.0`, and a positive subnormal is multiplied by `2^25` with
    //           `k -= 25`.
    // Why:      `log2f(0) = -inf`, negative input is not real, and scaling makes the
    //           exponent field usable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ix < 0x00800000 || (ix >>> 31) > 0) {
    //   if (ix << 1 === 0) return -1 / (x * x);
    //   if ((ix >>> 31) > 0) return (x - x) / 0.0;
    //   k -= 25; x *= x1p25f; ui = float32Bits(x); ix = ui;
    // }
    // ```
    if ix < 0x00800000 || (ix >> 31) > 0 {
        /* x < 2**-126  */
        // What:     `ix << 1 == 0` is true only for ±0; `-1. / (x * x)` returns `-inf`.
        // Why:      `log2(0)` is `-inf` and the signed zero both map there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if ((ix << 1) === 0) return -1 / (x * x);
        // ```
        if ix << 1 == 0 {
            return -1. / (x * x); /* log(+-0)=-inf */
        }
        // What:     A negative input (sign bit set) returns `(x - x) / 0.0`, which is NaN.
        // Why:      The real logarithm has no negative arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if ((ix >>> 31) !== 0) return (x - x) / 0.0;
        // ```
        if (ix >> 31) > 0 {
            return (x - x) / 0.0; /* log(-#) = NaN */
        }
        // What:     A positive subnormal: subtract 25 from `k`, multiply `x` by `2^25`, and
        //           reload `ui` and `ix` with the scaled bits.
        // Why:      Multiplying by `2^25` normalizes the mantissa and records the matching
        //           exponent shift.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // k -= 25; x *= x1p25f; ui = float32Bits(x); ix = ui;
        // ```
        /* subnormal number, scale up x */
        k -= 25;
        x *= x1p25f;
        ui = x.to_bits();
        ix = ui;
    } else if ix >= 0x7f800000 {
        // What:     An all-ones exponent field (infinity or NaN) returns `x` unchanged.
        // Why:      `log2(inf) = inf` and `log2(NaN) = NaN`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // else if (ix >= 0x7f800000) return x;
        // ```
        return x;
    } else if ix == 0x3f800000 {
        // What:     `0x3f800000` is exactly `1.0f`; its logarithm is `0.0f`.
        // Why:      Returning zero exactly avoids polynomial round-off at the identity point.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // else if (ix === 0x3f800000) return 0.0;
        // ```
        return 0.;
    }

    // What:     The reduction adds `0x3f800000 - 0x3f3504f3` to `ix`, extracts the exponent
    //           into `k`, and masks the mantissa so `x` lies in `[sqrt(2)/2, sqrt(2)]`;
    //           `ui` and `x` are rebuilt from the shifted bits.
    // Why:      `0x3f3504f3` is the `f32` bits of `sqrt(2)/2`; the shift performs the
    //           division by a power of two and moves the argument into the polynomial range.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ix += 0x3f800000 - 0x3f3504f3;
    // k += (ix >>> 23) - 0x7f;
    // ix = (ix & 0x007fffff) + 0x3f3504f3;
    // x = fromBits32(ix);
    // ```
    /* reduce x into [sqrt(2)/2, sqrt(2)] */
    ix += 0x3f800000 - 0x3f3504f3;
    k += (ix >> 23) as i32 - 0x7f;
    ix = (ix & 0x007fffff) + 0x3f3504f3;
    ui = ix;
    x = f32::from_bits(ui);

    // What:     `f` is `x - 1`, `s = f/(2+f)`, `z = s*s`, `w = z*z`; then `t1` groups
    //           `LG2 + w*LG4` and `t2` groups `LG1 + w*LG3`, and `r = t2 + t1`;
    //           `hfsq = 0.5*f*f`.
    // Why:      The logarithm identity turns the reduced polynomial into odd powers of `s`;
    //           `hfsq` is the exact quadratic term kept out for accuracy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // f = x - 1.0; s = f / (2.0 + f); z = s*s; w = z*z;
    // t1 = w * (LG2 + w * LG4); t2 = z * (LG1 + w * LG3); r = t2 + t1;
    // hfsq = 0.5 * f * f;
    // ```
    f = x - 1.0;
    s = f / (2.0 + f);
    z = s * s;
    w = z * z;
    t1 = w * (LG2 + w * LG4);
    t2 = z * (LG1 + w * LG3);
    r = t2 + t1;
    hfsq = 0.5 * f * f;

    // What:     `hi` is `f - hfsq` rounded to a multiple of `2^12` (low 12 bits cleared by
    //           the `0xfffff000` mask in `ui`), and `lo` is the remainder
    //           `f - hi - hfsq + s*(hfsq + r)`.
    // Why:      Splitting the logarithm into a high part with a clean mantissa and a low
    //           correction lets the final `IVLN2HI`/`IVLN2LO` multiplication keep the low
    //           bits when scaling to base 2.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // hi = f - hfsq;
    // ui = float32Bits(hi) & 0xfffff000;
    // hi = fromBits32(ui);
    // lo = f - hi - hfsq + s * (hfsq + r);
    // ```
    hi = f - hfsq;
    ui = hi.to_bits();
    ui &= 0xfffff000;
    hi = f32::from_bits(ui);
    lo = f - hi - hfsq + s * (hfsq + r);
    // What:     The tail expression returns
    //           `(lo + hi) * IVLN2LO + lo * IVLN2HI + hi * IVLN2HI + k as f32`.
    // Why:      Multiplying the split logarithm by the split `1/ln 2` and adding the integer
    //           exponent `k` yields `log2(x)` with the recorded accuracy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (lo + hi) * IVLN2LO + lo * IVLN2HI + hi * IVLN2HI + k;
    // ```
    return (lo + hi) * IVLN2LO + lo * IVLN2HI + hi * IVLN2HI + k as f32;
}
