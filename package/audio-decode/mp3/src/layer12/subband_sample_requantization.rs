//! What:
//!     Turns the quantized codewords of one subband into Q23 subband samples
//!     for Layer II,
//!     and holds the integer unscale functions that define the reference arithmetic.
//!     `layer1_frame_reader.rs` calls [`l1_unscale`] directly,
//!     while `layer2_frame_reader.rs` describes each subband with a [`Field`] and reads three samples per field
//!     for a twelfth of a frame.
//! Why:
//!     The quantizer classes,
//!     the grouped 3/5/9-level lookup tables and the 64-bit window reads
//!     are the hot part of Layer II decoding,
//!     and both the plain and AVX2 paths must produce the exact same bits.
//!     Keeping the descriptor,
//!     the tables and its two readers together lets the AVX2 twin be checked
//!     against the plain one in a sidecar test.
//!
//! # How a codeword becomes a sample
//!
//!     A Layer II allocation value selects a quantization class with 3, 5, 7, 9, 15, 31, ..., 65,535 levels.
//!     Most classes store one sample per codeword of `bits` bits, centred around zero:
//!     the zero level is `2^(bits-1) - 1`, so the 3-bit mantissa 7 is level 0.
//!     Three classes (3, 5 and 9 levels) store a GROUPED triple in one codeword:
//!     the codeword is three base-`steps` digits (least significant first),
//!     each with `steps / 2` subtracted to centre it around zero.
//!     For example the 5-bit codeword `01010` (10) in the 3-step class has digits 1, 0, 1,
//!     so its levels are 0, -1, 0.
//!     A scalefactor index `s` then gives each level its amplitude:
//!     `multiplier / 2^(octave + bit-count)` times `2^-23`,
//!     where `octave = s / 3` and the multiplier already carries the `2^(-(s % 3)/3)` mantissa.
//!     At scalefactor index 0 the 3-step multiplier is 11,184,811,
//!     so the level -1 becomes `-11,184,811 / 2^23`, about `-1.3333` in the filterbank's input scale,
//!     and the level 0 stays 0.
//!     Raising the scalefactor index by 3 halves the multiplier along with that band's amplitude,
//!     which is a 6 dB drop in the final sound.
//!
//! # How the fast path stays exact
//!
//!     `l1_unscale` and `l2_unscale_group` implement the reference formula
//!     `floor(level * (mult / 2^shift) + 1/2)`.
//!     The plain path computes that in `f64` with one multiply, an add and a floor,
//!     and the product is exact in `f64` because it needs at most 41 significant bits.
//!     The AVX2 path does the same floating-point operations on four lanes at once,
//!     and rebuilds the levels of an ungrouped class with a fixed-point shift
//!     that bends the bit pattern of `2^52` into a double.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function requantize(level: number, scale: number): number {
//!   return Math.floor(level * scale + 0.5) * Math.pow(2, -23);
//! }
//! ```

/// What:
///     `QUANT_BITS` and `QUANT_STEPS` are the Layer II quantization tables from
///     `layer2_allocation_tables`:
///     `QUANT_BITS[q]` is the codeword width (negative marks a grouped 3/5/9-step class)
///     and `QUANT_STEPS[q]` is the number of levels in class `q`.
///     Their siblings are the allocation rows in that same module,
///     which map a subband's allocation value to one of these `q` indices.
/// Why:
///     Building a `Field` and the grouped lookup tables needs the class's bit width and step count,
///     and both come from the one table that defines the format.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { QUANT_BITS, QUANT_STEPS } from './layer2_allocation_tables.ts';
/// ```
use super::layer2_allocation_tables::{
    QUANT_BITS,
    QUANT_STEPS,
};

/// What:
///     `FRAC_SCALE`,
///     `L1_MULT` and `L2_MULT` are the fixed-point tables from `requantization_tables`:
///     the `2^-23` scale,
///     the ungrouped multipliers and the grouped multipliers.
///     Their siblings are the integer unscale functions in this file,
///     which use the same values.
/// Why:
///     This file turns levels into floating-point samples,
///     so it needs the exact multipliers FFmpeg's float decoder uses and the shared `2^-23` scale.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { FRAC_SCALE, L1_MULT, L2_MULT } from './requantization_tables.ts';
/// ```
use super::requantization_tables::{
    FRAC_SCALE,
    L1_MULT,
    L2_MULT,
};

/// What:
///     `BitReader` is the MSB-first cursor over the frame payload:
///     `window()` returns the next 64 bits and `skip(n)` advances by a field width.
///     It is imported instead of reimplemented because both the Layer I reader and this file read
///     the same payload from the same cursor.
/// Why:
///     `read_twelfth_plain` and `read_twelfth_avx2` read the next codeword for every field
///     from one borrowed reader,
///     keeping the bit position exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { BitReader } from '../bitio.ts';
/// ```
use crate::bitio::BitReader;

/// What:
///     `GRANULE_LINES` is 576,
///     the number of subband samples in one granule's buffer
///     (32 subbands * 18 time lines).
///     Its siblings `SUBBAND_LINES` (18) and `SUBBANDS` (32) are the factors of that count.
/// Why:
///     The destination slice `half` has `[f32; GRANULE_LINES]` per channel,
///     so its type and the offset arithmetic in this file must agree with that constant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { GRANULE_LINES } from '../frame.ts'; const GRANULE_LINES = 576;
/// ```
use crate::frame::GRANULE_LINES;

