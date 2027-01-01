//! Requantization:
//! integer Huffman coefficients become dequantized frequency lines.
//!
//! What:
//!     The Huffman decoder produces small signed integers.
//!     Each one is a quantized frequency-line magnitude with its sign.
//!     This stage turns every integer `is` into a frequency line `xr` with
//!     `xr = sign(is) * |is|^(4/3) * 2^(0.25 * A) * 2^(-B)`.
//!     The exponent `A` folds in `global_gain` (minus the format's 210 offset) and,
//!     for short blocks,
//!     subtracts `8 * subblock_gain` for each window.
//!     The exponent `B` folds in the band's scalefactor scaled by `scalefac_scale`
//!     (and adds `preflag * pretab` for long bands the flag boosts).
//!     Example:
//!     a coefficient of 8 with `global_gain = 232`,
//!     scalefactor 3,
//!     and `scalefac_scale = false` has `q = (232 - 210) - 2 * 3 = 16`,
//!     so `2^(16 / 4) = 16`;
//!     `8^(4/3) = 16`,
//!     and the resulting line is `sign * 16 * 16 = sign * 256`.
//!     A quiet band's larger scalefactor lowers its step by about 0.707 per unit
//!     (or 0.5 per unit when `scalefac_scale` is true).
//! Why:
//!     The power law `|is|^(4/3)` is the decoder's inverse of the encoder's quantizer,
//!     and the band scale restores the loudness shape the scalefactors described.
//!     Short blocks also need their Huffman output reordered from scalefactor-band order into subband order;
//!     doing that reorder while writing the dequantized lines avoids a second pass over the spectrum.
//! Gotcha:
//!     Short blocks are reordered:
//!     coded position `window * width + freq` inside a band becomes interleaved line `3 * start + window + 3 * freq`.
//!     A mixed block's lowest two subbands stay in the long layout,
//!     so only its short bands are reordered.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function bandScale(gain: number, scalefacScale: boolean, sf: number): number;
//! function dequant(c: number, low: Float64Array, scale: number): number;
//! function apply(header: FrameHeader, gi: GranuleSideInfo, sf: ScaleFactors,
//!   coeffs: Int32Array, nz: number, out: Float32Array): void;
//! ```

/// What:
///     `BlockType` names the window sequence.
/// Why:
///     The test-only `apply_coded` reference path checks whether a block is short;
///     production checks the same field through the fused decoders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { BlockType } from '../frame.ts';
/// ```
#[cfg(test)]
use crate::frame::BlockType;
/// What:
///     `GRANULE_LINES` is the fixed 576-line spectrum length,
///     and `GranuleSideInfo` supplies the gains and flags.
/// Why:
///     This stage writes exactly one granule's 576 lines,
///     and reads each granule's global gain,
///     subblock gains,
///     preflag and scalefactor scale.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { GRANULE_LINES, type GranuleSideInfo } from '../frame.ts';
/// ```
use crate::frame::{
    GRANULE_LINES,
    GranuleSideInfo,
};
/// What:
///     `FrameHeader` selects the sample-rate band table and version,
///     and `MpegVersion` distinguishes MPEG-1 mixed blocks from MPEG-2/2.5 ones.
/// Why:
///     Band offsets and the number of long bands in a mixed block depend on the header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { type FrameHeader, type MpegVersion } from '../header.ts';
/// ```
use crate::header::{
    FrameHeader,
    MpegVersion,
};
/// What:
///     `powers` holds the exact `2^(n/16)` and `level^(4/3)` lookup tables.
/// Why:
///     The table values are bit-identical to the reference `powf` calls,
///     so decoded samples match the reference decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as powers from '../powers.ts';
/// ```
use crate::powers::{
    self,
    LOW,
};
/// What:
///     `tables` holds the scalefactor-band offsets and the pretab boost table.
/// Why:
///     Both the long and short reorder loops read their band boundaries from one shared table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as tables from '../tables.ts';
/// ```
use crate::tables;

/// What:
///     `ScaleFactors` is the per-band scalefactor record this stage looks values up in.
/// Why:
///     It carries the long and short band values that `band_scale` turns into powers of two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { type ScaleFactors } from './scalefactors.ts';
/// ```
use super::scalefactors::ScaleFactors;
/// What:
///     `Det` supplies the `dpowf` method used only in the out-of-range fallback of `band_scale`.
/// Why:
///     Every in-range exponent comes from the precomputed table,
///     but an exponent outside it still gets the same reference power result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { type Det } from '../dmath/mod.ts';
/// ```
use crate::dmath::Det;

