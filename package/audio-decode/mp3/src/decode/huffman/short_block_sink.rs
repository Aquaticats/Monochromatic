//! What:
//!     The fused short-block spectrum decoder and reorder sink.
//!     A short block has three interleaved windows;
//!     the decode stream stores their values one scalefactor band and window after another,
//!     while the transform expects the lines interleaved by window.
//!     `ShortSink` maps each decoded coded line to its final spectrum line while dequantizing it.
//!     `decode_dequant_short` returns the rzero count and how many top lines may hold stale data.
//!     For example a first short band of width 4 maps coded lines 0 through 3 to spectrum lines 0 and 3 and 6 and 9 for window 0.
//! Why:
//!     Short blocks reorder about so a plain `IntSink` would need a second pass over the whole spectrum;
//!     writing directly into subband order avoids that pass.
//!     Pinned by `fused_short_blocks_match_two_pass`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function decodeDequantShort(..., sf: ScaleFactors, out: Float32Array): [number, number];
//! ```

/// What:
///     `GRANULE_LINES` is the fixed 576-line spectrum size;
///     `GranuleSideInfo` supplies the block shape and gains and scalefactor selection.
/// Why:
///     Short blocks have 576 output floats and their runs come from the side information.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { GRANULE_LINES, GranuleSideInfo } from '../frame.ts';
/// ```
use crate::frame::{
    GRANULE_LINES,
    GranuleSideInfo,
};

/// What:
///     `FrameHeader` supplies the MPEG version and sample rate used to build short runs.
/// Why:
///     Mixed blocks use a version-dependent number of long bands and short widths depend on sample rate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { FrameHeader } from '../header.ts';
/// ```
use crate::header::FrameHeader;

/// What:
///     `powers` holds the precomputed power table;
///     `LOW` is its fixed length.
/// Why:
///     Single short-block values use the main power lookup to compute `|v|^(4/3)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { powers, LOW } from '../powers.ts';
/// ```
use crate::powers::{
    self,
    LOW,
};

/// What:
///     `requantize` builds the ordered short runs and dequantizes values;
///     `Run` is one consecutive coded range with one scale and one line mapping.
/// Why:
///     `ShortSink` walks the runs produced by `short_runs` and applies the same dequantization expression as `requantize`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { requantize, Run } from '../requantize.ts';
/// ```
use super::super::requantize::{
    self,
    Run,
};

/// What:
///     `ScaleFactors` carries the decoded short and long scalefactors for the granule.
/// Why:
///     `short_runs` computes each run's scale from those scalefactors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { ScaleFactors } from '../scalefactors.ts';
/// ```
use super::super::scalefactors::ScaleFactors;

/// What:
///     `decode_into` is the shared bitstream decode loop this function drives through `ShortSink`.
/// Why:
///     Short blocks use the same pair and quad bit rules as long blocks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { decodeInto } from './granule_decoder.ts';
/// ```
use super::granule_decoder::decode_into;

/// What:
///     `LineSink` is the sink trait;
///     `pair_powers` turns a packed pair entry into two signed powers;
///     `small_powers` builds the 32-entry table used for those entries.
/// Why:
///     The short sink implements the trait and reuses the same packed-entry power helpers as the long sink.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { LineSink, pairPowers, smallPowers } from './line_sinks.ts';
/// ```
use super::line_sinks::{
    LineSink,
    pair_powers,
    small_powers,
};