/// What:
///     `l1_unscale` is the integer requantization of one ungrouped sample,
///     FFmpeg's `l1_unscale` in Q23.
///     It subtracts the zero-level offset `2^n - 1` from the `n + 1`-bit mantissa,
///     multiplies by the table entry for the bit width and scalefactor fraction,
///     adds half the shift for rounding,
///     shifts right by the octave plus `n`,
///     and returns the signed Q23 integer.
///     `n` is the allocation value (bit width minus one,
///     1..=15),
///     `mant` the read bits and `scale` the 6-bit scalefactor index (0..=63).
///     The return type is `i32` because the value fits below `2^26`;
///     the intermediate product uses `i64` before the shift narrows it back.
/// Why:
///     `layer1_frame_reader.rs::read_layer1` calls this for every allocated sample,
///     and the tests compare the float `requantize` path against this exact integer reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function l1Unscale(n: number, mant: number, scale: number): number {
///   const shift = Math.floor(scale / 3) + n;
///   const mult = L1_MULT[Math.min(Math.max(n - 1, 0), 14)][scale % 3];
///   const val = (BigInt(mant) - (1n << BigInt(n)) + 1n) * mult;
///   return Number((val + (1n << BigInt(shift - 1))) >> BigInt(shift));
/// }
/// ```
#[inline]
pub(super) fn l1_unscale(
    n: u32,
    mant: u32,
    scale: u8,
) -> i32 {
    // What: `u32::from(scale / 3) + n` is the right-shift amount:
    // the scalefactor's octave `scale / 3` (0..=21) plus the bit width minus one `n` (1..=15),
    // so 1..=36. `u32` matches the shift count type.
    // Why: The multiplier carries the fractional scalefactor mantissa already;
    // the octave moves the binary point and `n` removes the mantissa's bit scaling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shift = Math.floor(scale / 3) + n;
    // ```
    let shift = u32::from(scale / 3) + n; // 1..=36: `n` is 1..=15, `scale / 3` 0..=21
    // What: `L1_MULT[...]` picks the multiplier for bit width `n + 1` (row `n - 1`, clamped to 0..=14)
    // and scalefactor fraction `scale % 3`. `n as usize` widens the index,
    // `.saturating_sub(1)` clamps a zero `n` to row 0 and `.min(14)` clamps row 15 to the last row.
    // Why: Allocation values are 1..=15;
    // `n = 15` is rejected for Layer I but Layer II can use 16-bit samples, where row 14 is valid.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mult = L1_MULT[Math.min(Math.max(n - 1, 0), 14)][scale % 3];
    // ```
    let mult = L1_MULT[(n as usize).saturating_sub(1).min(14)][usize::from(scale % 3)];
    // What: `(i64::from(mant) - (1i64 << n) + 1) * mult` widens `mant` to `i64`,
    // subtracts the zero-level offset `2^n - 1` and multiplies by the multiplier.
    // Why: The product reaches about 42 bits, so it must be computed in 64-bit arithmetic
    // to avoid overflow before the right shift.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const val = (BigInt(mant) - (1n << BigInt(n)) + 1n) * mult;
    // ```
    let val = (i64::from(mant) - (1i64 << n) + 1) * mult;
    // What: `(val + (1i64 << (shift - 1))) >> shift` adds half of `2^shift` and arithmetic-shifts
    // right by `shift`; for a signed integer that rounds to nearest.
    // Why: This is FFmpeg's rounding formula and produces the exact Q23 integer for each level.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shifted = (val + (1n << BigInt(shift - 1))) >> BigInt(shift);
    // ```
    let shifted = (val + (1i64 << (shift - 1))) >> shift;
    // What: `shifted as i32` narrows the 64-bit result to a signed 32-bit integer,
    // allowed with the lint exception because the value is below `2^26` in magnitude after the shift.
    // Why: The result is the Q23 sample integer, and downstream code casts to `f32` once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = Number(shifted); // fits 32-bit signed
    // ```
    // |val| < 2^16 * 2^25, and the shift is at least `n`, so |r| < 2^26.
    #[allow(clippy::cast_possible_truncation)]
    let result = shifted as i32;
    // What: `return result` hands the Q23 integer to `layer1_frame_reader.rs`.
    // Why: Layer I and the tests need the integer value, not a rounded float.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return result;
    // ```
    return result;
}

/// What:
///     `l2_unscale_group` is the integer requantization of one sample from a grouped triple,
///     FFmpeg's `l2_unscale_group` in Q23.
///     It subtracts `steps / 2` from the mantissa to centre the levels,
///     multiplies by the grouped table entry for `steps` and the scalefactor fraction,
///     and shifts right by the scalefactor's octave with rounding.
///     `steps` is 3,
///     5 or 9;
///     `mant` is one base-`steps` digit
///     (a little above `steps - 1` for an out-of-range codeword,
///     which FFmpeg tolerates);
///     `scale` is the 6-bit scalefactor index.
/// Why:
///     The production reader uses the float `requantize` path instead,
///     and `fields_requantize_as_the_integer_forms_do` in `subband_sample_requantization_tests.rs`
///     and `multiplier_tables_match_ffmpeg_float_build` in `requantization_tables_tests.rs`
///     compare the integer form against production,
///     so it exists only in test builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function l2UnscaleGroup(steps: number, mant: number, scale: number): number {
///   const shift = Math.floor(scale / 3);
///   const level = mant - (steps >> 1);
///   const val = level * L2_MULT[steps >> 2][scale % 3];
///   return shift > 0 ? Math.floor((val + (1 << (shift - 1))) / (1 << shift)) : val;
/// }
/// ```
#[cfg(test)]
pub(super) fn l2_unscale_group(
    steps: u32,
    mant: u32,
    scale: u8,
) -> i32 {
    // What: `u32::from(scale / 3)` is the shift amount from the scalefactor's octave (0..=21).
    // Why: The grouped multiplier carries only the fractional scalefactor mantissa,
    // and the octave determines how many bits to shift the product right.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shift = Math.floor(scale / 3);
    // ```
    let shift = u32::from(scale / 3); // 0..=21
    // What: `mant as i32 - (steps >> 1) as i32` subtracts half the step count from the digit.
    // The two casts are safe because `mant` is below 16 and `steps / 2` at most 4;
    // the lint exception notes this.
    // Why: Codeword digits are unsigned 0..steps-1 and must be centred around zero before scaling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const level = mant - (steps >> 1);
    // ```
    // `mant` < 16 and `steps / 2` <= 4: the difference fits easily.
    #[allow(clippy::cast_possible_wrap)]
    let level = mant as i32 - (steps >> 1) as i32;
    // What: `level * L2_MULT[(steps >> 2) as usize][usize::from(scale % 3)]` multiplies the level
    // by the grouped multiplier for this step class and scalefactor fraction.
    // Why: This is the integer product the shift below rounds into a Q23 sample.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const val = level * L2_MULT[steps >> 2][scale % 3];
    // ```
    let val = level * L2_MULT[(steps >> 2) as usize][usize::from(scale % 3)];
    // What: When `shift > 0`, `(val + (1 << (shift - 1))) >> shift` adds half the divisor and
    // arithmetic-shifts right to round to nearest;
    // when the octave is zero, the whole product is returned unchanged.
    // Why: `shift == 0` means the scalefactor has no octave part, so there is no division to round.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return shift > 0 ? Math.floor((val + (1 << (shift - 1))) / (1 << shift)) : val;
    // ```
    if shift > 0 {
        return (val + (1 << (shift - 1))) >> shift;
    } else {
        return val;
    }
}