/// Lowest quarter-exponent a band scale can take:
/// `gain_w - 4 * scalefac` with `gain >= -210`,
/// `8 * subblock_gain <= 56` and a 4-bit scalefactor at the x1.0 step (`4 * 15`),
/// with room to spare;
/// long bands add `pretab <= 3`.
///
/// What:
///     `const Q_MIN: i32` is the smallest integer quarter-exponent the lookup table stores,
///     -400.
///     Its sibling `i64` would hold the same small value;
///     `i32` matches the integer arithmetic on gains and scalefactors without casts.
/// Why:
///     The worst legal combination is around -330,
///     so -400 leaves room and makes the table's address range explicit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const Q_MIN = -400;
/// ```
const Q_MIN: i32 = -400;
/// Highest:
/// `global_gain = 255` with a zero scalefactor,
/// `255 - 210 = 45`.
///
/// What:
///     `const Q_MAX: i32` is the largest integer quarter-exponent the lookup table stores,
///     64.
///     Its sibling `i64` would need a cast to index the array;
///     `i32` matches `Q_MIN` and the gain arithmetic.
/// Why:
///     The largest legal gain term is 45,
///     so 64 bounds the table above with room to spare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const Q_MAX = 64;
/// ```
const Q_MAX: i32 = 64;

/// Decision D11:
/// `2^(q / 4)` for every integer `q` in `Q_MIN..=Q_MAX`.
///
/// What:
///     `static POW2_QUARTER` is an immutable lookup table of `f64` powers of two,
///     one entry for each integer quarter-exponent between [`Q_MIN`] and [`Q_MAX`].
///     Its sibling types are a runtime-built `Vec<f64>` and a function call to `powf`;
///     the table is constant after the process starts,
///     so a `static` array avoids allocation and locking.
/// Why:
///     A band's scale exponent is `0.25 * gain - sf_mult * (scalefac + pretab)`,
///     and every term is a small integer times 1/4 or 1/2,
///     so the f64 value is EXACTLY `q / 4` for the integer `q` that [`band_scale`] forms.
///     Reading one table entry replaces a `powf` per band and stays bit-identical to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const POW2_QUARTER = buildTable(Q_MIN, Q_MAX, (q) => Math.pow(2, q / 4));
/// ```
static POW2_QUARTER: [f64; (Q_MAX - Q_MIN) as usize + 1] = {
    // What: start with every table slot zero.
    // Why: the loop below fills every slot; a fixed array needs an initial value.
    let mut t = [0.0; (Q_MAX - Q_MIN) as usize + 1];
    // What: walk the integer exponents from the lowest to the highest inclusive.
    // Why: each index in the array corresponds to exactly one quarter-exponent.
    let mut q = Q_MIN;
    while q <= Q_MAX {
        // What: store `2^(q/4)` as `exp2_16(4 * q)`, since `exp2_16(n)` is `2^(n/16)`.
        // Why: `4 * q` is the same exponent in sixteenths,
        // and `exp2_16` reproduces the reference rounding exactly.
        t[(q - Q_MIN) as usize] = powers::exp2_16(4 * q);
        // What: advance to the next quarter-exponent.
        // Why: the next table slot holds `2^((q + 1)/4)`.
        q += 1;
    }
    // What: return the filled table as the static's initial value.
    // Why: `static` requires a constant expression,
    // and this block is evaluated once at compile time.
    t
};

/// The band scale `2^exp` for `exp = 0.25 * gain - sf_mult * sf`,
/// where `sf` is the scalefactor (plus pretab) and `sf_mult` is 0.5,
/// or 1.0 with `scalefac_scale`.
/// Returns exactly what `2f64.dpowf(exp)` returns.
///
/// What:
///     `fn band_scale(gain, scalefac_scale, sf) -> f64` converts a band's integer gain and scalefactor
///     into the power-of-two amplitude multiplier for every line in that band.
///     Example:
///     `gain = 20`,
///     `scalefac_scale = false`,
///     `sf = 4` gives `q = 20 - 2 * 4 = 12`,
///     so `band_scale` returns `2^(12/4) = 8`.
/// Why:
///     Every line in a band shares this multiplier;
///     computing it once per band is both faster and keeps the exact reference rounding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bandScale(gain: number, scalefacScale: boolean, sf: number): number {
///   const q = gain - (scalefacScale ? 4 * sf : 2 * sf);
///   return q >= -400 && q <= 64 ? POW2_QUARTER[q + 400] : Math.pow(2, q / 4);
/// }
/// ```
#[inline]
pub(crate) fn band_scale(
    gain: i32,
    scalefac_scale: bool,
    sf: i32,
) -> f64 {
    // What: form the integer quarter-exponent: gain minus 4*sf at full step or 2*sf at half step.
    // Why: one scalefactor unit lowers amplitude by 2^-1 when scalefac_scale is true and 2^-0.5 otherwise.
    let q = gain - if scalefac_scale { 4 * sf } else { 2 * sf };
    // What: look up `2^(q/4)` in the static table, allowing for a negative or out-of-range index.
    // Why: the normal case is a bounds-checked array read,
    // while a pathological value still gets the reference answer below.
    match POW2_QUARTER.get((q - Q_MIN) as usize) {
        // What: return the table entry when the exponent is inside the table.
        // Why: it was built to equal `2f64.dpowf(q / 4)` bit for bit.
        Some(&s) => return s,
        // What: evaluate `2^(q/4)` directly when the index is outside the table.
        // Why: Unreachable for side information the parser can produce;
        // evaluated directly so an out-of-range exponent still gets the reference value.
        None => return 2f64.dpowf(0.25 * f64::from(q)),
    }
}

