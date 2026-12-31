use crate::frame::{
    GRANULE_LINES,
    GranuleSideInfo,
};
use crate::header::FrameHeader;
use crate::powers;
use crate::tables;
use super::super::codebooks::PAIR_TABLES;
use super::super::requantize;
use super::super::scalefactors::ScaleFactors;
use super::bit_cache::BitCache;
use super::fast_pair_table::fast_pair;
use super::fast_quad_table::{
    QUAD_BITS,
    fast_quad,
};
use super::line_sinks::{
    DeqSink,
    IntSink,
    LineSink,
    small_powers,
};
use super::pair_decoder::decode_pairs;
use super::region_bounds::region_bounds;

/// Decode one granule/channel's quantized coefficients from `main` starting at
/// `*bit_pos`,
/// stopping at `part2_3_end`.
/// Returns the 576 integer coefficients
/// and the count of non-zero (decoded) lines — the rzero boundary.
///
/// **D9** — the shipping path:
/// one flat table per book that resolves a whole
/// pair (or quad) INCLUDING its sign bits in one lookup,
/// read through a 64-bit
/// bit cache that is refilled at most once per codeword.
/// The decode it replaces
/// ([`decode_reference`],
/// kept as the oracle) paid a codeword lookup,
/// then a
/// separate bounds-checked 8-byte peek for every sign bit and linbits field,
/// then
/// a table division to split the symbol -- four peeks per typical pair,
/// on the
/// stage that was ~36% of decode.
/// Every rule of the reference is kept:
/// the
/// per-pair budget test,
/// the region table switch,
/// the linbits escape on
/// `dim - 1`,
/// zero bits past the end of `main`,
/// and the straddling-quad drop.
/// Pinned by `fast_decode_matches_reference`.
pub fn decode(
    main: &[u8],
    bit_pos: &mut usize,
    part2_3_end: usize,
    header: &FrameHeader,
    gi: &GranuleSideInfo,
) -> ([i32; GRANULE_LINES], usize) {
    let mut out = [0i32; GRANULE_LINES];
    let nz = decode_into(
        main,
        bit_pos,
        part2_3_end,
        header,
        gi,
        &mut IntSink(&mut out),
    );
    return (out, nz);
}

/// **D16** — [`decode`] fused with the long-block requantizer:
/// each decoded
/// value goes straight to its dequantized line,
/// `out[i] = dequant(c, pow43,
/// scale(band(i)))` -- the expression and the band scale
/// [`requantize::apply`] uses for a non-short block -- so the
/// coefficient array,
/// its zero-fill and the second pass over it disappear,
/// and
/// the dequant arithmetic runs in the shadow of the latency-bound bit chain.
/// Lines at and above the returned rzero count are +0.0,
/// as `apply` leaves them.
/// For short blocks (which reorder) use `decode` + `apply`.
/// Pinned by
/// `fused_dequant_matches_two_pass`.
pub fn decode_dequant_long(
    main: &[u8],
    bit_pos: &mut usize,
    part2_3_end: usize,
    header: &FrameHeader,
    gi: &GranuleSideInfo,
    sf: &ScaleFactors,
    out: &mut [f32; GRANULE_LINES],
) -> usize {
    let nz = decode_dequant_coded(main, bit_pos, part2_3_end, header, gi, sf, out);
    out[nz..].fill(0.0);
    return nz;
}

/// [`decode_dequant_long`] without the tail:
/// writes the lines below the returned
/// rzero count and leaves the rest of `out` as it was.
/// The decoder reuses one
/// spectrum and knows how much of it the last granule touched,
/// so it clears only
/// that (`mod.rs`,
/// `touched_lines`).
pub(crate) fn decode_dequant_coded(
    main: &[u8],
    bit_pos: &mut usize,
    part2_3_end: usize,
    header: &FrameHeader,
    gi: &GranuleSideInfo,
    sf: &ScaleFactors,
    out: &mut [f32; GRANULE_LINES],
) -> usize {
    // No up-front fill: `decode_into` writes every line below the rzero count it
    // returns (empty-book regions included), so only the tail is zeroed, after.
    let gain = i32::from(gi.global_gain) - 210;
    let mut scales = [0f64; 22];
    for (b, s) in scales.iter_mut().enumerate() {
        let pre = i32::from(if gi.preflag { tables::PRETAB[b] } else { 0 });
        *s = requantize::band_scale(gain, gi.scalefac_scale, i32::from(sf.long[b]) + pre);
    }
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
    return decode_into(main, bit_pos, part2_3_end, header, gi, &mut sink);
}

/// The decode body shared by the sinks;
/// returns the rzero count.
#[inline]
pub(super) fn decode_into<S: LineSink>(
    main: &[u8],
    bit_pos: &mut usize,
    part2_3_end: usize,
    header: &FrameHeader,
    gi: &GranuleSideInfo,
    out: &mut S,
) -> usize {
    let mut r = BitCache::new(main, *bit_pos);

    let sfb_long = tables::sfb_long_offsets(header.sample_rate);
    let bv2 = (gi.big_values as usize * 2).min(GRANULE_LINES);
    let (r1, r2) = region_bounds(gi, sfb_long, bv2, header.sample_rate);

    // big_values: pairs, one table per region. The region bounds are all even
    // (scalefactor-band offsets), so stepping by two lands on each exactly, as
    // the reference's per-pair `i < r1` / `i < r2` test does.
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

    // count1: quads until the part2_3 budget is spent.
    let quad = fast_quad(gi.count1table_select);
    let count1_start = i;
    while i + 3 < GRANULE_LINES && r.pos < part2_3_end {
        if r.avail < QUAD_BITS {
            r.refill();
        }
        let e = quad[r.peek(QUAD_BITS) as usize & ((1 << QUAD_BITS) - 1)];
        r.consume(u32::from(e & 0xF));
        // Four 2-bit two's-complement values above the 4-bit length.
        out.put_quad(i, e);
        i += 4;
    }
    // The straddling-quad rule of the reference (see `decode_reference`).
    if i > count1_start && i + 3 < GRANULE_LINES && r.pos > part2_3_end {
        i -= 4;
        out.clear4(i);
    }

    let nonzero = i.min(GRANULE_LINES);
    *bit_pos = part2_3_end;
    return nonzero;
}