/// What:
///     `Field` describes how one subband's codewords are read and scaled for a twelfth of a frame:
///     where its three samples go in the destination half,
///     which channel or channels they belong to,
///     how many bits a codeword uses,
///     the lookup table for a grouped class or the bit width and zero level for an ungrouped one,
///     and the per-channel floating scale factor.
///     It is `Clone` and `Copy` because it is stored in a small array and copied by value,
///     and `Default` fills the unused tail of that array before it is replaced.
/// Why:
///     Building a field for every subband and part would recompute its constants twice;
///     one `Field` per allocated subband and part carries everything the read loop needs,
///     and the AVX2 path reads its precomputed masks and offsets from the same descriptor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Field = {
///   at: number; ch: number; shared: boolean; width: number;
///   levels: number[][]; bits: number; zero: number;
///   down: number[]; mask: number; above: number; scale: [number, number];
/// };
/// ```
#[derive(Clone, Copy, Default)]
pub(super) struct Field {
    /// What:
    ///     `at` is the starting offset in the destination half's line array for this subband:
    ///     `subband_index * SUBBAND_LINES` (18 per subband).
    ///     `usize` matches slice indices (siblings `u32`,
    ///     `u64`);
    ///     it is added to the time offset and used as a slice bound.
    /// Why:
    ///     Samples are stored subband-major,
    ///     so a subband's three samples at one time line sit
    ///     contiguously at `at + time_offset`.
    at: usize,
    /// What:
    ///     `ch` is the first channel this field writes,
    ///     0 or 1.
    ///     `usize` matches the channel index and the array subscript.
    /// Why:
    ///     The reader loops from `ch` through `ch + shared`,
    ///     so a non-shared field writes one channel
    ///     and a shared intensity field writes both.
    ch: usize,
    /// What:
    ///     `shared` is true when the second channel uses the same codeword as the first
    ///     (an intensity-stereo subband at or above the bound).
    ///     `bool` holds that one-bit fact;
    ///     a sibling integer would need masking at each use.
    /// Why:
    ///     A shared field reads one codeword and writes both channels with their own scalefactors,
    ///     while an unshared stereo field reads one codeword per channel.
    pub(super) shared: bool,
    /// What:
    ///     `width` is the number of bits one field's codeword occupies in the frame:
    ///     `bits` for a grouped triple and `3 * bits` for three ungrouped samples.
    ///     `u32` matches `self.bits` and the shift expression `64 - self.width` (siblings `u8`,
    ///     `usize`).
    /// Why:
    ///     The reader skips this many bits after taking the next 64-bit window.
    width: u32,
    /// What:
    ///     `levels` is the lookup table for a grouped class:
    ///     row `v` holds the three signed levels of codeword `v` plus a trailing zero.
    ///     It is a borrowed reference `&'static [[i8; 4]]` to a table in the binary;
    ///     the sibling `Vec` would allocate and an owned array could not choose among three tables.
    ///     An empty slice means an ungrouped class whose levels are extracted by bit shifts.
    ///     Each level is `i8` because the values are small (within -4..=8);
    ///     the fourth slot pads the row to four bytes so the AVX2 path can load it as one 32-bit integer.
    /// Why:
    ///     Grouped codewords are read often and the table replaces three divisions per codeword,
    ///     while the empty slice marks the other path without a separate flag.
    levels: &'static [[i8; 4]],
    /// What:
    ///     `bits` is the width of one ungrouped sample in bits,
    ///     and also the width of the grouped codeword for a grouped class.
    ///     `u32` fits the maximum 16-bit sample and matches the shift arithmetic.
    /// Why:
    ///     For ungrouped classes three samples sit back to back at this width;
    ///     the `mask` and `zero` fields below derive from it.
    bits: u32,
    /// What:
    ///     `zero` is the integer value of level 0 for an ungrouped sample:
    ///     `2^(bits - 1) - 1`.
    ///     `i32` holds the signed subtraction result (siblings `u32`,
    ///     `i64`);
    ///     levels are computed by subtracting this from an unsigned mantissa,
    ///     which can go negative.
    /// Why:
    ///     Subtracting this offset centres the unsigned codeword around zero,
    ///     matching `l1_unscale`'s `mant + (-1 << n) + 1` with `n = bits - 1`.
    zero: i32,
    /// What:
    ///     `down` is the AVX2 shift table for extracting three ungrouped samples from one word:
    ///     `[2 * bits, bits, 0, 0]` are the right shifts for the first,
    ///     second and third sample lanes.
    ///     `[i64; 4]` is the 4-lane 64-bit vector type the `_mm256_srlv_epi64` instruction reads
    ///     from memory;
    ///     the fourth lane is unused padding.
    /// Why:
    ///     One variable shift instruction extracts all three codewords in parallel in the AVX2 path.
    #[cfg(target_arch = "x86_64")]
    down: [i64; 4],
    /// What:
    ///     `mask` is `2^bits - 1`,
    ///     the bit mask that keeps one sample's bits after shifting.
    ///     `i64` matches the 64-bit vector lanes used by the AVX2 extraction (siblings `u32`,
    ///     `i32`);
    ///     the instruction operates on 64-bit lanes.
    /// Why:
    ///     After shifting each lane down by its offset,
    ///     masking isolates the `bits`-bit codeword.
    #[cfg(target_arch = "x86_64")]
    mask: i64,
    /// What:
    ///     `above` is `2^52 + zero`,
    ///     the double value the AVX2 path subtracts after converting
    ///     the extracted integer to its double bit pattern.
    ///     `f64` is used because the AVX2 lane is a double-precision value (siblings `f32`);
    ///     the bias trick only works in the double-precision exponent layout.
    /// Why:
    ///     Adding `2^52` to an integer's bit pattern encodes it as a double exactly,
    ///     and subtracting this precomputed `2^52 + zero` gives `mant - zero` as a double.
    #[cfg(target_arch = "x86_64")]
    above: f64,
    /// What:
    ///     `scale` holds one per-channel float multiplier `mult / 2^shift` for [`requantize`],
    ///     for channel 0 and channel 1.
    ///     `[f64; 2]` stores both in a fixed array;
    ///     `f64` keeps the multiply exact for the Q23 range.
    /// Why:
    ///     Multiplying a level by this precomputed value and adding 0.5 gives `requantize`'s input,
    ///     so the hot read loop does one multiply per sample without recomputing the scalefactor.
    scale: [f64; 2],
}

/// What:
///     `requantize` turns a signed level and its precomputed multiplier `scale` into a Q23 `f32` sample:
///     `x = level * scale + 0.5`,
///     then it floors `x` and multiplies by `FRAC_SCALE` (`2^-23`).
///     `cut = x as i32` truncates toward zero;
///     subtracting 1 when `cut > x` turns that into a floor for negative fractions.
///     `f64` is the working precision because the product needs up to 41 significant bits
///     (siblings `f32`,
///     which has only 24 bits);
///     `f32` is the return type because the synthesis filterbank works in `f32`.
/// Why:
///     Both the integer formulas and the AVX2 block converge on this same arithmetic statement;
///     using one `f64` multiply and floor keeps every path bit-identical.
///
/// They form `(level * mult + 2^(shift - 1)) >> shift`,
/// which is the floor of `level * (mult / 2^shift) + 1/2`.
/// Every step of that is exact in `f64`:
/// `level` has at most 16 bits and `mult` 26,
/// and the lowest bit is `2^-36`.
/// Where `shift` is 0 the product is whole and the half falls away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requantize(level: number, scale: number): number {
///   return Math.floor(level * scale + 0.5) * FRAC_SCALE;
/// }
/// ```
#[allow(clippy::cast_possible_truncation)] // |the value| < 2^26
#[allow(clippy::inline_always)]
#[inline(always)]
fn requantize(
    level: i32,
    scale: f64,
) -> f32 {
    // What: `f64::from(level) * scale + 0.5` multiplies the signed level by the per-level float scale
    // and adds a half so that a later floor rounds to nearest.
    // Why: The integer formula `(level * mult + 2^(shift-1)) >> shift` equals this floor exactly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const x = level * scale + 0.5;
    // ```
    let x = f64::from(level) * scale + 0.5;
    // What: `x as i32` converts the double to an integer toward zero.
    // For negative non-integers that is one too high; the next line corrects it.
    // Why: AVX2 can floor directly, but this scalar path converts through the integer type once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cut = Math.trunc(x);
    // ```
    let cut = x as i32; // towards zero: one too high below it, unless whole
    // What: `(cut - i32::from(f64::from(cut) > x)) as f32 * FRAC_SCALE` subtracts 1 when `cut` is
    // above the true value (a negative fraction), turns the integer into `f32`, and scales by `2^-23`.
    // `f64::from(cut) > x` is a boolean; `i32::from(bool)` makes it 0 or 1.
    // Why: This is exactly `floor(x) * 2^-23`, the Q23 sample the synthesis filterbank reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (cut - (Number(cut) > x ? 1 : 0)) * FRAC_SCALE;
    // ```
    return (cut - i32::from(f64::from(cut) > x)) as f32 * FRAC_SCALE;
}