/// Dequantize one line:
/// `sign(c)·|c|^(4/3)·scale`.
///
/// What:
///     `fn dequant(c, low, scale) -> f32` turns one signed Huffman coefficient into a frequency line.
///     It is branchless:
///     for `c == 0`,
///     `sign(0) = 0` and `pow[0] = 0`,
///     so the product is `0.0`,
///     identical to a guard,
///     which kept the per-line loop from vectorizing.
///     `pow` is the hoisted table for levels below [`LOW`].
/// Why:
///     The Huffman stage calls this for every nonzero line;
///     a branch-free body lets the compiler run several lines at once,
///     and the hoisted table avoids repeated table lookup setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dequant(c: number, low: Float64Array, scale: number): number {
///   return (Math.sign(c) * low[Math.abs(c)] * scale) as float32;
/// }
/// ```
#[inline]
pub(crate) fn dequant(
    c: i32,
    low: &[f64; LOW],
    scale: f64,
) -> f32 {
    // What: multiply sign, the hoisted `|c|^(4/3)` table value and the band scale in f64, then narrow once to f32.
    // Why: the reference arithmetic does the same in double precision and stores the result as a 32-bit sample line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return float32(f64(Math.sign(c)) * power(low, Math.abs(c)) * scale);
    // ```
    return (f64::from(c.signum()) * powers::power(low, c.unsigned_abs()) * scale) as f32;
}

/// Consecutive coded values of a short block that share a scale:
/// a window's lines of one band,
/// or a band of the long part of a mixed block.
/// Value `i` belongs on line `i * step - less`.
///
/// What:
///     `struct Run` describes one linear stretch of Huffman output values and where each lands after reorder.
///     `step` is 1 for the long part or 3 for interleaved short windows;
///     `less` shifts the mapped line back to the band's start.
/// Why:
///     The fused short-block decoder walks the Huffman output once;
///     one `Run` per band-window tells it the scale and destination without recomputing band offsets per value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Run = { end: number; step: number; less: number; scale: number; top: number };
/// ```
#[derive(Clone, Copy)]
pub(crate) struct Run {
    /// The first value past it.
    ///
    /// What:
    ///     `end: usize` is the first coded index that belongs to the next run.
    ///     `usize` matches the index arithmetic and lengths of the 576-line array.
    /// Why:
    ///     The fused decoder advances runs by comparing the current value index with this boundary.
    pub end: usize,
    /// Distance between the mapped lines of consecutive values:
    /// 1 in the long layout,
    /// 3 between windows.
    ///
    /// What:
    ///     `step: usize` is how many spectrum lines separate two consecutive coded values of this run.
    ///     Its siblings `u32` and `i32` would need casts in the index arithmetic;
    ///     `usize` keeps the mapping expression in one type.
    /// Why:
    ///     Short-block windows interleave,
    ///     so step is 3;
    ///     the mixed long part is contiguous,
    ///     so step is 1.
    pub step: usize,
    /// How much to subtract after multiplying by `step` to land on the run's first line.
    ///
    /// What:
    ///     `less: usize` completes the affine map `line = i * step - less`.
    ///     `usize` matches `i` and `step` in that expression.
    /// Why:
    ///     The first coded value of a band-window may map past the band start;
    ///     subtracting this offset places it on the right interleaved line.
    pub less: usize,
    /// The power-of-two band scale shared by every line in this run.
    ///
    /// What:
    ///     `scale: f64` is the `2^(q/4)` multiplier for this band and window.
    ///     Its sibling `f32` would round before multiplying the table powers;
    ///     `f64` matches the reference dequantization arithmetic.
    /// Why:
    ///     All paired powers are f64 before the final narrow to f32,
    ///     and this value was already computed by `band_scale`.
    pub scale: f64,
    /// The line past those its band can write.
    ///
    /// What:
    ///     `top: usize` is one past the highest reordered line this run's band can touch,
    ///     or 0 for a long-part run that does not reorder.
    ///     `usize` indexes the 576-line spectrum.
    /// Why:
    ///     The decoder must report the highest line a short-block band wrote so the next granule clears the right tail;
    ///     a partly coded band still reaches its own top after interleaving.
    pub top: usize,
}

