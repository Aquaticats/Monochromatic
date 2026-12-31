//! What:
//!     The original bit-at-a-time granule decoder,
//!     kept as the oracle the fast decoder is tested against.
//!     It reads each big-value pair through `PairTable::read` and each count1 quad through `QuadTable::read`,
//!     choosing tables by region and stopping at the same bit budget.
//!     For example pair table 1 code `000` plus sign bits `10` writes `(-1, +1)` to two output lines.
//! Why:
//!     The fast path uses packed lookup tables and a 64-bit cache;
//!     this plain loop is the definition of the format and proves the fast path bit-identical on random and hostile streams.
//!     The only in-repository caller is `fast_decode_matches_reference` in `huffman_tests.rs`;
//!     the `fuzzing` cfg also builds it for a fuzz harness outside this tree.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function decodeReference(main: Uint8Array, bitPos: { value: number }, end: number, header: FrameHeader, gi: GranuleSideInfo): [Int32Array, number];
//! ```

/// What:
///     `BitReader` is the MSB-first bit cursor that reads each pair and quad field directly.
///     Its sibling `BitCache` is the fast 64-bit window used by production.
/// Why:
///     The reference decoder is deliberately simple and field-by-field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { BitReader } from '../bitio.ts';
/// ```
use crate::bitio::BitReader;

/// What:
///     `GRANULE_LINES` is the fixed 576-line spectrum size;
///     `GranuleSideInfo` carries table selections and big-values.
/// Why:
///     The decoder fills a full spectrum array and follows the side information regions.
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
///     Region boundaries depend on the long-band offset table for the stream's rate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { FrameHeader } from '../header.ts';
/// ```
use crate::header::FrameHeader;

/// What:
///     `tables` provides the long-band offset table.
/// Why:
///     Both region boundaries and scalefactor band positions are entries in that table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as tables from '../tables.ts';
/// ```
use crate::tables;

/// What:
///     `PAIR_TABLES` holds the 32 canonical pair codebooks;
///     `QUAD_A` and `QUAD_B` are the two count1 codebooks.
/// Why:
///     The reference reader uses the slow `PairTable::read` and `QuadTable::read` on those exact tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { PAIR_TABLES, QUAD_A, QUAD_B } from '../codebooks.ts';
/// ```
use super::super::codebooks::{
    PAIR_TABLES,
    QUAD_A,
    QUAD_B,
};

/// What:
///     `region_bounds` computes the two pair-region boundaries.
/// Why:
///     The reference decoder chooses a pair table per region from the same boundary rule the fast decoder uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { regionBounds } from './region_bounds.ts';
/// ```
use super::region_bounds::region_bounds;