/// What:
///     `per_level` computes `mult / 2^shift` as an `f64`,
///     the per-level scale [`requantize`] multiplies
///     a level by.
///     `mult` is the table's integer multiplier (`i64` because the ungrouped table is `i64`),
///     `shift` the bit shift (`u32`),
///     and the result is `f64` to keep the division exact.
/// Why:
///     The read loop runs this once per field and channel,
///     not once per sample,
///     so it needs the same value the integer formula divides by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function perLevel(mult: bigint, shift: number): number {
///   return Number(mult) / Math.pow(2, shift);
/// }
/// ```
#[allow(clippy::cast_precision_loss)] // `mult` < 2^26
fn per_level(
    mult: i64,
    shift: u32,
) -> f64 {
    // What: `mult as f64 / (1u64 << shift) as f64` widens the integer multiplier to `f64`,
    // builds `2^shift` in 64 bits and divides.
    // Why: `f64` division by a power of two is exact, so the precomputed scale loses no bits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Number(mult) / (2 ** shift);
    // ```
    return mult as f64 / (1u64 << shift) as f64;
}

/// What:
///     `grouped` builds the lookup table of every codeword of a grouped class with `N` entries
///     and `steps` levels per digit.
///     For codeword `v` it stores three signed levels in the first three bytes and a zero pad in the fourth:
///     `(v % steps) - steps/2`,
///     `((v / steps) % steps) - steps/2`,
///     `(v / steps / steps) - steps/2`.
///     The digits are least significant first,
///     matching the bitstream order of the three samples.
///     An out-of-range codeword leaves a top digit at or above `steps`,
///     which is requantized as is,
///     as FFmpeg's division tables do.
///     It is a `const fn` so the tables are built at compile time;
///     the two casts truncate small values below 16,
///     which the lint exception states.
///     `const` generic `N` is used because one function builds the 32-,
///     128- and 1,024-entry tables
///     with only the array length differing;
///     three copy-pasted loops would be the sibling alternative.
/// Why:
///     A grouped codeword is read in one lookup instead of three integer divisions per sample triple.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function grouped(steps: number, N: number): number[][] {
///   const t = Array.from({ length: N }, () => [0, 0, 0, 0]);
///   const half = Math.floor(steps / 2);
///   for (let v = 0; v < N; v++) {
///     t[v] = [(v % steps) - half, (Math.floor(v / steps) % steps) - half,
///       Math.floor(v / steps / steps) - half, 0];
///   }
///   return t;
/// }
/// ```
#[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)] // digits below 16
const fn grouped<const N: usize>(steps: usize) -> [[i8; 4]; N] {
    // What: `t` is the table being filled, one `[i8; 4]` row per codeword.
    // Why: It is built in a const loop and returned as the table value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const t: number[][] = Array.from({ length: N }, () => [0, 0, 0, 0]);
    // ```
    let mut t = [[0; 4]; N];
    // What: `half = (steps / 2) as i8` is the bias subtracted from each base-`steps` digit to centre it.
    // Why: Digits are unsigned 0..steps-1; subtracting half makes the levels signed around zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const half = Math.floor(steps / 2);
    // ```
    let half = (steps / 2) as i8;
    // What: `v` is the codeword value counted from 0 to `N - 1`.
    // Why: The loop fills one row per possible bit pattern, including out-of-range values,
    // so a lookup never fails.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let v = 0;
    // ```
    let mut v = 0;
    // What: `while v < N` walks all codeword values.
    // Why: It is the const-compatible loop form.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (v < N) {
    // ```
    while v < N {
        // What: This array literal stores the three digits of `v` as signed levels
        // (`v % steps`, `(v / steps) % steps`, `v / steps / steps`, each minus `half`)
        // and a trailing zero pad. The casts narrow the small results to `i8`.
        // Why: The reader indexes this row by the codeword value and gets all three levels in one go.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // t[v] = [(v % steps) - half, (Math.floor(v / steps) % steps) - half,
        //   Math.floor(v / steps / steps) - half, 0];
        // ```
        t[v] = [
            (v % steps) as i8 - half,
            (v / steps % steps) as i8 - half,
            (v / steps / steps) as i8 - half,
            0,
        ];
        // What: `v += 1` advances to the next codeword value.
        // Why: The loop must end after `N` rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // v += 1;
        // ```
        v += 1;
    }
    // What: `t` is the last expression of the const function and becomes its return value.
    // Why: The filled table is what the static constant gets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return t;
    // ```
    return t;
}

/// What:
///     `GROUPED_3` is the 32-entry lookup table for the 3-step grouped class
///     (5-bit codewords:
///     2^5 = 32 rows).
///     Every row maps one 5-bit codeword to its three signed levels plus a zero pad.
/// Why:
///     A 5-bit codeword can be any value 0..=31,
///     so the table covers the whole bit width.
static GROUPED_3: [[i8; 4]; 32] = grouped(3);
/// What:
///     `GROUPED_5` is the 128-entry lookup table for the 5-step grouped class
///     (7-bit codewords:
///     2^7 = 128 rows).
/// Why:
///     It replaces the base-5 digit extraction for every 7-bit grouped codeword.
static GROUPED_5: [[i8; 4]; 128] = grouped(5);
/// What:
///     `GROUPED_9` is the 1,024-entry lookup table for the 9-step grouped class
///     (10-bit codewords:
///     2^10 = 1,024 rows).
/// Why:
///     It replaces the base-9 digit extraction for every 10-bit grouped codeword.
static GROUPED_9: [[i8; 4]; 1024] = grouped(9);

