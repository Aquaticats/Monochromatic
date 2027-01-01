/* origin: FreeBSD /usr/src/lib/msun/src/e_pow.c */
/*
 * ====================================================
 * Copyright (C) 2004 by Sun Microsystems, Inc. All rights reserved.
 *
 * Permission to use, copy, modify, and distribute this
 * software is freely granted, provided that this notice
 * is preserved.
 * ====================================================
 */
//! What:
//!     The double-precision power `pow(x, y) = x^y`,
//!     computed as `2^n * e^(y' ln 2)`
//!     after splitting `ln(x) = w1 + w2` and `y * ln(x) = n + y'` in extra precision,
//!     using only fixed IEEE 754 operations so every computer rounds the same way.
//! Why:
//!     `powers.rs` builds both of the decoder's power tables (`level^(4/3)` and
//!     `2^(n/16)`) from this function through `Det::dpowf`,
//!     and `decode/requantize.rs` calls `2f64.dpowf` as its fallback and test reference.
//!     The system `pow` may differ in the last bit between processors;
//!     that would change a decoded sample and make a song measure differently on another computer.
//!     A worked example in numbers:
//!     `pow(2.0, 4.0 / 3.0)` is about `2.5198420997897464` (level 2's requantized amplitude),
//!     and `pow(8.0, 4.0 / 3.0)` is exactly `16.0`;
//!     in sound terms,
//!     doubling a quantized code's amplitude is `2^(4/3)` = about `2.52` times,
//!     the curve the decoder expands Huffman levels with.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function pow(x: number, y: number): number;
//! ```

// pow(x,y) return x**y
//
//                    n
// Method:  Let x =  2   * (1+f)
//      1. Compute and return log2(x) in two pieces:
//              log2(x) = w1 + w2,
//         where w1 has 53-24 = 29 bit trailing zeros.
//      2. Perform y*log2(x) = n+y' by simulating multi-precision
//         arithmetic, where |y'|<=0.5.
//      3. Return x**y = 2**n*exp(y'*log2)
//
// Special cases:
//      1.  (anything) ** 0  is 1
//      2.  1 ** (anything)  is 1
//      3.  (anything except 1) ** NAN is NAN
//      4.  NAN ** (anything except 0) is NAN
//      5.  +-(|x| > 1) **  +INF is +INF
//      6.  +-(|x| > 1) **  -INF is +0
//      7.  +-(|x| < 1) **  +INF is +0
//      8.  +-(|x| < 1) **  -INF is +INF
//      9.  -1          ** +-INF is 1
//      10. +0 ** (+anything except 0, NAN)               is +0
//      11. -0 ** (+anything except 0, NAN, odd integer)  is +0
//      12. +0 ** (-anything except 0, NAN)               is +INF, raise divbyzero
//      13. -0 ** (-anything except 0, NAN, odd integer)  is +INF, raise divbyzero
//      14. -0 ** (+odd integer) is -0
//      15. -0 ** (-odd integer) is -INF, raise divbyzero
//      16. +INF ** (+anything except 0,NAN) is +INF
//      17. +INF ** (-anything except 0,NAN) is +0
//      18. -INF ** (+odd integer) is -INF
//      19. -INF ** (anything) = -0 ** (-anything), (anything except odd integer)
//      20. (anything) ** 1 is (anything)
//      21. (anything) ** -1 is 1/(anything)
//      22. (-anything) ** (integer) is (-1)**(integer)*(+anything**integer)
//      23. (-anything except 0 and inf) ** (non-integer) is NAN
//
// Accuracy:
//      pow(x,y) returns x**y nearly rounded. In particular
//                      pow(integer,integer)
//      always returns the correct integer provided it is
//      representable.
//
// Constants :
// The hexadecimal values are the intended ones for the following
// constants. The decimal values may be used, provided that the
// compiler will convert from decimal to binary accurately enough
// to produce the hexadecimal values shown.
//
/// Import the absolute-value helper for the log reduction.
/// What:
///     `fabs` is the parent module's function returning `|x|` for an `f64` by clearing the sign bit;
/// its sibling `fabsf` is the 32-bit test-only version.
/// Why:
///     The power algorithm reduces the magnitude of `x` into `[1, 2)` and recovers the
///     sign separately for negative bases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { fabs } from './mod.ts';
/// ```
use super::fabs;
/// Import the high-word reader for float bit fields.
/// What:
///     `get_high_word` returns the top 32 bits of an `f64` bit pattern as a `u32`;
///     its sibling `with_set_high_word` replaces that word.
/// Why:
///     The exponent extraction and final scaling use the high word of intermediate values to count powers of two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { getHighWord } from './mod.ts';
/// ```
use super::get_high_word;
/// Import the exponent scaler for the final `2^n` step.
/// What:
///     `scalbn` returns `x * 2^n` for an `f64` and `i32` exponent safely near the limits;
/// its sibling `scalbnf` is the single-precision test-only version.
/// Why:
///     After the polynomial computes the small exponential,
/// `pow` scales it by the integer exponent `n`;
/// `scalbn` handles subnormal results exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { scalbn } from './mod.ts';
/// ```
use super::scalbn;
/// Import the exact hardware square root for the `y = 0.5` fast path.
/// What:
///     `sqrt` is the parent module's `f64::sqrt` wrapper,
/// correctly rounded on every IEEE 754 target;
/// its sibling `sqrtf` is the 32-bit test-only version.
/// Why:
///     `pow(x, 0.5)` for positive `x` returns `sqrt(x)` directly to match the reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { sqrt } from './mod.ts';
/// ```
use super::sqrt;
/// Import the high-word writer for exponent normalization.
/// What:
///     `with_set_high_word` replaces the top 32 bits of an `f64` bit pattern,
/// leaving the low word unchanged;
/// its sibling `with_set_low_word` replaces the low word.
/// Why:
///     The reduction normalizes `ax` into `[1, 2)` by rewriting its high word and builds
///     the high part of `log(x)` the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { withSetHighWord } from './mod.ts';
/// ```
use super::with_set_high_word;
/// Import the low-word writer for two-part precision splits.
/// What:
///     `with_set_low_word` replaces the bottom 32 bits of an `f64` bit pattern (rounding it to a 32-bit-clean value);
/// its sibling `with_set_high_word` replaces the high word.
/// Why:
///     The algorithm splits `ss`,
/// `log`,
/// `p`,
/// and `y` into a rounded high part and a tail with this function so products keep more than 53 bits of accuracy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { withSetLowWord } from './mod.ts';
/// ```
use super::with_set_low_word;

