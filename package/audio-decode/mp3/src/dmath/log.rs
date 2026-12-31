/* origin: FreeBSD /usr/src/lib/msun/src/e_log.c */
/*
 * ====================================================
 * Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
 *
 * Developed at SunSoft, a Sun Microsystems, Inc. business.
 * Permission to use, copy, modify, and distribute this
 * software is freely granted, provided that this notice
 * is preserved.
 * ====================================================
 */
/* log(x)
 * Return the logarithm of x
 *
 * Method :
 *   1. Argument Reduction: find k and f such that
 *                      x = 2^k * (1+f),
 *         where  sqrt(2)/2 < 1+f < sqrt(2) .
 *
 *   2. Approximation of log(1+f).
 *      Let s = f/(2+f) ; based on log(1+f) = log(1+s) - log(1-s)
 *               = 2s + 2/3 s**3 + 2/5 s**5 + .....,
 *               = 2s + s*R
 *      We use a special Remez algorithm on [0,0.1716] to generate
 *      a polynomial of degree 14 to approximate R The maximum error
 *      of this polynomial approximation is bounded by 2**-58.45. In
 *      other words,
 *                      2      4      6      8      10      12      14
 *          R(z) ~ Lg1*s +Lg2*s +Lg3*s +Lg4*s +Lg5*s  +Lg6*s  +Lg7*s
 *      (the values of Lg1 to Lg7 are listed in the program)
 *      and
 *          |      2          14          |     -58.45
 *          | Lg1*s +...+Lg7*s    -  R(z) | <= 2
 *          |                             |
 *      Note that 2s = f - s*f = f - hfsq + s*hfsq, where hfsq = f*f/2.
 *      In order to guarantee error in log below 1ulp, we compute log
 *      by
 *              log(1+f) = f - s*(f - R)        (if f is not too large)
 *              log(1+f) = f - (hfsq - s*(hfsq+R)).     (better accuracy)
 *
 *      3. Finally,  log(x) = k*ln2 + log(1+f).
 *                          = k*ln2_hi+(f-(hfsq-(s*(hfsq+R)+k*ln2_lo)))
 *         Here ln2 is split into two floating point number:
 *                      ln2_hi + ln2_lo,
 *         where n*ln2_hi is always exact for |n| < 2000.
 *
 * Special cases:
 *      log(x) is NaN with signal if x < 0 (including -INF) ;
 *      log(+INF) is +INF; log(0) is -INF with signal;
 *      log(NaN) is that NaN with no signal.
 *
 * Accuracy:
 *      according to an error analysis, the error is always less than
 *      1 ulp (unit in the last place).
 *
 * Constants:
 * The hexadecimal values are the intended ones for the following
 * constants. The decimal values may be used, provided that the
 * compiler will convert from decimal to binary accurately enough
 * to produce the hexadecimal values shown.
 */
//! What:
//!     The double-precision natural logarithm `log(x) = ln(x)`:
//!     reduce `x` to `2^k * (1 + f)` with `sqrt(2)/2 < 1 + f < sqrt(2)`,
//!     approximate `log(1 + f)` by a degree-14 polynomial in `s = f/(2 + f)`,
//!     and add `k * ln 2` in two parts.
//! Why:
//!     No release decoder code calls it;
//!     it exists for the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`).
//!     A worked example in numbers:
//!     `log(1.0)` is exactly `0.0`,
//!     `log(e)` is about `1.0`,
//!     and `log(2.0)` is about `0.6931471805599453` (`ln 2`):
//!     the reduction finds `k = 1`,
//!     `f = 0`,
//!     and returns `1 * ln 2`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function log(x: number): number;
//! ```

