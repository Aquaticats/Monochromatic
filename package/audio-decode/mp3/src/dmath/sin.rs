// origin: FreeBSD /usr/src/lib/msun/src/s_sin.c */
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
//!     The double-precision sine `sin(x)` for an angle `x` in radians,
//!     built from the deterministic argument-reduction function `rem_pio2` and the
//!     two short-interval polynomials `k_sin` and `k_cos`.
//! Why:
//!     The table constants in `decode/imdct.rs`,
//!     `decode/synthesis.rs` and `decode/stereo.rs` are built by calling `dsin` (through `Det`).
//!     They need a sine
//!     whose last bit does not depend on which platform maths library is installed.
//!     A one-bit difference in a twiddle factor changes a decoded sample by one step,
//!     and the repository requires the same song to measure identically on every computer.
//!     A worked example in numbers:
//!     `sin(0.0)` is `0.0`,
//!     `sin(pi / 2)` is `1.0` (to the nearest double),
//!     and `sin(0.5)` is about `0.479425538604203`:
//!     a 1 kHz tone sampled at 44.1 kHz passes an angle of `2*pi*1000/44100` per sample,
//!     and the table stores these sines so the transform knows each frequency's phase.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function sin(x: number): number;
//! ```

/// Import the short-interval cosine polynomial used for odd quarter-turns.
/// What:
///     `k_cos` is the function in `k_cos.rs` that evaluates `cos(x + y)` for a small
///     `x` in `[-pi/4, pi/4]` and a small correction tail `y`.
///     It is a same-project function,
/// not a library:
/// its sibling `k_sin` holds the sine polynomial,
/// and keeping them in separate files lets each formula stay short.
/// Why:
///     When the reduced angle is near `pi/2` or `3*pi/2`,
/// the sine is a cosine of the small remainder,
/// so the caller swaps to this polynomial for full precision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { kCos } from './k_cos.ts';
/// ```
use super::k_cos;
/// Import the short-interval sine polynomial for the tiny-angle and main path.
/// What:
///     `k_sin` is the function in `k_sin.rs` that evaluates `sin(x + y)` for a small
///     `x` in `[-pi/4, pi/4]` plus a two-part correction tail `y`.
///     Its sibling `k_cos` computes the cosine polynomial on the same interval.
/// Why:
///     Most angles reduce to the sine of a small remainder,
/// so this is the usual kernel called after reducing the quadrant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { kSin } from './k_sin.ts';
/// ```
use super::k_sin;
/// Import the argument reducer that splits an angle by multiples of `pi/2`.
/// What:
///     `rem_pio2` is the function in `rem_pio2.rs` that returns
///     `(quadrant, y0, y1)` with `x = quadrant * pi/2 + y0 + y1` and `y0 + y1` bounded by about `pi/4`,
/// keeping the low bits of `pi/2` in a second part.
///     Its sibling `rem_pio2f` does the single-precision version for the test-only files.
/// Why:
///     A plain `x - n * pi/2` would lose most of the small angle's bits when `x` is large;
///     the two-part remainder keeps enough precision for the polynomial to end correctly rounded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { remPio2 } from './rem_pio2.ts';
/// ```
use super::rem_pio2;

// sin(x)
// Return sine function of x.
//
// kernel function:
//      k_sin            ... sine function on [-pi/4,pi/4]
//      k_cos            ... cose function on [-pi/4,pi/4]
//      rem_pio2         ... argument reduction routine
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