/// What:
///     `decode_dequant_short` decodes one short block and writes dequantized floats straight into subband order.
///     `out` must already be all `+0.0` because `ShortSink` writes only the lines it decodes.
///     It returns `(nz, top)`:
///     `nz` is the rzero count in coded order and `top` is the highest line that may have been written.
/// Why:
///     The reorder interleaves windows so a band that is only partly coded still reaches its end in output order.
///     The caller uses `top` to know how much of its reused buffer is dirty.
///     Pinned by `fused_short_blocks_match_two_pass`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeDequantShort(main: Uint8Array, bitPos: { value: number }, end: number, header: FrameHeader, gi: GranuleSideInfo, sf: ScaleFactors, out: Float32Array): [number, number] {
///   const [runs, count] = requantize.shortRuns(header, gi, sf);
///   const sink = new ShortSink(out, powers.low(), smallPowers(), runs);
///   const nz = decodeInto(main, bitPos, end, header, gi, sink);
///   const last = runs.slice(0, count).find(r => nz <= r.end);
///   return [nz, Math.min(Math.max(last ? last.top : nz, nz), GRANULE_LINES)];
/// }
/// ```
pub(crate) fn decode_dequant_short(
    main: &[u8],
    bit_pos: &mut usize,
    part2_3_end: usize,
    header: &FrameHeader,
    gi: &GranuleSideInfo,
    sf: &ScaleFactors,
    out: &mut [f32; GRANULE_LINES],
) -> (usize, usize) {
    // What:
    //     `(runs, count)` is the fixed array of runs and how many are valid from `short_runs`;
    //     `sink` borrows `out` and the power tables and starts at run 0 with `at = 0`.
    //     `runs[0]` is safe because a short block always has at least one run.
    // Why:
    //     The sink needs the run map before decoding the first value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [runs, count] = requantize.shortRuns(header, gi, sf);
    // const sink = new ShortSink(out, powers.low(), smallPowers(), runs, 0, runs[0]);
    // ```
    let (runs, count) = requantize::short_runs(header, gi, sf);
    let mut sink = ShortSink {
        out,
        pow: powers::low(),
        small: small_powers(),
        runs: &runs,
        at: 0,
        run: runs[0],
    };
    // What:
    //     `nz = decode_into(..., &mut sink)` runs the shared decode and returns the coded rzero count.
    // Why:
    //     All pair and quad bit rules stay in the shared loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nz = decodeInto(main, bitPos, end, header, gi, sink);
    // ```
    let nz = decode_into(main, bit_pos, part2_3_end, header, gi, &mut sink);
    // What:
    //     `last` finds the first run whose coded `end` is at or past `nz`;
    //     `last.map_or(nz, |r| return r.top)` takes that run's output top or `nz` if none;
    //     `.max(nz).min(GRANULE_LINES)` keeps the answer at least `nz` and at most 576.
    // Why:
    //     A partially decoded run may have written up to its run's top line;
    //     the caller must clear that far for the next granule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const last = runs.slice(0, count).find(r => nz <= r.end);
    // return [nz, Math.min(Math.max(last ? last.top : nz, nz), GRANULE_LINES)];
    // ```
    let mut top = nz;
    for run in &runs[..count] {
        if nz <= run.end {
            top = run.top;
            break;
        }
    }
    return (nz, top.max(nz).min(GRANULE_LINES));
}

/// What:
///     `ShortSink<'a>` writes short-block values directly into subband order.
///     It borrows `out` mutably and the power tables statically,
///     holds a borrowed array of the runs and how many values it has,
///     and remembers the current run (`run`) and its index (`at`).
///     `runs: &'a [Run; Run::MOST]` is a mutable-borrow-free array slice of all possible runs;
///     its sibling `Vec<Run>` would own heap memory that `short_runs` already returns on the stack.
/// Why:
///     Lines arrive in increasing coded order;
///     one upward run cursor maps each coded line to its final reordered spectrum line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ShortSink = { out: Float32Array; pow: Float64Array; small: Float64Array; runs: Run[]; at: number; run: Run };
/// ```
struct ShortSink<'a> {
    /// What:
    ///     `out` borrows the caller's 576-line spectrum buffer mutably.
    /// Why:
    ///     Values are written directly to their final subband lines.
    out: &'a mut [f32; GRANULE_LINES],
    /// What:
    ///     `pow` borrows the crate's full `|v|^(4/3)` table.
    /// Why:
    ///     Single and odd values use it in `put`.
    pow: &'static [f64; LOW],
    /// What:
    ///     `small` borrows the 32-entry signed power table for packed pair values.
    /// Why:
    ///     Plain pair entries use the shorter table.
    small: &'static [f64; 32],
    /// What:
    ///     `runs` borrows the array of runs computed for this granule.
    /// Why:
    ///     The sink walks runs without owning the array that lives in `decode_dequant_short`.
    runs: &'a [Run; Run::MOST],
    /// What:
    ///     `at` is the index of the last run used.
    /// Why:
    ///     Coded line indices only increase so the run index only moves forward.
    at: usize,
    /// What:
    ///     `run` copies the current run's fields for quick repeated access.
    /// Why:
    ///     `Run` is `Copy` so holding one value avoids indexing the array per line.
    run: Run,
}