/// What:
///     `LN2_HI: f64` is the high part of `ln(2)` with low bits cleared (about `0.6931471803691238`),
///     so `k * LN2_HI` is exact for small integer `k`.
///     Its type `f64` (64-bit float;
///     siblings `f32`,
///     `f128`) keeps the split precision.
/// Why:
///     The final `k * ln 2` addition splits `ln 2` into high and low parts so adding it
///     to the small polynomial result does not lose the tail bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LN2_HI = 6.93147180369123816490e-01;
/// ```
const LN2_HI: f64 = 6.93147180369123816490e-01; /* 3fe62e42 fee00000 */
/// What:
///     `LN2_LO: f64` is the low tail `ln(2) - LN2_HI` (about `1.9082e-10`).
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the tail's precision.
/// Why:
///     Adding `k * LN2_LO` after the high part preserves the low bits of `k * ln 2`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LN2_LO = 1.90821492927058770002e-10;
/// ```
const LN2_LO: f64 = 1.90821492927058770002e-10; /* 3dea39ef 35793c76 */
/// What:
///     `LG1: f64` is the first coefficient of the polynomial for `R(s) = 2s + 2/3 s^3 + ...` split out as `2s + s*R`,
///     equal to about `2/3`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     The polynomial is chosen so `log(1+f) = f - (hfsq - s*(hfsq + R))` stays below one ulp of error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LG1 = 6.666666666666735130e-01;
/// ```
const LG1: f64 = 6.666666666666735130e-01; /* 3FE55555 55555593 */
/// What:
///     `LG2: f64` is the second coefficient,
///     about `2/5`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     It is the `s^2` term inside the grouped even/odd polynomial evaluation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LG2 = 3.999999999940941908e-01;
/// ```
const LG2: f64 = 3.999999999940941908e-01; /* 3FD99999 9997FA04 */
/// What:
///     `LG3: f64` is the third coefficient,
///     about `2/7`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     It is the `s^3` term of the split polynomial.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LG3 = 2.857142874366239149e-01;
/// ```
const LG3: f64 = 2.857142874366239149e-01; /* 3FD24924 94229359 */
/// What:
///     `LG4: f64` is the fourth coefficient,
///     about `2/9`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     It is the `s^4` term of the polynomial for `R`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LG4 = 2.222219843214978396e-01;
/// ```
const LG4: f64 = 2.222219843214978396e-01; /* 3FCC71C5 1D8E78AF */
/// What:
///     `LG5: f64` is the fifth coefficient,
///     about `2/11`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     It is the `s^5` term of the polynomial for `R`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LG5 = 1.818357216161805012e-01;
/// ```
const LG5: f64 = 1.818357216161805012e-01; /* 3FC74664 96CB03DE */
/// What:
///     `LG6: f64` is the sixth coefficient,
///     about `2/13`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     It is the `s^6` term grouped with `LG2` and `LG4`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LG6 = 1.531383769920937332e-01;
/// ```
const LG6: f64 = 1.531383769920937332e-01; /* 3FC39A09 D078C69F */
/// What:
///     `LG7: f64` is the seventh and last coefficient,
///     about `2/15`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     It completes the degree-14 approximating polynomial so the error stays under
///     `2^-58.45` on the reduced interval.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LG7 = 1.479819860511658591e-01;
/// ```
const LG7: f64 = 1.479819860511658591e-01; /* 3FC2F112 DF3E5244 */

