/* origin: FreeBSD /usr/src/lib/msun/src/e_rem_pio2f.c */
/*
 * Conversion to float by Ian Lance Taylor, Cygnus Support, ian@cygnus.com.
 * Debugged and optimized by Bruce D. Evans.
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
//!     The single-precision argument reducer `rem_pio2f(x)`:
//!     it writes an `f32` angle `x` as `n * (pi/2) + y`,
//!     returning the signed integer `n`
//!     and the remainder `y` as an `f64` for the small-angle kernels.
//! Why:
//!     The test-only single-precision `sinf` and `cosf` call it for angles beyond the direct-reduction range;
//!     computing the remainder in double precision from a float
//!     angle keeps the low bits that the `f32` polynomial needs.
//!     No release decoder code calls it:
//!     it exists for the pinned-bits test `dmath::tests::every_function_gives_the_pinned_bits` (in `dmath/mod_tests.rs`).
//!     A worked example in numbers:
//!     for `x = 2.0f`,
//!     `n = 1` and `y = 0.4292036732051034` in `f64`,
//!     which `k_cosf` uses to give `sinf(2.0f) = 0.9092974f`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function remPio2f(x: number): [number, number];
//! ```

/// Import the helper that reports an angle beyond this reducer's supported range.
/// What:
///     `out_of_range` is the parent module's function that asserts in debug builds and
///     returns `(0, NaN, NaN)` in release builds for an angle the port cannot reduce;
///     `rem_pio2f` uses only its first two parts.
/// Why:
///     The original C code has reduction tables for very large `f32` angles that this port omitted;
/// sharing the parent's invalid-result helper keeps that limit consistent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { outOfRange } from './mod.ts';
/// ```
use super::out_of_range;

/// What:
///     `TOINT: f64` is `1.5 / f64::EPSILON`,
///     a large double whose addition and subtraction rounds a double to the nearest integer (`rint` trick).
///     Its type `f64` (64-bit float;
///     siblings `f32`,
///     32-bit,
///     and `f128`) matches the double-precision arithmetic the reduction uses on the widened float.
/// Why:
///     `x64 * INV_PIO2 + TOINT - TOINT` produces the nearest quarter-turn count without a `rint` function,
///     matching the original library's exact rounding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOINT = 1.5 / Number.EPSILON;
/// ```
const TOINT: f64 = 1.5 / f64::EPSILON;

/// What:
///     `INV_PIO2: f64` is `2 / pi` rounded to 53 bits (about `0.6366197723675814`),
///     stored in double precision to multiply the widened float angle.
///     Its type `f64` (siblings `f32`,
///     `f128`) gives the quarter-turn estimate more bits
///     than the `f32` input carries.
/// Why:
///     `x64 * INV_PIO2` estimates the nearest multiple of `pi/2` before the remainder is computed in double precision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INV_PIO2 = 6.36619772367581382433e-01;
/// ```
/// 53 bits of 2/pi
const INV_PIO2: f64 = 6.36619772367581382433e-01; /* 0x3FE45F30, 0x6DC9C883 */
/// What:
///     `PIO2_1: f64` holds the first 25 bits of `pi/2` (about `1.5707963109`),
///     chosen so the product with an integer `n` up to 28 bits is exact in `f64`.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the chunk exact when multiplied.
/// Why:
///     The single-precision reducer subtracts `f_n * PIO2_1` and its tail from the widened angle;
///     the 25-bit split keeps the subtraction exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PIO2_1 = 1.57079631090164184570e+00;
/// ```
/// first 25 bits of pi/2
const PIO2_1: f64 = 1.57079631090164184570e+00; /* 0x3FF921FB, 0x50000000 */
/// What:
///     `PIO2_1T: f64` is `pi/2 - PIO2_1` (about `1.589325477e-8`),
///     the 53-bit tail of the first chunk.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the tail's precision for the final subtraction.
/// Why:
///     Every subtraction of a chunk from the double angle must also subtract its tail so
///     the remainder stays accurate to double precision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PIO2_1T = 1.58932547735281966916e-08;
/// ```
/// pi/2 - pio2_1
const PIO2_1T: f64 = 1.58932547735281966916e-08; /* 0x3E5110b4, 0x611A6263 */