/// What:
///     `decode_reference(main, bit_pos, part2_3_end, header, gi)` decodes one granule and channel into 576 integer coefficients
///     and returns them with the rzero count.
///     It is compiled for tests and fuzzing because production uses the fast `decode`.
///     It starts a `BitReader` at `*bit_pos`,
///     walks big-value pairs by region,
///     walks count1 quads,
///     drops a quad that ends past the bit budget,
///     and sets `*bit_pos = part2_3_end`.
/// Why:
///     `fast_decode_matches_reference` in `huffman_tests.rs` compares every coefficient and cursor position against this function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeReference(main: Uint8Array, bitPos: { value: number }, end: number, header: FrameHeader, gi: GranuleSideInfo): [Int32Array, number] {
///   const r = new BitReader(main); r.seekBits(bitPos.value);
///   const out = new Int32Array(GRANULE_LINES);
///   const sfbLong = tables.sfbLongOffsets(header.sampleRate);
///   const bv2 = Math.min(gi.bigValues * 2, GRANULE_LINES);
///   const [r1, r2] = regionBounds(gi, sfbLong, bv2, header.sampleRate);
///   let i = 0;
///   while (i + 1 < bv2 && r.bitPos() < end) {
///     const t = i < r1 ? gi.tableSelect[0] : i < r2 ? gi.tableSelect[1] : gi.tableSelect[2];
///     const [x, y] = PAIR_TABLES[Math.min(t, PAIR_TABLES.length - 1)].read(r);
///     out[i] = x; out[i + 1] = y; i += 2;
///   }
///   const quad = gi.count1TableSelect ? QUAD_B : QUAD_A;
///   const count1Start = i;
///   while (i + 3 < GRANULE_LINES && r.bitPos() < end) {
///     const [v, w, x, y] = quad.read(r);
///     out[i] = v; out[i + 1] = w; out[i + 2] = x; out[i + 3] = y; i += 4;
///   }
///   if (i > count1Start && i + 3 < GRANULE_LINES && r.bitPos() > end) { i -= 4; out.fill(0, i, i + 4); }
///   const nonzero = Math.min(i, GRANULE_LINES);
///   bitPos.value = end;
///   return [out, nonzero];
/// }
/// ```
#[cfg(any(test, fuzzing))]
pub fn decode_reference(
    main: &[u8],
    bit_pos: &mut usize,
    part2_3_end: usize,
    header: &FrameHeader,
    gi: &GranuleSideInfo,
) -> ([i32; GRANULE_LINES], usize) {
    // What:
    //     `r` is a `BitReader` over the whole main-data slice;
    //     `r.seek_bits(*bit_pos)` moves it to the granule's starting bit;
    //     `out` is a zeroed 576-element integer coefficient array.
    // Why:
    //     The reference starts at the same bit the fast cache starts at and writes a full spectrum.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const r = new BitReader(main);
    // r.seekBits(bitPos.value);
    // const out = new Int32Array(GRANULE_LINES);
    // ```
    let mut r = BitReader::new(main);
    r.seek_bits(*bit_pos);
    let mut out = [0i32; GRANULE_LINES];
    // What:
    //     `sfb_long` is the long-band offset table;
    //     `bv2` is twice `big_values` clipped to 576;
    //     `(r1, r2)` are the two region ends.
    // Why:
    //     Big-value pair regions are measured in pair lines and chosen by table selection.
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
    //     `i` starts at line zero and the `while i + 1 < bv2 && r.bit_pos() < part2_3_end` loop decodes one pair per iteration.
    //     Inside, `t` picks table selection 0 or 1 or 2 by comparing `i` with `r1` and `r2`;
    //     `t.min(PAIR_TABLES.len() - 1)` clips a corrupt selection to the last table.
    //     `PAIR_TABLES[t].read(&mut r)` returns `(x, y)`, which are stored at lines `i` and `i + 1`.
    // Why:
    //     Big-values are stored as pairs region by region until the budget or line end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let i = 0;
    // while (i + 1 < bv2 && r.bitPos() < end) {
    //   const t = i < r1 ? gi.tableSelect[0] : i < r2 ? gi.tableSelect[1] : gi.tableSelect[2];
    //   const [x, y] = PAIR_TABLES[Math.min(t, PAIR_TABLES.length - 1)].read(r);
    //   out[i] = x; out[i + 1] = y; i += 2;
    // }
    // ```
    let mut i = 0;
    while i + 1 < bv2 && r.bit_pos() < part2_3_end {
        let t = if i < r1 {
            gi.table_select[0]
        } else if i < r2 {
            gi.table_select[1]
        } else {
            gi.table_select[2]
        } as usize;
        let (x, y) = PAIR_TABLES[t.min(PAIR_TABLES.len() - 1)].read(&mut r);
        out[i] = x;
        out[i + 1] = y;
        i += 2;
    }
    // What:
    //     `quad` borrows the selected canonical quad table;
    //     `count1_start` records where the count1 region began.
    // Why:
    //     The straddling check below must only drop a quad decoded in the count1 region.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quad = gi.count1TableSelect ? QUAD_B : QUAD_A;
    // const count1Start = i;
    // ```
    let quad = if gi.count1table_select {
        &QUAD_B
    } else {
        &QUAD_A
    };
    let count1_start = i;
    // What:
    //     `while i + 3 < GRANULE_LINES && r.bit_pos() < part2_3_end` decodes quads while four lines fit and budget remains;
    //     `quad.read(&mut r)` returns `(v, w, x, y)` and the four writes fill lines `i` through `i + 3`;
    //     `i += 4` moves to the next quad.
    // Why:
    //     count1 holds groups of four values each in -1 or 0 or +1.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (i + 3 < GRANULE_LINES && r.bitPos() < end) {
    //   const [v, w, x, y] = quad.read(r);
    //   out[i] = v; out[i + 1] = w; out[i + 2] = x; out[i + 3] = y;
    //   i += 4;
    // }
    // ```
    while i + 3 < GRANULE_LINES && r.bit_pos() < part2_3_end {
        let (v, w, x, y) = quad.read(&mut r);
        out[i] = v;
        out[i + 1] = w;
        out[i + 2] = x;
        out[i + 3] = y;
        i += 4;
    }
    // What:
    //     `if i > count1_start && i + 3 < GRANULE_LINES && r.bit_pos() > part2_3_end` detects a count1 quad whose codeword ended past the budget;
    //     `i -= 4` steps back over it and `out[i..i + 4].fill(0)` zeros those four lines.
    // Why:
    //     Some encoders size the budget so the final quad straddles into the next granule;
    //     FFmpeg and minimp3 drop that overrun quad.
    //     Keeping it put up to four spurious values at the top of count1 and disagreed with FFmpeg on tested shine streams.
    //     A quad that fills the spectrum to line 576 is kept because the loop stopped on the line limit,
    //     and the `i + 3 < GRANULE_LINES` condition excludes that case from the drop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (i > count1Start && i + 3 < GRANULE_LINES && r.bitPos() > end) {
    //   i -= 4;
    //   out.fill(0, i, i + 4);
    // }
    // ```
    if i > count1_start && i + 3 < GRANULE_LINES && r.bit_pos() > part2_3_end {
        i -= 4;
        out[i..i + 4].fill(0);
    }
    // What:
    //     `nonzero = i.min(GRANULE_LINES)` clamps the decoded line count;
    //     `*bit_pos = part2_3_end` advances the shared cursor to the granule's stated bit end;
    //     `return (out, nonzero)` returns both results.
    // Why:
    //     The bitstream contract places the next granule at `part2_3_end` regardless of overrun or stuffing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nonzero = Math.min(i, GRANULE_LINES);
    // bitPos.value = end;
    // return [out, nonzero];
    // ```
    let nonzero = i.min(GRANULE_LINES);
    *bit_pos = part2_3_end;
    return (out, nonzero);
}