/// What:
///     `per_level_scale` computes the [`requantize`] multiplier for one channel of a field:
///     for a grouped class it uses the grouped table entry for `QUANT_STEPS[q] >> 2` and the
///     scalefactor fraction,
///     divided by `2^octave`;
///     for an ungrouped class it uses the ungrouped table entry for `bits` and the fraction,
///     divided by `2^(octave + bits - 1)`.
///     `q` is the qindex,
///     `bits` the absolute sample bit width,
///     `grouped` the class kind and `scale`
///     the 6-bit scalefactor index;
///     the result is `f64`.
/// Why:
///     `Field::new` needs one scale per channel and this keeps the two-branch formula in one named
///     place;
///     the previous inline closure captured four variables for the same work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function perLevelScale(q: number, bits: number, grouped: boolean, scale: number): number {
///   const oct = Math.floor(scale / 3), third = scale % 3;
///   return grouped ? perLevel(L2_MULT[QUANT_STEPS[q] >> 2][third], oct)
///     : perLevel(L1_MULT[bits - 2][third], oct + bits - 1);
/// }
/// ```
fn per_level_scale(
    q: usize,
    bits: u32,
    grouped: bool,
    scale: u8,
) -> f64 {
    // What: `oct` is the scalefactor's octave `scale / 3` and `third` its remainder `scale % 3`.
    // `u32::from` and `usize::from` widen the byte fields for the arithmetic and table index.
    // Why: The octave is the right-shift amount and `third` picks one of the three mantissa columns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const oct = Math.floor(scale / 3), third = scale % 3;
    // ```
    let (oct, third) = (u32::from(scale / 3), usize::from(scale % 3));
    // What: `if grouped` returns the grouped `per_level` value; otherwise it returns the ungrouped one.
    // `i64::from(L2_MULT[...])` widens the grouped `i32` entry to match `per_level`'s `i64` parameter,
    // and `bits as usize - 2` indexes the ungrouped table by bit width minus two.
    // Why: Grouped classes shift only by the octave and include the extra `4 / steps` factor in the
    // table, while ungrouped samples also divide out the `bits - 1` mantissa range.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (grouped) return perLevel(BigInt(L2_MULT[QUANT_STEPS[q] >> 2][third]), oct);
    // return perLevel(L1_MULT[bits - 2][third], oct + bits - 1);
    // ```
    if grouped {
        return per_level(
            i64::from(L2_MULT[(QUANT_STEPS[q] >> 2) as usize][third]),
            oct,
        );
    }
    return per_level(L1_MULT[bits as usize - 2][third], oct + bits - 1);
}

/// What:
///     `level_byte` returns the single byte of an `i8` level's little-endian representation,
///     which is its bit pattern as a `u8`.
///     `i8` is the signed 8-bit integer stored in the grouped tables;
///     `u8` is the unsigned byte the AVX2 byte-to-integer lane needs (siblings `i32`,
///     `u16`).
/// Why:
///     The AVX2 path needs four bytes to build a 4-lane 32-bit integer before widening to doubles;
///     a named function replaces a no-capture closure so the conversion can be passed as a path.
///     It is compiled only on x86-64,
///     like its AVX2 caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function levelByte(level: number): number { return level & 0xff; }
/// ```
#[cfg(target_arch = "x86_64")]
fn level_byte(level: i8) -> u8 {
    // What: `level.to_le_bytes()` returns a one-element byte array; `[0]` reads that byte.
    // Why: The byte's bit pattern is what the AVX2 `_mm_cvtepi8_epi32` sign-extension expects.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return level & 0xff;
    // ```
    return level.to_le_bytes()[0];
}

/// What:
///     `impl Field` groups the constructor that precomputes one subband's constants
///     and the inline decoder that turns a 64-bit window into three levels.
/// Why:
///     Both methods read the same fields and run in the inner sample loop,
///     so keeping them beside the struct keeps the hot arithmetic in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class Field { constructor(...); read(word: bigint): [number, number, number]; }
/// ```
impl Field {
    /// What:
    ///     `new` builds a `Field` for qindex `q`,
    ///     the two channel scalefactor indices in `scales`,
    ///     the sample offset `at`,
    ///     the first channel `ch` and whether the field is `shared`.
    ///     It resolves the bit width,
    ///     selects the grouped lookup table or marks the class ungrouped,
    ///     computes the per-channel float scale and precomputes the AVX2 masks and bias.
    /// Why:
    ///     The Layer II reader builds one descriptor per allocated subband and part,
    ///     and the read loop then needs no branch on the quantization class beyond the table check.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new(q: number, scales: [number, number], at: number, ch: number, shared: boolean): Field
    /// ```
    pub(super) fn new(
        q: usize,
        scales: [u8; 2],
        at: usize,
        ch: usize,
        shared: bool,
    ) -> Self {
        // What: `u32::from(QUANT_BITS[q].unsigned_abs())` takes the absolute value of the class's
        // bit-width entry, which is negative for grouped classes, and widens it to `u32`.
        // Why: `bits` is the positive width used for masks, shifts and the ungrouped table index;
        // the sign of `QUANT_BITS[q]` only says whether the class is grouped.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bits = Math.abs(QUANT_BITS[q]);
        // ```
        let bits = u32::from(QUANT_BITS[q].unsigned_abs());
        // What: The `match` on `(QUANT_BITS[q] < 0, QUANT_STEPS[q])` picks the grouped table:
        // an empty slice for ungrouped classes, `GROUPED_3` for 3 steps, `GROUPED_5` for 5 and
        // `GROUPED_9` otherwise (9 steps).
        // The borrowed slice `&[[i8; 4]]` points into one of the static tables with no copy.
        // Why: `levels.is_empty()` below tells the read path whether to use the table or bit shifts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const levels = QUANT_BITS[q] < 0
        //   ? (QUANT_STEPS[q] === 3 ? GROUPED_3 : QUANT_STEPS[q] === 5 ? GROUPED_5 : GROUPED_9) : [];
        // ```
        let levels: &[[i8; 4]] = match (QUANT_BITS[q] < 0, QUANT_STEPS[q]) {
            (false, _) => &[],
            (_, 3) => &GROUPED_3,
            (_, 5) => &GROUPED_5,
            _ => &GROUPED_9,
        };
        // What: `grouped = !levels.is_empty()` is true when the table slice has rows.
        // Why: It is the one-bit summary of the class kind used for width and scale selection.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const grouped = levels.length !== 0;
        // ```
        let grouped = !levels.is_empty();
        // What: `scale` is a two-element array holding `per_level_scale` for `scales[0]` and `scales[1]`.
        // Why: Both channels' per-level float multipliers are needed by shared fields and by the
        // per-channel read loop, and computing them once per field avoids repeating them per sample.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const scale = [perLevelScale(q, bits, grouped, scales[0]), perLevelScale(q, bits, grouped, scales[1])];
        // ```
        let scale = [
            per_level_scale(q, bits, grouped, scales[0]),
            per_level_scale(q, bits, grouped, scales[1]),
        ];
        // What: `return Self { ... }` constructs the struct value and is the function's tail.
        // `width` is `bits` for a grouped codeword or `3 * bits` for three ungrouped samples.
        // `zero` is `2^(bits - 1) - 1`, the level-0 mantissa offset.
        // On x86-64, `down` is the 4-lane shift offsets, `mask` the `2^bits - 1` bit mask,
        // and `above` is `2^52 + zero` for the AVX2 integer-to-double trick.
        // Why: Every field is a constant the read loops would otherwise recompute per sample;
        // packing them into a `Copy` descriptor keeps the hot loop branch-light.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { at, ch, shared, width: grouped ? bits : 3 * bits, levels, bits,
        //   zero: (1 << (bits - 1)) - 1, down: [2 * bits, bits, 0, 0],
        //   mask: (1 << bits) - 1, above: 2 ** 52 + ((1 << (bits - 1)) - 1), scale };
        // ```
        return Self {
            at,
            ch,
            shared,
            width: if grouped { bits } else { 3 * bits },
            levels,
            bits,
            zero: (1 << (bits - 1)) - 1,
            #[cfg(target_arch = "x86_64")]
            down: [2 * i64::from(bits), i64::from(bits), 0, 0],
            #[cfg(target_arch = "x86_64")]
            mask: (1 << bits) - 1,
            #[cfg(target_arch = "x86_64")]
            above: 4_503_599_627_370_496.0 + f64::from((1 << (bits - 1)) - 1),
            scale,
        };
    }

