/* origin: FreeBSD /usr/src/lib/msun/src/s_cosf.c */
/*
 * Conversion to float by Ian Lance Taylor, Cygnus Support, ian@cygnus.com.
 * Optimized by Bruce D. Evans.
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
//!     The single-precision cosine `cosf(x)` for an angle `x` in radians:
//!     it handles the four small quadrant bands with direct constants and falls back
//!     to `rem_pio2f` plus the short-interval kernels for larger angles.
//! Why:
//!     No release decoder code calls it;
//!     it exists for the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`).
//!     A worked example in numbers:
//!     `cosf(0.0)` is `1.0f`,
//!     `cosf(1.0)` is about `0.5403023f`,
//!     and `cosf(2.0)` is about `-0.41614684f`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function cosf(x: number): number;
//! ```

/// Import the mathematical constant `pi/2` in double precision.
/// What:
///     `FRAC_PI_2` is `pi / 2` as an `f64` constant from Rust's core library;
///     its siblings `PI` and `FRAC_PI_4` differ by factors of two.
///     `f64` (64-bit float) is chosen because the scaled multiples are computed in double
///     precision to keep more angle precision than the `f32` input carries.
/// Why:
///     `C1_PIO2`..`C4_PIO2` are the 1x..4x multiples of `pi/2` used to shift a small angle
///     into the short kernel's interval.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: const FRAC_PI_2 = Math.PI / 2;
/// ```
use core::f64::consts::FRAC_PI_2;

/// Import the short single-precision cosine kernel `k_cosf`.
/// What:
///     `k_cosf` is the function in `k_cosf.rs` evaluating `cos(x)` on `[-pi/4, pi/4]`
///     in double precision and narrowing to `f32`;
/// its sibling `k_sinf` is the sine kernel.
/// Why:
///     Angles near even quarter-turns (`0`,
/// `pi`,
/// `2*pi`) stay cosine;
/// `cosf` calls this kernel directly with the small shift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { kCosf } from './k_cosf.ts';
/// ```
use super::k_cosf;
/// Import the short single-precision sine kernel `k_sinf`.
/// What:
///     `k_sinf` is the function in `k_sinf.rs` evaluating `sin(x)` on `[-pi/4, pi/4]`
///     in double precision and narrowing to `f32`;
/// its sibling `k_cosf` is the cosine kernel.
/// Why:
///     Angles near odd quarter-turns (`pi/2`,
/// `3*pi/2`) turn into a sine of the small shift;
/// `cosf` calls this kernel for those bands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { kSinf } from './k_sinf.ts';
/// ```
use super::k_sinf;
/// Import the single-precision angle reducer `rem_pio2f`.
/// What:
///     `rem_pio2f` is the function in `rem_pio2f.rs` returning `(n, y)` with `x = n*(pi/2) + y` in double precision;
/// its sibling `rem_pio2` is the double version.
/// Why:
///     Angles beyond the four direct bands need the quadrant count and a precise double
///     remainder before the kernels run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { remPio2f } from './rem_pio2f.ts';
/// ```
use super::rem_pio2f;

/* Small multiples of pi/2 rounded to double precision. */
/// What:
///     `C1_PIO2: f64` is `1 * pi/2` (about `1.5707963267948966`) in double precision.
///     Its type `f64` (64-bit float;
///     siblings `f32`,
///     `f128`) is chosen because the subtractions happen in double before the kernels narrow to `f32`.
/// Why:
///     An angle up to `3*pi/4` reduces by one quarter-turn to a sine of the small shift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const C1_PIO2 = Math.PI / 2;
/// ```
const C1_PIO2: f64 = 1. * FRAC_PI_2; /* 0x3FF921FB, 0x54442D18 */
/// What:
///     `C2_PIO2: f64` is `2 * pi/2 = pi` (about `3.141592653589793`) in double precision.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double subtraction exact.
/// Why:
///     An angle up to `5*pi/4` reduces by two quarter-turns to `-cos` of the small shift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const C2_PIO2 = Math.PI;
/// ```
const C2_PIO2: f64 = 2. * FRAC_PI_2; /* 0x400921FB, 0x54442D18 */
/// What:
///     `C3_PIO2: f64` is `3 * pi/2` (about `4.71238898038469`) in double precision.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double subtraction exact.
/// Why:
///     An angle up to `7*pi/4` reduces by three quarter-turns to a sine of the small shift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const C3_PIO2 = 3 * Math.PI / 2;
/// ```
const C3_PIO2: f64 = 3. * FRAC_PI_2; /* 0x4012D97C, 0x7F3321D2 */
/// What:
///     `C4_PIO2: f64` is `4 * pi/2 = 2*pi` (about `6.283185307179586`) in double precision.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double subtraction exact.
/// Why:
///     An angle up to `9*pi/4` reduces by four quarter-turns to `cos` of the small shift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const C4_PIO2 = 2 * Math.PI;
/// ```
const C4_PIO2: f64 = 4. * FRAC_PI_2; /* 0x401921FB, 0x54442D18 */

