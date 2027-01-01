// origin: FreeBSD /usr/src/lib/msun/src/s_cos.c */
//
// ====================================================
// Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
//
// Developed at SunPro, a Sun Microsystems, Inc. business.
// Permission to use, copy, modify, and distribute this
// software is freely granted, provided that this notice
// is preserved.
// ====================================================
//! What:
//!     The double-precision cosine `cos(x)` for an angle `x` in radians,
//!     built from the deterministic argument reducer `rem_pio2` and the two
//!     short-interval polynomials `k_cos` and `k_sin`.
//! Why:
//!     The decoder's twiddle tables (for example the synthesis window and the IMDCT
//!     constants) need a cosine that rounds the same on every computer,
//!     so that a song decodes to the same samples everywhere.
//!     A worked example in numbers:
//!     `cos(0.0)` is `1.0`,
//!     `cos(pi)` is `-1.0`,
//!     and `cos(1.0)` is about `0.5403023058681398`;
//!     in a 44.1 kHz tone,
//!     the transform's cosine factor repeats every period and its
//!     exact last bit decides whether two computers decode the same sample or two neighboring 24-bit values.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function cos(x: number): number;
//! ```

/// Import the short-interval cosine polynomial used directly on a small remainder.
/// What:
///     `k_cos` is the function in `k_cos.rs` that evaluates `cos(x + y)` for `|x| <= pi/4` with a correction tail `y`.
///     Its sibling `k_sin` evaluates the sine polynomial on the same interval.
/// Why:
///     Angles that reduce into quadrant 0 need the cosine kernel on the small remainder;
///     keeping it in its own file keeps the polynomial coefficients readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { kCos } from './k_cos.ts';
/// ```
use super::k_cos;
/// Import the short-interval sine polynomial for the odd-quadrant path.
/// What:
///     `k_sin` is the function in `k_sin.rs` that evaluates `sin(x + y)` on `[-pi/4, pi/4]`.
///     Its sibling `k_cos` computes the cosine polynomial there.
/// Why:
///     Quadrants 1 and 3 return the sine polynomial of the reduced remainder because
///     `cos(pi/2 + r) = -sin(r)` and `cos(3*pi/2 + r) = sin(r)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { kSin } from './k_sin.ts';
/// ```
use super::k_sin;
/// Import the argument reducer that splits an angle by multiples of `pi/2`.
/// What:
///     `rem_pio2` is the function in `rem_pio2.rs` that returns `(quadrant, y0, y1)`
///     such that `x = quadrant * pi/2 + y0 + y1` and the sum of the two remainder parts is near zero.
///     Its sibling `rem_pio2f` handles the single-precision test-only path.
/// Why:
///     Cosine needs the quadrant and a precise small remainder for large angles;
///     one double subtraction would lose precision in the low bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { remPio2 } from './rem_pio2.ts';
/// ```
use super::rem_pio2;

// cos(x)
// Return cosine function of x.
//
// kernel function:
//      k_sin           ... sine function on [-pi/4,pi/4]
//      k_cos           ... cosine function on [-pi/4,pi/4]
//      rem_pio2        ... argument reduction routine
//
// Method.
//      Let S,C and T denote the sin, cos and tan respectively on
//      [-PI/4, +PI/4]. Reduce the argument x to y1+y2 = x-k*pi/2
//      in [-pi/4 , +pi/4], and let n = k mod 4.
//      We have
//
//          n        sin(x)      cos(x)        tan(x)
//     ----------------------------------------------------------
//          0          S           C             T
//          1          C          -S            -1/T
//          2         -S          -C             T
//          3         -C           S            -1/T
//     ----------------------------------------------------------
//
// Special cases:
//      Let trig be any of sin, cos, or tan.
//      trig(+-INF)  is NaN, with signals;
//      trig(NaN)    is that NaN;
//
// Accuracy:
//      TRIG(x) returns trig(x) nearly rounded
//

