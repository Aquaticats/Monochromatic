//! What:
//!     The fixed-point multiplier tables that turn a quantized level and a 6-bit scalefactor
//!     into a Q23 subband sample (an integer counted in units of `2^-23`).
//!     A scalefactor index `s` means `2^(-s/3)`:
//!     it has an octave part `s / 3`
//!     and a one-of-three part `s % 3` whose mantissas are `1`,
//!     `0.7937` and `0.62996`.
//!     The two tables here combine that mantissa with the quantizer's step size
//!     for ungrouped Layer I / Layer II samples (`L1_MULT`) and for Layer II's
//!     grouped 3/5/9-level samples (`L2_MULT`).
//! Why:
//!     The numbers reproduce FFmpeg's float MPEG audio decoder bit for bit;
//!     a different rounding here would shift every decoded sample.
//!     Building them at compile time from the same literal mantissas keeps the literals in one place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const FRAC_BITS = 23;
//! const FRAC_SCALE = 1.0 / (1 << FRAC_BITS);
//! const SCALE_MANT = [1.0, 0.7937005259, 0.6299605249];
//! const L1_MULT: bigint[][] = /* 15 x 3 */;
//! const L2_MULT: number[][] = /* 3 x 3 */;
//! ```

/// What:
///     `FRAC_BITS` is the number 23,
///     the count of fractional bits in the fixed-point subband samples.
///     `u32` is an unsigned 32-bit integer (siblings `u8`,
///     `u16`,
///     `u64`,
///     `usize`);
///     it matches the shift count type expected by the `<<` and `>>` operators.
/// Why:
///     Both `FRAC_SCALE` and the two multiplier builders need the same `2^23` scale,
///     so it is named once.
const FRAC_BITS: u32 = 23;

/// What:
///     `FRAC_SCALE` is `2^-23`,
///     the value one Q23 fixed-point unit represents in the synthesis
///     filterbank's floating-point scale.
///     It is computed as `1.0 / (1u32 << 23)` rather than written as a decimal so the division is exact.
///     `f32` is a 32-bit floating point number (siblings `f64` and the integers);
///     the synthesis filterbank works in `f32`,
///     so scaling the samples to `f32` here avoids a later cast.
/// Why:
///     A Q23 sample is an integer;
///     multiplying it by this constant converts it to the `f32` amplitude
///     the filterbank expects without introducing rounding,
///     because `2^-23` is a power of two.
///     Layer I and Layer II samples share this conversion with the rest of the decoder.
pub(super) const FRAC_SCALE: f32 = 1.0 / (1u32 << FRAC_BITS) as f32;

/// What:
///     `SCALE_MANT` holds the three mantissas of a scalefactor's fractional octave:
///     `2^(-k/3)` for `k = 0, 1, 2`,
///     namely `1.0`,
///     `0.7937005259` and `0.6299605249`.
///     These are the literal digits FFmpeg's float build writes,
///     not rounded again.
///     `f64` is a 64-bit floating point number (siblings `f32` and integers);
///     the literals are computed in double to match FFmpeg's table initialization before narrowing.
/// Why:
///     The scalefactor step is `2^(-s/3)`,
///     which separates into an octave shift `s / 3`
///     and one of these three mantissas `s % 3`;
///     both multiplier tables start from them.
const SCALE_MANT: [f64; 3] = [1.0, 0.7937005259, 0.6299605249];

