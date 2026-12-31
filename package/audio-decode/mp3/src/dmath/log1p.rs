/* origin: FreeBSD /usr/src/lib/msun/src/s_log1p.c */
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
/* double log1p(double x)
 * Return the natural logarithm of 1+x.
 *
 * Method :
 *   1. Argument Reduction: find k and f such that
 *                      1+x = 2^k * (1+f),
 *         where  sqrt(2)/2 < 1+f < sqrt(2) .
 *
 *      Note. If k=0, then f=x is exact. However, if k!=0, then f
 *      may not be representable exactly. In that case, a correction
 *      term is need. Let u=1+x rounded. Let c = (1+x)-u, then
 *      log(1+x) - log(u) ~ c/u. Thus, we proceed to compute log(u),
 *      and add back the correction term c/u.
 *      (Note: when x > 2**53, one can simply return log(x))
 *
 *   2. Approximation of log(1+f): See log.c
 *
 *   3. Finally, log1p(x) = k*ln2 + log(1+f) + c/u. See log.c
 *
 * Special cases:
 *      log1p(x) is NaN with signal if x < -1 (including -INF) ;
 *      log1p(+INF) is +INF; log1p(-1) is -INF with signal;
 *      log1p(NaN) is that NaN with no signal.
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
 *
 * Note: Assuming log() return accurate answer, the following
 *       algorithm can be used to compute log1p(x) to within a few ULP:
 *
 *              u = 1+x;
 *              if(u==1.0) return x ; else
 *                         return log(u)*(x/(u-1.0));
 *
 *       See HP-15C Advanced Functions Handbook, p.193.
 */
