/* origin: FreeBSD /usr/src/lib/msun/src/s_expm1.c */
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
//!     The double-precision `expm1(x) = e^x - 1`:
//!     evaluate the exponential minus one directly,
//!     so a tiny `x` returns `x` plus the
//!     `x^2/2` terms instead of losing them by subtracting two nearly equal numbers.
//! Why:
//!     No release decoder code calls it;
//!     it exists for the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`).
//!     A worked example in numbers:
//!     for `x = 1e-10`,
//!     a plain `exp(x) - 1` loses most digits (or rounds to zero),
//!     while `expm1(1e-10)` is about `1.00000000005e-10`,
//!     keeping the `x^2/2 = 5e-21` term.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function expm1(x: number): number;
//! ```

/// What:
///     `O_THRESHOLD: f64` is the largest `x` whose `e^x - 1` is finite in double precision,
///     about `709.78271289338397`.
///     Its type `f64` (64-bit float;
///     siblings `f32`,
///     `f128`) matches the input and output.
/// Why:
///     Above it the exponential overflows,
///     so the function multiplies by `2^1023` and returns infinity the way the reference does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const O_THRESHOLD = 7.09782712893383973096e+02;
/// ```
const O_THRESHOLD: f64 = 7.09782712893383973096e+02; /* 0x40862E42, 0xFEFA39EF */
/// What:
///     `LN2_HI: f64` is the high part of `ln(2)` (low bits cleared),
///     so `k * LN2_HI` is exact for small integer `k`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the split precision.
/// Why:
///     The reduction subtracts `k ln 2` in two parts to keep the small remainder accurate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LN2_HI = 6.93147180369123816490e-01;
/// ```
const LN2_HI: f64 = 6.93147180369123816490e-01; /* 0x3fe62e42, 0xfee00000 */
/// What:
///     `LN2_LO: f64` is the low tail `ln(2) - LN2_HI` (about `1.9082e-10`).
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the tail's precision.
/// Why:
///     The reduction's second subtraction keeps `x - k ln 2` accurate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LN2_LO = 1.90821492927058770002e-10;
/// ```
const LN2_LO: f64 = 1.90821492927058770002e-10; /* 0x3dea39ef, 0x35793c76 */
/// What:
///     `INVLN2: f64` is `1 / ln 2` (about `1.4426950408889634`),
///     used to pick the integer reduction count `k`.
///     Its type `f64` (siblings `f32`,
///     `f128`) matches the double arithmetic.
/// Why:
///     `k = trunc(INVLN2 * x ± 0.5)` reduces the argument into `[-0.5 ln 2, 0.5 ln 2]`
///     before the rational polynomial.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INVLN2 = 1.44269504088896338700e+00;
/// ```
const INVLN2: f64 = 1.44269504088896338700e+00; /* 0x3ff71547, 0x652b82fe */
/* Scaled Q's: Qn_here = 2**n * Qn_above, for R(2*z) where z = hxs = x*x/2: */
/// What:
///     `Q1: f64` is the leading coefficient of the degree-5 polynomial for the scaled rational `R(2z)`,
///     about `-1/30`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     The rational form evaluates `e^x - 1` with these coefficients,
///     accurate even near zero where `exp(x) - 1` would cancel.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const Q1 = -3.33333333333331316428e-02;
/// ```
const Q1: f64 = -3.33333333333331316428e-02; /* BFA11111 111110F4 */
/// What:
///     `Q2: f64` is the second coefficient,
///     about `1/630`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     It is the `z^2` correction of the polynomial for `R(2z)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const Q2 = 1.58730158725481460165e-03;
/// ```
const Q2: f64 = 1.58730158725481460165e-03; /* 3F5A01A0 19FE5585 */
/// What:
///     `Q3: f64` is the third coefficient,
///     about `-1/12600`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     It is the `z^3` term of the rational approximation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const Q3 = -7.93650757867487942473e-05;
/// ```
const Q3: f64 = -7.93650757867487942473e-05; /* BF14CE19 9EAADBB7 */
/// What:
///     `Q4: f64` is the fourth coefficient,
///     about `1/249480`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     It is the `z^4` term that refines the approximation near zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const Q4 = 4.00821782732936239552e-06;
/// ```
const Q4: f64 = 4.00821782732936239552e-06; /* 3ED0CFCA 86E65239 */
/// What:
///     `Q5: f64` is the fifth and last coefficient,
///     about `-1/4976640`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     It completes the degree-5 polynomial so the rational error stays below one ulp.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const Q5 = -2.01099218183624371326e-07;
/// ```
const Q5: f64 = -2.01099218183624371326e-07; /* BE8AFDB7 6E09C32D */