/// The number of runs a short block can need.
///
/// What:
///     `impl Run::MOST` is the fixed capacity of the run array:
///     39 entries.
///     It is a constant on [`Run`] rather than a separate free constant because it sizes the array of `Run` values.
/// Why:
///     A short block has at most 12 bands times 3 windows = 36 runs,
///     and a mixed block adds up to 8 long runs while dropping 3 short bands,
///     so 39 holds every legal block.
impl Run {
    /// Eight long bands and ten short ones,
    /// or thirteen short ones.
    ///
    /// What:
    ///     `const MOST: usize` is the maximum number of runs `short_runs` can emit.
    ///     `usize` is used because the same value sizes arrays indexed with `usize`.
    /// Why:
    ///     The caller stores the runs in a fixed stack array without allocation.
    pub const MOST: usize = 3 * 13;
}

/// Store one run in the next free slot of the fixed run array.
///
/// What:
///     `fn store_run(runs, used, run)` writes `run` at `runs[*used]`
///     and advances `*used` when that slot exists.
///     Both `runs` and `used` are borrowed and mutated in place.
/// Why:
///     The two run-building loops share the same bounds check and counter update;
///     a named function keeps the check in one place without a closure capturing the counter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function storeRun(runs: Run[], used: { value: number }, run: Run): void {
///   if (used.value < runs.length) runs[used.value++] = run;
/// }
/// ```
#[inline]
fn store_run(
    runs: &mut [Run; Run::MOST],
    used: &mut usize,
    run: Run,
) {
    // What: check that the fixed array has a slot at the current count.
    // Why: `Run::MOST` is above the legal maximum,
    // but the check keeps indexing safe for any side information.
    if let Some(slot) = runs.get_mut(*used) {
        // What: write the run into the free slot.
        // Why: runs must stay in coded value order for the fused decoder to walk them.
        *slot = run;
        // What: advance the used-run count.
        // Why: the next stored run goes into the following slot.
        *used += 1;
    }
}

/// Whether every coefficient in a slice is zero.
///
/// What:
///     `fn all_zero(values: &[i32]) -> bool` scans a borrowed coefficient slice and returns true only when every
///     value is zero.
/// Why:
///     `fused_dequant_matches_two_pass` in `huffman_tests.rs` runs the debug-only rzero invariant
///     check through this test-only helper;
///     a plain loop makes the condition explicit and is removed from release builds with the assertion.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function allZero(values: Int32Array): boolean { return values.every((v) => v === 0); }
/// ```
#[cfg(test)]
fn all_zero(values: &[i32]) -> bool {
    // What: start assuming the slice is all zero.
    // Why: one nonzero value below clears the flag.
    let mut zero = true;
    // What: visit every coefficient in the borrowed slice.
    // Why: the rzero invariant says the whole tail must be zero.
    for &value in values {
        // What: clear the flag when this value is nonzero.
        // Why: a single nonzero value above the boundary breaks the invariant.
        zero &= value == 0;
    }
    // What: return whether every value was zero.
    // Why: the debug assertion reports a broken rzero boundary when this is false.
    return zero;
}

