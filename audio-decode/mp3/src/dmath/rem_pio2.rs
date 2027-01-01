// origin: FreeBSD /usr/src/lib/msun/src/e_rem_pio2.c
//
// ====================================================
// Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
//
// Developed at SunPro, a Sun Microsystems, Inc. business.
// Permission to use, copy, modify, and distribute this
// software is freely granted, provided that this notice
// is preserved.
// ====================================================
//
// Optimized by Bruce D. Evans. */
//! What:
//!     The double-precision argument reducer `rem_pio2(x)`:
//!     it writes `x` as `n * (pi/2) + y0 + y1`,
//!     returning the signed integer `n`
//!     and the two `f64` parts `y0`,
//!     `y1` whose sum is the small remainder near zero.
//! Why:
//!     The short sine and cosine polynomials only work on angles in `[-pi/4, pi/4]`;
//!     reducing a large angle by subtracting a single rounded `pi/2` would lose the low bits of the remainder,
//!     and those bits decide the sign and last bits of the result.
//!     This reducer keeps the remainder in two parts (about 100 bits together) so a tone
//!     at a high frequency gets the same phase,
//!     and therefore the same sample,
//!     on every computer.
//!     A worked example in numbers:
//!     for `x = 2.0`,
//!     the nearest multiple of `pi/2` is one (`n = 1`),
//!     and the remainder is `y0 = 2.0 - 1.5707963267341256 = 0.4292036732051034`
//!     (plus a tiny `y1` tail near `1e-16`),
//!     which `k_cos` turns into `sin(2.0) = 0.9092974268256817`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function remPio2(x: number): [number, number, number];
//! ```

/// Import the helper that reports an angle beyond this reducer's supported range.
/// What:
///     `out_of_range` is the parent module's function that asserts in debug builds
///     and returns `(0, NaN, NaN)` in release builds when a trig function receives an angle larger than it can reduce.
///     It is a same-project helper,
/// not a library;
/// its sibling path is `super::mod`.
/// Why:
///     The original code handles very large angles with additional tables that this port dropped;
/// calling the parent's helper makes that limit explicit and consistent between `rem_pio2` and `rem_pio2f`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { outOfRange } from './mod.ts';
/// ```
use super::out_of_range;

// #if FLT_EVAL_METHOD==0 || FLT_EVAL_METHOD==1
// #define EPS DBL_EPSILON
/// What:
///     `EPS: f64` is double-precision machine epsilon,
///     `2^-52` (about `2.22e-16`),
///     the distance between 1 and the next representable double.
///     Its type `f64` (64-bit float;
///     siblings `f32`,
///     32-bit,
///     and `f128`) matches the precision of the reduction it thresholds.
/// Why:
///     `TO_INT = 1.5 / EPS` is the classic constant that turns "add and truncate" into round-to-nearest;
///     it is the value the original C code builds from `DBL_EPSILON`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EPS = Number.EPSILON; // 2.220446049250313e-16
/// ```
const EPS: f64 = 2.2204460492503131e-16;
// #elif FLT_EVAL_METHOD==2
// #define EPS LDBL_EPSILON
// #endif
// Rust evaluates every f64 operation at f64 width, so the C code's FLT_EVAL_METHOD
// variants collapse to this one constant.

