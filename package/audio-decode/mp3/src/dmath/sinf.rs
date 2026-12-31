/* origin: FreeBSD /usr/src/lib/msun/src/s_sinf.c */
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
//!     The single-precision sine `sinf(x)` for an angle `x` in radians:
//!     it handles the four small quadrant bands with direct constants and falls back
//!     to `rem_pio2f` plus the short-interval kernels for larger angles.
//! Why:
//!     No release decoder code calls it;
//!     it exists for the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`).
//!     A worked example in numbers:
//!     `sinf(0.0)` is `0.0f`,
//!     `sinf(0.5)` is about `0.47942555f`,
//!     and `sinf(2.0)` is about `0.9092974f`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function sinf(x: number): number;
//! ```

/// Import the mathematical constant `pi/2` in double precision.
/// What:
///     `FRAC_PI_2` is `pi / 2` as an `f64` constant from Rust's core library.
///     Its siblings are `FRAC_PI_4` and `PI`;
/// `f64` (64-bit float) is chosen because the scaled multiples below are computed in double before use,
/// keeping more angle precision than the `f32` input carries.
/// Why:
///     `S1_PIO2`..`S4_PIO2` are the 1x,
/// 2x,
/// 3x and 4x multiples of `pi/2` used to bring
///     a small angle near a quadrant boundary into the short kernel's interval.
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
///     Angles near odd quarter-turns (`pi/2`,
/// `3*pi/2`) turn into a cosine of the small shift;
/// `sinf` calls this kernel for those bands.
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
///     Angles near even quarter-turns (`0`,
/// `pi`,
/// `2*pi`) turn into a sine of the small shift;
/// `sinf` calls this kernel for those bands.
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
///     `S1_PIO2: f64` is `1 * pi/2` (about `1.5707963267948966`) in double precision.
///     Its type `f64` (64-bit float;
///     siblings `f32`,
///     `f128`) is used because the constants
///     are stored as doubles and the subtraction with the widened angle happens in double.
/// Why:
///     A small positive or negative angle up to `3*pi/4` reduces by one quarter-turn;
///     subtracting this exact double multiple keeps the small remainder accurate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const S1_PIO2 = Math.PI / 2;
/// ```
const S1_PIO2: f64 = 1. * FRAC_PI_2; /* 0x3FF921FB, 0x54442D18 */
/// What:
///     `S2_PIO2: f64` is `2 * pi/2 = pi` (about `3.141592653589793`) in double precision.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double-precision subtraction exact.
/// Why:
///     Angles up to `5*pi/4` reduce by two quarter-turns to a small negative sine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const S2_PIO2 = Math.PI;
/// ```
const S2_PIO2: f64 = 2. * FRAC_PI_2; /* 0x400921FB, 0x54442D18 */
/// What:
///     `S3_PIO2: f64` is `3 * pi/2` (about `4.71238898038469`) in double precision.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double subtraction exact.
/// Why:
///     Angles up to `7*pi/4` reduce by three quarter-turns,
///     a cosine of the small shift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const S3_PIO2 = 3 * Math.PI / 2;
/// ```
const S3_PIO2: f64 = 3. * FRAC_PI_2; /* 0x4012D97C, 0x7F3321D2 */
/// What:
///     `S4_PIO2: f64` is `4 * pi/2 = 2*pi` (about `6.283185307179586`) in double precision.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the double subtraction exact.
/// Why:
///     Angles up to `9*pi/4` reduce by four quarter-turns to a sine of the small shift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const S4_PIO2 = 2 * Math.PI;
/// ```
const S4_PIO2: f64 = 4. * FRAC_PI_2; /* 0x401921FB, 0x54442D18 */