/// What:
///     `cos(x)` returns the cosine of the angle `x` in radians as an `f64`
///     (64-bit float;
///     its sibling `f32` lives in the test-only `cosf.rs`).
///     It reduces `x` into one of four quadrants and returns the matching sign of
///     `k_cos` or `k_sin` on the small remainder.
/// Why:
///     `decode/imdct.rs`,
///     `decode/synthesis.rs` and `decode/stereo.rs` call it for deterministic table constants.
///     A worked example:
///     `cos(1.0)` is in quadrant 0 with remainder `1.0` and returns `k_cos(1.0, 0.0)`,
///     about `0.5403023058681398`;
///     `cos(2.0)` reduces by `pi/2` to quadrant 1 and returns `-k_sin` of remainder `0.4292036732051034`,
///     about `-0.4161468365471424`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cos(x: number): number {
///   if (|x| <= pi/4) return kCos(x, 0.0);
///   if (NaN or Infinity) return NaN;
///   const [n, y0, y1] = remPio2(x);
///   switch (n & 3) { case 0: return kCos(y0, y1); /* ... */ }
/// }
/// ```
pub(crate) fn cos(x: f64) -> f64 {
    // What:     `ix` is the high 32 bits of `x` with the sign bit cleared: an unsigned
    //           32-bit integer holding the exponent and top mantissa bits.
    //           Siblings: `i32` would keep a sign, `u64` holds all 64 bits.
    // Why:      Range checks compare this word against thresholds for `pi/4`, tiny angles
    //           and NaN/infinity the same way the original C macros did.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ix = (float64Bits(x) >> 32n) & 0x7fffffffn;
    // ```
    let ix = (f64::to_bits(x) >> 32) as u32 & 0x7fffffff; // High word of x.

    // What:     `0x3fe921fb` is the high word of `pi/4`; this arm is the small-angle path.
    // Why:      Within `pi/4` the cosine needs no argument reduction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ix <= 0x3fe921fb) { ... }
    // ```
    if ix <= 0x3fe921fb {
        // What:     `0x3e46a09e` is the high word of `2^-27 * sqrt(2)`; below it cosine is
        //           `1.0` to double precision.
        // Why:      Returning `1.0` for such tiny angles avoids a polynomial whose round-off
        //           could produce a value other than exactly one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (ix < 0x3e46a09e) { ... }
        // ```
        if ix < 0x3e46a09e {
            // What:     `x as i32 == 0` tests whether `|x| < 1` (the conversion truncates toward
            //           zero), which is true for every value in this branch; the `if` returns
            //           the exact `1.0` and raises the inexact flag through no arithmetic.
            // Why:      This is the original library's guard for `cos(±0) == 1`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (Math.trunc(x) === 0) return 1.0;
            // ```
            /* if x < 2**-27 * sqrt(2) */
            /* raise inexact if x != 0 */
            if x as i32 == 0 {
                return 1.0;
            }
        }
        // What:     `k_cos(x, 0.0)` evaluates the short-interval cosine polynomial with no
        //           correction tail.
        // Why:      This is the `|x| <= pi/4` cosine path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return kCos(x, 0.0);
        // ```
        return k_cos(x, 0.0);
    }

    // What:     `0x7ff00000` marks an all-ones exponent: infinity or NaN; `x - x` is NaN
    //           for either input.
    // Why:      `cos(±inf)` and `cos(NaN)` must return NaN.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ix >= 0x7ff00000) return NaN;
    // ```
    /* cos(Inf or NaN) is NaN */
    if ix >= 0x7ff00000 {
        return x - x;
    }

    // What:     `rem_pio2(x)` returns the signed quadrant multiple `n` and the two-part
    //           remainder `y0 + y1` of the angle after subtracting `n * pi/2`.
    // Why:      The two parts keep the low bits of pi/2 so the small remainder is accurate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [n, y0, y1] = remPio2(x);
    // ```
    /* argument reduction needed */
    let (n, y0, y1) = rem_pio2(x);
    // What:     `n & 3` selects the quadrant; the arms return +cos, -sin, -cos, +sin
    //           in the order the table above lists.
    // Why:      This is the four-row identity table encoded as a `match`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (n & 3) { case 0: return kCos(y0, y1); case 1: return -kSin(y0, y1, 1); ... }
    // ```
    match n & 3 {
        // What:     Quadrant 0: cosine of the small remainder directly.
        // Why:      `cos(r)` for the reduced remainder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 0: return kCos(y0, y1);
        // ```
        0 => return k_cos(y0, y1),
        // What:     Quadrant 1: cosine is the negative sine of the remainder.
        // Why:      `cos(pi/2 + r) = -sin(r)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 1: return -kSin(y0, y1, 1);
        // ```
        1 => return -k_sin(y0, y1, 1),
        // What:     Quadrant 2: cosine is the negative cosine of the remainder.
        // Why:      `cos(pi + r) = -cos(r)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 2: return -kCos(y0, y1);
        // ```
        2 => return -k_cos(y0, y1),
        // What:     Quadrant 3 (the `_` pattern): cosine is the sine of the remainder.
        // Why:      `cos(3*pi/2 + r) = sin(r)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: return kSin(y0, y1, 1);
        // ```
        _ => return k_sin(y0, y1, 1),
    }
}