/// What:
///     `sin(x)` returns the sine of the angle `x` in radians as an `f64`
///     (64-bit float;
///     its sibling `f32` has fewer fraction bits and is computed only by the test-only `sinf`).
///     It reduces `x` into one of four quadrants and returns the matching sign of
///     `k_sin` or `k_cos` on the small remainder.
/// Why:
///     `decode/imdct.rs`,
///     `decode/synthesis.rs` and `decode/stereo.rs` call this through
///     the `Det` trait while building their table constants,
///     so the same song produces the same samples everywhere.
///     A worked example:
///     `sin(0.5)` reduces to quadrant 0 with remainder `0.5` and returns `k_sin(0.5, 0, 0)`,
///     about `0.479425538604203`;
///     `sin(2.0)` reduces by `pi/2` to quadrant 1 and returns `k_cos` of the remainder `0.4292036732051034`,
///     about `0.9092974268256817`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sin(x: number): number {
///   if (|x| <= pi/4) return kSin(x, 0, 0);
///   if (NaN or Infinity) return NaN;
///   const [n, y0, y1] = remPio2(x);
///   switch (n & 3) { case 0: return kSin(y0, y1, 1); /* ... */ }
/// }
/// ```
pub(crate) fn sin(x: f64) -> f64 {
    // What:     `x1p120` is the double `2^120`, built from its raw bit pattern
    //           (0x4770000000000000); it is a large finite number used only to make an
    //           inexact/underflow operation happen.
    // Why:      The copied algorithm forces a floating-point evaluation for tiny inputs so
    //           the result keeps the reference library's arithmetic path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const x1p120 = 2 ** 120;
    // ```
    let x1p120 = f64::from_bits(0x4770000000000000); // 0x1p120f === 2 ^ 120

    // What:     `ix` is the high 32 bits of `x` with the sign bit cleared: the unsigned
    //           32-bit integer holds the exponent and top mantissa bits used for range checks.
    //           `f64::to_bits(x)` reinterprets the float as a `u64`; `>> 32` takes the high
    //           word, `& 0x7fffffff` clears the sign bit.
    // Why:      Comparing `ix` against hexadecimal thresholds is how the original library
    //           checks `|x| <= pi/4`, `|x| < 2^-26` and NaN/infinity without a branchy
    //           floating-point comparison.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ix = (float64Bits(x) >> 32n) & 0x7fffffffn;
    // ```
    let ix = (f64::to_bits(x) >> 32) as u32 & 0x7fffffff; // High word of x.

    // What:     `0x3fe921fb` is the high word of `pi/4`; this line enters the small-angle path
    //           when `|x| <= pi/4`.
    // Why:      For a small angle no reduction is needed and the short polynomial is accurate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ix <= 0x3fe921fb) { ... }
    // ```
    if ix <= 0x3fe921fb {
        // What:     `0x3e500000` is the high word of `2^-26`; below it the sine is so close
        //           to `x` that returning `x` is within half a unit in the last place.
        // Why:      This preserves the exact sign of tiny values (including `-0.0`) and
        //           skips the polynomial.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (ix < 0x3e500000) { ...; return x; }
        // ```
        if ix < 0x3e500000 {
            // What:     For a subnormal `x` (high word below 0x00100000) the original code
            //           divides by `2^120` so hardware raises the underflow flag; otherwise
            //           adding `2^120` raises the inexact flag; `force_eval!` keeps the
            //           compiler from deleting the operation.
            // Why:      Floating-point flags are not read here, but keeping the evaluation
            //           preserves the pinned-bit reference arithmetic path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (ix < 0x00100000) blackBox(x / x1p120); else blackBox(x + x1p120);
            // ```
            /* |x| < 2**-26 */
            /* raise inexact if x != 0 and underflow if subnormal*/
            if ix < 0x00100000 {
                force_eval!(x / x1p120);
            } else {
                force_eval!(x + x1p120);
            }
            // What:     Returning `x` directly ends the tiny-angle branch.
            // Why:      For `|x| < 2^-26`, `sin(x) = x` to double precision, with its sign kept.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return x;
            // ```
            return x;
        }
        // What:     `k_sin(x, 0.0, 0)` evaluates the short-interval sine polynomial with no
        //           correction tail; a zero `iy` tells it `y` is exactly zero.
        // Why:      This is the main `|x| <= pi/4` path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return kSin(x, 0.0, 0);
        // ```
        return k_sin(x, 0.0, 0);
    }

    // What:     `0x7ff00000` is the high word where the exponent field is all ones:
    //           infinities and NaN. `x - x` returns NaN for either.
    // Why:      The standard requires `sin(±inf)` and `sin(NaN)` to be NaN.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ix >= 0x7ff00000) return x - x;
    // ```
    /* sin(Inf or NaN) is NaN */
    if ix >= 0x7ff00000 {
        return x - x;
    }

    // What:     `rem_pio2(x)` returns the reduced angle: `n` (the signed multiple of `pi/2`)
    //           and two doubles `y0`, `y1` whose sum is the small remainder.
    // Why:      Subtracting a single double `n * pi/2` would lose bits of the remainder
    //           for large angles; two parts preserve the precision the polynomial expects.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [n, y0, y1] = remPio2(x);
    // ```
    /* argument reduction needed */
    let (n, y0, y1) = rem_pio2(x);
    // What:     `n & 3` keeps the quadrant in 0..3; each arm returns the corresponding
    //           sine or cosine polynomial and sign: +S, +C, -S, -C.
    // Why:      This is the quadrant table in the comment above, encoded as a `match`.
    //           `match` is Rust's typed switch; `_` is the only other bit pattern (3).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (n & 3) { case 0: return kSin(y0, y1, 1); case 1: return kCos(y0, y1); ... }
    // ```
    match n & 3 {
        // What:     Quadrant 0: sine is `k_sin` with nonzero tail flag.
        // Why:      The reduction leaves the angle near its original quadrant.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 0: return kSin(y0, y1, 1);
        // ```
        0 => return k_sin(y0, y1, 1),
        // What:     Quadrant 1: sine becomes `k_cos` of the remainder.
        // Why:      `sin(pi/2 + r) = cos(r)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 1: return kCos(y0, y1);
        // ```
        1 => return k_cos(y0, y1),
        // What:     Quadrant 2: sine is the negative `k_sin` of the remainder.
        // Why:      `sin(pi + r) = -sin(r)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 2: return -kSin(y0, y1, 1);
        // ```
        2 => return -k_sin(y0, y1, 1),
        // What:     Quadrant 3 (the `_` pattern): sine is the negative `k_cos` of the remainder.
        // Why:      `sin(3*pi/2 + r) = -cos(r)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: return -kCos(y0, y1);
        // ```
        _ => return -k_cos(y0, y1),
    }
}