/// The runs of a short block in coded order,
/// and how many there are.
///
/// What:
///     `fn short_runs(header, gi, sf) -> ([Run; Run::MOST], usize)` builds one [`Run`] per
///     long band of a mixed block and per (band,
///     window) of its short part,
///     in the order the Huffman values arrive.
///     They cover the 576 values;
///     `apply_coded` in the test-only reference path is the same map written as loops.
/// Why:
///     The fused short-block Huffman path needs to know where each coded value lands and its band scale before decoding;
///     building the run list once per granule avoids recomputing it per value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shortRuns(header: FrameHeader, gi: GranuleSideInfo, sf: ScaleFactors): [Run[], number]
/// ```
pub(crate) fn short_runs(
    header: &FrameHeader,
    gi: &GranuleSideInfo,
    sf: &ScaleFactors,
) -> ([Run; Run::MOST], usize) {
    // What: start every run slot with an unreachable sentinel `end`, step 1 and zero scale.
    // Why: the returned count says how many slots are real,
    // and a sentinel that never matches a valid value index keeps unused slots harmless.
    let mut runs = [Run {
        end: usize::MAX,
        step: 1,
        less: usize::MAX / 2,
        scale: 0.0,
        top: GRANULE_LINES,
    }; Run::MOST];
    // What: count how many real runs have been stored.
    // Why: the caller receives this count and only walks the stored prefix.
    let mut n = 0;
    // What: compute the base gain by removing the format's 210 offset from global_gain.
    // Why: the requantization exponent uses the signed difference that remains.
    let gain = i32::from(gi.global_gain) - 210;
    // What: store runs while the fixed array still has room.
    // Why: `Run::MOST` was chosen above the legal maximum,
    // so the guard is unreachable for valid side information but keeps indexing safe.
    // In TS you'd write (pseudocode):
    // ```ts
    // const put = (run: Run) => { if (n < runs.length) runs[n++] = run; };
    // ```
    // What: determine the first short scalefactor band, reading the mixed block's long runs first.
    // Why: a mixed block starts with long bands and continues with short bands from band 3;
    // an all-short block starts at band 0.
    let first_short = if gi.mixed_block {
        // What: MPEG-1 keeps 8 long bands in a mixed block and MPEG-2/2.5 keeps 6.
        // Why: the two layouts have different long-band tables.
        let long_end = if header.version == MpegVersion::V1 {
            8
        } else {
            6
        };
        // What: take the long scalefactor-band offset table for this sample rate.
        // Why: each long band's coded range is its pair of consecutive offsets.
        let off = tables::sfb_long_offsets(header.sample_rate);
        // What: build one long-layout run per leading long band.
        // Why: those bands are not reordered and use long scalefactors and pretab.
        for sfb in 0..long_end {
            // What: add the pretab boost for this band when preflag is set.
            // Why: preflag raises selected high-band scalefactors on top of their stored value.
            let pre = i32::from(if gi.preflag { tables::PRETAB[sfb] } else { 0 });
            // What: form this band's combined scalefactor plus pretab value.
            // Why: `band_scale` expects the sum in one signed integer.
            let long_scale = i32::from(sf.long[sfb]) + pre;
            // What: store the long bubble-free run for this band.
            // Why: values in this band map straight from coded index to the same line index.
            store_run(
                &mut runs,
                &mut n,
                Run {
                    end: usize::from(off[sfb + 1]),
                    step: 1,
                    less: 0,
                    scale: band_scale(gain, gi.scalefac_scale, long_scale),
                    top: 0,
                },
            );
        }
        // What: the short part of a mixed block begins at scalefactor band 3.
        // Why: its first three short bands are replaced by the long subbands.
        3
    } else {
        // What: an all-short block has no long part.
        // Why: its runs begin at short scalefactor band 0.
        0
    };
    // What: compute each window's gain by subtracting 8 times its subblock gain from the base gain.
    // Why: the three short windows each carry an independent 3-bit gain offset.
    // In TS you'd write (pseudocode):
    // ```ts
    // const gains = gi.subblockGain.map((g) => gain - 8 * g);
    // ```
    let mut gains = [0i32; 3];
    // What: visit each of the three windows and its stored subblock gain together.
    // Why: the two arrays have the same length and each window's gain uses its own offset.
    for (window_gain, subblock_gain) in gains.iter_mut().zip(gi.subblock_gain) {
        // What: form this window's base gain by subtracting eight times its 3-bit offset.
        // Why: one subblock_gain unit lowers that window's requantization exponent by eight quarter-steps.
        *window_gain = gain - 8 * i32::from(subblock_gain);
    }
    // What: take the short scalefactor-band offset table for this sample rate.
    // Why: each short band's start and width in one window come from consecutive offsets.
    let off = tables::sfb_short_offsets(header.sample_rate);
    // What: walk short scalefactor bands from the first short band to band 12 exclusive.
    // Why: band 12 has no transmitted scalefactor and is reordered from band 11's range in the tables.
    for sfb in first_short..13 {
        // What: read the band's start and end offsets in one window.
        // Why: their difference is the number of frequencies per window in this band.
        let (start, end) = (usize::from(off[sfb]), usize::from(off[sfb + 1]));
        // What: compute the band's width in one window.
        // Why: each window contributes that many consecutive coded values.
        let width = end - start;
        // What: emit one run per short window.
        // Why: each window has its own gain scale and its own interleaved destination lines.
        for window in 0..3 {
            // What: compute the first coded index of this window's slice in this band.
            // Why: the bitstream stores three windows' values one window after another inside a band.
            let from = 3 * start + window * width;
            // What: read this window's scalefactor for this band.
            // Why: the short scale depends on both band and window.
            let short_scale = i32::from(sf.short[window][sfb]);
            // What: store this (band, window) run.
            // Why: it maps its consecutive coded values with step 3 into interleaved spectrum lines.
            store_run(
                &mut runs,
                &mut n,
                Run {
                    end: from + width,
                    step: 3,
                    // from * 3 - less == start * 3 + window
                    // What: compute the offset that makes coded index `from` land on start * 3 + window.
                    // Why: the affine `index * 3 - less` then steps by 3 across frequencies.
                    less: 3 * from - 3 * start - window,
                    scale: band_scale(gains[window], gi.scalefac_scale, short_scale),
                    top: 3 * end,
                },
            );
        }
    }
    // What: return the fixed run array and the number of real entries.
    // Why: the caller walks only `runs[..count]`,
    // while unused sentinel entries stay out of the way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [runs, n];
    // ```
    return (runs, n);
}