/// What:
///     `BP` is the pair `[1.0, 1.5]`:
///     the two base offsets used to reduce `x` into `[sqrt(2)/2, sqrt(2)]` around 1.0 or 1.5.
///     Each is `f64` (64-bit float;
///     siblings `f32`,
///     `f128`) matching the double algorithm;
///     the 2-element array is indexed by the interval choice.
/// Why:
///     Choosing the nearer of 1.0 and 1.5 makes the reduced ratio `s = (x-bp)/(x+bp)` small,
///     so the log polynomial converges quickly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BP = [1.0, 1.5];
/// ```
const BP: [f64; 2] = [1.0, 1.5];
/// What:
///     `DP_H` is the high part of `log2(BP[k])` in the two-part table:
///     `0.0` for `k = 0` and about `0.58496` (`log2(1.5)`) for `k = 1`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double split.
/// Why:
///     The reduction expresses `log2(ax) = n + DP_H[k] + z_h + z_l`;
///     keeping the base offset's high part separately preserves the low bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DP_H = [0.0, 5.84962487220764160156e-01];
/// ```
const DP_H: [f64; 2] = [0.0, 5.84962487220764160156e-01]; /* 0x3fe2b803_40000000 */
/// What:
///     `DP_L` is the low tail of `log2(BP[k])`:
///     `0.0` for 1.0 and about `1.35004e-8` for 1.5.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double split.
/// Why:
///     Adding `DP_L[k]` to `z_l` recovers the bits of `log2(1.5)` lost when `DP_H` was
///     rounded to a 32-bit-clean double.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DP_L = [0.0, 1.35003920212974897128e-08];
/// ```
const DP_L: [f64; 2] = [0.0, 1.35003920212974897128e-08]; /* 0x3E4CFDEB, 0x43CFD006 */
/// What:
///     `TWO53` is `2^53 = 9007199254740992.0`,
///     the scale used to lift a subnormal `x` into the normal range before reading its exponent.
///     Its type `f64` (siblings `f32`,
///     `f128`) is the double constant `2^53`.
/// Why:
///     Multiplying a subnormal by `2^53` makes its exponent normal and the code subtracts 53 from the tracked power;
///     without it the exponent extraction would read zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TWO53 = 2 ** 53;
/// ```
const TWO53: f64 = 9007199254740992.0; /* 0x43400000_00000000 */
/// What:
///     `HUGE` is `1.0e300`,
///     an overflowing multiplier used to return infinity for overflow cases via `HUGE * HUGE`.
///     Its type `f64` (siblings `f32`,
///     `f128`) overflows to infinity when squared.
/// Why:
///     `pow` returns `HUGE * HUGE` (infinity) for overflow without needing an infinity literal,
///     matching the reference's result and sign handling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HUGE = 1.0e300;
/// ```
const HUGE: f64 = 1.0e300;
/// What:
///     `TINY` is `1.0e-300`,
///     an underflowing multiplier used to return zero for underflow cases via `TINY * TINY`.
///     Its type `f64` (siblings `f32`,
///     `f128`) underflows to zero when squared.
/// Why:
///     `pow` returns `TINY * TINY` (zero) for underflow with the right sign.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TINY = 1.0e-300;
/// ```
const TINY: f64 = 1.0e-300;