//! What:
//!     The double-precision `log1p(x) = ln(1 + x)`:
//!     it computes the logarithm of one plus `x` without forming `1 + x` first,
//!     so a tiny `x` keeps all its digits instead of being swallowed by the leading one.
//! Why:
//!     No release decoder code calls it;
//!     it exists for the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`).
//!     A worked example in numbers:
//!     for `x = 1e-16`,
//!     `1 + x` rounds to `1.0` in double precision and a plain `log(1 + x)` returns `0.0`,
//!     while `log1p(1e-16)` returns `1e-16` (plus the tiny `-5e-33` correction).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function log1p(x: number): number;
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
///     Adding `k * LN2_LO` plus the correction term `c` preserves the low bits of the sum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LN2_LO = 1.90821492927058770002e-10;
/// ```
const LN2_LO: f64 = 1.90821492927058770002e-10; /* 3dea39ef 35793c76 */
/// What:
///     `LG1: f64` is the first coefficient of the odd series for `log(1+f)` after `f/(2+f)`,
///     about `2/3`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     The polynomial is chosen so `log(1+f) = f - (hfsq - s*(hfsq + R))` stays below one ulp of error;
///     `LG1` starts `R`.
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
///     `log1p(x)` returns `ln(1 + x)` as an `f64`
///     (64-bit float;
///     siblings `f32`,
///     `f128`).
///     It reduces `1 + x` to `2^k(1 + f)`,
///     keeps a correction `c` for the rounding of `1 + x`,
///     evaluates the polynomial on `f`,
///     and combines `k ln 2 + log(1+f) + c/(1+x)`.
/// Why:
///     No decoder path calls it;
///     the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`) hashes its output against libm 0.2.16.
///     A worked example:
///     `log1p(1.0)` computes `ln(2) = 0.6931471805599453`,
///     while `log1p(1e-16)` returns `1e-16` without cancellation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function log1p(x: number): number {
///   if (x <= -1) return x === -1 ? -Infinity : NaN;
///   if (|x| tiny) return x;
///   let u = 1 + x; let c = (1 + x) - u;
///   reduce u = 2^k * (1 + f);
///   return polynomial(f) + k*LN2_LO + c/u + k*LN2_HI;
/// }
/// ```
pub(crate) fn log1p(x: f64) -> f64 {
    // What:     `ui` holds the raw 64-bit bits of `x` (and later of `1 + x`), `f` is the
    //           reduced fraction, `c` the correction for rounding of `1 + x`, `s`, `z`,
    //           `w` the polynomial powers, `r` the polynomial result, `hfsq` half the
    //           square of `f`, `dk` the widened exponent, `hx`/`hu` the high bit words and
    //           `k` the integer exponent. Each type mirrors the C declarations so each
    //           variable is documented at its assignment.
    // Why:      The algorithm needs the original bit pattern to compute `u = 1 + x` and the
    //           rounding error, and keeps the same arithmetic order as the reference.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let ui, hfsq, f = 0, c = 0, s, z, r, w, t1, t2, dk, hx, hu, k;
    // ```
    let mut ui: u64 = x.to_bits();
    let hfsq: f64;
    let mut f: f64 = 0.;
    let mut c: f64 = 0.;
    let s: f64;
    let z: f64;
    let r: f64;
    let w: f64;
    let t1: f64;
    let t2: f64;
    let dk: f64;
    let hx: u32;
    let mut hu: u32;
    let mut k: i32;

    // What:     `hx` is the high 32 bits of `x` (unsigned `u32`, siblings `i32`, `u64`) and
    //           `k` starts at 1, meaning "still needs reduction" (set to 0 for the small
    //           range where `f = x` directly).
    // Why:      The branches use the high word to classify negative values, `x <= -1`,
    //           tiny `x`, and the middle range that must scale `1 + x`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // hx = Number(ui >> 32n);
    // k = 1;
    // ```
    hx = (ui >> 32) as u32;
    k = 1;
    // What:     `0x3fda827a` is the high word of `sqrt(2) - 1` (about 0.414); the sign
    //           check `<` or negative selects the left side where `1 + x < sqrt(2)`.
    // Why:      This region includes all negative inputs, values near zero, and `x` below
    //           `sqrt(2) - 1`, which are handled specially or need no exponent shift.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (hx < 0x3fda827a || negative) { ... } else if (hx >= 0x7ff00000) return x;
    // ```
    if hx < 0x3fda827a || (hx >> 31) > 0 {
        /* 1+x < sqrt(2)+ */
        // What:     `0xbff00000` is the bit pattern of `-1.0`; values at or above this high
        //           word (i.e. `x <= -1`) are the domain errors: `x == -1` returns `-inf`
        //           via `x / 0.0`, smaller returns `(x - x) / 0.0` which is NaN.
        // Why:      `ln(1 + x)` is `-inf` at `x = -1` and not real below it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (hx >= 0xbff00000) {
        //   if (x === -1) return x / 0.0;
        //   return (x - x) / 0.0;
        // }
        // ```
        if hx >= 0xbff00000 {
            /* x <= -1.0 */
            // What:     Exactly `-1` returns `x / 0.0` (`-inf`).
            // Why:      `ln(1 + (-1)) = ln(0) = -inf`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (x === -1) return -Infinity;
            // ```
            if x == -1. {
                return x / 0.0; /* log1p(-1) = -inf */
            }
            // What:     Any smaller `x` returns `(x - x) / 0.0`, which is NaN.
            // Why:      The logarithm of a negative number is not real.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return NaN;
            // ```
            return (x - x) / 0.0; /* log1p(x<-1) = NaN */
        }
        // What:     `hx << 1 < 0x3ca00000 << 1` compares the shifted word (ignoring sign)
        //           with `2 * 2^-53`, i.e. `|x| < 2^-54`; inside it a subnormal `x` gets
        //           `force_eval!(x as f32)` and `x` itself is returned.
        // Why:      For `|x| < 2^-54`, `ln(1 + x) = x` to double precision, and the forced
        //           conversion raises underflow for subnormals.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (hx << 1 < 0x3ca00000 << 1) {
        //   if ((hx & 0x7ff00000) === 0) blackBox(Math.fround(x));
        //   return x;
        // }
        // ```
        if hx << 1 < 0x3ca00000 << 1 {
            /* |x| < 2**-53 */
            // What:     A zero exponent field (`hx & 0x7ff00000 == 0`) means a subnormal;
            //           `force_eval!(x as f32)` keeps an evaluation that raises underflow.
            // Why:      Keeps the reference's floating-point flag behavior.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if ((hx & 0x7ff00000) === 0) blackBox(Math.fround(x));
            // ```
            /* underflow if subnormal */
            if (hx & 0x7ff00000) == 0 {
                force_eval!(x as f32);
            }
            // What:     The tail returns `x` itself.
            // Why:      At this scale `ln(1 + x) = x` exactly in double precision.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return x;
            // ```
            return x;
        }
        // What:     `0xbfd2bec4` is the high word of `sqrt(2)/2 - 1` (about -0.293);
        //           below it (negative but above -1) `1 + x` lies in `[sqrt(2)/2, 1]`, so
        //           no exponent reduction is needed: `k = 0`, `c = 0`, `f = x`.
        // Why:      In this range `1 + x` is already in the polynomial's interval and `f = x`
        //           keeps all of `x`'s bits without forming `1 + x`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (hx <= 0xbfd2bec4) { k = 0; c = 0; f = x; }
        // ```
        if hx <= 0xbfd2bec4 {
            /* sqrt(2)/2- <= 1+x < sqrt(2)+ */
            // What:     `k = 0` marks no scaling, `c = 0` no rounding correction, and `f = x`
            //           uses `x` itself as the reduced fraction.
            // Why:      `ln(1 + x)` is evaluated directly as the polynomial in `x` here.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // k = 0; c = 0.0; f = x;
            // ```
            k = 0;
            c = 0.;
            f = x;
        }
    } else if hx >= 0x7ff00000 {
        // What:     An all-ones exponent field (infinity or NaN) returns `x` unchanged.
        // Why:      `log1p(inf) = inf` and `log1p(NaN) = NaN`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // else if (hx >= 0x7ff00000) return x;
        // ```
        return x;
    }
    // What:     When `k > 0` the value still needs reduction: `ui` becomes the bits of
    //           `1 + x`, `hu` its high word, and the same `sqrt(2)/2` shift as `log`
    //           computes `k`; then `c` captures the rounding error `(1 + x) - u` divided by
    //           `u`, and `f = u - 1` after shifting `u` into the polynomial interval.
    // Why:      The rounding error `c` is the whole point of `log1p` for moderate `x`:
    //           adding `c/u` back restores the low bits lost when `1 + x` rounded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (k > 0) {
    //   ui = float64Bits(1 + x); hu = Number(ui >> 32n);
    //   hu += 0x3ff00000 - 0x3fe6a09e; k = Number(hu >> 20n) - 0x3ff;
    //   c = (1 - (u - x)) / u if k >= 2 else (x - (u - 1)) / u;  // when k < 54
    //   hu = (hu & 0xfffff) + 0x3fe6a09e; ui = (BigInt(hu) << 32n) | (ui & 0xffffffffn);
    //   f = fromBits(ui) - 1.0;
    // }
    // ```
    if k > 0 {
        // What:     `ui` is set to the bits of `1.0 + x` and `hu` to its high word.
        // Why:      The rounded sum `u = 1 + x` is what the reduction shifts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ui = float64Bits(1.0 + x);
        // hu = Number(ui >> 32n);
        // ```
        ui = (1. + x).to_bits();
        hu = (ui >> 32) as u32;
        // What:     The `sqrt(2)/2` shift adjusts `hu` and extracts the integer exponent `k`.
        // Why:      It moves `u` into `[sqrt(2)/2, sqrt(2)]` without a float division loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // hu += 0x3ff00000 - 0x3fe6a09e;
        // k = Number(hu >> 20n) - 0x3ff;
        // ```
        hu += 0x3ff00000 - 0x3fe6a09e;
        k = (hu >> 20) as i32 - 0x3ff;
        // What:     When `k < 54` (no catastrophic loss of low bits), `c` is computed as
        //           `1 - (u - x)` for `k >= 2` or `x - (u - 1)` for `k < 2`, divided by `u`;
        //           for larger `k` the low bits are gone and `c = 0`.
        // Why:      `c` records how much `1 + x` rounded; `log1p(x) - log(u) ≈ c/u`, and
        //           for very large `x` the correction is below the double's last bit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (k < 54) {
        //   c = k >= 2 ? 1 - (u - x) : x - (u - 1);
        //   c /= u;
        // } else c = 0;
        // ```
        if k < 54 {
            // What:     The `if`/`else` chooses the subtraction order that keeps the bits of
            //           `c`: for `k >= 2` (`u < 4`) use `1 - (u - x)`, otherwise `x - (u - 1)`.
            // Why:      Each order avoids subtracting two large equal numbers.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // c = k >= 2 ? 1.0 - (u - x) : x - (u - 1.0);
            // ```
            c = if k >= 2 {
                1. - (f64::from_bits(ui) - x)
            } else {
                x - (f64::from_bits(ui) - 1.)
            };
            // What:     Dividing `c` by `u` turns the absolute rounding into the correction
            //           to the logarithm.
            // Why:      `log(1 + x) - log(u) ≈ ((1+x) - u) / u`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // c /= u;
            // ```
            c /= f64::from_bits(ui);
        } else {
            // What:     For `k >= 54`, `c` is set to `0.0`.
            // Why:      `x` is so large that `1 + x`'s low-bit loss is far below the result's
            //           precision.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // c = 0.0;
            // ```
            c = 0.;
        }
        // What:     The same mask shift moves `u` into the polynomial's interval and rebuilds
        //           it, then `f = u - 1` from the shifted value.
        // Why:      The polynomial evaluates `log(1 + f)` for the reduced fraction `f`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // hu = (hu & 0xfffff) + 0x3fe6a09e;
        // ui = (BigInt(hu) << 32n) | (ui & 0xffffffffn);
        // f = fromBits(ui) - 1.0;
        // ```
        hu = (hu & 0x000fffff) + 0x3fe6a09e;
        ui = ((hu as u64) << 32) | (ui & 0xffffffff);
        f = f64::from_bits(ui) - 1.;
    }
    // What:     `hfsq` is `0.5 * f * f`, `s = f/(2 + f)`, `z = s*s`, `w = z*z`.
    // Why:      These are the shared intermediate powers for the polynomial for `log(1 + f)`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // hfsq = 0.5 * f * f;
    // s = f / (2.0 + f);
    // z = s * s;
    // w = z * z;
    // ```
    hfsq = 0.5 * f * f;
    s = f / (2.0 + f);
    z = s * s;
    w = z * z;
    // What:     `t1` groups the even coefficients and `t2` the odd ones; `r` is their sum.
    // Why:      Same split polynomial as `log`, accurate to below one ulp.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // t1 = w * (LG2 + w * (LG4 + w * LG6));
    // t2 = z * (LG1 + w * (LG3 + w * (LG5 + w * LG7)));
    // r = t2 + t1;
    // ```
    t1 = w * (LG2 + w * (LG4 + w * LG6));
    t2 = z * (LG1 + w * (LG3 + w * (LG5 + w * LG7)));
    r = t2 + t1;
    // What:     `dk` is the integer exponent widened to `f64`.
    // Why:      It multiplies the split `ln 2` terms in the final line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // dk = k;
    // ```
    dk = k as f64;
    // What:     The tail expression returns
    //           `s*(hfsq + r) + (dk*LN2_LO + c) - hfsq + f + dk*LN2_HI`.
    // Why:      `c` joins the low part of `k ln 2` before the final sums, so the rounding
    //           correction of `1 + x` survives into the result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return s * (hfsq + r) + (dk * LN2_LO + c) - hfsq + f + dk * LN2_HI;
    // ```
    return s * (hfsq + r) + (dk * LN2_LO + c) - hfsq + f + dk * LN2_HI;
}