/// What:
///     `rem_pio2f(x)` returns `(n, y)` with `x = n * (pi/2) + y`,
///     where `n` is the signed nearest multiple (a 32-bit signed integer,
///     siblings `u32`,
///     `i64`) and `y` is the remainder as an `f64` (64-bit float,
///     siblings `f32`,
///     `f128`).
/// Why:
///     The single-precision sine and cosine narrow their angle into the small-interval kernels using this remainder;
///     computing it in `f64` keeps the bits the `f32` kernels need before they narrow the result.
///     A worked example:
///     `rem_pio2f(2.0f)` computes `f_n = 1`,
///     returns `(1, 2.0 - PIO2_1 - PIO2_1T)`,
///     the double remainder about `0.4292036732051034`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remPio2f(x: number): [number, number] {
///   const x64 = x;
///   if (|x| < 2^28 * pi/2) { ... return [n, x64 - fn * PIO2_1 - fn * PIO2_1T]; }
///   if (NaN/inf) return [0, x64 - x64];
///   return outOfRange()[0..1];
/// }
/// ```
pub(crate) fn rem_pio2f(x: f32) -> (i32, f64) {
    // What:     `x64` is the `f32` angle widened to an `f64` so the reduction arithmetic
    //           runs in double precision with 29 extra fraction bits.
    // Why:      A single-precision subtraction of `pi/2` would lose the remainder's low
    //           bits; the original code widens once and works in `f64`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const x64 = x; // JS numbers are already float64
    // ```
    let x64 = x as f64;

    // What:     `ix` is the `f32` bit pattern with the sign bit cleared (`0x7fffffff` mask),
    //           an unsigned 32-bit integer (`u32`, siblings `i32`, `u64`) used for range
    //           checks.
    // Why:      Comparing `ix` with the float bit pattern of `2^28 * pi/2` decides whether
    //           the angle is small enough for the direct double reduction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ix = float32Bits(x) & 0x7fffffff;
    // ```
    let ix = x.to_bits() & 0x7fffffff;
    // What:     `0x4dc90fdb` is the `f32` bit pattern just below `2^28 * (pi/2)`; inside it
    //           the `TOINT` round trick computes `f_n` and returns the remainder after
    //           subtracting `f_n * PIO2_1` and `f_n * PIO2_1T`.
    // Why:      Up to 28 bits of quarter-turn count the 25-bit chunk product is exact in
    //           double precision, so one subtraction gives a correctly rounded remainder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ix < 0x4dc90fdb) { ... }
    // ```
    /* 25+53 bit pi is good enough for medium size */
    if ix < 0x4dc90fdb {
        /* |x| ~< 2^28*(pi/2), medium size */
        /* Use a specialized rint() to get fn.  Assume round-to-nearest. */
        // What:     `tmp` is `x64 * INV_PIO2 + TOINT`, the rounded quarter-turn estimate in
        //           floating-point form before subtracting the bias `TOINT`.
        // Why:      The add-and-subtract trick rounds to the nearest integer without calling
        //           a platform `rint`, matching the reference on every target.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tmp = x64 * INV_PIO2 + TOINT;
        // ```
        let tmp = x64 * INV_PIO2 + TOINT;
        // What:     On x87 without SSE2 this forces the intermediate to `f64` storage; on
        //           modern targets it compiles away.
        // Why:      Prevents 80-bit intermediate precision from changing the rounding of the
        //           round-to-nearest estimate on old x86.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // no effect on JS engines
        // ```
        // force rounding of tmp to it's storage format on x87 to avoid
        // excess precision issues.
        #[cfg(all(target_arch = "x86", not(target_feature = "sse2")))]
        let tmp = force_eval!(tmp);
        // What:     `f_n` is `tmp - TOINT`, the nearest integer multiple of `pi/2` as a
        //           double; `f_n as i32` is that count as a signed 32-bit integer for the
        //           quadrant.
        // Why:      The sine/cosine kernels later use `n & 3` to choose the quadrant.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const f_n = tmp - TOINT;
        // return [f_n | 0, x64 - f_n * PIO2_1 - f_n * PIO2_1T];
        // ```
        let f_n = tmp - TOINT;
        // What:     The tuple tail expression returns the quadrant and the two-part
        //           subtraction `x64 - f_n * PIO2_1 - f_n * PIO2_1T` in double precision.
        // Why:      Subtracting the 25-bit chunk and its 53-bit tail leaves the remainder
        //           accurate to about 53 bits for the kernels.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [f_n | 0, x64 - f_n * PIO2_1 - f_n * PIO2_1T];
        // ```
        return (f_n as i32, x64 - f_n * PIO2_1 - f_n * PIO2_1T);
    }
    // What:     `0x7f800000` is the `f32` exponent-all-ones word (infinity/NaN);
    //           `x64 - x64` makes a NaN and is returned with quadrant 0.
    // Why:      The standard requires NaN results for NaN or infinite `f32` angles.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ix >= 0x7f800000) return [0, x64 - x64];
    // ```
    if ix >= 0x7f800000 {
        /* x is inf or NaN */
        return (0, x64 - x64);
    }
    // What:     Any remaining finite angle exceeds this port's single-precision reduction
    //           range; `out_of_range()` provides the invalid tuple and only its first two
    //           parts `(n, y)` are returned.
    // Why:      It keeps the same debug assertion and NaN marker as the double reducer;
    //           the decoder never passes such an angle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [n, y] = outOfRange();
    // return [n, y];
    // ```
    let (n, y, _) = out_of_range();
    // What:     The tuple tail expression returns the quadrant and the remainder from the
    //           helper, discarding its unused third part.
    // Why:      The single-precision callers expect only two values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [n, y];
    // ```
    return (n, y);
}
