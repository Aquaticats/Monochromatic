//! What:
//!     The entry points that decode one granule and channel's spectrum.
//!     `decode` and `decode_dequant_long` are test-only references returning integer coefficients or
//!     a zero-filled float spectrum;
//!     `decode_dequant_coded` is the production long-block entry point that writes scaled floats
//!     into the caller's spectrum buffer.
//!     `decode_into` is the shared body:
//!     it walks up to three big-value pair regions then count1 quads,
//!     stops at the granule's bit budget,
//!     and applies the straddling-quad rule.
//!     For example a pair region table 1 coding `000 1 0` writes `(-1, +1)` to two lines;
//!     a count1 quad B `0101 1 0` writes `(-1, 0, +1, 0)` to four.
//! Why:
//!     Every MP3 channel granule passes through this body;
//!     keeping the integer path and both fused paths on one loop keeps their bit rules identical.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function decode(main: Uint8Array, bitPos: { value: number }, end: number, header: FrameHeader, gi: GranuleSideInfo): [Int32Array, number];
//! function decodeDequantLong(..., sf: ScaleFactors, out: Float32Array): number;
//! ```

/// What:
///     `GRANULE_LINES` is the fixed 576 spectrum lines in one granule and channel;
///     `GranuleSideInfo` carries big-values and table selections and the block shape.
/// Why:
///     The decoder writes a fixed array of 576 coefficients and reads the region and table fields from side information.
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
///     `FrameHeader` supplies the sample rate used for scalefactor band offsets.
/// Why:
///     The long-band table depends on sample rate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { FrameHeader } from '../header.ts';
/// ```
use crate::header::FrameHeader;

/// What:
///     `powers` holds the precomputed `|x|^(4/3)` tables used by the fused dequantizing sink.
/// Why:
///     Dequantization looks up powers instead of calling a power function per line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { powers } from '../powers.ts';
/// ```
use crate::powers;

/// What:
///     `tables` holds the long-band offsets and preflag table.
/// Why:
///     The fused sink needs each band's scale and each line's band boundary for this sample rate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as tables from '../tables.ts';
/// ```
use crate::tables;

/// What:
///     `PAIR_TABLES` is the static array of 32 ISO pair codebooks.
/// Why:
///     Each region's selected index reads its fast table and canonical table from this array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { PAIR_TABLES } from '../codebooks.ts';
/// ```
use super::super::codebooks::PAIR_TABLES;

/// What:
///     `requantize` holds the band-scale function used to build the fused sink's 22 long-block scales.
/// Why:
///     The fused path must calculate exactly the same scale as the two-pass requantizer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as requantize from '../requantize.ts';
/// ```
use super::super::requantize;

/// What:
///     `ScaleFactors` carries the decoded scalefactors for the granule and channel.
/// Why:
///     Each long band's scale comes from its scalefactor plus optional preflag.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { ScaleFactors } from '../scalefactors.ts';
/// ```
use super::super::scalefactors::ScaleFactors;

/// What:
///     `BitCache` is the 64-bit bit window used for the whole granule decode.
/// Why:
///     Pair and quad decoding share one cache so the bit cursor carries across regions and count1.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { BitCache } from './bit_cache.ts';
/// ```
use super::bit_cache::BitCache;

/// What:
///     `fast_pair` returns the cached flat table for one ISO pair codebook.
/// Why:
///     Each big-value region decodes through one of those tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { fastPair } from './fast_pair_table.ts';
/// ```
use super::fast_pair_table::fast_pair;

/// What:
///     `QUAD_BITS` is the 10-bit quad table width;
///     `fast_quad` returns the cached flat table for the selected count1 codebook.
/// Why:
///     The count1 loop peeks exactly ten bits and indexes the chosen table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { QUAD_BITS, fastQuad } from './fast_quad_table.ts';
/// ```
use super::fast_quad_table::{
    QUAD_BITS,
    fast_quad,
};