/// What:
///     `L1_MULT` is the `[bits - 2][scale % 3]` table of Layer I and Layer II ungrouped multipliers.
///     For a sample of `bits` bits (2..=16) and the fractional part `scale % 3` of the scalefactor,
///     the entry is `norm * 2 * SCALE_MANT[k]` truncated to an integer,
///     where `norm = 2^bits * 2^23 / (2^bits - 1)`.
///     For example,
///     the 2-bit entry at `k = 0` is `4 * 2^23 / 3 * 2 = 22,369,620`.
///     `i64` is a signed 64-bit integer (siblings `i32`,
///     `u32`,
///     `u64`);
///     `l1_unscale` multiplies a 16-bit mantissa by this value before shifting,
///     which needs up to 42 bits and would overflow `i32`.
///     This is FFmpeg's `scale_factor_mult` in its float build:
///     `MULLx(norm, FIXR(m * 2.0), FRAC_BITS)` evaluates to `(float)(m * 2.0) * norm`.
/// Why:
///     A quantized sample is stored as an integer `mant`;
///     the unscale step subtracts the zero level,
///     multiplies by this entry and shifts right by the octave and bit count.
///     The factor 2.0 accounts for the `bits`-bit mantissa range;
///     matching FFmpeg's `f32` multiply and truncation keeps the decoded samples bit-identical.
// The f64 -> f32 rounding and the f32 -> integer truncation ARE the reference
// arithmetic; the products are below 2^26, far inside i64.
#[allow(clippy::cast_possible_truncation)]
pub(super) const L1_MULT: [[i64; 3]; 15] = {
    // What: `t` is the 15-row by 3-column table being filled, `t[i][k]`.
    // `[[0i64; 3]; 15]` makes a mutable fixed-size array of arrays; `i64` matches the constant's type.
    // Why: A `const` block needs a fixed shape it can build in a loop at compile time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const t: bigint[][] = Array.from({ length: 15 }, () => [0n, 0n, 0n]);
    // ```
    let mut t = [[0i64; 3]; 15];
    // What: `i` counts the table rows from 0 to 14; `bits = i + 2` is the sample bit width from 2 to 16.
    // Why: The table is indexed by `bits - 2`, so row `i` stores the values for `bits = i + 2`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let i = 0;
    // ```
    let mut i = 0;
    // What: `while i < 15` loops over the 15 rows.
    // Why: A `while` loop with an explicit counter can run in a `const` initializer
    // (iterator adapters are not const).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (i < 15) {
    // ```
    while i < 15 {
        // What: `bits` is the sample bit width for this row; `1i64 << bits` is `2^bits`.
        // `norm` is `((1 << bits) << FRAC_BITS) / ((1 << bits) - 1)`, a Q23 scale corrected for
        // the mantissa range being `2^bits - 1` nonzero levels.
        // Why: The unscale step divides by `2^bits - 1` so the largest mantissa reaches a fixed range.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bits = i + 2;
        // const norm = ((1n << BigInt(bits)) << 23n) / ((1n << BigInt(bits)) - 1n);
        // ```
        let bits = i + 2;
        let norm = ((1i64 << bits) << FRAC_BITS) / ((1i64 << bits) - 1);
        // What: `k` counts the three fractional scalefactor mantissas.
        // Why: Each row needs one multiplier per `s % 3`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let k = 0;
        // ```
        let mut k = 0;
        // What: `while k < 3` fills the three columns.
        // Why: The three mantissas correspond to the three possible remainders of the scalefactor index.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (k < 3) {
        // ```
        while k < 3 {
            // What: This computes `(SCALE_MANT[k] * 2.0)` rounded to `f32`,
            // multiplies by `norm` in `f32`, then truncates to `i64`.
            // The two `as` casts perform the exact narrowing/truncation FFmpeg's float build does.
            // Why: Storing the same integer multipliers makes the unscale shifts produce the same
            // sample values as the float decoder.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // t[i][k] = BigInt(Math.trunc(Math.fround(SCALE_MANT[k] * 2.0) * Math.fround(Number(norm))));
            // ```
            t[i][k] = ((SCALE_MANT[k] * 2.0) as f32 * norm as f32) as i64;
            // What: `k += 1` advances to the next scalefactor mantissa.
            // Why: The loop must eventually reach `k == 3` and stop.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // k += 1;
            // ```
            k += 1;
        }
        // What: `i += 1` advances to the next bit width.
        // Why: The loop must eventually reach `i == 15` and stop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // i += 1;
        // ```
        i += 1;
    }
    // What: `t` is the last expression of the `const` block, so it is the array value the constant gets.
    // Why: The filled table is what `L1_MULT` holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // t;
    // ```
    t
};