/// What:
///     `cosf(x)` returns the cosine of the angle `x` in radians as an `f32`
///     (32-bit float;
///     siblings `f64`,
///     `f128`).
///     It widens `x` to `f64`,
///     handles the small bands up to `9*pi/4` directly with the 1x..4x multiples of `pi/2`,
///     and uses `rem_pio2f` plus the short kernels for larger angles.
/// Why:
///     No decoder path calls it;
///     the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`) hashes its output against libm 0.2.16.
///     A worked example:
///     `cosf(2.0f)` widens to `2.0`,
///     lies in the `> 3*pi/4` band of the first block,
///     and returns `-k_cosf(2.0 - pi)` = `-k_cosf(-1.141592653589793)`,
///     about `-0.41614684f`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cosf(x: number): number {
///   const x64 = x;
///   if (|x| <= pi/4) return kCosf(x64);
///   if (|x| <= 5pi/4) { ... }
///   if (|x| <= 9pi/4) { ... }
///   if (NaN/inf) return NaN;
///   const [n, y] = remPio2f(x);
///   switch (n & 3) { ... }
/// }
/// ```
pub(crate) fn cosf(x: f32) -> f32 {
    // What:     `x64` is the `f32` angle widened to `f64` for the constant subtractions
    //           and the double-precision kernels; `x1p120` is `2^120` as `f32` bits for
    //           forcing an inexact evaluation of tiny inputs.
    // Why:      Widening keeps the exact angle and lets kernels evaluate in `f64` before
    //           rounding once to `f32`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const x64 = x;
    // const x1p120 = Math.fround(2 ** 120);
    // ```
    let x64 = x as f64;

    let x1p120 = f32::from_bits(0x7b800000); // 0x1p120f === 2 ^ 120

    // What:     `ix` is the raw `f32` bit pattern of `x`, `sign` its top bit as a bool,
    //           and the mask leaves the magnitude word for the band checks.
    // Why:      The bands compare `|x|` with the `f32` bits of `pi/4`, `5*pi/4` and `9*pi/4`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let ix = float32Bits(x);
    // const sign = (ix >>> 31) !== 0;
    // ix &= 0x7fffffff;
    // ```
    let mut ix = x.to_bits();
    let sign = (ix >> 31) != 0;
    ix &= 0x7fffffff;

    // What:     `0x3f490fda` is the `f32` bits of `pi/4`; inside this band a tiny angle
    //           below `2^-12` (`0x39800000`) forces `x + x1p120` and returns `1.0`,
    //           otherwise `k_cosf(x64)` evaluates the short polynomial.
    // Why:      For `|x| <= pi/4` no reduction is needed and the single kernel is exact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ix <= 0x3f490fda) {
    //   if (ix < 0x39800000) { blackBox(x + x1p120); return 1.0; }
    //   return kCosf(x64);
    // }
    // ```
    if ix <= 0x3f490fda {
        /* |x| ~<= pi/4 */
        // What:     `0x39800000` is the `f32` bits of `2^-12`; below it the function raises
        //           the inexact flag with `force_eval!(x + x1p120)` and returns `1.0`.
        // Why:      For `|x| < 2^-12`, `cos(x) = 1` to `f32` precision.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (ix < 0x39800000) { blackBox(x + x1p120); return 1.0; }
        // ```
        if ix < 0x39800000 {
            /* |x| < 2**-12 */
            /* raise inexact if x != 0 */
            // What:     `force_eval!(x + x1p120)` keeps the floating-point addition alive to
            //           raise the inexact flag for a nonzero `x`.
            // Why:      It preserves the reference's flag behavior.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // blackBox(x + x1p120);
            // ```
            force_eval!(x + x1p120);
            // What:     The tail returns exactly `1.0`.
            // Why:      Cosine of such a small angle is exactly one in single precision.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 1.0;
            // ```
            return 1.;
        }
        // What:     `k_cosf(x64)` evaluates the short cosine polynomial and narrows to `f32`.
        // Why:      This is the main `|x| <= pi/4` path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return kCosf(x64);
        // ```
        return k_cosf(x64);
    }
    // What:     `0x407b53d1` is the `f32` bits of `5*pi/4`; inside it, angles above
    //           `3*pi/4` (`0x4016cbe3`) return `-k_cosf(x64 ± pi)`, and the lower band
    //           returns `k_sinf(x64 + pi/2)` for negative or `k_sinf(pi/2 - x64)` for
    //           positive angles.
    // Why:      These identities reduce angles up to `5*pi/4` into the short kernels.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ix <= 0x407b53d1) {
    //   if (ix > 0x4016cbe3) return -kCosf(sign ? x64 + C2_PIO2 : x64 - C2_PIO2);
    //   else if (sign) return kSinf(x64 + C1_PIO2);
    //   else return kSinf(C1_PIO2 - x64);
    // }
    // ```
    if ix <= 0x407b53d1 {
        /* |x| ~<= 5*pi/4 */
        // What:     `0x4016cbe3` is the `f32` bits of `3*pi/4`; above it (and up to
        //           `5*pi/4`) the result is `-k_cosf` of the shifted angle.
        // Why:      `cos(x) = -cos(x - pi)` for positive and `-cos(x + pi)` for negative,
        //           in this band.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (ix > 0x4016cbe3) return -kCosf(sign ? x64 + C2_PIO2 : x64 - C2_PIO2);
        // ```
        if ix > 0x4016cbe3 {
            /* |x|  ~> 3*pi/4 */
            // What:     Negative angle: `-k_cosf(x64 + pi)`; positive: `-k_cosf(x64 - pi)`.
            // Why:      The shifted argument lies within `pi/4` of zero and the sign matches
            //           the quadrant.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return -kCosf(sign ? x64 + C2_PIO2 : x64 - C2_PIO2);
            // ```
            return -k_cosf(if sign { x64 + C2_PIO2 } else { x64 - C2_PIO2 });
        } else if sign {
            // What:     Negative angle up to `3*pi/4`: `k_sinf(x64 + pi/2)`.
            // Why:      `cos(x) = sin(x + pi/2)` and the shifted argument is small.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return kSinf(x64 + C1_PIO2);
            // ```
            return k_sinf(x64 + C1_PIO2);
        } else {
            // What:     Positive angle up to `3*pi/4`: `k_sinf(pi/2 - x64)`.
            // Why:      `cos(x) = sin(pi/2 - x)` and the shifted argument is small.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return kSinf(C1_PIO2 - x64);
            // ```
            return k_sinf(C1_PIO2 - x64);
        }
    }
    // What:     `0x40e231d5` is the `f32` bits of `9*pi/4`; inside it, angles above
    //           `7*pi/4` (`0x40afeddf`) return `k_cosf(x64 ± 2*pi)`, and the lower band
    //           returns `k_sinf(-x64 - 3*pi/2)` for negative or `k_sinf(x64 - 3*pi/2)` for
    //           positive angles.
    // Why:      These identities extend direct handling through nine quarter-turns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ix <= 0x40e231d5) {
    //   if (ix > 0x40afeddf) return kCosf(sign ? x64 + C4_PIO2 : x64 - C4_PIO2);
    //   else if (sign) return kSinf(-x64 - C3_PIO2);
    //   else return kSinf(x64 - C3_PIO2);
    // }
    // ```
    if ix <= 0x40e231d5 {
        /* |x| ~<= 9*pi/4 */
        // What:     `0x40afeddf` is the `f32` bits of `7*pi/4`; above it (up to `9*pi/4`)
        //           returns `k_cosf(x64 ± 2*pi)` with the sign of `x`.
        // Why:      Cosine has period `2*pi`, so shifting by `2*pi` brings the angle within
        //           one full turn.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (ix > 0x40afeddf) return kCosf(sign ? x64 + C4_PIO2 : x64 - C4_PIO2);
        // ```
        if ix > 0x40afeddf {
            /* |x| ~> 7*pi/4 */
            // What:     Negative angle: `k_cosf(x64 + 2*pi)`; positive: `k_cosf(x64 - 2*pi)`.
            // Why:      The shifted argument lies near the original angle modulo a full turn.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return kCosf(sign ? x64 + C4_PIO2 : x64 - C4_PIO2);
            // ```
            return k_cosf(if sign { x64 + C4_PIO2 } else { x64 - C4_PIO2 });
        } else if sign {
            // What:     Negative angle: `k_sinf(-x64 - 3*pi/2)`.
            // Why:      `cos(x) = -sin(x + 3*pi/2)` for negative `x` in this band, keeping the
            //           kernel argument small.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return kSinf(-x64 - C3_PIO2);
            // ```
            return k_sinf(-x64 - C3_PIO2);
        } else {
            // What:     Positive angle: `k_sinf(x64 - 3*pi/2)`.
            // Why:      `cos(x) = sin(x - 3*pi/2)` for positive `x` in this band, keeping the
            //           kernel argument small.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return kSinf(x64 - C3_PIO2);
            // ```
            return k_sinf(x64 - C3_PIO2);
        }
    }

    // What:     `0x7f800000` is the all-ones exponent word of `f32` (infinity or NaN);
    //           `x - x` returns NaN for either.
    // Why:      `cos(±inf)` and `cos(NaN)` must be NaN.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ix >= 0x7f800000) return x - x;
    // ```
    /* cos(Inf or NaN) is NaN */
    if ix >= 0x7f800000 {
        return x - x;
    }

    // What:     `rem_pio2f(x)` returns the signed quadrant count `n` and the double
    //           remainder `y` for angles beyond the direct bands.
    // Why:      The direct constants only cover nine quarter-turns; the reducer produces a
    //           small argument for any supported angle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [n, y] = remPio2f(x);
    // ```
    /* general argument reduction needed */
    let (n, y) = rem_pio2f(x);
    // What:     `n & 3` selects the quadrant; the arms return the short kernel matching the
    //           cosine identity table.
    // Why:      This finishes the reduction for large angles.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (n & 3) { case 0: return kCosf(y); case 1: return kSinf(-y); ... }
    // ```
    match n & 3 {
        // What:     Quadrant 0: `k_cosf(y)`.
        // Why:      The remainder is already in the cosine's small interval.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 0: return kCosf(y);
        // ```
        0 => return k_cosf(y),
        // What:     Quadrant 1: `k_sinf(-y)`.
        // Why:      `cos(pi/2 + r) = -sin(r)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 1: return kSinf(-y);
        // ```
        1 => return k_sinf(-y),
        // What:     Quadrant 2: `-k_cosf(y)`.
        // Why:      `cos(pi + r) = -cos(r)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 2: return -kCosf(y);
        // ```
        2 => return -k_cosf(y),
        // What:     Quadrant 3 (`_`): `k_sinf(y)`.
        // Why:      `cos(3*pi/2 + r) = sin(r)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: return kSinf(y);
        // ```
        _ => return k_sinf(y),
    }
}