/// What:
///     `IntSink` writes integer coefficients for the test-only `decode` reference.
/// Why:
///     `fused_short_blocks_match_two_pass`,
///     `fused_dequant_matches_two_pass` and `fast_decode_matches_reference`
///     in `huffman_tests.rs` need plain coefficients before their own reorder and requantize steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { IntSink } from './line_sinks.ts'; // test-only
/// ```
#[cfg(test)]
use super::line_sinks::IntSink;
/// What:
///     `DeqSink` writes dequantized floats;
///     `LineSink` is the shared trait;
///     `small_powers` is the precomputed power table for pair entries.
/// Why:
///     `decode_into` is generic over the sink and needs the long-block sink plus the helper that builds its scales.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { DeqSink, LineSink, smallPowers } from './line_sinks.ts';
/// ```
use super::line_sinks::{
    DeqSink,
    LineSink,
    small_powers,
};

/// What:
///     `decode_pairs` is the loop that decodes big-value pairs for one region.
/// Why:
///     `decode_into` calls it once per region with that region's table and end line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { decodePairs } from './pair_decoder.ts';
/// ```
use super::pair_decoder::decode_pairs;

/// What:
///     `region_bounds` computes the two pair-region boundaries from the side information.
/// Why:
///     The three regions need their end lines before the pair loop starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { regionBounds } from './region_bounds.ts';
/// ```
use super::region_bounds::region_bounds;

/// What:
///     `decode(main, bit_pos, part2_3_end, header, gi)` decodes one granule and channel into 576 integer coefficients.
///     `main: &[u8]` borrows the granule's main-data bytes;
///     `bit_pos: &mut usize` is the shared bit cursor that the decoder moves to `part2_3_end`.
///     `header: &FrameHeader` and `gi: &GranuleSideInfo` borrow the stream parameters and side information read-only.
///     It returns the coefficient array and the count of decoded lines (`rzero`).
///     This is the D9 fast path:
///     one flat table resolves a pair or quad including its signs,
///     reading through the 64-bit bit cache.
/// Why:
///     `fused_short_blocks_match_two_pass`,
///     `fused_dequant_matches_two_pass` and
///     `fast_decode_matches_reference` in `huffman_tests.rs` need plain coefficients before their own
///     reorder and requantize steps.
///     The fast path is pinned against the reference decoder by `fast_decode_matches_reference`.
///     This function exists only in test builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decode(main: Uint8Array, bitPos: { value: number }, end: number, header: FrameHeader, gi: GranuleSideInfo): [Int32Array, number] {
///   const out = new Int32Array(GRANULE_LINES);
///   const nz = decodeInto(main, bitPos, end, header, gi, new IntSink(out));
///   return [out, nz];
/// }
/// ```
#[cfg(test)]
pub fn decode(
    main: &[u8],
    bit_pos: &mut usize,
    part2_3_end: usize,
    header: &FrameHeader,
    gi: &GranuleSideInfo,
) -> ([i32; GRANULE_LINES], usize) {
    // What:
    //     `out` is a zeroed 576-element array of `i32`;
    //     `nz = decode_into(..., &mut IntSink(&mut out))` runs the shared decode loop with an integer sink borrowing `out`.
    //     `&mut IntSink(&mut out)` constructs the sink value and borrows it mutably for the call.
    // Why:
    //     The integer path needs a full coefficient array and the rzero count reported together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const out = new Int32Array(GRANULE_LINES);
    // const nz = decodeInto(main, bitPos, end, header, gi, new IntSink(out));
    // return [out, nz];
    // ```
    let mut out = [0i32; GRANULE_LINES];
    let nz = decode_into(
        main,
        bit_pos,
        part2_3_end,
        header,
        gi,
        &mut IntSink(&mut out),
    );
    // What:
    //     `return (out, nz);` returns the coefficient array and count as a tuple.
    // Why:
    //     The caller needs both the samples and how far into the spectrum was coded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [out, nz];
    // ```
    return (out, nz);
}