/// What:
///     `TO_INT: f64` is `1.5 / EPS`,
///     a large constant whose addition and subtraction rounds a double to the nearest integer in the `rint` trick.
///     Its type `f64` (siblings `f32`,
///     `f128`) matches the arithmetic it joins.
/// Why:
///     Writing `x * INV_PIO2 + TO_INT` and subtracting `TO_INT` does the same as
///     `rint(x * 2/pi)` without relying on a `rint` library function,
///     which keeps the result identical on every platform.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TO_INT = 1.5 / Number.EPSILON;
/// ```
const TO_INT: f64 = 1.5 / EPS;
/// What:
///     `INV_PIO2: f64` is `2 / pi` rounded to 53 bits (about `0.6366197723675814`),
///     the multiplier that turns an angle into a count of quarter-turns.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps all 53 bits of the constant.
/// Why:
///     `x * INV_PIO2` estimates the multiple `n` of `pi/2` nearest to `x` before the
///     multi-part subtraction refines the remainder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const INV_PIO2 = 6.36619772367581382433e-01;
/// ```
/// 53 bits of 2/pi
const INV_PIO2: f64 = 6.36619772367581382433e-01; /* 0x3FE45F30, 0x6DC9C883 */
/// What:
///     `PIO2_1: f64` holds the first 33 bits of `pi/2` (about `1.5707963267341256`).
///     Its type `f64` (siblings `f32`,
///     `f128`) lets the product `n * PIO2_1` be exact
///     for small `n`.
/// Why:
///     Splitting `pi/2` into 33-bit chunks means each chunk's product with a small integer
///     `n` can be subtracted exactly,
///     keeping the remainder's bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PIO2_1 = 1.57079632673412561417e+00;
/// ```
/// first 33 bits of pi/2
const PIO2_1: f64 = 1.57079632673412561417e+00; /* 0x3FF921FB, 0x54400000 */
/// What:
///     `PIO2_1T: f64` is the remainder `pi/2 - PIO2_1` (about `6.0771e-11`),
///     the tail of the first chunk.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the tail's own precision.
/// Why:
///     Every subtraction with `PIO2_1` must also subtract `n * PIO2_1T` so the first chunk's truncation is corrected.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PIO2_1T = 6.07710050650619224932e-11;
/// ```
/// pi/2 - PIO2_1
const PIO2_1T: f64 = 6.07710050650619224932e-11; /* 0x3DD0B461, 0x1A626331 */
/// What:
///     `PIO2_2: f64` is the first 33 bits of the tail `PIO2_1T` (about `6.07710050630e-11`).
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the second chunk exact in products.
/// Why:
///     When the first reduction loses more than 16 bits of exponent,
///     the second round subtracts this chunk to gain another ~33 bits of precision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PIO2_2 = 6.07710050630396597660e-11;
/// ```
/// second 33 bits of pi/2
const PIO2_2: f64 = 6.07710050630396597660e-11; /* 0x3DD0B461, 0x1A600000 */
/// What:
///     `PIO2_2T: f64` is `pi/2 - (PIO2_1 + PIO2_2)` (about `2.0222662488e-21`),
///     the tail after the first two chunks.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the tail's own precision.
/// Why:
///     The second reduction round subtracts `n * PIO2_2T` to account for the second chunk's truncation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PIO2_2T = 2.02226624879595063154e-21;
/// ```
/// pi/2 - (PIO2_1+PIO2_2)
const PIO2_2T: f64 = 2.02226624879595063154e-21; /* 0x3BA3198A, 0x2E037073 */
/// What:
///     `PIO2_3: f64` is the first 33 bits of the second tail (about `2.0222662487e-21`).
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the third chunk exact in products.
/// Why:
///     The third reduction round fires when more than 49 bits were lost and needs this
///     chunk for the final ~33 bits of precision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PIO2_3 = 2.02226624871116645580e-21;
/// ```
/// third 33 bits of pi/2
const PIO2_3: f64 = 2.02226624871116645580e-21; /* 0x3BA3198A, 0x2E000000 */
/// What:
///     `PIO2_3T: f64` is `pi/2 - (PIO2_1 + PIO2_2 + PIO2_3)` (about `8.4784e-32`),
///     the tail after three chunks.
///     Its type `f64` (siblings `f32`,
///     `f128`) keeps the tail's own precision.
/// Why:
///     The third round subtracts `n * PIO2_3T` to complete the 151-bit reduction that
///     covers every angle this reducer accepts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PIO2_3T = 8.47842766036889956997e-32;
/// ```
/// pi/2 - (PIO2_1+PIO2_2+PIO2_3)
const PIO2_3T: f64 = 8.47842766036889956997e-32; /* 0x397B839A, 0x252049C1 */