/// What:
///     `sinf(x)` returns the sine of the angle `x` in radians as an `f32`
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
///     `sinf(2.0f)` widens to `2.0`,
///     lies in the `<= 3*pi/4` band,
///     and returns `k_cosf(2.0 - pi/2)` = `k_cosf(0.4292036732051034)` about `0.9092974f`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sinf(x: number): number {
///   const x64 = x; // widen to double
///   if (|x| <= pi/4) return kSinf(x64);
///   if (|x| <= 5pi/4) { ... kCosf or kSinf with ±S1/S2_PIO2 }
///   if (|x| <= 9pi/4) { ... }
///   if (NaN/inf) return NaN;
///   const [n, y] = remPio2f(x);
///   switch (n & 3) { ... }
/// }
/// ```
pub(crate) fn sinf(x: f32) -> f32 {
    // What:     `x64` is the `f32` angle widened to `f64` for the constant subtractions
    //           and the double-precision kernels; `x1p120` is the `f32` value `2^120`
    //           used to raise inexact for tiny inputs.
    // Why:      Widening keeps the angle's exact value and lets the kernels evaluate in
    //           `f64` before narrowing their result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const x64 = x;
    // const x1p120 = Math.fround(2 ** 120);
    // ```
    let x64 = x as f64;

    let x1p120 = f32::from_bits(0x7b800000); // 0x1p120f === 2 ^ 120

    // What:     `ix` is the raw `f32` pattern of `x`; `sign` its top bit as a bool;
    //           clearing the sign gives the magnitude word for the band checks.
    // Why:      The small-angle bands compare `|x|` with the `f32` bit patterns of
    //           `pi/4`, `5*pi/4` and `9*pi/4`.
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

    // What:     `0x3f490fda` is the `f32` bits of `pi/4`; inside this band, a subnormal
    //           or tiny angle under `2^-12` (`0x39800000`) forces an evaluation and returns
    //           `x`, otherwise `k_sinf(x64)` evaluates the short polynomial.
    // Why:      For `|x| <= pi/4` no reduction is needed and the single kernel is exact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ix <= 0x3f490fda) {
    //   if (ix < 0x39800000) { blackBox(ix < 0x00800000 ? x/x1p120 : x+x1p120); return x; }
    //   return kSinf(x64);
    // }
    // ```
    if ix <= 0x3f490fda {
        /* |x| ~<= pi/4 */
        // What:     `0x39800000` is the `f32` bits of `2^-12`; below it the code forces
        //           `x / x1p120` for subnormals (`ix < 0x00800000`) or `x + x1p120`
        //           otherwise, then returns `x`.
        // Why:      For `|x| < 2^-12`, `sin(x) = x` to `f32`, and the forced operation
        //           preserves the reference's flag behavior.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (ix < 0x39800000) { blackBox(ix < 0x00800000 ? x / x1p120 : x + x1p120); return x; }
        // ```
        if ix < 0x39800000 {
            /* |x| < 2**-12 */
            /* raise inexact if x!=0 and underflow if subnormal */
            // What:     The `if` expression selects division by `2^120` for subnormal `x`
            //           or addition of `2^120` otherwise, and `force_eval!` keeps the
            //           evaluation alive.
            // Why:      It raises the matching floating-point flag as the reference does.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // blackBox(ix < 0x00800000 ? x / x1p120 : x + x1p120);
            // ```
            force_eval!(if ix < 0x00800000 {
                x / x1p120
            } else {
                x + x1p120
            });
            // What:     The tail returns `x`.
            // Why:      At this scale `sin(x) = x` exactly in single precision.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return x;
            // ```
            return x;
        }
        // What:     `k_sinf(x64)` evaluates the short-interval sine polynomial and narrows
        //           the result to `f32`.
        // Why:      This is the main `|x| <= pi/4` path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return kSinf(x64);
        // ```
        return k_sinf(x64);
    }
    // What:     `0x407b53d1` is the `f32` bits of `5*pi/4`; inside it, the `3*pi/4` band
    //           (`0x4016cbe3`) uses `k_cosf` of `x64 ± pi/2` with the sign of `x`, and the
    //           outer band uses `k_sinf` of `±(x64 ± pi)`.
    // Why:      These identities reduce angles up to `5*pi/4` into the short kernels without
    //           the slowing general reducer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ix <= 0x407b53d1) {
    //   if (ix <= 0x4016cbe3) return sign ? -kCosf(x64 + S1_PIO2) : kCosf(x64 - S1_PIO2);
    //   return kSinf(sign ? -(x64 + S2_PIO2) : -(x64 - S2_PIO2));
    // }
    // ```
    if ix <= 0x407b53d1 {
        /* |x| ~<= 5*pi/4 */
        // What:     `0x4016cbe3` is the `f32` bits of `3*pi/4`; inside it the code returns
        //           `-k_cosf(x64 + pi/2)` for negative angles and `k_cosf(x64 - pi/2)` for
        //           positive ones.
        // Why:      `sin(x) = -cos(x + pi/2)` on the negative side and `cos(x - pi/2)` on
        //           the positive side, where the argument is small.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (ix <= 0x4016cbe3) {
        //   if (sign) return -kCosf(x64 + S1_PIO2);
        //   return kCosf(x64 - S1_PIO2);
        // }
        // ```
        if ix <= 0x4016cbe3 {
            /* |x| ~<= 3pi/4 */
            // What:     Negative small angle: `-k_cosf(x64 + pi/2)`.
            // Why:      The shifted argument lies within `pi/4` of zero.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (sign) return -kCosf(x64 + S1_PIO2);
            // ```
            if sign {
                return -k_cosf(x64 + S1_PIO2);
            } else {
                // What:     Positive small angle: `k_cosf(x64 - pi/2)`.
                // Why:      The shifted argument lies within `pi/4` of zero.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // else return kCosf(x64 - S1_PIO2);
                // ```
                return k_cosf(x64 - S1_PIO2);
            }
        }
        // What:     The tail returns `k_sinf` of `-(x64 + pi)` for negative and
        //           `-(x64 - pi)` for positive (the sign negates the sine of the shifted
        //           remainder).
        // Why:      `sin(x) = -sin(x + pi)` for negative `x` and `-sin(x - pi)` for positive
        //           in `[3*pi/4, 5*pi/4]`, keeping the kernel argument small.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return kSinf(sign ? -(x64 + S2_PIO2) : -(x64 - S2_PIO2));
        // ```
        return k_sinf(if sign {
            -(x64 + S2_PIO2)
        } else {
            -(x64 - S2_PIO2)
        });
    }
    // What:     `0x40e231d5` is the `f32` bits of `9*pi/4`; inside it the `7*pi/4` band
    //           (`0x40afeddf`) uses `k_cosf` of `x ± 3*pi/2` with sign adjustments, and the
    //           outer band uses `k_sinf` of `x ± 2*pi`.
    // Why:      These identities extend the direct small-angle handling through nine
    //           quarter-turns without the general reducer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ix <= 0x40e231d5) {
    //   if (ix <= 0x40afeddf) return sign ? kCosf(x64 + S3_PIO2) : -kCosf(x64 - S3_PIO2);
    //   return kSinf(sign ? x64 + S4_PIO2 : x64 - S4_PIO2);
    // }
    // ```
    if ix <= 0x40e231d5 {
        /* |x| ~<= 9*pi/4 */
        // What:     `0x40afeddf` is the `f32` bits of `7*pi/4`; inside it returns
        //           `k_cosf(x64 + 3*pi/2)` for negative angles and `-k_cosf(x64 - 3*pi/2)`
        //           for positive.
        // Why:      `sin(x) = -cos(x - 3*pi/2)` on the positive side and `cos(x + 3*pi/2)`
        //           on the negative side.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (ix <= 0x40afeddf) {
        //   if (sign) return kCosf(x64 + S3_PIO2);
        //   return -kCosf(x64 - S3_PIO2);
        // }
        // ```
        if ix <= 0x40afeddf {
            /* |x| ~<= 7*pi/4 */
            // What:     Negative angle: `k_cosf(x64 + 3*pi/2)`.
            // Why:      The shifted argument lies within `pi/4` of zero.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (sign) return kCosf(x64 + S3_PIO2);
            // ```
            if sign {
                return k_cosf(x64 + S3_PIO2);
            } else {
                // What:     Positive angle: `-k_cosf(x64 - 3*pi/2)`.
                // Why:      The shifted argument lies within `pi/4` of zero and the sign
                //           matches the quadrant.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // else return -kCosf(x64 - S3_PIO2);
                // ```
                return -k_cosf(x64 - S3_PIO2);
            }
        }
        // What:     The tail returns `k_sinf(x64 + 2*pi)` for negative angles and
        //           `k_sinf(x64 - 2*pi)` for positive ones.
        // Why:      `sin` has period `2*pi`, so subtracting or adding `2*pi` brings the angle
        //           near zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return kSinf(sign ? x64 + S4_PIO2 : x64 - S4_PIO2);
        // ```
        return k_sinf(if sign { x64 + S4_PIO2 } else { x64 - S4_PIO2 });
    }

    // What:     `0x7f800000` is the all-ones exponent word of `f32` (infinity or NaN);
    //           `x - x` returns NaN for either.
    // Why:      `sin(±inf)` and `sin(NaN)` must be NaN.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ix >= 0x7f800000) return x - x;
    // ```
    /* sin(Inf or NaN) is NaN */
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
    // What:     `n & 3` selects the quadrant; the arms return the short kernel with the
    //           sign matching the sine identity table.
    // Why:      This finishes the reduction for large angles.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (n & 3) { case 0: return kSinf(y); case 1: return kCosf(y); ... }
    // ```
    match n & 3 {
        // What:     Quadrant 0: `k_sinf(y)`.
        // Why:      The remainder is already in the sine's small interval.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 0: return kSinf(y);
        // ```
        0 => return k_sinf(y),
        // What:     Quadrant 1: `k_cosf(y)`.
        // Why:      `sin(pi/2 + r) = cos(r)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 1: return kCosf(y);
        // ```
        1 => return k_cosf(y),
        // What:     Quadrant 2: `k_sinf(-y)`.
        // Why:      `sin(pi + r) = -sin(r)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // case 2: return kSinf(-y);
        // ```
        2 => return k_sinf(-y),
        // What:     Quadrant 3 (`_`): `-k_cosf(y)`.
        // Why:      `sin(3*pi/2 + r) = -cos(r)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // default: return -kCosf(y);
        // ```
        _ => return -k_cosf(y),
    }
}