/// What:
///     `decode_dequant_long` fuses `decode` with the long-block requantizer.
///     Each decoded value goes straight to its dequantized float line:
///     `out[i] = dequant(c, pow43, scale(band(i)))`.
///     It returns the rzero count and leaves every line at or above it as `+0.0`.
///     It is the D16 path for long and start and stop blocks;
///     short blocks use `decode` plus their own reorder.
/// Why:
///     `fused_dequant_matches_two_pass` in `huffman_tests.rs` compares this zero-filled reference
///     with `decode` followed by `requantize::apply`;
///     production and short blocks use the fused paths directly.
///     This function exists only in test builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeDequantLong(..., sf: ScaleFactors, out: Float32Array): number {
///   const nz = decodeDequantCoded(..., sf, out);
///   out.fill(0.0, nz);
///   return nz;
/// }
/// ```
#[cfg(test)]
pub fn decode_dequant_long(
    main: &[u8],
    bit_pos: &mut usize,
    part2_3_end: usize,
    header: &FrameHeader,
    gi: &GranuleSideInfo,
    sf: &ScaleFactors,
    out: &mut [f32; GRANULE_LINES],
) -> usize {
    // What:
    //     `nz = decode_dequant_coded(...)` fills lines below its returned rzero count;
    //     `out[nz..].fill(0.0)` writes `+0.0` to every remaining line.
    // Why:
    //     The fused decoder writes only decoded lines;
    //     the public contract of this entry point is that lines above `nz` are zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nz = decodeDequantCoded(main, bitPos, end, header, gi, sf, out);
    // for (let i = nz; i < out.length; i++) out[i] = 0.0;
    // return nz;
    // ```
    let nz = decode_dequant_coded(main, bit_pos, part2_3_end, header, gi, sf, out);
    out[nz..].fill(0.0);
    // What:
    //     `return nz;` reports where the coded lines end.
    // Why:
    //     The caller stores this watermark alongside the spectrum buffer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return nz;
    // ```
    return nz;
}

/// What:
///     `decode_dequant_coded` is `decode_dequant_long` without the tail fill.
///     It writes lines below its returned rzero count and leaves the rest of `out` as it was.
/// Why:
///     The frame decoder reuses one spectrum buffer and knows how many lines the previous granule touched;
///     it clears only that stale tail itself in `mod.rs` (`touched_lines`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeDequantCoded(..., sf: ScaleFactors, out: Float32Array): number {
///   // build 22 band scales and a DeqSink then call decodeInto
/// }
/// ```
pub(crate) fn decode_dequant_coded(
    main: &[u8],
    bit_pos: &mut usize,
    part2_3_end: usize,
    header: &FrameHeader,
    gi: &GranuleSideInfo,
    sf: &ScaleFactors,
    out: &mut [f32; GRANULE_LINES],
) -> usize {
    // What:
    //     `gain` is the global gain biased by the standard's minus 210 offset;
    //     `scales` is a zeroed array of 22 long-block band scales that the loop below fills.
    // Why:
    //     Every WAV-like line in one long scalefactor band shares one scale;
    //     computing the 22 scales once avoids work per decoded value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gain = gi.globalGain - 210;
    // const scales = new Float64Array(22);
    // ```
    let gain = i32::from(gi.global_gain) - 210;
    let mut scales = [0f64; 22];
    // What:
    //     `for (b, s) in scales.iter_mut().enumerate()` walks each band index and mutable scale slot;
    //     `pre` is the preflag table value when `gi.preflag` is set or zero;
    //     `*s = requantize::band_scale(...)` writes the band's scale through the reference.
    // Why:
    //     The fused sink needs the same `2^(quarter-exponent)` value the two-pass requantizer computes for band `b`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let b = 0; b < 22; b++) {
    //   const pre = gi.preflag ? tables.PRETAB[b] : 0;
    //   scales[b] = requantize.bandScale(gain, gi.scalefacScale, sf.long[b] + pre);
    // }
    // ```
    for (b, s) in scales.iter_mut().enumerate() {
        let pre = i32::from(if gi.preflag { tables::PRETAB[b] } else { 0 });
        *s = requantize::band_scale(gain, gi.scalefac_scale, i32::from(sf.long[b]) + pre);
    }
    // What:
    //     `off` is the long-band line offset table for this sample rate;
    //     `sink` is a `DeqSink` borrowing `out` and the power tables and holding `scales` and the starting band boundary.
    //     `band: 0` and `band_end: off[1] as usize` start the band cursor at the first band's end.
    // Why:
    //     The sink advances its band cursor as lines arrive and writes dequantized floats straight to `out`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const off = tables.sfbLongOffsets(header.sampleRate);
    // const sink = { out, pow: powers.low(), small: smallPowers(), scales, off, band: 0, bandEnd: off[1] };
    // return decodeInto(main, bitPos, end, header, gi, sink);
    // ```
    let off = tables::sfb_long_offsets(header.sample_rate);
    let mut sink = DeqSink {
        out,
        pow: powers::low(),
        small: small_powers(),
        scales,
        off,
        band: 0,
        band_end: off[1] as usize,
    };
    // What:
    //     `return decode_into(..., &mut sink);` runs the shared decode with the float sink and returns the rzero count.
    // Why:
    //     The caller records how many lines were written so it can clear the rest when reusing the buffer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return decodeInto(main, bitPos, end, header, gi, sink);
    // ```
    return decode_into(main, bit_pos, part2_3_end, header, gi, &mut sink);
}