    /// What:
    ///     `read` takes the 64-bit `word` at the top of the bit reader's window and returns three
    ///     signed levels for this field.
    ///     For a grouped class it shifts the top `width` bits down and looks the row up in `levels`.
    ///     For an ungrouped class it masks out three `bits`-wide codewords and subtracts `zero`
    ///     from each (first sample from the highest bits,
    ///     then the middle,
    ///     then the lowest).
    /// Why:
    ///     The read functions call this once per field per time line and then requantize the levels;
    ///     a direct table lookup makes the common grouped case one shift and one load.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// read(word: bigint): [number, number, number] {
    ///   const v = word >> BigInt(64 - this.width);
    ///   const row = this.levels[Number(v)];
    ///   if (row) return [row[0], row[1], row[2]];
    ///   const mask = (1 << this.bits) - 1;
    ///   return [((v >> (2 * this.bits)) & mask) - this.zero,
    ///     ((v >> this.bits) & mask) - this.zero, (v & mask) - this.zero];
    /// }
    /// ```
    #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)] // 16 bits at most
    #[allow(clippy::inline_always)]
    #[inline(always)]
    fn read(
        &self,
        word: u64,
    ) -> [i32; 3] {
        // What: `word >> (64 - self.width)` keeps the top `width` bits of the 64-bit window as `v`.
        // Why: The bit reader is MSB-first, so the next codeword sits at the top of the window;
        // grouped classes need `width` bits and ungrouped classes `3 * bits` bits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const v = word >> BigInt(64 - this.width);
        // ```
        let v = word >> (64 - self.width);
        // What: `if let Some(&[a, b, c, _]) = self.levels.get(v as usize)` looks up the grouped table
        // row for `v` (widened to the slice index) and destructures its first three bytes.
        // `return [i32::from(a), i32::from(b), i32::from(c)]` widens each `i8` level to `i32`
        // and returns them in bitstream order.
        // Why: Grouped codewords are the common Layer II case, and the table row already has the
        // levels decoded and centred; an empty table makes `get` return `None` for ungrouped classes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const row = this.levels[Number(v)];
        // if (row) return [row[0], row[1], row[2]];
        // ```
        if let Some(&[a, b, c, _]) = self.levels.get(v as usize) {
            return [i32::from(a), i32::from(b), i32::from(c)];
        }
        // What: `mask = (1 << self.bits) - 1` builds the `bits`-wide mask for one ungrouped sample.
        // Why: Each of the three codewords is isolated by shifting it down and masking.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const mask = (1 << this.bits) - 1;
        // ```
        let mask = (1 << self.bits) - 1;
        // What: `first`, `second` and `third` extract the top, middle and bottom `bits`-wide codewords
        // of `v`, mask them, cast the unsigned value to `i32` and subtract `self.zero`.
        // Why: The three codewords arrive back-to-back with the first sample in the highest bits,
        // and subtracting the zero-level offset turns each into a signed level.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = ((Number(v >> BigInt(2 * this.bits)) & mask)) - this.zero;
        // const second = ((Number(v >> BigInt(this.bits)) & mask)) - this.zero;
        // const third = (Number(v & BigInt(mask))) - this.zero;
        // ```
        let first = ((v >> (2 * self.bits)) & mask) as i32 - self.zero;
        let second = ((v >> self.bits) & mask) as i32 - self.zero;
        let third = (v & mask) as i32 - self.zero;
        // What: The array literal returns the three levels in bitstream order.
        // Why: `read_twelfth_plain` iterates the three levels and writes one sample per level in order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [first, second, third];
        // ```
        return [first, second, third];
    }
}

/// What:
///     `read_twelfth_plain` reads three samples for every field from the bit reader into `half`:
///     for each field it takes the next levels,
///     advances the reader by the field's width,
///     and for each channel the field covers (one,
///     or both when shared) writes three requantized
///     samples at `at + v` in that channel's line array.
///     `v` is the time-line offset within a half (0,
///     3,
///     6,
///     9,
///     12 or 15),
///     `half` is the two-channel destination slice and `br` is the borrowed bit reader.
///     It returns early if the destination slice is too short,
///     which cannot happen for a valid
///     layout because every field's `at + v + 3` stays inside the 576-line half.
/// Why:
///     This is the reference loop for one twelfth of a Layer II frame,
///     and the AVX2 twin is tested against it bit for bit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTwelfthPlain(br: BitReader, fields: Field[], half: Float32Array[], v: number): void {
///   for (const f of fields) {
///     const levels = f.read(br.window()); br.skip(f.width);
///     for (let ch = f.ch; ch <= f.ch + (f.shared ? 1 : 0); ch++) {
///       const out = half[ch & 1].subarray(f.at + v, f.at + v + 3);
///       for (let i = 0; i < 3; i++) out[i] = requantize(levels[i], f.scale[ch & 1]);
///     }
///   }
/// }
/// ```
fn read_twelfth_plain(
    br: &mut BitReader<'_>,
    fields: &[Field],
    half: &mut [[f32; GRANULE_LINES]; 2],
    v: usize,
) {
    // What: `for f in fields` walks the subband descriptors in bitstream order.
    // Why: The frame sends fields subband by subband, channel inside, for each time line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const f of fields) {
    // ```
    for f in fields {
        // What: `f.read(br.window())` extracts three levels from the next 64 bits,
        // and `br.skip(f.width)` advances the reader past this field's codeword bits.
        // Why: Each field consumes exactly `width` bits;
        // reading the window before skipping keeps the bit position exact for the next field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const levels = f.read(br.window()); br.skip(f.width);
        // ```
        let levels = f.read(br.window());
        br.skip(f.width);
        // What: `for ch in f.ch..=f.ch + usize::from(f.shared)` loops over one channel,
        // or both channels when the field is shared; `usize::from(bool)` turns the flag into 0 or 1.
        // Why: An intensity-stereo field carries one codeword applied to both channels with each
        // channel's own scale, while an independent field covers one channel.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let ch = f.ch; ch <= f.ch + (f.shared ? 1 : 0); ch++) {
        // ```
        for ch in f.ch..=f.ch + usize::from(f.shared) {
            // What: `half[ch & 1].get_mut(f.at + v..)` borrows the tail of this channel's line array
            // from the sample offset, and `.and_then(<[f32]>::first_chunk_mut::<3>)` takes the first
            // three elements as a fixed-size `&mut [f32; 3]`.
            // The `let ... else { return; }` exits the whole function when the slice is too short.
            // Why: The three samples sit contiguously, and a fixed-size chunk lets the compiler unroll
            // the three requantizations without bounds checks per element.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const out = half[ch & 1].slice(f.at + v, f.at + v + 3);
            // if (out.length < 3) return;
            // ```
            let Some(out) = half[ch & 1]
                .get_mut(f.at + v..)
                .and_then(<[f32]>::first_chunk_mut::<3>)
            else {
                return;
            };
            // What: `for (o, level) in out.iter_mut().zip(levels)` pairs each destination float with
            // its level and assigns `requantize(level, f.scale[ch & 1])`, the Q23 `f32` sample.
            // Why: All three samples of this field and channel use the same per-level scale,
            // so the scale is read once from the field and reused by the three assignments.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let i = 0; i < 3; i++) out[i] = requantize(levels[i], f.scale[ch & 1]);
            // ```
            for (o, level) in out.iter_mut().zip(levels) {
                *o = requantize(level, f.scale[ch & 1]);
            }
        }
    }
}