// return the remainder of x rem pi/2 in y[0]+y[1]
// rusty_mp3: large x is not supported (see `out_of_range`)
//
// caller must handle the case when reduction is not needed: |x| ~<= pi/4 */
/// What:
///     `rem_pio2(x)` returns `(n, y0, y1)` with `x = n * (pi/2) + y0 + y1`,
///     where `n` is the signed nearest integer multiple of `pi/2` (a 32-bit signed integer,
///     siblings `u32`,
///     `i64`) and `y0`,
///     `y1` are two `f64` parts whose sum is the small remainder in `[-pi/4, pi/4]`.
///     The caller must already know reduction is needed (`|x|` above `pi/4`).
/// Why:
///     `sin` and `cos` use the quadrant `n mod 4` and the two-part remainder in their short polynomials;
///     keeping two parts preserves the low bits of the original angle.
///     A worked example:
///     `rem_pio2(2.0)` returns `(1, 0.4292036732051034, 1.2e-16)`,
///     so `sin(2.0) = k_cos(y0, y1)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remPio2(x: number): [number, number, number] {
///   // for |x| near small multiples of pi/2, subtract the matching chunk directly;
///   // for medium x use the medium() helper; for larger x return outOfRange().
/// }
/// ```
pub(crate) fn rem_pio2(x: f64) -> (i32, f64, f64) {
    // What:     `sign` is the top bit of `x` (0 for positive, 1 for negative),
    //           extracted from the `u64` bit pattern and narrowed to `i32`
    //           (a 32-bit signed integer, siblings `u32`, `i64`).
    // Why:      The reduction branches choose subtraction or addition depending on the sign
    //           of the angle, and work with its magnitude bits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sign = Number(float64Bits(x) >> 63n);
    // ```
    let sign = (f64::to_bits(x) >> 63) as i32;
    // What:     `ix` is the high 32 bits of `x` with the sign bit cleared: the unsigned
    //           magnitude word (`u32`, siblings `i32`, `u64`) used for threshold tests.
    // Why:      Comparing magnitudes as words is how the original decides which direct
    //           subtraction (1, 2, 3 or 4 quarter turns) or the slow `medium` path applies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ix = Number((float64Bits(x) >> 32n) & 0x7fffffffn);
    // ```
    let ix = (f64::to_bits(x) >> 32) as u32 & 0x7fffffff;

    /// What:
    ///     `medium(x, ix)` reduces a medium-sized angle (`|x|` up to about `2^20 * pi/2`) with one,
    ///     two or three rounds of subtracting 33-bit chunks of `pi/2`;
    ///     it returns `(n, y0, y1)` like the outer function.
    ///     It is a local helper function,
    ///     not exported,
    ///     so the outer function stays a short dispatcher for small direct cases.
    /// Why:
    ///     The `medium` path is the only one that needs the multi-round loop logic;
    ///     keeping it nested makes clear it is private to this reducer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function medium(x: number, ix: number): [number, number, number] { ... }
    /// ```
    fn medium(
        x: f64,
        ix: u32,
    ) -> (i32, f64, f64) {
        // What:     `tmp` is `x * 2/pi` shifted by `TO_INT` so subtracting `TO_INT`
        //           leaves the nearest integer in floating-point form (`rint` trick).
        // Why:      The estimate `f_n` must be the nearest multiple, not a truncated one,
        //           so the remainder stays within `pi/4` of zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tmp = x * INV_PIO2 + TO_INT;
        // ```
        /* rint(x/(pi/2)), Assume round-to-nearest. */
        let tmp = x * INV_PIO2 + TO_INT;
        // What:     On old x87 targets without SSE2, `force_eval!` forces `tmp` to be
        //           stored as a 64-bit double before the subtraction, preventing an
        //           80-bit intermediate from changing the rounding. The `#[cfg]` line
        //           compiles this out on every modern target.
        // Why:      The original library guards against excess precision on x87; modern
        //           targets already round every intermediate to `f64`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // no effect on modern JS engines: all numbers are already float64
        // ```
        // force rounding of tmp to it's storage format on x87 to avoid
        // excess precision issues.
        #[cfg(all(target_arch = "x86", not(target_feature = "sse2")))]
        let tmp = force_eval!(tmp);
        // What:     `f_n` is `tmp - TO_INT`, the integer multiple `n` in floating-point form,
        //           and `n` is the same value narrowed to `i32` (the quadrant count).
        // Why:      One subtraction recovers `n` without a rounding function; the cast is
        //           exact because `n` is an integer in the supported range.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const f_n = tmp - TO_INT;
        // const n = f_n | 0;
        // ```
        let f_n = tmp - TO_INT;
        let n = f_n as i32;
        // What:     `r` is the first subtraction `x - f_n * PIO2_1`, exact because `f_n`
        //           is integer and `PIO2_1` has only 33 significant bits; `w` is the
        //           matching `f_n * PIO2_1T` tail correction.
        // Why:      Splitting pi/2 into chunks keeps the product exact and lets the
        //           remainder keep its low bits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let r = x - f_n * PIO2_1;
        // let w = f_n * PIO2_1T;
        // ```
        let mut r = x - f_n * PIO2_1;
        let mut w = f_n * PIO2_1T; /* 1st round, good to 85 bits */
        // What:     `y0` is the first rounded remainder `r - w`; `ui` is its bit pattern
        //           and `ey` its exponent field, compared with `ex` (the original angle's
        //           exponent) to see how many bits were lost in cancellation.
        // Why:      If more than 16 bits were lost, one 85-bit round is not enough and a
        //           second (or third) round with smaller chunks is needed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let y0 = r - w;
        // const ey = exponentOf(y0);
        // if (ex - ey > 16) { /* round 2 */ }
        // ```
        let mut y0 = r - w;
        let ui = f64::to_bits(y0);
        let ey = (ui >> 52) as i32 & 0x7ff;
        let ex = (ix >> 20) as i32;
        // What:     `ex - ey > 16` detects heavy cancellation; then the code redoes the
        //           remainder with `PIO2_2` / `PIO2_2T`, and if `ex - ey_round2 > 49` does a
        //           third round with `PIO2_3` / `PIO2_3T`.
        // Why:      Each round recovers about 33 more bits, enough to cover every angle up
        //           to the `2^20 * pi/2` limit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (ex - ey > 16) { /* second round */ if (...) { /* third round */ } }
        // ```
        if ex - ey > 16 {
            /* 2nd round, good to 118 bits */
            // What:     `t` keeps the previous `r`, `w` becomes the next chunk's product,
            //           and `r` and `w` are updated to the second-round remainder and tail.
            // Why:      `((t - r) - w)` recovers the part of `t` lost in the subtraction so
            //           the correction stays exact.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const t = r; w = f_n * PIO2_2; r = t - w; w = f_n * PIO2_2T - ((t - r) - w);
            // ```
            let t = r;
            w = f_n * PIO2_2;
            r = t - w;
            w = f_n * PIO2_2T - ((t - r) - w);
            y0 = r - w;
            // What:     `ey_round2` is the new exponent of `y0`; a loss of more than 49 bits
            //           triggers the third round.
            // Why:      The third round has the smallest chunks and covers the extreme case.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const ey2 = exponentOf(y0);
            // if (ex - ey2 > 49) { ... }
            // ```
            let ey_round2 = (f64::to_bits(y0) >> 52) as i32 & 0x7ff;
            if ex - ey_round2 > 49 {
                /* 3rd round, good to 151 bits, covers all cases */
                // What:     Third-round remainder and tail using `PIO2_3` and `PIO2_3T`.
                // Why:      It recovers the final bits for angles that cancelled heavily.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const r0 = r; w = f_n * PIO2_3; r = r0 - w; w = f_n * PIO2_3T - ((r0 - r) - w);
                // ```
                let r_before = r;
                w = f_n * PIO2_3;
                r = r_before - w;
                w = f_n * PIO2_3T - ((r_before - r) - w);
                y0 = r - w;
            }
        }
        // What:     `y1` is the leftover tail `(r - y0) - w`, the difference between the
        //           exact remainder `r` before rounding and the rounded `y0`, minus `w`.
        // Why:      The caller passes both `y0` and `y1` to the polynomial so the tail
        //           contributes its low bits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const y1 = (r - y0) - w;
        // return [n, y0, y1];
        // ```
        let y1 = (r - y0) - w;
        // What:     The tuple tail expression returns the quadrant and the two remainder parts.
        // Why:      The caller needs all three to pick the cosine/sine kernel and supply its
        //           tail argument.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [n, y0, y1];
        // ```
        return (n, y0, y1);
    }

    // What:     `0x400f6a7a` is the high word of `5*pi/4`; the first block covers
    //           angles up to five quarter-turns.
    // Why:      Small multiples of `pi/2` can be subtracted directly with the first chunk
    //           (and its tail), skipping the general `medium` arithmetic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ix <= 0x400f6a7a) { ... }
    // ```
    if ix <= 0x400f6a7a {
        /* |x| ~<= 5pi/4 */
        // What:     `(ix & 0xfffff) == 0x921fb` detects an angle whose top mantissa bits
        //           equal those of `pi/2` (exact cancellation); `medium` handles it.
        // Why:      Subtracting a chunk from such a near-multiple would leave a tiny
        //           remainder that needs the multi-round path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if ((ix & 0xfffff) === 0x921fb) return medium(x, ix);
        // ```
        if (ix & 0xfffff) == 0x921fb {
            /* |x| ~= pi/2 or 2pi/2 */
            return medium(x, ix); /* cancellation -- use medium case */
        }
        // What:     `0x4002d97c` is the high word of `3*pi/4`; inside it one quarter-turn
        //           (`PIO2_1`) is subtracted or added according to the sign.
        // Why:      For a small multiple one chunk suffices and the sign decides direction.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (ix <= 0x4002d97c) { const z = sign ? x + PIO2_1 : x - PIO2_1; ... }
        // ```
        if ix <= 0x4002d97c {
            /* |x| ~<= 3pi/4 */
            // What:     Positive angle: subtract one chunk `PIO2_1` and its tail `PIO2_1T`,
            //           returning quadrant 1 and the two-part remainder.
            // Why:      `x = 1*(pi/2) + y0 + y1` with `y0 = z - PIO2_1T` and
            //           `y1 = (z - y0) - PIO2_1T`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const z = x - PIO2_1; const y0 = z - PIO2_1T; const y1 = (z - y0) - PIO2_1T;
            // return [1, y0, y1];
            // ```
            if sign == 0 {
                let z = x - PIO2_1; /* one round good to 85 bits */
                let y0 = z - PIO2_1T;
                let y1 = (z - y0) - PIO2_1T;
                return (1, y0, y1);
            } else {
                // What:     Negative angle: add the chunk instead, returning quadrant -1.
                // Why:      The remainder keeps the same magnitude and the sign of the
                //           quarter count follows the angle.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const z = x + PIO2_1; ... return [-1, y0, y1];
                // ```
                let z = x + PIO2_1;
                let y0 = z + PIO2_1T;
                let y1 = (z - y0) + PIO2_1T;
                return (-1, y0, y1);
            }
        } else if sign == 0 {
            // What:     Positive angle between `3*pi/4` and `5*pi/4`: subtract two chunks
            //           `2*PIO2_1` plus `2*PIO2_1T`, returning quadrant 2.
            // Why:      The nearest multiple of `pi/2` is two, and the doubled chunk stays
            //           exact for this small count.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const z = x - 2.0 * PIO2_1; const y0 = z - 2.0 * PIO2_1T; ...
            // return [2, y0, y1];
            // ```
            let z = x - 2.0 * PIO2_1;
            let y0 = z - 2.0 * PIO2_1T;
            let y1 = (z - y0) - 2.0 * PIO2_1T;
            return (2, y0, y1);
        } else {
            // What:     The matching negative case adds two chunks and returns quadrant -2.
            // Why:      Same reduction in the other direction.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const z = x + 2.0 * PIO2_1; ... return [-2, y0, y1];
            // ```
            let z = x + 2.0 * PIO2_1;
            let y0 = z + 2.0 * PIO2_1T;
            let y1 = (z - y0) + 2.0 * PIO2_1T;
            return (-2, y0, y1);
        }
    }
    // What:     `0x401c463b` is the high word of `9*pi/4`; this block handles angles up
    //           to nine quarter-turns.
    // Why:      The same direct subtraction works for three and four chunks, with exact
    //           cancellation cases sent to `medium`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ix <= 0x401c463b) { ... }
    // ```
    if ix <= 0x401c463b {
        /* |x| ~<= 9pi/4 */
        // What:     `0x4015fdbc` is the high word of `7*pi/4`; inside it the angle is up to
        //           seven quarter-turns and the code handles three chunks (or exact `3*pi/2`).
        // Why:      Three is the nearest multiple for that band.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (ix <= 0x4015fdbc) { ... }
        // ```
        if ix <= 0x4015fdbc {
            /* |x| ~<= 7pi/4 */
            // What:     `ix == 0x4012d97c` matches exactly `3*pi/2`'s high word and defers
            //           to `medium` for the cancellation.
            // Why:      Subtracting three chunks here would leave a tiny inaccurate remainder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (ix === 0x4012d97c) return medium(x, ix);
            // ```
            if ix == 0x4012d97c {
                /* |x| ~= 3pi/2 */
                return medium(x, ix);
            }
            if sign == 0 {
                // What:     Positive angle up to `7*pi/4`: subtract three chunks and their
                //           tails, returning quadrant 3.
                // Why:      Three is the nearest multiple of `pi/2` in this band.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const z = x - 3.0 * PIO2_1; ... return [3, y0, y1];
                // ```
                let z = x - 3.0 * PIO2_1;
                let y0 = z - 3.0 * PIO2_1T;
                let y1 = (z - y0) - 3.0 * PIO2_1T;
                return (3, y0, y1);
            } else {
                // What:     Negative angle up to `7*pi/4`: add three chunks, return quadrant -3.
                // Why:      Matching reduction on the negative side.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const z = x + 3.0 * PIO2_1; ... return [-3, y0, y1];
                // ```
                let z = x + 3.0 * PIO2_1;
                let y0 = z + 3.0 * PIO2_1T;
                let y1 = (z - y0) + 3.0 * PIO2_1T;
                return (-3, y0, y1);
            }
        } else {
            // What:     `ix == 0x401921fb` matches exactly `2*pi`'s high word, again sent to
            //           `medium`.
            // Why:      `2*pi` cancels with four chunks and needs the careful path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (ix === 0x401921fb) return medium(x, ix);
            // ```
            if ix == 0x401921fb {
                /* |x| ~= 4pi/2 */
                return medium(x, ix);
            }
            if sign == 0 {
                // What:     Positive angle up to `9*pi/4`: subtract four chunks, return quadrant 4.
                // Why:      Four is the nearest multiple of `pi/2` in this band.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const z = x - 4.0 * PIO2_1; ... return [4, y0, y1];
                // ```
                let z = x - 4.0 * PIO2_1;
                let y0 = z - 4.0 * PIO2_1T;
                let y1 = (z - y0) - 4.0 * PIO2_1T;
                return (4, y0, y1);
            } else {
                // What:     Negative angle up to `9*pi/4`: add four chunks, return quadrant -4.
                // Why:      Matching reduction on the negative side.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const z = x + 4.0 * PIO2_1; ... return [-4, y0, y1];
                // ```
                let z = x + 4.0 * PIO2_1;
                let y0 = z + 4.0 * PIO2_1T;
                let y1 = (z - y0) + 4.0 * PIO2_1T;
                return (-4, y0, y1);
            }
        }
    }
    // What:     `0x413921fb` is the high word just below `2^20 * (pi/2)`; angles below it
    //           use the `medium` helper.
    // Why:      `medium` handles up to a million quarter-turns with its round logic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ix < 0x413921fb) return medium(x, ix);
    // ```
    if ix < 0x413921fb {
        /* |x| ~< 2^20*(pi/2), medium size */
        return medium(x, ix);
    }
    // What:     `0x7ff00000` marks infinity/NaN; `x - x` makes a NaN for either and is
    //           returned as both remainder parts with quadrant 0.
    // Why:      The standard requires NaN results for NaN/infinite angles.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ix >= 0x7ff00000) { const y0 = x - x; return [0, y0, y0]; }
    // ```
    /*
     * all other (large) arguments
     */
    if ix >= 0x7ff00000 {
        /* x is inf or NaN */
        let y0 = x - x;
        let y1 = y0;
        return (0, y0, y1);
    }
    // What:     Any remaining finite angle is beyond this port's reduction range; the tail
    //           expression returns `out_of_range()` directly (0 and two NaNs, debug-asserted).
    // Why:      Returning the helper's tuple keeps the same invalid-result marker as the
    //           rest of the ported module; the decoder never reaches this path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return outOfRange();
    // ```
    return out_of_range();
}