/// What:
///     The `impl ShortSink` block holds `place` and `set`.
/// Why:
///     Both map a coded line to its output line and band scale and then write a float.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // ShortSink.place(i): [to, scale]; ShortSink.set(i, x): void;
/// ```
impl ShortSink<'_> {
    /// What:
    ///     `place(&mut self, i)` returns `(to, scale)` for coded line `i`:
    ///     `to` is its interleaved output line and `scale` is the current run's band scale.
    ///     While `i >= self.run.end` it advances `at` and loads the next run;
    ///     if no run remains it returns `(GRANULE_LINES, 0.0)` as a harmless out-of-range target.
    ///     The expression `(i * step).wrapping_sub(less)` computes `i * 3 - less` without a debug overflow panic.
    /// Why:
    ///     Short runs map three interleaved windows with step 3;
    ///     wrapping arithmetic handles the precomputed subtraction even when `less` is large.
    ///     For example band width 4 starts at 0;
    ///     coded line 1 maps to output line 3.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function place(sink: ShortSink, i: number): [number, number] {
    ///   while (i >= sink.run.end) {
    ///     sink.at += 1;
    ///     const run = sink.runs[sink.at];
    ///     if (run === undefined) return [GRANULE_LINES, 0.0];
    ///     sink.run = run;
    ///   }
    ///   return [(i * sink.run.step - sink.run.less) >>> 0, sink.run.scale];
    /// }
    /// ```
    #[inline]
    fn place(
        &mut self,
        i: usize,
    ) -> (usize, f64) {
        // What:
        //     `while i >= self.run.end` moves past finished runs;
        //     `let Some(&run) = self.runs.get(self.at) else { return (GRANULE_LINES, 0.0); };`
        //     uses `let ... else` to copy the next run or return a sentinel target.
        //     The `&run` pattern borrows a copy of the `Run` value since `Run` is `Copy`.
        // Why:
        //     A coded index belongs to exactly one run and the runs cover the spectrum in order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (i >= sink.run.end) {
        //   sink.at += 1;
        //   const run = sink.runs[sink.at];
        //   if (run === undefined) return [GRANULE_LINES, 0.0];
        //   sink.run = run;
        // }
        // ```
        while i >= self.run.end {
            self.at += 1;
            let Some(&run) = self.runs.get(self.at) else {
                return (GRANULE_LINES, 0.0);
            };
            self.run = run;
        }
        // What:
        //     `let Run { step, less, scale, .. } = self.run;` destructures the current run's mapping fields;
        //     `..` ignores the unused `end` and `top` fields.
        // Why:
        //     `place` needs only the step and subtraction and scale for this line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { step, less, scale } = sink.run;
        // ```
        let Run {
            step,
            less,
            scale,
            ..
        } = self.run;
        // What:
        //     `return ((i * step).wrapping_sub(less), scale);` returns the output line as a `usize`
        //     and the run's scale as an `f64` pair.
        // Why:
        //     The caller writes the scaled value at that output line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [(i * step - less) >>> 0, scale];
        // ```
        return ((i * step).wrapping_sub(less), scale);
    }

    // The output precision is the same as `dequant` uses.
    #[inline]
    #[allow(clippy::cast_possible_truncation)]
    /// What:
    ///     `set(&mut self, i, x)` writes the value `x` times the band scale at coded line `i`'s output line.
    ///     `x: f64` is the pre-scale power value;
    ///     `(x * scale) as f32` rounds once to the output precision.
    ///     `if let Some(line) = self.out.get_mut(to)` writes only when the target line is inside the spectrum.
    /// Why:
    ///     Escapes and fallback values share this one write path;
    ///     out-of-range targets from damaged streams are ignored instead of panicking.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function set(sink: ShortSink, i: number, x: number): void {
    ///   const [to, scale] = place(sink, i);
    ///   if (to < sink.out.length) sink.out[to] = Math.fround(x * scale);
    /// }
    /// ```
    fn set(
        &mut self,
        i: usize,
        x: f64,
    ) {
        // What:
        //     `let (to, scale) = self.place(i);` finds the output line and scale;
        //     `if let Some(line) = self.out.get_mut(to)` borrows that output slot when it exists;
        //     `*line = (x * scale) as f32;` writes through the reference.
        // Why:
        //     The target may be the sentinel past 576 when the coded index has run past the table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [to, scale] = place(sink, i);
        // if (to < sink.out.length) sink.out[to] = Math.fround(x * scale);
        // ```
        let (to, scale) = self.place(i);
        if let Some(line) = self.out.get_mut(to) {
            *line = (x * scale) as f32;
        }
    }
}