/// What:
///     `read_twelfth` dispatches to this CPU's kernel:
///     on x86-64 with AVX2 detected it calls the `unsafe` register path `read_twelfth_avx2`,
///     and on every other CPU it calls `read_twelfth_plain`.
/// Why:
///     `layer2_frame_reader.rs` calls this one function regardless of architecture,
///     while the AVX2 path is selected once per frame by the runtime CPU check;
///     the scalar path is the exact reference and fallback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTwelfth(br: BitReader, fields: Field[], half: Float32Array[], v: number): void {
///   if (hasAvx2()) return readTwelfthAvx2(br, fields, half, v);
///   readTwelfthPlain(br, fields, half, v);
/// }
/// ```
pub(super) fn read_twelfth(
    br: &mut BitReader<'_>,
    fields: &[Field],
    half: &mut [[f32; GRANULE_LINES]; 2],
    v: usize,
) {
    // What: On x86-64, `if crate::decode::isa::use_avx2()` asks the cached CPU feature check whether
    // the AVX2 instruction set is present, then `unsafe { read_twelfth_avx2(...) }` runs the
    // `#[target_feature(enable = "avx2")]` function.
    // The `return` leaves the scalar fallback unreached.
    // Why: AVX2 handles four lanes at once and is the fast path on x86-64;
    // the safety note justifies the `unsafe` call because `use_avx2()` was just true.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (isX86 && useAvx2()) return readTwelfthAvx2(br, fields, half, v);
    // ```
    #[cfg(target_arch = "x86_64")]
    if crate::decode::isa::use_avx2() {
        // SAFETY: `use_avx2()` means the CPU has AVX2.
        return unsafe { read_twelfth_avx2(br, fields, half, v) };
    }
    // What: Every non-x86-64 CPU and every x86-64 CPU without AVX2 reaches this call to the plain loop.
    // Why: The decoder must produce the same samples on all supported targets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readTwelfthPlain(br, fields, half, v);
    // ```
    read_twelfth_plain(br, fields, half, v);
}