/// What:
///     `log(x)` returns the natural logarithm of `x` as an `f64`
///     (64-bit float;
///     siblings `f32`,
///     `f128`).
///     It scales subnormals into the normal range,
///     reduces `x` to `1 + f` in `[sqrt(2)/2, sqrt(2)]`,
///     evaluates the polynomial
///     and adds `k * ln 2`.
/// Why:
///     No decoder path calls it;
///     the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`) hashes its output against libm 0.2.16.
///     A worked example:
///     `log(2.0)` reduces to `k = 1`,
///     `f = 0`;
///     the polynomial is zero and the result is `LN2_HI + LN2_LO = 0.6931471805599453`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function log(x: number): number {
///   if (x <= 0 or NaN/inf) return special case;
///   reduce x = 2^k * (1 + f) with f near 0;
///   const s = f / (2 + f);
///   const r = (s*s)*(LG1 + ...);
///   return s * (0.5*f*f + r) + k*LN2_LO - 0.5*f*f + f + k*LN2_HI;
/// }
/// ```
pub(crate) fn log(mut x: f64) -> f64 {
    // What:     `x1p54` is `2^54` as a raw double bit pattern, used to lift a subnormal
    //           input into the normal range by multiplying.
    // Why:      A subnormal has too few leading bits for the exponent reduction to work
    //           directly, so it is scaled up by 54 powers of two and `k` is adjusted by -54.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const x1p54 = 2 ** 54;
    // ```
    let x1p54 = f64::from_bits(0x4350000000000000); // 0x1p54 === 2 ^ 54

    // What:     `ui` is the raw 64-bit pattern of `x`, `hx` its high 32 bits (`u32`; siblings
    //           `i32`, `u64`) and `k` the integer power-of-two exponent found by reduction.
    // Why:      The special cases and the range reduction work on the bit pattern's sign and
    //           exponent fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let ui = float64Bits(x);
    // let hx = Number(ui >> 32n);
    // let k = 0;
    // ```
    let mut ui = x.to_bits();
    let mut hx: u32 = (ui >> 32) as u32;
    let mut k: i32 = 0;

    // What:     The first `if` handles `x < 2^-126` or negative: zero gives `-inf` via
    //           `-1/(x*x)`, a negative number gives NaN via `(x-x)/0.0`, and a positive
    //           subnormal is multiplied by `2^54` with `k -= 54`.
    // Why:      `log(0)` is `-inf`, `log(negative)` is NaN, and lifting subnormals makes the
    //           exponent field normal so the reduction below is exact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (hx < 0x00100000 || signBit) {
    //   if (ui << 1n === 0n) return -1 / (x * x);
    //   if (signBit) return (x - x) / 0;
    //   k -= 54; x *= x1p54; ui = float64Bits(x); hx = Number(ui >> 32n);
    // }
    // ```
    if (hx < 0x00100000) || ((hx >> 31) != 0) {
        /* x < 2**-126  */
        // What:     `ui << 1 == 0` tests whether every bit except the sign is zero, i.e.
        //           `x` is plus or minus zero; `-1 / (x*x)` is `-inf` for both.
        // Why:      The standard defines `log(±0) = -inf` (and raises division by zero).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if ((ui << 1n) === 0n) return -1 / (x * x);
        // ```
        if ui << 1 == 0 {
            return -1. / (x * x); /* log(+-0)=-inf */
        }
        // What:     The sign bit set (`hx >> 31 != 0`) returns `(x - x) / 0.0`, which is NaN.
        // Why:      The logarithm of a negative number is not real.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (signBit) return (x - x) / 0;
        // ```
        if hx >> 31 != 0 {
            return (x - x) / 0.0; /* log(-#) = NaN */
        }
        // What:     For a positive subnormal, `k -= 54`, `x *= 2^54`, and `ui`/`hx` are
        //           recomputed from the scaled value.
        // Why:      Multiplying by `2^54` makes the number normal and the shift records the
        //           matching exponent to add back at the end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // k -= 54; x *= x1p54; ui = float64Bits(x); hx = Number(ui >> 32n);
        // ```
        /* subnormal number, scale x up */
        k -= 54;
        x *= x1p54;
        ui = x.to_bits();
        hx = (ui >> 32) as u32;
    } else if hx >= 0x7ff00000 {
        // What:     An all-ones exponent field (`0x7ff00000`) means infinity or NaN; both
        //           are returned unchanged.
        // Why:      `log(+inf) = +inf` and `log(NaN) = NaN`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // else if (hx >= 0x7ff00000) return x;
        // ```
        return x;
    } else if hx == 0x3ff00000 && ui << 32 == 0 {
        // What:     `hx == 0x3ff00000` is exponent 0 and the `ui << 32 == 0` low word zero
        //           tests for exactly `1.0`; the result is `0.0`.
        // Why:      `ln(1) = 0` exactly and returning it avoids a polynomial round-off.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // else if (x === 1.0) return 0.0;
        // ```
        return 0.;
    }

    // What:     The reduction adds `0x3ff00000 - 0x3fe6a09e` to `hx`, takes the exponent
    //           difference into `k`, clears the mantissa into `[0x3fe6a09e, ...)` so `x`
    //           lands in `[sqrt(2)/2, sqrt(2)]`, and rebuilds `x` from the bits.
    // Why:      `0x3fe6a09e` is the high word of `sqrt(2)/2`; this one integer add and mask
    //           performs the division by a power of two and shifts the interval without a float
    //           loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // hx += 0x3ff00000 - 0x3fe6a09e;
    // k += (hx >> 20) - 0x3ff;
    // hx = (hx & 0x000fffff) + 0x3fe6a09e;
    // ui = (BigInt(hx) << 32n) | (ui & 0xffffffffn);
    // x = fromBits(ui);
    // ```
    /* reduce x into [sqrt(2)/2, sqrt(2)] */
    hx += 0x3ff00000 - 0x3fe6a09e;
    k += ((hx >> 20) as i32) - 0x3ff;
    hx = (hx & 0x000fffff) + 0x3fe6a09e;
    ui = ((hx as u64) << 32) | (ui & 0xffffffff);
    x = f64::from_bits(ui);

    // What:     `f` is `x - 1` after reduction; `hfsq` is `0.5 * f * f` (half the square);
    //           `s` is `f / (2 + f)`; `z` is `s * s`; `w` is `z * z`.
    // Why:      The identity `log(1+f) = 2 atanh(f/(2+f))` turns the series into odd powers
    //           of `s`, and `hfsq` is the exact `f^2/2` term kept separate for accuracy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const f = x - 1.0;
    // const hfsq = 0.5 * f * f;
    // const s = f / (2.0 + f);
    // const z = s * s;
    // const w = z * z;
    // ```
    let f: f64 = x - 1.0;
    let hfsq: f64 = 0.5 * f * f;
    let s: f64 = f / (2.0 + f);
    let z: f64 = s * s;
    let w: f64 = z * z;
    // What:     `t1` groups the even coefficients `LG2 + w*(LG4 + w*LG6)` multiplied by `w`;
    //           `t2` groups the odd ones `LG1 + w*(LG3 + w*(LG5 + w*LG7))` multiplied by `z`;
    //           `r` is their sum.
    // Why:      Splitting even and odd powers halves the polynomial evaluation depth and
    //           keeps the error below one ulp.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const t1 = w * (LG2 + w * (LG4 + w * LG6));
    // const t2 = z * (LG1 + w * (LG3 + w * (LG5 + w * LG7)));
    // const r = t2 + t1;
    // ```
    let t1: f64 = w * (LG2 + w * (LG4 + w * LG6));
    let t2: f64 = z * (LG1 + w * (LG3 + w * (LG5 + w * LG7)));
    let r: f64 = t2 + t1;
    // What:     `dk` widens the integer exponent `k` to `f64` for the final `k * ln 2` terms.
    // Why:      The reduction's integer count must join the floating-point sum.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dk = k;
    // ```
    let dk: f64 = k as f64;
    // What:     The tail expression returns
    //           `s * (hfsq + r) + dk * LN2_LO - hfsq + f + dk * LN2_HI`: the polynomial
    //           result with the exact `f - hfsq` part and the split `k ln 2`.
    // Why:      This arrangement adds the small terms before the large ones so the low
    //           bits survive rounding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return s * (hfsq + r) + dk * LN2_LO - hfsq + f + dk * LN2_HI;
    // ```
    return s * (hfsq + r) + dk * LN2_LO - hfsq + f + dk * LN2_HI;
}