/// What:
///     The `impl LineSink for ShortSink` block maps decoded values through `place` and `set` into subband order.
/// Why:
///     The shared decode loop writes through `LineSink` without knowing that short blocks reorder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // ShortSink implements LineSink using place and set.
/// ```
impl LineSink for ShortSink<'_> {
    /// What:
    ///     `put` turns one signed integer `v` into `sign(v) * |v|^(4/3)` and writes it at coded line `i`'s output line.
    /// Why:
    ///     Escape values and single values need the full power lookup before scaling.
    #[inline]
    fn put(
        &mut self,
        i: usize,
        v: i32,
    ) {
        // What:
        //     `f64::from(v.signum())` is -1 or 0 or +1;
        //     `powers::power(self.pow, v.unsigned_abs())` is `|v|^(4/3)` from the low table;
        //     their product `x` goes to `self.set(i, x)`.
        // Why:
        //     This is the `dequant` expression split before scale multiplication.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const x = Math.sign(v) * powers.power(sink.pow, Math.abs(v));
        // set(sink, i, x);
        // ```
        let x = f64::from(v.signum()) * powers::power(self.pow, v.unsigned_abs());
        self.set(i, x);
    }
    // Pair values fit in a short power table and the cast has the same rounding as `dequant`.
    #[inline]
    #[allow(clippy::cast_possible_truncation)]
    /// What:
    ///     `put_pair` writes a plain packed pair at coded lines `i` and `i + 1` into their reordered output lines.
    ///     If the pair stays inside the current run it computes the next output line as `to + self.run.step`;
    ///     if it crosses a run boundary it falls back to two `set` calls.
    /// Why:
    ///     Two coded lines in one run map to two output lines the run's step apart;
    ///     the fast path writes both with one `place` lookup.
    ///     For example window 0 of a width-4 band maps coded lines 0 and 1 to output lines 0 and 3.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function putPair(sink: ShortSink, i: number, e: number): void {
    ///   const [to, scale] = place(sink, i);
    ///   const [x, y] = pairPowers(sink.small, e);
    ///   if (i + 2 > sink.run.end) { set(sink, i, x); set(sink, i + 1, y); return; }
    ///   const next = to + sink.run.step;
    ///   if (next < GRANULE_LINES && to < GRANULE_LINES) {
    ///     sink.out[to] = Math.fround(x * scale);
    ///     sink.out[next] = Math.fround(y * scale);
    ///   }
    /// }
    /// ```
    fn put_pair(
        &mut self,
        i: usize,
        e: u16,
    ) {
        // What:
        //     `(to, scale)` is the output line and scale for coded line `i`;
        //     `[x, y]` are the two signed powers from `pair_powers`.
        //     `if i + 2 > self.run.end` detects a pair crossing into the next run;
        //     the fallback calls `self.set` for each coded line.
        // Why:
        //     A crossing pair must use two run maps and two scales.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [to, scale] = place(sink, i);
        // const [x, y] = pairPowers(sink.small, e);
        // if (i + 2 > sink.run.end) { set(sink, i, x); set(sink, i + 1, y); return; }
        // ```
        let (to, scale) = self.place(i);
        let [x, y] = pair_powers(self.small, e);
        if i + 2 > self.run.end {
            self.set(i, x);
            self.set(i + 1, y);
            return;
        }
        // What:
        //     `next = to + self.run.step` is the output line of coded line `i + 1`;
        //     `if next < GRANULE_LINES && to < GRANULE_LINES` checks both target lines are in the spectrum;
        //     the two assignments write the scaled `x` and `y`.
        // Why:
        //     Both lines share `scale` and map with the run's fixed step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const next = to + sink.run.step;
        // if (next < GRANULE_LINES && to < GRANULE_LINES) {
        //   sink.out[to] = Math.fround(x * scale);
        //   sink.out[next] = Math.fround(y * scale);
        // }
        // ```
        let next = to + self.run.step;
        if next < GRANULE_LINES && to < GRANULE_LINES {
            self.out[to] = (x * scale) as f32;
            self.out[next] = (y * scale) as f32;
        }
    }
    /// What:
    ///     `clear4` resets the run cursor to the first run and writes zero at each of coded lines `i` through `i + 3`'s output lines.
    /// Why:
    ///     A dropped straddling quad is four coded lines that may map to non-adjacent reordered lines;
    ///     resetting the cursor lets `place` find their output lines from the start.
    fn clear4(
        &mut self,
        i: usize,
    ) {
        // What:
        //     `self.at = 0; self.run = self.runs[0];` rewinds the run cursor;
        //     `for index in i..i + 4 { self.set(index, 0.0); }` writes zero at each mapped output line.
        // Why:
        //     The overrun quad may have been decoded after the cursor moved past its run;
        //     rewinding guarantees the four lines are cleared.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // sink.at = 0; sink.run = sink.runs[0];
        // for (let k = i; k < i + 4; k++) set(sink, k, 0.0);
        // ```
        self.at = 0;
        self.run = self.runs[0];
        for index in i..i + 4 {
            self.set(index, 0.0);
        }
    }
    /// What:
    ///     `zero` does nothing because a short block's output buffer is required to be all `+0.0` already.
    /// Why:
    ///     An empty pair table's lines are silence;
    ///     writing them again through the reorder would be wasted work because they start zero.
    fn zero(
        &mut self,
        _: usize,
        _: usize,
    ) {
    }
}