// poly coefs for (3/2)*(log(x)-2s-2/3*s**3:
/// What:
///     `L1` is the first coefficient of the `log` polynomial in `(3/2)*(log(x) - 2s - 2/3*s^3)`,
///     about `0.6`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     The reduced logarithm uses `s = (x-bp)/(x+bp)` and this six-term polynomial to
///     approximate `log(x)` to extra precision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const L1 = 5.99999999999994648725e-01;
/// ```
const L1: f64 = 5.99999999999994648725e-01; /* 0x3fe33333_33333303 */
/// What:
///     `L2` is the second `log` polynomial coefficient,
///     about `3/7`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     It is the `s^2` term of the six-term log polynomial.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const L2 = 4.28571428578550184252e-01;
/// ```
const L2: f64 = 4.28571428578550184252e-01; /* 0x3fdb6db6_db6fabff */
/// What:
///     `L3` is the third `log` polynomial coefficient,
///     about `1/3`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     It is the `s^3` term of the log polynomial.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const L3 = 3.33333329818377432918e-01;
/// ```
const L3: f64 = 3.33333329818377432918e-01; /* 0x3fd55555_518f264d */
/// What:
///     `L4` is the fourth `log` polynomial coefficient,
///     about `3/11`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     It is the `s^4` term of the log polynomial.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const L4 = 2.72728123808534006489e-01;
/// ```
const L4: f64 = 2.72728123808534006489e-01; /* 0x3fd17460_a91d4101 */
/// What:
///     `L5` is the fifth `log` polynomial coefficient,
///     about `3/13`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     It is the `s^5` term of the log polynomial.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const L5 = 2.30660745775561754067e-01;
/// ```
const L5: f64 = 2.30660745775561754067e-01; /* 0x3fcd864a_93c9db65 */
/// What:
///     `L6` is the sixth and last `log` polynomial coefficient,
///     about `3/15`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     It completes the six-term log polynomial to the recorded accuracy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const L6 = 2.06975017800338417784e-01;
/// ```
const L6: f64 = 2.06975017800338417784e-01; /* 0x3fca7e28_4a454eef */
/// What:
///     `P1` is the first coefficient of the rational correction for `e^z`,
///     about `1/6`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     The final `2^(n+y')` step uses `1 + 2p/(2-c)` with the same degree-5 polynomial
///     as `exp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const P1 = 1.66666666666666019037e-01;
/// ```
const P1: f64 = 1.66666666666666019037e-01; /* 0x3fc55555_5555553e */
/// What:
///     `P2` is the second exponential correction coefficient,
///     about `-1/360`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     It is the `z^2` term of the rational exponential polynomial.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const P2 = -2.77777777770155933842e-03;
/// ```
const P2: f64 = -2.77777777770155933842e-03; /* 0xbf66c16c_16bebd93 */
/// What:
///     `P3` is the third exponential coefficient,
///     about `1/15120`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     It is the `z^3` term of the rational exponential polynomial.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const P3 = 6.61375632143793436117e-05;
/// ```
const P3: f64 = 6.61375632143793436117e-05; /* 0x3f11566a_af25de2c */
/// What:
///     `P4` is the fourth exponential coefficient,
///     about `-1/604800`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     It is the `z^4` term of the rational exponential polynomial.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const P4 = -1.65339022054652515390e-06;
/// ```
const P4: f64 = -1.65339022054652515390e-06; /* 0xbebbbd41_c5d26bf1 */
/// What:
///     `P5` is the fifth and last exponential coefficient,
///     about `1/24192000`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision fit.
/// Why:
///     It completes the degree-5 polynomial for the final `e^z` step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const P5 = 4.13813679705723846039e-08;
/// ```
const P5: f64 = 4.13813679705723846039e-08; /* 0x3e663769_72bea4d0 */
/// What:
///     `LG2` is `ln(2)` rounded to double (about `0.6931471805599453`).
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps full double precision.
/// Why:
///     The final step forms `e^(y' ln2)` by splitting `ln 2` into `LG2_H + LG2_L` and multiplying by this full value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LG2 = Math.LN2;
/// ```
const LG2: f64 = 6.93147180559945286227e-01; /* 0x3fe62e42_fefa39ef */
/// What:
///     `LG2_H` is the high 24-bit part of `ln(2)` (about `0.6931471824645996`),
///     used so the product with a small `y'` stays exact before adding `LG2_L`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the split.
/// Why:
///     `t * LG2_H` is exact when `t` is 12-bit clean,
///     letting the tail `LG2_L` hold the low bits of the exponent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LG2_H = 6.93147182464599609375e-01;
/// ```
const LG2_H: f64 = 6.93147182464599609375e-01; /* 0x3fe62e43_00000000 */
/// What:
///     `LG2_L` is the low tail `ln(2) - LG2_H` (about `-1.90465e-9`).
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the tail's precision.
/// Why:
///     Adding `t * LG2_L` recovers the low bits lost when `LG2_H` was truncated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LG2_L = -1.90465429995776804525e-09;
/// ```
const LG2_L: f64 = -1.90465429995776804525e-09; /* 0xbe205c61_0ca86c39 */
/// What:
///     `OVT` is `-(1024 - log2(overflow + 0.5ulp))`,
///     about `8.0086e-17`,
///     a tiny threshold offset used in the overflow/underflow checks of `z`.
///     Its type `f64` (siblings `f32`,
///     `f128`) matches the `z` arithmetic.
/// Why:
///     `p_l + OVT > z - p_h` decides whether the exact product exceeds the rounding boundary by this margin,
///     matching the reference's overflow boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const OVT = 8.0085662595372944372e-017;
/// ```
const OVT: f64 = 8.0085662595372944372e-017; /* -(1024-log2(ovfl+.5ulp)) */
/// What:
///     `CP` is `2 / (3 * ln 2)`,
///     about `0.9617967`,
///     the scaling constant that combines the log polynomial (which carries a factor 3/2) with base 2.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps double precision.
/// Why:
///     `z_h = CP_H * p_h` and `z_l = CP_L*p_h + p_l*CP + DP_L[k]` form `log2(ax)` in two parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CP = 9.61796693925975554329e-01;
/// ```
const CP: f64 = 9.61796693925975554329e-01; /* 0x3feec709_dc3a03fd =2/(3ln2) */
/// What:
///     `CP_H` is the high 24-bit part of `CP` (about `0.9617967009544373`).
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the split.
/// Why:
///     Multiplying the 24-bit-clean `p_h` by `CP_H` is exact,
///     and `CP_L` carries the tail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CP_H = 9.61796700954437255859e-01;
/// ```
const CP_H: f64 = 9.61796700954437255859e-01; /* 0x3feec709_e0000000 =(float)cp */
/// What:
///     `CP_L` is the low tail `CP - CP_H` (about `-7.02846e-9`).
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the tail's precision.
/// Why:
///     It recovers the low bits of `log2(ax)` when `p_h` is multiplied by the constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CP_L = -7.02846165095275826516e-09;
/// ```
const CP_L: f64 = -7.02846165095275826516e-09; /* 0xbe3e2fe0_145b01f5 =tail of cp_h*/
/// What:
///     `IVLN2` is `1 / ln 2` (about `1.4426950408889634`),
///     the direct scale from natural log base to power of two.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps double precision.
/// Why:
///     The huge-exponent branch computes `log(x)` by a short series and multiplies by
///     `IVLN2` (split into `IVLN2_H` and `IVLN2_L`) to get `log2(x)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IVLN2 = 1 / Math.LN2;
/// ```
const IVLN2: f64 = 1.44269504088896338700e+00; /* 0x3ff71547_652b82fe =1/ln2 */
/// What:
///     `IVLN2_H` is the high 21-bit part of `IVLN2` (about `1.4426950216293335`).
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the split.
/// Why:
///     `t * IVLN2_H` is exact for the small 20-bit difference `t = ax - 1`,
///     and `IVLN2_L` carries the tail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IVLN2_H = 1.44269502162933349609e+00;
/// ```
const IVLN2_H: f64 = 1.44269502162933349609e+00; /* 0x3ff71547_60000000 =24b 1/ln2*/
/// What:
///     `IVLN2_L` is the low tail `IVLN2 - IVLN2_H` (about `1.92596e-8`).
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the tail's precision.
/// Why:
///     Adding `t * IVLN2_L` recovers the low bits of the huge-branch `log2(x)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const IVLN2_L = 1.92596299112661746887e-08;
/// ```
const IVLN2_L: f64 = 1.92596299112661746887e-08; /* 0x3e54ae0b_f85ddf44 =1/ln2 tail*/