/// What:
///     `expm1(x)` returns `e^x - 1` as an `f64`
///     (64-bit float;
///     siblings `f32`,
///     `f128`),
///     accurate even when `x` is very small.
/// Why:
///     No decoder path calls it;
///     the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`) hashes it against libm 0.2.16.
///     A worked example:
///     `expm1(0.5)` is about `0.6487212707001282`,
///     while `expm1(1e-10)` returns `1.00000000005e-10` without cancellation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expm1(x: number): number {
///   if (|x| >= 56*ln2) return x > threshold ? Infinity : -1;
///   reduce x to k*ln2 + r; evaluate the rational; scale by 2^k and subtract 1 carefully;
/// }
/// ```
pub(crate) fn expm1(mut x: f64) -> f64 {
    // What:     `hi` and `lo` are the reduced argument's two parts, `k` the integer
    //           power of two, `c` the reduction correction, `t` a temporary, `y` the
    //           final result.
    // Why:      The declarations mirror the C variables so the rounding sequence is the
    //           same as the reference.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let hi, lo, k, c, t, y;
    // ```
    let hi: f64;
    let lo: f64;
    let k: i32;
    let c: f64;
    let mut t: f64;
    let mut y: f64;

    // What:     `ui` is the raw 64-bit pattern of `x`; `hx` its high word with the sign
    //           cleared (`u32`, siblings `i32`, `u64`), and `sign` its top bit as `i32`.
    // Why:      The huge-argument checks and the reduction's sign need the magnitude word
    //           and sign bit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let ui = float64Bits(x);
    // const hx = (ui >> 32n) & 0x7fffffffn;
    // const sign = Number(ui >> 63n);
    // ```
    let mut ui = x.to_bits();
    let hx = ((ui >> 32) & 0x7fffffff) as u32;
    let sign = (ui >> 63) as i32;

    // What:     `0x4043687a` is the high word of `56 * ln 2` (about 38.8); above it the
    //           huge-argument cases apply: NaN returns itself, a negative value returns
    //           `-1.0`, and a positive one above `O_THRESHOLD` overflows to infinity.
    // Why:      `e^x - 1` saturates to `-1` or `+infinity` outside the representable range.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (hx >= 0x4043687a) {
    //   if (Number.isNaN(x)) return x;
    //   if (sign) return -1.0;
    //   if (x > O_THRESHOLD) return x * 2**1023;
    // }
    // ```
    /* filter out huge and non-finite argument */
    if hx >= 0x4043687A {
        /* if |x|>=56*ln2 */
        // What:     `x.is_nan()` returns the input unchanged for any NaN payload.
        // Why:      NaN must stay NaN.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (Number.isNaN(x)) return x;
        // ```
        if x.is_nan() {
            return x;
        }
        // What:     A negative `x` beyond the threshold returns exactly `-1.0`.
        // Why:      `e^x` underflows to zero, so `e^x - 1 = -1`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (sign !== 0) return -1.0;
        // ```
        if sign != 0 {
            return -1.0;
        }
        // What:     A positive `x` above `O_THRESHOLD` multiplies by `2^1023` (from
        //           exponent bits) and returns that infinity.
        // Why:      The finite result would overflow the double range.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (x > O_THRESHOLD) { x *= 2 ** 1023; return x; }
        // ```
        if x > O_THRESHOLD {
            x *= f64::from_bits(0x7fe0000000000000);
            return x;
        }
    }

    // What:     `0x3fd62e42` is the high word of `0.5 ln 2`; above it the argument is
    //           reduced: for `|x| < 1.5 ln 2` one step `hi = x ± ln2`, `lo = ±ln2_lo`,
    //           `k = ±1`; for larger inputs `k = trunc(INVLN2*x ± 0.5)`,
    //           `hi = x - k*LN2_HI`, `lo = k*LN2_LO`; then `x = hi - lo` and
    //           `c = (hi - x) - lo`.
    // Why:      The reduction separates the integer power of two from a small remainder
    //           and records the rounding error `c` so the final combination is exact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (hx > 0x3fd62e42) { ... } else if (hx < 0x3c900000) { return x; } else { c = 0; k = 0; }
    // ```
    /* argument reduction */
    if hx > 0x3fd62e42 {
        /* if  |x| > 0.5 ln2 */
        // What:     `0x3FF0A2B2` is the high word of `1.5 ln 2`; below it the reduction is
        //           one exact `ln 2` step with positive or negative sign.
        // Why:      In this narrow band the nearest multiple is ±1, so subtracting
        //           `LN2_HI` directly keeps the remainder exact.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (hx < 0x3FF0A2B2) { hi = sign ? x + LN2_HI : x - LN2_HI; lo = sign ? -LN2_LO : LN2_LO; k = sign ? -1 : 1; }
        // ```
        if hx < 0x3FF0A2B2 {
            /* and |x| < 1.5 ln2 */
            // What:     Positive `x`: subtract the high and low parts of `ln 2` and set
            //           `k = 1`.
            // Why:      `x = 1 * ln 2 + (x - ln 2)` prepares the scaled exponential.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (sign === 0) { hi = x - LN2_HI; lo = LN2_LO; k = 1; }
            // ```
            if sign == 0 {
                hi = x - LN2_HI;
                lo = LN2_LO;
                k = 1;
            } else {
                // What:     Negative `x`: add `LN2_HI`, negate `LN2_LO`, set `k = -1`.
                // Why:      The matching reduction for a negative argument.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // else { hi = x + LN2_HI; lo = -LN2_LO; k = -1; }
                // ```
                hi = x + LN2_HI;
                lo = -LN2_LO;
                k = -1;
            }
        } else {
            // What:     `k` is the nearest integer multiple via
            //           `INVLN2 * x + (±0.5)` truncated; `t` is `k` as `f64`; `hi` and `lo`
            //           split `x - k ln 2`.
            // Why:      For larger `x`, the rounded product handles any integer count.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // k = Math.trunc(INVLN2 * x + (sign ? -0.5 : 0.5));
            // t = k; hi = x - t * LN2_HI; lo = t * LN2_LO;
            // ```
            k = (INVLN2 * x + if sign != 0 { -0.5 } else { 0.5 }) as i32;
            t = k as f64;
            hi = x - t * LN2_HI; /* t*ln2_hi is exact here */
            lo = t * LN2_LO;
        }
        // What:     `x` becomes `hi - lo` (the reduced argument) and `c` records the
        //           rounding error `(hi - x) - lo` of that subtraction.
        // Why:      The exact `x = k ln2 + x_reduced - c` lets the polynomial add `c` back
        //           without losing precision.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // x = hi - lo;
        // c = (hi - x) - lo;
        // ```
        x = hi - lo;
        c = (hi - x) - lo;
    } else if hx < 0x3c900000 {
        /* |x| < 2**-54, return x */
        // What:     `0x3c900000` is the high word of `2^-54`; below it the function
        //           returns `x` itself (after `force_eval!` for subnormal inputs).
        // Why:      For `|x| < 2^-54`, `e^x - 1 = x` to double precision.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (hx < 0x00100000) blackBox(x);
        // return x;
        // ```
        if hx < 0x00100000 {
            force_eval!(x);
        }
        return x;
    } else {
        // What:     In the remaining middle range `c = 0.0` and `k = 0`: the input needs no
        //           reduction at all.
        // Why:      The polynomial handles `|x|` up to `0.5 ln 2` directly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // c = 0.0; k = 0;
        // ```
        c = 0.0;
        k = 0;
    }

    // What:     `hfx` is `0.5 * x`, `hxs` is `x * hfx` (`x^2/2`), `r1` evaluates
    //           `1 + hxs*(Q1 + hxs*(Q2 + ... + hxs*Q5))`, and `t = 3 - r1*hfx`.
    // Why:      These are the numerator and denominator pieces of the rational form
    //           that keeps the `x^2` terms when `x` is tiny.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hfx = 0.5 * x;
    // const hxs = x * hfx;
    // const r1 = 1 + hxs * (Q1 + hxs * (Q2 + hxs * (Q3 + hxs * (Q4 + hxs * Q5))));
    // t = 3.0 - r1 * hfx;
    // ```
    /* x is now in primary range */
    let hfx = 0.5 * x;
    let hxs = x * hfx;
    let r1 = 1.0 + hxs * (Q1 + hxs * (Q2 + hxs * (Q3 + hxs * (Q4 + hxs * Q5))));
    t = 3.0 - r1 * hfx;
    // What:     `e` is the rational correction `hxs * ((r1 - t) / (6.0 - x*t))`.
    // Why:      It combines numerator and denominator into the correction to subtract from
    //           `x` when no reduction was needed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let e = hxs * ((r1 - t) / (6.0 - x * t));
    // ```
    let mut e = hxs * ((r1 - t) / (6.0 - x * t));
    // What:     If `k == 0`, return `x - (x*e - hxs)`, the cancellation-free form of
    //           `x + hxs*(1 - e*x)`.
    // Why:      For small and middle `x` this preserves the low-order terms that a plain
    //           `exp(x) - 1` would lose.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (k === 0) return x - (x * e - hxs);
    // ```
    if k == 0 {
        /* c is 0 */
        return x - (x * e - hxs);
    }
    // What:     With reduction, `e` is updated to `x*(e - c) - c - hxs`.
    // Why:      The reduction's correction `c` must be folded back before scaling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // e = x * (e - c) - c; e -= hxs;
    // ```
    e = x * (e - c) - c;
    e -= hxs;
    // What:     `k == -1` returns `0.5 * (x - e) - 0.5`, which equals
    //           `2^-1 * (1 + x - e) - 1`.
    // Why:      It keeps the small exponential term separate from subtracting 1.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (k === -1) return 0.5 * (x - e) - 0.5;
    // ```
    /* exp(x) ~ 2^k (x_reduced - e + 1) */
    if k == -1 {
        return 0.5 * (x - e) - 0.5;
    }
    // What:     `k == 1` returns `-2*(e - (x + 0.5))` when `x < -0.25`, otherwise
    //           `1 + 2*(x - e)`.
    // Why:      Two arrangements of `2*(1 + x - e) - 1` keep the low bits for negative and
    //           positive reduced arguments.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (k === 1) return x < -0.25 ? -2.0 * (e - (x + 0.5)) : 1.0 + 2.0 * (x - e);
    // ```
    if k == 1 {
        if x < -0.25 {
            return -2.0 * (e - (x + 0.5));
        }
        return 1.0 + 2.0 * (x - e);
    }
    // What:     `ui` gets the bits of `2^k` (bias 0x3ff plus k shifted left 52) and
    //           `twopk` is that float.
    // Why:      The general `k` path scales the reduced value by `2^k` directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui = BigInt(0x3ff + k) << 52n;
    // const twopk = fromBits(ui);
    // ```
    ui = ((0x3ff + k) as u64) << 52; /* 2^k */
    let twopk = f64::from_bits(ui);
    // What:     When `k` is outside `0..=56`, the series is summed as `x - e + 1`, scaled
    //           by `twopk` (or by two `2^1023` steps if `k == 1024`), and then 1 is
    //           subtracted.
    // Why:      For very large or negative `k`, the `x - e + 1` order keeps `e` from
    //           vanishing against 1 before `twopk` lifts it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!(k >= 0 && k <= 56)) {
    //   y = x - e + 1.0;
    //   y = k === 1024 ? y * 2.0 * 2**1023 : y * twopk;
    //   return y - 1.0;
    // }
    // ```
    if !(0..=56).contains(&k) {
        /* suffice to return exp(x)-1 */
        // What:     `y` is the sum `x - e + 1.0` (the reduced exponential plus its leading 1).
        // Why:      Multiplying after adding 1 avoids underflow of the small `x-e` term
        //           when `k` is far from zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // y = x - e + 1.0;
        // ```
        y = x - e + 1.0;
        // What:     `k == 1024` scales by `2 * 2^1023` in two steps to avoid building an
        //           out-of-range exponent; other `k` multiply by `twopk` directly; then
        //           subtract `1.0`.
        // Why:      This is the only `k` where a single `twopk` bit pattern cannot
        //           represent `2^k`; the tail produces the correctly rounded difference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (k === 1024) y = y * 2.0 * 2**1023; else y = y * twopk;
        // return y - 1.0;
        // ```
        if k == 1024 {
            y = y * 2.0 * f64::from_bits(0x7fe0000000000000);
        } else {
            y = y * twopk;
        }
        return y - 1.0;
    }
    // What:     For `0 <= k <= 56`, `ui` gets the bits of `2^-k` and `uf` is that float.
    // Why:      Splitting `2^k*(1 + x - e)` into `(x - e + (1 - 2^-k))*2^k` keeps the
    //           subtraction of 1 free of cancellation for small `k`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ui = BigInt(0x3ff - k) << 52n;
    // const uf = fromBits(ui);
    // ```
    ui = ((0x3ff - k) as u64) << 52; /* 2^-k */
    let uf = f64::from_bits(ui);
    // What:     For `k < 20`, `y` is `(x - e + (1 - uf)) * twopk`; otherwise
    //           `(x - (e + uf) + 1) * twopk`.
    // Why:      The two groupings keep the small terms from being lost when `k` is around
    //           20 bits of the result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (k < 20) y = (x - e + (1.0 - uf)) * twopk;
    // else y = (x - (e + uf) + 1.0) * twopk;
    // return y;
    // ```
    if k < 20 {
        y = (x - e + (1.0 - uf)) * twopk;
    } else {
        y = (x - (e + uf) + 1.0) * twopk;
    }
    // What:     The final tail expression returns the scaled `expm1` value `y`.
    // Why:      This is the general-`k` result after all corrections.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return y;
    // ```
    return y;
}