/// What:
///     `decode_into(main, bit_pos, part2_3_end, header, gi, out)` is the shared decode body.
///     It starts a `BitCache` at `*bit_pos`,
///     decodes pairs in three region segments,
///     then decodes count1 quads while the bit budget lasts,
///     drops a quad that straddles the budget,
///     sets `*bit_pos = part2_3_end` and returns the rzero count.
///     The generic parameter `S: LineSink` selects the output representation at compile time.
/// Why:
///     Integer coefficients and dequantized floats follow identical bitstream rules;
///     one body with a sink trait keeps them from drifting apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeIntoS(main: Uint8Array, bitPos: { value: number }, end: number, header: FrameHeader, gi: GranuleSideInfo, out: S): number {
///   const r = new BitCache(main, bitPos.value);
///   const sfbLong = tables.sfbLongOffsets(header.sampleRate);
///   const bv2 = Math.min(gi.bigValues * 2, GRANULE_LINES);
///   const [r1, r2] = regionBounds(gi, sfbLong, bv2, header.sampleRate);
///   let i = 0;
///   for (const [regionEnd, sel] of [[r1, 0], [r2, 1], [bv2, 2]]) {
///     const t = Math.min(gi.tableSelect[sel], PAIR_TABLES.length - 1);
///     decodePairs(r, fastPair(t), PAIR_TABLES[t], out, i, regionEnd, end);
///   }
///   const quad = fastQuad(gi.count1TableSelect);
///   const count1Start = i;
///   while (i + 3 < GRANULE_LINES && r.pos < end) {
///     if (r.avail < QUAD_BITS) r.refill();
///     const e = quad[r.peek(QUAD_BITS)];
///     r.consume(e & 0xF);
///     out.putQuad(i, e);
///     i += 4;
///   }
///   if (i > count1Start && i + 3 < GRANULE_LINES && r.pos > end) { i -= 4; out.clear4(i); }
///   const nonzero = Math.min(i, GRANULE_LINES);
///   bitPos.value = end;
///   return nonzero;
/// }
/// ```
#[inline]
pub(super) fn decode_into<S: LineSink>(
    main: &[u8],
    bit_pos: &mut usize,
    part2_3_end: usize,
    header: &FrameHeader,
    gi: &GranuleSideInfo,
    out: &mut S,
) -> usize {
    // What:
    //     `r` is a fresh `BitCache` over the granule's bytes starting at the current bit position.
    //     `*bit_pos` dereferences the shared cursor to read the starting position.
    // Why:
    //     The fast decoder reads the whole granule through this one cache.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const r = new BitCache(main, bitPos.value);
    // ```
    let mut r = BitCache::new(main, *bit_pos);
    // What:
    //     `sfb_long` is the long-band offset table for this sample rate;
    //     `bv2` is `big_values * 2` clipped to 576 lines;
    //     `(r1, r2)` are the two region boundaries returned by `region_bounds`.
    // Why:
    //     Big-values are stored as pairs so the line count is twice the pair count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sfbLong = tables.sfbLongOffsets(header.sampleRate);
    // const bv2 = Math.min(gi.bigValues * 2, GRANULE_LINES);
    // const [r1, r2] = regionBounds(gi, sfbLong, bv2, header.sampleRate);
    // ```
    let sfb_long = tables::sfb_long_offsets(header.sample_rate);
    let bv2 = (gi.big_values as usize * 2).min(GRANULE_LINES);
    let (r1, r2) = region_bounds(gi, sfb_long, bv2, header.sample_rate);
    // What:
    //     `i` is the current spectrum line index, starting at zero.
    //     The `for` loop walks the three region end points `(r1, 0)`, `(r2, 1)`, and `(bv2, 2)`.
    //     Each iteration reads the selected pair table index clipped to the 32 tables and calls `decode_pairs`.
    //     `&mut i` lends the line index so the next region continues where this one stopped.
    // Why:
    //     Big-value pairs use one table per region;
    //     the three regions are contiguous and each loop call stops at its end.
    //     The region bounds are even so stepping by two lands on each end exactly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let i = 0;
    // for (const [endLine, sel] of [[r1, 0], [r2, 1], [bv2, 2]]) {
    //   const t = Math.min(gi.tableSelect[sel], PAIR_TABLES.length - 1);
    //   decodePairs(r, fastPair(t), PAIR_TABLES[t], out, i, endLine, end);
    // }
    // ```
    let mut i = 0;
    for (end, sel) in [(r1, 0), (r2, 1), (bv2, 2)] {
        let t = (gi.table_select[sel] as usize).min(PAIR_TABLES.len() - 1);
        decode_pairs(
            &mut r,
            fast_pair(t),
            PAIR_TABLES[t],
            out,
            &mut i,
            end,
            part2_3_end,
        );
    }
    // What:
    //     `quad` is the cached 10-bit lookup table for the selected count1 codebook;
    //     `count1_start` remembers where the quad region began for the straddling check.
    // Why:
    //     Count1 quads fill the remaining lines four at a time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quad = fastQuad(gi.count1TableSelect);
    // const count1Start = i;
    // ```
    let quad = fast_quad(gi.count1table_select);
    let count1_start = i;
    // What:
    //     `while i + 3 < GRANULE_LINES && r.pos < part2_3_end` repeats while four more lines fit and budget remains.
    //     If fewer than ten bits are cached it refills.
    //     `e` looks up the next ten bits; `r.consume(u32::from(e & 0xF))` consumes the low-four-bit bit count;
    //     `out.put_quad(i, e)` writes four values and `i += 4` moves to the next quad.
    // Why:
    //     This is the count1 region loop;
    //     the bit count includes the sign bits so one consume advances the whole field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (i + 3 < GRANULE_LINES && r.pos < end) {
    //   if (r.avail < QUAD_BITS) r.refill();
    //   const e = quad[r.peek(QUAD_BITS)];
    //   r.consume(e & 0xF);
    //   out.putQuad(i, e);
    //   i += 4;
    // }
    // ```
    while i + 3 < GRANULE_LINES && r.pos < part2_3_end {
        if r.avail < QUAD_BITS {
            r.refill();
        }
        let e = quad[r.peek(QUAD_BITS) as usize & ((1 << QUAD_BITS) - 1)];
        r.consume(u32::from(e & 0xF));
        out.put_quad(i, e);
        i += 4;
    }
    // What:
    //     `if i > count1_start && i + 3 < GRANULE_LINES && r.pos > part2_3_end` detects the last quad ending past the bit budget;
    //     `i -= 4` steps back to it and `out.clear4(i)` zeroes those four lines.
    // Why:
    //     Some encoders size the budget so the final quad straddles into the next granule;
    //     FFmpeg and minimp3 drop that overrun quad.
    //     A quad that fills the spectrum to line 576 is kept because the loop stopped on the line limit,
    //     and the `i + 3 < GRANULE_LINES` test keeps that case out of the drop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (i > count1Start && i + 3 < GRANULE_LINES && r.pos > end) {
    //   i -= 4;
    //   out.clear4(i);
    // }
    // ```
    if i > count1_start && i + 3 < GRANULE_LINES && r.pos > part2_3_end {
        i -= 4;
        out.clear4(i);
    }
    // What:
    //     `nonzero` is `i` clamped to 576 lines;
    //     `*bit_pos = part2_3_end` writes the granule's stated bit end through the shared cursor;
    //     `return nonzero;` reports the rzero boundary.
    // Why:
    //     The bit cursor always advances to the granule budget regardless of stuffing or overrun;
    //     the caller needs the line count to clear or reuse the spectrum tail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nonzero = Math.min(i, GRANULE_LINES);
    // bitPos.value = end;
    // return nonzero;
    // ```
    let nonzero = i.min(GRANULE_LINES);
    *bit_pos = part2_3_end;
    return nonzero;
}