/// What:
///     `pow(x, y)` returns `x` raised to the power `y` as an `f64`
///     (64-bit float;
///     siblings `f32`,
///     `f128`).
///     It handles the standard special values
///     (zero,
///     one,
///     infinity,
///     NaN,
///     integer exponents on negative bases) first,
///     then splits `log2(x)` and `y*log2(x)` into extra-precision parts and finally computes
///     `2^n * e^y'` with the same rational polynomial as `exp`.
/// Why:
///     `powers.rs` builds the decoder's power tables with it and `decode/requantize.rs`
///     uses it as its fallback and test reference;
///     the deterministic rounding keeps a song's samples equal on every computer.
///     A worked example:
///     `pow(2.0, 4.0/3.0)` splits `log2(2) = 1`,
///     `y' = 1/3` and returns `2 * e^(1/3 ln 2)` about `2.5198420997897464`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pow(x: number, y: number): number {
///   handle x**0, 1**y, NaN/Inf and y = ±1, ±2, 0.5 special cases;
///   if (x < 0) determine if y is an odd/even integer;
///   if (|y| > 2^31) handle overflow/underflow or short-log case;
///   else reduce ax into [sqrt(2)/2, sqrt(2)] around 1.0/1.5 and compute log2(ax) in two parts;
///   multiply by y in two parts; overflow/underflow check;
///   compute 2^(n + y') via rational exp polynomial; scale by 2^n;
/// }
/// ```
pub(crate) fn pow(
    x: f64,
    y: f64,
) -> f64 {
    // What:     `t1` and `t2` hold the two-part `log2(x)` and later the two-part product
    //           `y * log2(x)`; each is `f64` (64-bit float, siblings `f32`, `f128`).
    // Why:      Keeping a high part and a correction tail gives the reduction extra bits
    //           of accuracy before the final exponential polynomial.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let t1: number, t2: number;
    // ```
    let t1: f64;
    let t2: f64;

    // What:     `hx, lx` are the high and low 32-bit words of `x`; `hy, ly` those of `y`.
    //           `hx`, `hy` are signed `i32` (so the sign bit shows) and `lx`, `ly` unsigned `u32`.
    // Why:      The special-case and sign tests work directly on IEEE 754 exponent and
    //           mantissa words, and the signed words detect negative bases and exponents.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [hx, lx] = splitBits64(x);
    // const [hy, ly] = splitBits64(y);
    // ```
    let (hx, lx): (i32, u32) = ((x.to_bits() >> 32) as i32, x.to_bits() as u32);
    let (hy, ly): (i32, u32) = ((y.to_bits() >> 32) as i32, y.to_bits() as u32);

    // What:     `ix` and `iy` are the magnitudes of `x` and `y` (sign bit masked off).
    // Why:      All range thresholds are compared on magnitude, while the sign words stay
    //           available for the odd/even-integer logic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let ix = hx & 0x7fffffff;
    // const iy = hy & 0x7fffffff;
    // ```
    let mut ix: i32 = hx & 0x7fffffff_i32;
    let iy: i32 = hy & 0x7fffffff_i32;

    // What:     `((iy as u32) | ly) == 0` tests whether `y` is exactly zero (both words
    //           zero except the sign bit); the result is `1.0` even for a NaN base.
    // Why:      The standard defines `x**0 = 1` for every `x`, including NaN.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ((iy | ly) === 0) return 1.0;
    // ```
    /* x**0 = 1, even if x is NaN */
    if ((iy as u32) | ly) == 0 {
        return 1.0;
    }

    // What:     `hx == 0x3ff00000 && lx == 0` tests for `x == 1.0`; the result is `1.0`
    //           even if `y` is NaN.
    // Why:      `1**y = 1` for every `y`, including NaN.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (hx === 0x3ff00000 && lx === 0) return 1.0;
    // ```
    /* 1**y = 1, even if y is NaN */
    if hx == 0x3ff00000 && lx == 0 {
        return 1.0;
    }

    // What:     The four conditions detect NaN in `x` or `y` (exponent all ones and a
    //           nonzero mantissa); a NaN input returns `x + y` (a NaN).
    // Why:      Any NaN operand must produce NaN.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isNaN(x) || isNaN(y)) return x + y;
    // ```
    /* NaN if either arg is NaN */
    if ix > 0x7ff00000
        || (ix == 0x7ff00000 && lx != 0)
        || iy > 0x7ff00000
        || (iy == 0x7ff00000 && ly != 0)
    {
        return x + y;
    }

    // What:     `yisint` records whether `y` is an integer and its parity:
    //           0 = not an integer, 1 = an odd integer, 2 = an even integer.
    // Why:      Negative bases need to know whether a negative base raised to `y` is real
    //           (integer) and its sign (odd/even); the later branches use `yisint`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let yisint = 0; // 0 non-int, 1 odd int, 2 even int
    // ```
    /* determine if y is an odd int when x < 0
     * yisint = 0       ... y is not an integer
     * yisint = 1       ... y is an odd int
     * yisint = 2       ... y is an even int
     */
    let mut yisint: i32 = 0;
    // What:     `k` and `j` are temporaries for exponent and mantissa shifts in the
    //           integer-parity test and later for the power-of-two exponent.
    // Why:      Keeping them at function scope matches the original variable order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let k: number, j: number;
    // ```
    let mut k: i32;
    let mut j: i32;
    // What:     `hx < 0` means `x` is negative; the nested branches inspect `y`'s mantissa
    //           to decide whether it is an integer and odd/even.
    //           `iy >= 0x43400000` means `|y| >= 2^52` (automatically an even integer);
    //           `iy >= 0x3ff00000` means `|y| >= 1` and the mantissa bits are checked.
    // Why:      The parity decides both whether a negative base yields NaN and the sign of
    //           the result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (x < 0) {
    //   if (iy >= 0x43400000) yisint = 2;
    //   else if (iy >= 0x3ff00000) { /* check mantissa integer and parity */ }
    // }
    // ```
    if hx < 0 {
        // What:     `iy >= 0x43400000` (high word of `2^52`) means `|y|` is at least 2^52,
        //           where every representable double is an even integer: `yisint = 2`.
        // Why:      No fractional bits exist above 2^52, so `y` is even.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (iy >= 0x43400000) yisint = 2;
        // ```
        if iy >= 0x43400000 {
            yisint = 2; /* even integer y */
        } else if iy >= 0x3ff00000 {
            // What:     `k` is the binary exponent of `y`; its mantissa below is shifted
            //           to check whether any fractional bits remain.
            // Why:      The shift amount depends on the exponent.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // k = (iy >>> 20) - 0x3ff;
            // ```
            k = (iy >> 20) - 0x3ff; /* exponent */

            // What:     For exponents `k > 20`, `j` shifts the high mantissa word `ly` down
            //           to the integer bits; shifting it back tests for zero fraction and
            //           `yisint = 2 - (j & 1)` records odd (1) or even (2).
            // Why:      This detects integer exponents in the high mantissa word.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (k > 20) { j = ly >>> (52 - k); if ((j << (52 - k)) === ly) yisint = 2 - (j & 1); }
            // ```
            if k > 20 {
                j = (ly >> (52 - k)) as i32;

                if (j << (52 - k)) == (ly as i32) {
                    yisint = 2 - (j & 1);
                }
            } else if ly == 0 {
                // What:     For `k <= 20` with a zero low word, the integer bits are in
                //           `iy`; shifting them down tests integrality and parity.
                // Why:      This handles smaller integer exponents.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // else if (ly === 0) { j = iy >> (20 - k); if ((j << (20 - k)) === iy) yisint = 2 - (j & 1); }
                // ```
                j = iy >> (20 - k);

                if (j << (20 - k)) == iy {
                    yisint = 2 - (j & 1);
                }
            }
        }
    }

    // What:     `ly == 0` means `y` has no low-word fraction bits; inside it the code
    //           special-cases `y = ±inf` (`iy == 0x7ff00000`), `y = ±1`
    //           (`iy == 0x3ff00000`), `y = 2` (`hy == 0x40000000`) and `y = 0.5`
    //           (`hy == 0x3fe00000` for `x >= 0` returning `sqrt(x)`).
    // Why:      These common exponents have exact results that must match the standard
    //           without going through the general logarithm/exponential path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ly === 0) {
    //   if (y === ±Infinity) return ...;
    //   if (y === ±1) return hy >= 0 ? x : 1/x;
    //   if (y === 2) return x * x;
    //   if (y === 0.5 && x >= 0) return sqrt(x);
    // }
    // ```
    if ly == 0 {
        /* special value of y */
        // What:     `iy == 0x7ff00000` is `y = ±inf`; the nested expression implements the
        //           standard's table: `(-1)^±inf = 1`, `|x| > 1` gives `y` or `0`, and
        //           `|x| < 1` gives `0` or `-y` according to the sign of `y`.
        // Why:      Infinite exponents have exact limits that must not take the log path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (iy === 0x7ff00000) { ... return ...; }
        // ```
        if iy == 0x7ff00000 {
            /* y is +-inf */

            // What:     The tail expression returns the ±infinity rule result:
            //           `x == -1` gives 1, `|x| >= 1` gives `y` or 0 by `hy` sign,
            //           `|x| < 1` gives 0 or `-y` by `hy` sign.
            // Why:      It is the standard's `pow` table for infinite exponents.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return ((ix - 0x3ff00000) | lx) === 0 ? 1.0
            //   : ix >= 0x3ff00000 ? (hy >= 0 ? y : 0.0)
            //   : (hy >= 0 ? 0.0 : -y);
            // ```
            return if ((ix - 0x3ff00000) | (lx as i32)) == 0 {
                /* (-1)**+-inf is 1 */
                1.0
            } else if ix >= 0x3ff00000 {
                /* (|x|>1)**+-inf = inf,0 */
                if hy >= 0 { y } else { 0.0 }
            } else {
                /* (|x|<1)**+-inf = 0,inf */
                if hy >= 0 { 0.0 } else { -y }
            };
        }

        // What:     `iy == 0x3ff00000` with zero low word is `y = ±1`; returns `x` for
        //           +1 and `1.0 / x` for -1.
        // Why:      `x**1 = x` and `x**-1 = 1/x` exactly, without polynomial work.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (iy === 0x3ff00000) return hy >= 0 ? x : 1.0 / x;
        // ```
        if iy == 0x3ff00000 {
            /* y is +-1 */
            return if hy >= 0 { x } else { 1.0 / x };
        }

        // What:     `hy == 0x40000000` is `y = 2`; returns `x * x`.
        // Why:      Squaring is one multiply with correct rounding.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (hy === 0x40000000) return x * x;
        // ```
        if hy == 0x40000000 {
            /* y is 2 */
            return x * x;
        }

        // What:     `hy == 0x3fe00000` is `y = 0.5`; for non-negative `x` returns
        //           `sqrt(x)` directly.
        // Why:      The square root is correctly rounded and matches `pow(x, 0.5)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (hy === 0x3fe00000 && hx >= 0) return sqrt(x);
        // ```
        if hy == 0x3fe00000 {
            /* y is 0.5 */
            if hx >= 0 {
                /* x >= +0 */
                return sqrt(x);
            }
        }
    }

    // What:     `ax` is `|x|`; `fabs(x)` clears the sign bit.
    // Why:      The logarithm and reduction work on the magnitude; the sign of the result
    //           is handled separately by `hx`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let ax = Math.abs(x);
    // ```
    let mut ax: f64 = fabs(x);
    // What:     `lx == 0` means `x` has no low-word fraction bits; for `x` equal to
    //           `±0`, `±inf` or `±1` (`ix == 0x7ff00000`, `0`, or `0x3ff00000`), the code
    //           computes the special result: start `z = ax`, invert if `hy < 0`, then for
    //           negative `x` return NaN if non-integer `y`, `-z` if odd integer.
    // Why:      These bases have exact rules (`0^y`, `inf^y`, `(-1)^y`) that bypass the
    //           logarithm path (which cannot take log of zero or negative).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (lx === 0 && (ix === 0x7ff00000 || ix === 0 || ix === 0x3ff00000)) {
    //   let z = ax; if (hy < 0) z = 1/z;
    //   if (hx < 0) { if (y non-integer) z = NaN; else if (odd y) z = -z; }
    //   return z;
    // }
    // ```
    if lx == 0 {
        /* special value of x */
        if ix == 0x7ff00000 || ix == 0 || ix == 0x3ff00000 {
            /* x is +-0,+-inf,+-1 */
            // What:     `z` starts as `|x|` and becomes `1/|x|` when `hy < 0`.
            // Why:      Inverting the base handles a negative exponent for these exact bases.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let z = ax; if (hy < 0) z = 1.0 / z;
            // ```
            let mut z: f64 = ax;

            if hy < 0 {
                /* z = (1/|x|) */
                z = 1.0 / z;
            }

            // What:     For negative `x`, non-integer `y` produces `(z - z)/(z - z)` (NaN),
            //           odd-integer `y` negates `z`, and even-integer `y` leaves it positive.
            // Why:      The sign rules for negative bases follow parity `yisint`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (hx < 0) { if (((ix - 0x3ff00000) | yisint) === 0) z = NaN; else if (yisint === 1) z = -z; }
            // ```
            if hx < 0 {
                if ((ix - 0x3ff00000) | yisint) == 0 {
                    z = (z - z) / (z - z); /* (-1)**non-int is NaN */
                } else if yisint == 1 {
                    z = -z; /* (x<0)**odd = -(|x|**odd) */
                }
            }

            // What:     The tail returns the computed `z`.
            // Why:      This is the exact result for zero, infinite and ±1 bases.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return z;
            // ```
            return z;
        }
    }

    // What:     `s` starts at `+1.0` and becomes `-1.0` for a negative base with an odd
    //           integer exponent; a negative base with non-integer exponent returns NaN.
    // Why:      This carries the sign of the final result independently of the magnitude
    //           logarithm.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let s = 1.0;
    // if (hx < 0) { if (yisint === 0) return NaN; if (yisint === 1) s = -1.0; }
    // ```
    let mut s: f64 = 1.0; /* sign of result */
    if hx < 0 {
        if yisint == 0 {
            /* (x<0)**(non-int) is NaN */
            return (x - x) / (x - x);
        }

        if yisint == 1 {
            /* (x<0)**(odd int) */
            s = -1.0;
        }
    }

    // What:     `iy > 0x41e00000` means `|y| > 2^31`; inside it, if `|y| > 2^64`
    //           (`iy > 0x43f00000`) the result is immediate overflow or underflow; otherwise
    //           for `x` not within `2^-20` of one the result is also immediate. Close to one,
    //           a short series `t - t^2/2 + t^3/3 - t^4/4` computes `log(x)` with `t = ax-1`
    //           (which has 20 trailing zero bits), then `IVLN2` scales it.
    // Why:      For huge exponents the reduced logarithm loses too many bits; this special
    //           branch uses the small `t` directly and decides overflow/underflow early.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (|y| > 2**31) {
    //   if (|y| > 2**64 || |x-1| large) return overflow/underflow;
    //   const t = ax - 1; ... t1, t2 = log2(ax) in two parts;
    // }
    // ```
    /* |y| is HUGE */
    if iy > 0x41e00000 {
        /* if |y| > 2**31 */
        // What:     For `|y| > 2^64`, `x <= 1 - 2^-20` overflows to `HUGE*HUGE` or underflows
        //           to `TINY*TINY` depending on `hy`, and `x >= 1` does the opposite.
        // Why:      The exponent is far too large for `x` near anything but exactly one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (|y| > 2**64) { if (x <= 1-2^-20) return hy < 0 ? Infinity : 0; if (x >= 1) return hy > 0 ? Infinity : 0; }
        // ```
        if iy > 0x43f00000 {
            /* if |y| > 2**64, must o/uflow */
            if ix <= 0x3fefffff {
                return if hy < 0 { HUGE * HUGE } else { TINY * TINY };
            }

            if ix >= 0x3ff00000 {
                return if hy > 0 { HUGE * HUGE } else { TINY * TINY };
            }
        }

        // What:     For `x < 1` (`ix < 0x3fefffff`), the result overflows or underflows
        //           with sign `s`; for `x > 1` (`ix > 0x3ff00000`) the opposite.
        // Why:      These bases are not close enough to one for the short-log branch, and
        //           huge `y` magnifies the difference past the representable range.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (ix < 0x3fefffff) return hy < 0 ? s*Infinity : s*0;
        // if (ix > 0x3ff00000) return hy > 0 ? s*Infinity : s*0;
        // ```
        /* over/underflow if x is not close to one */
        if ix < 0x3fefffff {
            return if hy < 0 {
                s * HUGE * HUGE
            } else {
                s * TINY * TINY
            };
        }
        if ix > 0x3ff00000 {
            return if hy > 0 {
                s * HUGE * HUGE
            } else {
                s * TINY * TINY
            };
        }

        // What:     For `|1 - x| <= 2^-20`, `t = ax - 1` has at most 20 significant bits;
        //           `w` approximates the quadratic/cubic/quartic tail
        //           `t^2*(0.5 - t*(1/3 - t/4))`, `u` and `v` split `t * IVLN2` into high
        //           and low, and `t1`/`t2` store the two-part `log2(ax)`.
        // Why:      `t`'s trailing zeros let the small `log(1+t)` series stay exact enough
        //           for the huge-exponent branch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const t = ax - 1;
        // const w = t*t*(0.5 - t*(1/3 - t*0.25));
        // const u = IVLN2_H * t; const v = t * IVLN2_L - w * IVLN2;
        // t1 = withSetLowWord(u + v, 0); t2 = v - (t1 - u);
        // ```
        /* now |1-x| is TINY <= 2**-20, suffice to compute
        log(x) by x-x^2/2+x^3/3-x^4/4 */
        let t: f64 = ax - 1.0; /* t has 20 trailing zeros */
        let w: f64 = (t * t) * (0.5 - t * (0.3333333333333333333333 - t * 0.25));
        let u: f64 = IVLN2_H * t; /* ivln2_h has 21 sig. bits */
        let v: f64 = t * IVLN2_L - w * IVLN2;
        // What:     `t1` is `u + v` rounded to a 32-bit-clean low word and `t2` is the
        //           leftover `v - (t1 - u)`.
        // Why:      The split gives `t * log2(x)` in two parts for the following multiply by
        //           `y`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // t1 = withSetLowWord(u + v, 0); t2 = v - (t1 - u);
        // ```
        t1 = with_set_low_word(u + v, 0);
        t2 = v - (t1 - u);
    } else {
        // What:     The normal branch computes `n` (the integer power-of-two exponent of
        //           `ax`), `table_index` (which of BP[0]/BP[1] is used), and two-part locals
        //           for `log2(ax)`.
        // Why:      The branch reduces `ax` into `[sqrt(2)/2, sqrt(2)]` and computes
        //           `log2(ax) = n + DP_H[table_index] + z_h + z_l` in two-precision pairs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let n = 0; // and the local two-part variables
        // ```
        // double ss,s2,s_h,s_l,t_h,t_l;
        let mut n: i32 = 0;

        // What:     For a subnormal `ax` (`ix < 0x00100000`), multiply by `TWO53` (`2^53`),
        //           subtract 53 from `n`, and reload `ix` from the scaled high word.
        // Why:      Normalizing the subnormal exposes its exponent for the reduction below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (ix < 0x00100000) { ax *= TWO53; n -= 53; ix = getHighWord(ax); }
        // ```
        if ix < 0x00100000 {
            /* take care subnormal number */
            ax *= TWO53;
            n -= 53;
            ix = get_high_word(ax) as i32;
        }

        // What:     `n += (ix >> 20) - 0x3ff` extracts the integer exponent of `ax`;
        //           `j = ix & 0x000fffff` takes the fraction bits, and `ix = j | 0x3ff00000`
        //           sets the exponent to 1 so `ax` lies in `[1, 2)`.
        // Why:      The reduction needs the value normalized near 1.0 or 1.5 and the exponent
        //           stored separately in `n`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // n += (ix >>> 20) - 0x3ff; j = ix & 0x000fffff; ix = j | 0x3ff00000;
        // ```
        n += (ix >> 20) - 0x3ff;
        j = ix & 0x000fffff;

        // What:     `table_index` is chosen by the mantissa bits: `j <= 0x3988E` picks 0
        //           (`bp = 1.0`, below `sqrt(3/2)`), `j < 0xBB67A` picks 1 (`bp = 1.5`,
        //           below `sqrt(3)`), and the top range re-centers at 1.0 with `n += 1` and
        //           `ix -= 0x00100000` so `ax` rounds to 2 with bp 1.0.
        // Why:      Choosing the nearer of 1.0 and 1.5 keeps the ratio
        //           `|(x-bp)/(x+bp)| <= 0.1716` for the log polynomial.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let tableIndex;
        // if (j <= 0x3988E) tableIndex = 0;
        // else if (j < 0xBB67A) tableIndex = 1;
        // else { tableIndex = 0; n += 1; ix -= 0x00100000; }
        // ```
        /* determine interval */
        let table_index: i32;
        ix = j | 0x3ff00000; /* normalize ix */
        if j <= 0x3988E {
            /* |x|<sqrt(3/2) */
            table_index = 0;
        } else if j < 0xBB67A {
            /* |x|<sqrt(3)   */
            table_index = 1;
        } else {
            /* |x|>=sqrt(3) */
            table_index = 0;
            n += 1;
            ix -= 0x00100000;
        }
        // What:     `ax = with_set_high_word(ax, ix as u32)` writes the normalized exponent
        //           word back into `ax`, making it the chosen interval's base.
        // Why:      The normalized `ax` is the value the polynomial approximation starts from.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ax = withSetHighWord(ax, ix);
        // ```
        ax = with_set_high_word(ax, ix as u32);

        // What:     `u = ax - bp[k]`, `v = 1/(ax + bp[k])`, `ss = u*v` computes
        //           `s = (x - bp)/(x + bp)` for the chosen base `bp = BP[table_index]`;
        //           `s_h` is `ss` rounded to a 32-bit-clean low word.
        // Why:      `log(x/bp) = 2 atanh(s) ≈ 2s + 2/3 s^3 + ...`; `s_h` and `s_l` below
        //           split the small ratio into two parts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const u = ax - BP[tableIndex]; const v = 1.0 / (ax + BP[tableIndex]);
        // const ss = u * v; const s_h = withSetLowWord(ss, 0);
        // ```
        /* compute ss = s_h+s_l = (x-1)/(x+1) or (x-1.5)/(x+1.5) */
        let u: f64 = ax - i!(BP, table_index as usize); /* bp[0]=1.0, bp[1]=1.5 */
        let v: f64 = 1.0 / (ax + i!(BP, table_index as usize));
        let ss: f64 = u * v;
        let s_h = with_set_low_word(ss, 0);

        // What:     `t_h` builds the high part of `ax + bp[k]` from the exponent/mantissa
        //           bits of `ix` and `table_index`; `t_l = ax - (t_h - bp[k])` is its tail,
        //           and `s_l = v*((u - s_h*t_h) - s_h*t_l)` is the low part of `ss`.
        // Why:      This keeps `s = (ax-bp)/(ax+bp)` in two parts (`s_h + s_l`) for the
        //           polynomial at extra precision.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const t_h = withSetHighWord(0, ((ix >>> 1) | 0x20000000) + 0x00080000 + (tableIndex << 18));
        // const t_l = ax - (t_h - BP[tableIndex]);
        // const s_l = v * ((u - s_h * t_h) - s_h * t_l);
        // ```
        /* t_h=ax+bp[k] High */
        let t_h: f64 = with_set_high_word(
            0.0,
            ((ix as u32 >> 1) | 0x20000000) + 0x00080000 + ((table_index as u32) << 18),
        );
        let t_l: f64 = ax - (t_h - i!(BP, table_index as usize));
        let s_l: f64 = v * ((u - s_h * t_h) - s_h * t_l);

        // What:     `s2` is `ss*ss`, `r` evaluates the six-term polynomial
        //           `s2^2*(L1 + s2*(L2 + ... + s2*L6))` plus `s_l*(s_h + ss)`;
        //           `high_sq = s_h*s_h`, `rounded_hi = round32(3 + high_sq + r)` and
        //           `rounded_lo = r - ((rounded_hi - 3) - high_sq)`.
        // Why:      This computes `log(x) = 2s + s*R` in a high part with a tail, the first
        //           half of `log2(x)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let s2 = ss*ss;
        // let r = s2*s2*(L1 + s2*(L2 + s2*(L3 + s2*(L4 + s2*(L5 + s2*L6))))) + s_l*(s_h+ss);
        // const high_sq = s_h*s_h; const rounded_hi = withSetLowWord(3 + high_sq + r, 0);
        // const rounded_lo = r - ((rounded_hi - 3) - high_sq);
        // ```
        /* compute log(ax) */
        let s2: f64 = ss * ss;
        let mut r: f64 = s2 * s2 * (L1 + s2 * (L2 + s2 * (L3 + s2 * (L4 + s2 * (L5 + s2 * L6)))));
        r += s_l * (s_h + ss);
        let high_sq: f64 = s_h * s_h;
        let rounded_hi: f64 = with_set_low_word(3.0 + high_sq + r, 0);
        let rounded_lo: f64 = r - ((rounded_hi - 3.0) - high_sq);

        // What:     `scaled_hi = s_h*rounded_hi` and
        //           `scaled_lo = s_l*rounded_hi + rounded_lo*ss` multiply the two-part `s`
        //           by the two-part `rounded` value.
        // Why:      This forms `log(x)` in two parts before scaling by `2/(3 ln 2)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const scaled_hi = s_h * rounded_hi; const scaled_lo = s_l * rounded_hi + rounded_lo * ss;
        // ```
        /* u+v = ss*(1+...) */
        let scaled_hi: f64 = s_h * rounded_hi;
        let scaled_lo: f64 = s_l * rounded_hi + rounded_lo * ss;

        // What:     `p_h` is `scaled_hi + scaled_lo` rounded and `p_l` the tail.
        // Why:      This forms `log(x)` in two parts before scaling by `2/(3 ln 2)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const p_h = withSetLowWord(scaled_hi + scaled_lo, 0); const p_l = scaled_lo - (p_h - scaled_hi);
        // ```
        /* 2/(3log2)*(ss+...) */
        let p_h: f64 = with_set_low_word(scaled_hi + scaled_lo, 0);
        let p_l = scaled_lo - (p_h - scaled_hi);
        // What:     `z_h = CP_H*p_h` and `z_l = CP_L*p_h + p_l*CP + DP_L[table_index]`
        //           scale the two-part log by `2/(3 ln 2)` and add the base's table tail.
        // Why:      This produces the low part of `log2(ax)` with the chosen base offset.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const z_h = CP_H * p_h; const z_l = CP_L * p_h + p_l * CP + DP_L[tableIndex];
        // ```
        let z_h: f64 = CP_H * p_h; /* cp_h+cp_l = 2/(3*log2) */
        let z_l: f64 = CP_L * p_h + p_l * CP + i!(DP_L, table_index as usize);

        // What:     `t` is `n` as a double; `t1` is
        //           `round32((z_h + z_l) + DP_H[table_index] + t)` and `t2` is the tail
        //           `z_l - (((t1 - t) - DP_H) - z_h)`.
        // Why:      This completes `log2(ax) = n + DP_H[k] + z_h + z_l` in two parts; the
        //           carefully ordered subtraction keeps the exponent and table offset bits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const t = n;
        // t1 = withSetLowWord((z_h + z_l) + DP_H[tableIndex] + t, 0);
        // t2 = z_l - (((t1 - t) - DP_H[tableIndex]) - z_h);
        // ```
        /* log2(ax) = (ss+..)*2/(3*log2) = n + dp_h + z_h + z_l */
        let t: f64 = n as f64;
        t1 = with_set_low_word(((z_h + z_l) + i!(DP_H, table_index as usize)) + t, 0);
        t2 = z_l - (((t1 - t) - i!(DP_H, table_index as usize)) - z_h);
    }

    // What:     `y1 = with_set_low_word(y, 0)` splits `y` into a 32-bit-clean high part
    //           `y1` and its tail `y - y1`; `p_l = (y - y1)*t1 + y*t2`, `p_h = y1*t1`,
    //           and `z = p_l + p_h` multiply `y` by the two-part `log2(x)`.
    // Why:      `y * log2(x)` must keep the low bits of both factors before the final
    //           exponential.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const y1 = withSetLowWord(y, 0);
    // const p_l = (y - y1) * t1 + y * t2; let p_h = y1 * t1; const z = p_l + p_h;
    // ```
    /* split up y into y1+y2 and compute (y1+y2)*(t1+t2) */
    let y1: f64 = with_set_low_word(y, 0);
    let p_l: f64 = (y - y1) * t1 + y * t2;
    let mut p_h: f64 = y1 * t1;
    let z: f64 = p_l + p_h;
    // What:     `high` is the high 32-bit word of `z` (signed `i32`) and `low_bits` its low
    //           word as `i32`, used to detect overflow (`z >= 1024`) and underflow
    //           (`z <= -1075`).
    // Why:      The exact overflow/underflow boundary needs both words of `z` and the
    //           `p_l` tail; comparing raw exponent words is the reference's fast check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let high = (float64Bits(z) >> 32) | 0; const lowBits = float64Bits(z) | 0;
    // ```
    let mut high: i32 = (z.to_bits() >> 32) as i32;
    let low_bits: i32 = z.to_bits() as i32;
    // let (j, i): (i32, i32) = ((z.to_bits() >> 32) as i32, z.to_bits() as i32);

    // What:     `0x40900000` is the high word of `1024.0`; if `z > 1024` (or exactly with
    //           the tail past `OVT`) return `s * HUGE * HUGE` (signed infinity).
    // Why:      `2^z` overflows once `z` exceeds 1024; the `OVT` check catches the boundary
    //           case where `p_l + OVT > z - p_h`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (high >= 0x40900000) { if (z > 1024) return s*Infinity; if (p_l + OVT > z - p_h) return s*Infinity; }
    // ```
    if high >= 0x40900000 {
        /* z >= 1024 */
        if (high - 0x40900000) | low_bits != 0 {
            /* if z > 1024 */
            return s * HUGE * HUGE; /* overflow */
        }

        if p_l + OVT > z - p_h {
            return s * HUGE * HUGE; /* overflow */
        }
    } else if (high & 0x7fffffff) >= 0x4090cc00 {
        // What:     `0x4090cc00` with sign masked is the magnitude word of `-1075.0`;
        //           when `z < -1075` or boundary tail `<= z - p_h`, return `s*TINY*TINY`
        //           (signed zero).
        // Why:      `2^z` underflows to zero below `-1075`; the tail check keeps the two
        //           boundaries consistent with the overflow side.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // else if ((high & 0x7fffffff) >= 0x4090cc00) {
        //   if (((high - 0xc090cc00) | lowBits) !== 0) return s*0;
        //   if (p_l <= z - p_h) return s*0;
        // }
        // ```
        /* z <= -1075 */
        if (((high as u32) - 0xc090cc00) | (low_bits as u32)) != 0 {
            /* z < -1075 */
            return s * TINY * TINY; /* underflow */
        }

        if p_l <= z - p_h {
            return s * TINY * TINY; /* underflow */
        }
    }

    // What:     `magnitude` is `|z|`'s high word; `k = (magnitude >> 20) - 0x3ff`
    //           estimates the binary exponent of `|z|`; if `|z| > 0.5` the next block
    //           rounds `z` to an integer `n`, adjusts `k`, subtracts its high part `t`
    //           from `p_h`, and keeps only the fractional `y'` in `p_h + p_l`.
    // Why:      The final `2^z = 2^n * e^(y' ln2)` split puts the whole exponent into the
    //           integer `n` and leaves `|y'| <= 0.5` for the polynomial.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let magnitude = high & 0x7fffffff; k = (magnitude >>> 20) - 0x3ff; let n = 0;
    // if (magnitude > 0x3fe00000) { /* round z to integer n and subtract its high part */ }
    // ```
    /* compute 2**(p_h+p_l) */
    let magnitude: i32 = high & 0x7fffffff_i32;
    k = (magnitude >> 20) - 0x3ff;
    let mut n: i32 = 0;

    // What:     `0x3fe00000` is the high word of `0.5`; above it `|z| > 0.5` and the
    //           block computes the integer part `n` from the exponent and mantissa of `z`.
    // Why:      The polynomial below requires a small fractional exponent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (magnitude > 0x3fe00000) { ... }
    // ```
    if magnitude > 0x3fe00000 {
        /* if |z| > 0.5, set n = [z+0.5] */
        n = high + (0x00100000 >> (k + 1));
        k = ((n & 0x7fffffff) >> 20) - 0x3ff; /* new k for n */
        let t: f64 = with_set_high_word(0.0, (n & !(0x000fffff >> k)) as u32);
        n = ((n & 0x000fffff) | 0x00100000) >> (20 - k);
        if high < 0 {
            n = -n;
        }
        p_h -= t;
    }

    // What:     `t_hi` is `p_l + p_h` rounded to a 32-bit-clean low word; `u = t_hi*LG2_H`,
    //           `v = (p_l - (t_hi - p_h))*LG2 + t_hi*LG2_L` splits `e^(fraction*ln2)`'s
    //           exponent into high and low products; `power = u + v`, `w = v - (power - u)`.
    // Why:      The rational exponential needs the reduced exponent's high part and tail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const t_hi = withSetLowWord(p_l + p_h, 0);
    // const u = t_hi * LG2_H; const v = (p_l - (t_hi - p_h)) * LG2 + t_hi * LG2_L;
    // let power = u + v; const w = v - (power - u);
    // ```
    let t_hi: f64 = with_set_low_word(p_l + p_h, 0);
    let u: f64 = t_hi * LG2_H;
    let v: f64 = (p_l - (t_hi - p_h)) * LG2 + t_hi * LG2_L;
    let mut power: f64 = u + v;
    let w: f64 = v - (power - u);
    // What:     `squared` is `power*power`; `poly` evaluates the degree-5 rational
    //           correction `power - squared*(P1 + squared*(...))`;
    //           `r = (power*poly)/(poly - 2) - (w + power*w)`; `power = 1 - (r - power)`
    //           computes `e^(fraction ln2)`.
    // Why:      This is the same rational form as `exp`: `e^z = 1 + 2z/(2 - z - ...)`
    //           rearranged to keep the low bits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const squared = power*power;
    // const poly = power - squared*(P1 + squared*(P2 + squared*(P3 + squared*(P4 + squared*P5))));
    // const r = (power*poly)/(poly - 2.0) - (w + power*w); power = 1.0 - (r - power);
    // ```
    let squared: f64 = power * power;
    let poly: f64 =
        power - squared * (P1 + squared * (P2 + squared * (P3 + squared * (P4 + squared * P5))));
    let r: f64 = (power * poly) / (poly - 2.0) - (w + power * w);
    power = 1.0 - (r - power);
    // What:     `high` is recomputed as the high word of `power`, then increased by
    //           `n << 20` (adding `n` to its binary exponent field). If the resulting
    //           exponent (`high >> 20`) is `<= 0`, the result is subnormal and
    //           `scalbn(power, n)` rescales it; else the exponent word is written back with
    //           `with_set_high_word`.
    // Why:      Multiplying by `2^n` by adding to the exponent field is exact for normal
    //           results; `scalbn` handles the subnormal case where the exponent field cannot
    //           hold the shift directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // high = getHighWord(power); high += n << 20;
    // if ((high >> 20) <= 0) power = scalbn(power, n); else power = withSetHighWord(power, high);
    // ```
    high = get_high_word(power) as i32;
    high += n << 20;

    if (high >> 20) <= 0 {
        /* subnormal output */
        power = scalbn(power, n);
    } else {
        power = with_set_high_word(power, high as u32);
    }

    // What:     The tail expression returns `s * power`: the `2^(y*log2(x))` magnitude
    //           times the sign `s` from the negative-base parity rules.
    // Why:      This is the final `x^y` value with the correct sign.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return s * power;
    // ```
    return s * power;
}