/// What:
///     `L2_MULT` is the `[steps >> 2][scale % 3]` table of Layer II grouped multipliers
///     for grouped classes of 3,
///     5 and 9 steps.
///     Its entry is `round(SCALE_MANT[k] * (4 / steps) * 2^23)`,
///     truncated after adding 0.5.
///     For 3 steps at `k = 0` that is `round(4/3 * 2^23) = 11,184,811`;
///     for 5 steps it is `round(4/5 * 2^23) = 6,710,886`;
///     for 9 steps it is `round(4/9 * 2^23) = 3,728,270`.
///     `i32` is a signed 32-bit integer (siblings `i64`,
///     `u32`,
///     `u16`);
///     the largest entry is below `2^24` and a level times it fits `i32`,
///     so the wider `i64` is not needed.
///     This is FFmpeg's `scale_factor_mult2`,
///     computed in double with `FIXR_OLD`.
/// Why:
///     A grouped Layer II codeword holds three levels in 3,
///     5 or 9 steps;
///     the extra factor `4 / steps` maps those levels to the same full-scale range the ungrouped
///     classes use,
///     and the scalefactor mantissa scales that band's loudness.
// Truncation after `+ 0.5` is the reference's rounding; values are below 2^24.
#[allow(clippy::cast_possible_truncation)]
pub(super) const L2_MULT: [[i32; 3]; 3] = {
    // What: `v` holds the three `4 / steps` factors for 3, 5 and 9 steps, in table row order.
    // Why: Row `steps >> 2` maps 3 -> 0, 5 -> 1 and 9 -> 2, matching this array and the loop index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const v = [4.0 / 3.0, 4.0 / 5.0, 4.0 / 9.0];
    // ```
    let v = [4.0 / 3.0, 4.0 / 5.0, 4.0 / 9.0];
    // What: `t` is the 3-row by 3-column table being filled; `i32` matches the constant's element type.
    // Why: A fixed-size array can be built in a `const` loop and copied into the static table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const t: number[][] = Array.from({ length: 3 }, () => [0, 0, 0]);
    // ```
    let mut t = [[0i32; 3]; 3];
    // What: `i` counts the three step classes (3, 5, 9).
    // Why: Each row corresponds to one grouped class.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let i = 0;
    // ```
    let mut i = 0;
    // What: `while i < 3` loops over the three classes.
    // Why: It is the const-compatible form of the loop over rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (i < 3) {
    // ```
    while i < 3 {
        // What: `k` counts the three fractional scalefactor mantissas.
        // Why: Each row needs one multiplier per `s % 3`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let k = 0;
        // ```
        let mut k = 0;
        // What: `while k < 3` fills the three columns of this row.
        // Why: It is the const-compatible form of the inner loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (k < 3) {
        // ```
        while k < 3 {
            // What: `(SCALE_MANT[k] * v[i] * (1u32 << FRAC_BITS) as f64 + 0.5) as i32` computes the
            // double-precision product, adds 0.5 and truncates to `i32`, which rounds to nearest.
            // The cast of `1u32 << 23` to `f64` keeps the multiplication in double.
            // Why: Storing the rounded double values matches FFmpeg's `FIXR_OLD` table.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // t[i][k] = Math.trunc(SCALE_MANT[k] * v[i] * (1 << 23) + 0.5);
            // ```
            t[i][k] = (SCALE_MANT[k] * v[i] * (1u32 << FRAC_BITS) as f64 + 0.5) as i32;
            // What: `k += 1` advances to the next scalefactor mantissa.
            // Why: The loop must stop after three mantissas.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // k += 1;
            // ```
            k += 1;
        }
        // What: `i += 1` advances to the next grouped class.
        // Why: The loop must stop after three classes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // i += 1;
        // ```
        i += 1;
    }
    // What: `t` is the last expression of the `const` block and becomes the constant's value.
    // Why: The filled table is what `L2_MULT` holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // t;
    // ```
    t
};

/// What:
///     `tests` is the sidecar test module `requantization_tables_tests.rs` beside this file.
///     `#[cfg(test)]` excludes it from the shipped binary,
///     and `#[path = "requantization_tables_tests.rs"]` points at the file beside this one.
/// Why:
///     The multiplier spot tests stay out of the source file's line budget while remaining
///     a child module that reaches the private tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { describe, it, expect } from 'vitest';
/// ```
#[cfg(test)]
#[path = "requantization_tables_tests.rs"]
mod tests;