/// Dequantize `coeffs` into `out` (576 lines),
/// applying gains,
/// scalefactors,
/// and — for short blocks — the reorder.
///
/// What:
///     `fn apply(header, gi, sf, coeffs, nz, out)` clears `out` to 576 zeros,
///     then dequantizes every coded coefficient below `nz` into its band's line.
///     `nz` is the rzero boundary:
///     the index past the last coefficient Huffman decoded.
/// Why:
///     `fused_dequant_matches_two_pass` in `huffman_tests.rs` and the tests in `requantize_tests.rs`
///     use this full clear-and-write path as their reference;
///     production decodes fused in `huffman::decode_dequant_coded` and `huffman::decode_dequant_short`.
///     It exists only in test builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function apply(header: FrameHeader, gi: GranuleSideInfo, sf: ScaleFactors,
///   coeffs: Int32Array, nz: number, out: Float32Array): void {
///   out.fill(0);
///   applyCoded(header, gi, sf, coeffs, nz, out);
/// }
/// ```
#[cfg(test)]
pub fn apply(
    header: &FrameHeader,
    gi: &GranuleSideInfo,
    sf: &ScaleFactors,
    coeffs: &[i32; GRANULE_LINES],
    nz: usize,
    out: &mut [f32; GRANULE_LINES],
) {
    // What: set every one of the 576 output lines to +0.0.
    // Why: bands at or above the rzero boundary keep this zero value.
    out.fill(0.0);
    // D8 rests on this: the Huffman stage writes only [0, nz) into a zeroed
    // array, so everything above the rzero boundary is zero and can be skipped.
    // Cheap to assert, and a silent corruption if it ever stops holding.
    // What: in debug builds, confirm no coefficient at or above `nz` is nonzero.
    // Why: skipping that tail is exact only while the rzero invariant holds;
    // the check catches a broken caller in tests without costing release speed.
    debug_assert!(
        all_zero(&coeffs[nz.min(GRANULE_LINES)..]),
        "rzero invariant broken: non-zero coefficient at or above nz={nz}"
    );
    // What: dequantize the coded prefix into the already zeroed output.
    // Why: this is the shared body that both paths use.
    apply_coded(header, gi, sf, coeffs, nz, out);
}