/// What:
///     `read_twelfth_avx2` is the AVX2 twin of [`read_twelfth_plain`]:
///     it reads each field's three levels into one 256-bit register of four `f64` lanes,
///     multiplies by the per-channel scale,
///     adds 0.5,
///     floors with `_mm256_floor_pd`,
///     converts to `f32` and scales by `FRAC_SCALE`,
///     then stores the three results.
///     The products and floor are the same exact `f64` operations as [`requantize`],
///     so the output bits match the plain loop (pinned by a sidecar test over random fields and bits).
///     It is `unsafe` because it executes AVX2 instructions;
///     its contract requires the CPU to have AVX2.
/// Why:
///     Layer II reads many small fields per frame;
///     handling three samples with one multiply and one floor per field instead of three scalar calls
///     keeps up with playback on x86-64.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readTwelfthAvx2(br: BitReader, fields: Field[], half: Float32Array[], v: number): void {
///   for (const f of fields) {
///     const word = br.window() >> BigInt(64 - f.width); br.skip(f.width);
///     const levels = /* 4 f64 lanes: table lookup or three masked shifts */;
///     for (let ch = f.ch; ch <= f.ch + (f.shared ? 1 : 0); ch++) {
///       const out = half[ch & 1].slice(f.at + v, f.at + v + 3); if (out.length < 3) return;
///       for (let i = 0; i < 3; i++) out[i] = Math.floor(levels[i] * f.scale[ch & 1] + 0.5) * FRAC_SCALE;
///     }
///   }
/// }
/// ```
///
/// # Safety
/// The CPU must have AVX2.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2")]
#[allow(clippy::cast_possible_wrap, clippy::cast_possible_truncation)] // bit patterns, and `v` < 1024
unsafe fn read_twelfth_avx2(
    br: &mut BitReader<'_>,
    fields: &[Field],
    half: &mut [[f32; GRANULE_LINES]; 2],
    v: usize,
) {
    /// What:
    ///     `std::arch::x86_64::*` brings in the AVX2/SSE intrinsics used below
    ///     (`_mm256_set1_pd`,
    ///     `_mm256_cvtepi32_pd`,
    ///     `_mm256_floor_pd`,
    ///     `_mm_storel_epi64`, ...).
    ///     It is a glob import because each name appears once and the names are long;
    ///     the sibling form would import every intrinsic individually.
    /// Why:
    ///     The AVX2 path is written with raw intrinsics to keep each sample in a register;
    ///     the glob keeps the arithmetic readable.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // import * as simd from 'x86-avx2';
    /// ```
    use std::arch::x86_64::*;
    /// What:
    ///     `BIG` is `2^52` (`4,503,599,627,370,496`),
    ///     the double whose low mantissa bits line up with
    ///     52-bit integers:
    ///     adding an integer below `2^52` to `BIG`'s bit pattern yields the double
    ///     representing `BIG + integer`.
    ///     `f64` is required for that IEEE-754 exponent layout (siblings `f32`,
    ///     which has only 23 bits).
    /// Why:
    ///     The ungrouped path turns a 64-bit integer word into lanes of doubles without scalar casts
    ///     by OR-ing the integer bits with `BIG` and subtracting `2^52 + zero`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const BIG = 4503599627370496; // 2 ** 52
    /// ```
    const BIG: f64 = 4_503_599_627_370_496.0;
    // What: The `unsafe` block contains every intrinsic call; the contract is this function's
    // `# Safety` clause, and nothing here touches memory beyond loading four bytes of a table row
    // and storing two-plus-one floats into the three-element output array.
    // Why: The intrinsics are `unsafe` by Rust's rule even though the CPU check already happened
    // in `read_twelfth`; the block keeps one safety comment over the whole body.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // trusted SIMD block
    // ```
    // SAFETY: AVX2 per this fn's contract. Nothing here touches memory but the load of
    // four `i8`s from an `[i8; 4]` and the stores of two floats and one into `out`, an
    // `[f32; 3]`.
    unsafe {
        // What: `big` is a four-lane register filled with `BIG`,
        // `near` one filled with `0.5`, and `unit` a four-lane 32-bit float register filled with
        // `FRAC_SCALE`.
        // Why: They are the constants for the integer-to-double bias, the rounding half and the
        // final `2^-23` scale, loaded once per twelfth rather than per field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const big = set1pd(BIG), near = set1pd(0.5), unit = set1ps(FRAC_SCALE);
        // ```
        let (big, near) = (_mm256_set1_pd(BIG), _mm256_set1_pd(0.5));
        let unit = _mm_set1_ps(FRAC_SCALE);
        // What: `for f in fields` walks the same descriptors as the plain loop.
        // Why: Both paths must process fields in bitstream order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const f of fields) {
        // ```
        for f in fields {
            // What: `word = br.window() >> (64 - f.width)` extracts the next codeword bits exactly as
            // `Field::read` does, and `br.skip(f.width)` advances the reader.
            // Why: Keeping the window word and width here avoids a function call per field.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const word = br.window() >> BigInt(64 - f.width); br.skip(f.width);
            // ```
            let word = br.window() >> (64 - f.width);
            br.skip(f.width);
            // What: `levels` is the four-lane `__m256d` register holding the field's three levels
            // (plus an unused fourth lane), as doubles.
            // If the grouped table has a row for `word`, the row's four bytes are loaded into the low
            // 32 bits of an XMM register by `_mm_cvtsi32_si128(i32::from_le_bytes(...))`,
            // sign-extended to four 32-bit integers by `_mm_cvtepi8_epi32`, and converted to doubles
            // by `_mm256_cvtepi32_pd`.
            // The bytes come from `levels.map(level_byte)`, which maps each signed `i8` to its byte.
            // Otherwise (an ungrouped class) `all` broadcasts `word as i64` to four 64-bit lanes,
            // `_mm256_srlv_epi64` shifts lane `m` right by `f.down[m]` bits,
            // `_mm256_and_si256` masks to `f.mask`,
            // and `_mm256_or_pd` with `big` bends the integer bits into doubles;
            // subtracting `f.above` subtracts `2^52 + zero`, leaving `mant - zero`.
            // Why: This reproduces `Field::read`'s three levels as exact doubles without branches per
            // sample.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const levels = f.levels[Number(word)]
            //   ? cvtepi32pd(cvtepi8epi32(bytePack(levels)))
            //   : subpd(orpd(cast(srlv(set1i64(Number(word)), f.down), f.mask), big), set1pd(f.above));
            // ```
            let levels = if let Some(levels) = f.levels.get(word as usize) {
                _mm256_cvtepi32_pd(_mm_cvtepi8_epi32(_mm_cvtsi32_si128(i32::from_le_bytes(
                    levels.map(level_byte),
                ))))
            } else {
                let all = _mm256_set1_epi64x(word as i64);
                let extracted = _mm256_and_si256(
                    _mm256_srlv_epi64(all, _mm256_loadu_si256(f.down.as_ptr().cast())),
                    _mm256_set1_epi64x(f.mask),
                );
                let biased = _mm256_or_pd(_mm256_castsi256_pd(extracted), big);
                _mm256_sub_pd(biased, _mm256_set1_pd(f.above))
            };
            // What: `for ch in f.ch..=f.ch + usize::from(f.shared)` loops over the channels this field
            // writes, one or both when shared, as in the plain path.
            // Why: Each channel has its own scale factor for a shared field.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let ch = f.ch; ch <= f.ch + (f.shared ? 1 : 0); ch++) {
            // ```
            for ch in f.ch..=f.ch + usize::from(f.shared) {
                // What: `destination` borrows the tail of this channel's line array from `f.at + v`,
                // and `let ... else { return; }` takes its first three floats as `out_slot` or exits.
                // Why: The output slice must be at least three samples long;
                // the else branch keeps the function from panicking on an impossible short slice.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const destination = half[ch & 1].slice(f.at + v);
                // if (destination.length < 3) return;
                // const outSlot = destination.subarray(0, 3);
                // ```
                let destination = half[ch & 1].get_mut(f.at + v..);
                let Some(out_slot) = destination.and_then(<[f32]>::first_chunk_mut::<3>) else {
                    return;
                };
                // What: `scaled = _mm256_mul_pd(levels, _mm256_set1_pd(f.scale[ch & 1]))` multiplies
                // the four level lanes by this channel's per-level scale.
                // `rounded = _mm256_cvtpd_ps(_mm256_floor_pd(_mm256_add_pd(scaled, near)))` adds 0.5,
                // floors each double lane and narrows four doubles to four `f32` values in the low
                // 128 bits. `quantized = _mm_mul_ps(rounded, unit)` multiplies by `2^-23`.
                // Why: This is `requantize`'s floor, scale and conversion in registers for three samples
                // at once; narrowing after the floor is exact because the floor is below `2^26`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const scaled = mulpd(levels, set1pd(f.scale[ch & 1]));
                // const rounded = cvtpdps(floorpd(addpd(scaled, near)));
                // const quantized = mulps(rounded, unit);
                // ```
                let scaled = _mm256_mul_pd(levels, _mm256_set1_pd(f.scale[ch & 1]));
                let rounded = _mm256_cvtpd_ps(_mm256_floor_pd(_mm256_add_pd(scaled, near)));
                let quantized = _mm_mul_ps(rounded, unit);
                // What: `_mm_storel_epi64(out_slot.as_mut_ptr().cast(), _mm_castps_si128(quantized))`
                // stores the low 64 bits (two `f32` samples) into the first two output slots,
                // and `_mm_store_ss(out_slot.as_mut_ptr().add(2), _mm_movehl_ps(quantized, quantized))`
                // stores the third sample at offset 2.
                // Why: The four-lane multiply produced three useful `f32` values;
                // two stores place them in the `[f32; 3]` destination without touching memory past it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // outSlot[0] = quantized[0]; outSlot[1] = quantized[1]; outSlot[2] = quantized[2];
                // ```
                _mm_storel_epi64(out_slot.as_mut_ptr().cast(), _mm_castps_si128(quantized));
                _mm_store_ss(
                    out_slot.as_mut_ptr().add(2),
                    _mm_movehl_ps(quantized, quantized),
                );
            }
        }
    }
}

/// What:
///     `tests` is the sidecar test module `subband_sample_requantization_tests.rs` beside this file.
///     `#[cfg(test)]` excludes it from the shipped binary,
///     and `#[path = "subband_sample_requantization_tests.rs"]` points at the file beside this one.
/// Why:
///     The requantization and AVX2 comparison tests stay out of the source file's line budget
///     while remaining a child module that reaches the private tables and helper types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { describe, it, expect } from 'vitest';
/// ```
#[cfg(test)]
#[path = "subband_sample_requantization_tests.rs"]
mod tests;