/// [`apply`] onto an `out` that is already all +0.0,
/// reading only `coeffs[..nz]`
/// (whatever lies above is ignored).
/// Returns the line `out` is still zero from.
///
/// What:
///     `fn apply_coded(header, gi, sf, coeffs, nz, out) -> usize` dequantizes the coded prefix
///     without clearing the whole array first,
///     and returns the line index from which `out` is still +0.0.
///     For a long block that is `nz`;
///     for a short block it may be higher because the reorder interleaves a partly coded band to that band's end.
/// Why:
///     `fused_short_blocks_match_two_pass` in `huffman_tests.rs` uses this path as the reference
///     for the fused short-block decoder;
///     production decodes fused in `huffman::decode_dequant_coded` and `huffman::decode_dequant_short`.
///     It exists only in test builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyCoded(header: FrameHeader, gi: GranuleSideInfo, sf: ScaleFactors,
///   coeffs: Int32Array, nz: number, out: Float32Array): number
/// ```
#[cfg(test)]
pub(crate) fn apply_coded(
    header: &FrameHeader,
    gi: &GranuleSideInfo,
    sf: &ScaleFactors,
    coeffs: &[i32; GRANULE_LINES],
    nz: usize,
    out: &mut [f32; GRANULE_LINES],
) -> usize {
    // What: initialize the watermark to the rzero count.
    // Why: a long block writes only lines below `nz`;
    // the short branch raises this to cover reordered bands.
    let mut top = nz;
    // What: fetch the shared `|level|^(4/3)` table once for this granule.
    // Why: every band's line formula reads from it,
    // and hoisting the `OnceLock` lookup out of the loops saves a check per line.
    let pow = powers::low();
    // What: compute the signed base gain by removing the 210 offset.
    // Why: band scales are formed from this gain minus scalefactor terms.
    let gain = i32::from(gi.global_gain) - 210;
    // What: recognize whether this granule is a short block (including mixed short blocks).
    // Why: short blocks need the band-window reorder while long blocks write contiguous band ranges.
    let is_short = gi.window_switching && gi.block_type == BlockType::Short;

    // **D8** — stop at the rzero boundary. `nz` is the index past the last
    // coefficient the Huffman stage actually decoded; everything above it is
    // zero, `out` was just filled with 0.0, and `dequant(0, ..) == 0.0` exactly
    // (`0.signum() == 0`), so the tail is already correct. This is byte-identical,
    // not an approximation.
    //
    // It was already being computed and handed to us as `_nz`, then ignored: the
    // stage dequantized all 576 lines on every granule. On real music the rzero
    // boundary typically sits well below 576, so this also skips those bands'
    // per-band `2f64.dpowf(exp)` entirely.
    // What: branch between the short-block reorder path and the long-block contiguous path.
    // Why: they map coded values to output lines differently.
    if is_short {
        // Short block: dequant per (band, window) and reorder into subband order.
        //
        // A MIXED block codes its lowest two subbands LONG: the first `long_end`
        // long scalefactor bands (8 for MPEG-1, 6 for MPEG-2/2.5 -- FFmpeg's
        // `switch_point` rule) take the long gain, long scalefactors and pretab,
        // with no subblock gain and no reorder; the short bands then start at 3.
        // Treating those lines as short applied a subblock gain and a reorder to
        // long data: ISO l3-si_block decoded 19/126 granules wrong.
        // What: set the first short band to 3 for a mixed block after writing its long bands,
        // or 0 for an all-short block.
        // Why: mixed blocks keep their lowest subbands in the long layout.
        let first_short = if gi.mixed_block {
            // What: MPEG-1 mixed blocks code 8 long bands and MPEG-2/2.5 code 6.
            // Why: the long-band offset tables differ between the two versions.
            let long_end = if header.version == MpegVersion::V1 {
                8
            } else {
                6
            };
            // What: take the long scalefactor-band offsets for this sample rate.
            // Why: each long band's line range is a pair of consecutive offsets.
            let off = tables::sfb_long_offsets(header.sample_rate);
            // What: walk the leading long bands of the mixed block.
            // Why: these bands use long scalefactors, pretab and a contiguous line map without reorder.
            for sfb in 0..long_end {
                // What: read the first line of this long band.
                // Why: if it is at or past the rzero boundary, this band and every higher one are all zero.
                let start = off[sfb] as usize;
                if start >= nz {
                    break;
                }
                // What: find the last line to write in this band, clamped to the rzero boundary.
                // Why: coefficients at or above `nz` are known zero and need no dequantization.
                let end = (off[sfb + 1] as usize).min(nz);
                // What: add the pretab boost for this band when preflag is set.
                // Why: preflag raises selected high-band scalefactors on top of their stored value.
                let pre = i32::from(if gi.preflag { tables::PRETAB[sfb] } else { 0 });
                // What: compute this band's power-of-two scale.
                // Why: every line in the band multiplies its `|c|^(4/3)` by this scale.
                let scale = band_scale(gain, gi.scalefac_scale, i32::from(sf.long[sfb]) + pre);
                // What: dequantize every coded line of this long band.
                // Why: long bands write straight from coded index to the same output line.
                for i in start..end {
                    out[i] = dequant(coeffs[i], pow, scale);
                }
            }
            // What: mixed short bands start at scalefactor band 3.
            // Why: the lowest short bands were replaced by the long part.
            3
        } else {
            // What: an all-short block starts its short bands at band 0.
            // Why: it has no long part.
            0
        };
        // What: take the short scalefactor-band offsets for this sample rate.
        // Why: band start and width in one window come from consecutive offsets.
        let off = tables::sfb_short_offsets(header.sample_rate);
        // What: walk the short bands from `first_short` to band 12 exclusive.
        // Why: band 12 has no separate transmitted band; its lines come from the 13th offset range.
        for sfb in first_short..13 {
            // What: read this band's start offset in one window.
            // Why: the coded values for this band begin at three times this offset.
            let start = off[sfb] as usize;
            // What: compute this band's width in one window.
            // Why: each of the three windows has that many coded values.
            let width = (off[sfb + 1] - off[sfb]) as usize;
            // What: stop once this band's coded start is at or past the rzero boundary.
            // Why: rzero is in bitstream order, and every later band starts even higher.
            if start * 3 >= nz {
                // What: leave the loop when no value in this or higher bands was coded.
                // Why: the remaining lines are already zero.
                break; // rzero, in bitstream order
            }
            // The reorder interleaves the windows, so a band that is only partly
            // coded still reaches its own end.
            // What: raise the watermark to this band's highest reordered line.
            // Why: even a partly coded band writes a line near the band's end after interleaving,
            // so the next granule must clear up to there.
            top = top.max((start + width) * 3);
            // What: process each of the three short windows.
            // Why: each window has its own subblock gain and its own interleaving phase.
            for window in 0..3 {
                // What: subtract 8 times this window's subblock gain from the base gain.
                // Why: each short window carries an independent gain offset.
                let gain_w = gain - 8 * i32::from(gi.subblock_gain[window]);
                // What: compute this window's band scale.
                // Why: all frequencies of this band in this window share one power-of-two multiplier.
                let scale = band_scale(gain_w, gi.scalefac_scale, i32::from(sf.short[window][sfb]));
                // What: walk the frequencies of this band in this window.
                // Why: each coded value lands on one interleaved output line.
                for f in 0..width {
                    // What: compute the coefficient's index in the band-major coded stream.
                    // Why: the three windows sit consecutively inside each band in the Huffman output.
                    let src = start * 3 + window * width + f;
                    // What: stop this window's loop once the coded index passes the rzero boundary.
                    // Why: no coefficient from here upward was decoded; it stays zero.
                    if src >= nz {
                        // What: leave the frequency loop at the rzero boundary.
                        // Why: later frequencies are already zero in the output.
                        break; // this window's run is past rzero
                    }
                    // What: compute the interleaved destination line.
                    // Why: short windows interleave as window + 3 * frequency inside the band.
                    let dst = start * 3 + window + f * 3;
                    // What: write the dequantized line when both indices are inside the 576-line spectrum.
                    // Why: the guards keep a table quirk from writing past the fixed array.
                    if src < GRANULE_LINES && dst < GRANULE_LINES {
                        // What: dequantize the coefficient and store it at its reordered line.
                        // Why: this produces the short-block spectrum the alias-reduction and IMDCT stages read.
                        out[dst] = dequant(coeffs[src], pow, scale);
                    }
                }
            }
        }
    } else {
        // Long block: each band scales a contiguous run of lines.
        // What: take the long scalefactor-band offsets for this sample rate.
        // Why: each band's range is a pair of consecutive offsets.
        let off = tables::sfb_long_offsets(header.sample_rate);
        // What: walk the 22 long scalefactor bands in order.
        // Why: long-block coefficients are stored band by band in increasing line order.
        for sfb in 0..22 {
            // What: read this band's first line.
            // Why: once it reaches the rzero boundary, this band and all higher bands are zero.
            let start = off[sfb] as usize;
            if start >= nz {
                // What: stop at the first band past the rzero boundary.
                // Why: its coefficients and every later band's were never decoded and stay zero.
                break; // rzero: this band and every band above it is all zeros
            }
            // What: find the last line to write in this band, clamped to the spectrum length and rzero boundary.
            // Why: coefficients at or above either limit need no dequantization.
            let end = (off[sfb + 1] as usize).min(GRANULE_LINES).min(nz);
            // What: add the pretab boost for this band when preflag is set.
            // Why: preflag raises selected high-band scalefactors on top of their stored value.
            let pre = i32::from(if gi.preflag { tables::PRETAB[sfb] } else { 0 });
            // What: compute this band's power-of-two scale.
            // Why: every line in the band multiplies its `|c|^(4/3)` by this scale.
            let scale = band_scale(gain, gi.scalefac_scale, i32::from(sf.long[sfb]) + pre);
            // What: dequantize every coded line in this band.
            // Why: long bands map coded index straight to the same output line.
            for i in start..end {
                out[i] = dequant(coeffs[i], pow, scale);
            }
        }
    }
    // What: return the first line still known to be zero, clamped to the spectrum length.
    // Why: the decoder records this watermark so the next granule clears exactly the touched range.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.min(top, GRANULE_LINES);
    // ```
    return top.min(GRANULE_LINES);
}

/// The tests of requantization,
/// kept beside the source in a sidecar file.
#[cfg(test)]
#[path = "requantize_tests.rs"]
mod tests;
