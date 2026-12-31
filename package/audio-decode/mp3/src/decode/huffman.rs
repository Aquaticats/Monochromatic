//! Huffman decoding of the quantized spectrum.
//!
//! The `big_values` region is `2 * big_values` lines decoded as **pairs** (x,
//! y)
//! by up to three sub-regions,
//! each using one of the 32 ISO pair-tables (square,
//! side `dim`,
//! with a `linbits` escape on the max value).
//! After it,
//! the `count1`
//! region decodes **quads** (v,
//! w,
//! x,
//! y ∈ {0,
//! ±1}) with one of two tables.
//! The
//! rest of the 576 lines are implicit zeros.
//!
//! Following the AAC decoder's approach,
//! the *logic* here is proven with
//! synthetic tables;
//! the real ISO codebooks are transcribed into [`tables`] and
//! gated by Kraft/prefix-free validation.
//! A table is two parallel arrays —
//! `codes[i]`/`lens[i]` in (x·dim + y) raster order — matched MSB-first.

// Parses untrusted bytes: narrowing casts are lint-enforced here (see the crate
// lint policy in Cargo.toml) -- every one is masked, typed, or states its bound.
#![warn(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]

use std::sync::OnceLock;

use crate::bitio::BitReader;
use crate::frame::{
    BlockType,
    GRANULE_LINES,
    GranuleSideInfo,
};
use crate::header::FrameHeader;
use crate::powers::{
    self,
    LOW,
};
use crate::tables;

use super::requantize::Run;
use super::scalefactors::ScaleFactors;

use super::codebooks::{
    PAIR_TABLES,
    QUAD_A,
    QUAD_B,
};

/// Root LUT width cap.
/// Codewords up to this length resolve in one table lookup;
/// the (rare,
/// large-coefficient) longer codes fall back to a linear scan.
/// Bounds
/// each book's table at `2^12 = 4096` entries.
const LUT_BITS_CAP: u8 = 12;

/// `DIV_TAB[d][i] == i / d` for `d <= 16`,
/// `i < 256` — the pair tables' whole
/// index range.
/// Built at compile time so the hot path never divides.
#[allow(clippy::cast_possible_truncation)] // `i / d` with i < 256, d >= 1: fits u8
const DIV_TAB: [[u8; 256]; 17] = {
    let mut t = [[0u8; 256]; 17];
    let mut d = 1;
    while d < 17 {
        let mut i = 0;
        while i < 256 {
            t[d][i] = (i / d) as u8;
            i += 1;
        }
        d += 1;
    }
    t
};

/// One decode-LUT slot:
/// `(symbol_index, codeword_length)`.
/// `len == 0` marks an
/// "escape" — the peeked prefix belongs to a codeword longer than `lut_bits`
/// (or no codeword),
/// to be resolved by the linear fallback.
#[derive(Clone, Copy)]
struct LutSlot {
    sym: u16,
    len: u8,
}

/// A prefix-free codeword book:
/// parallel codeword / bit-length arrays,
/// plus a
/// lazily-built lookup table for O(1) decode.
pub struct HuffBook {
    codes: &'static [u16],
    lens: &'static [u8],
    max_len: u8,
    /// Peek width for the LUT = `min(max_len, LUT_BITS_CAP)`.
    lut_bits: u8,
    lut: OnceLock<Vec<LutSlot>>,
    /// Second level for the codewords longer than `lut_bits` (see [`LongLut`]).
    long: OnceLock<LongLut>,
}

/// The second-level table for codewords longer than a book's `lut_bits`. Each
/// first-level escape prefix that heads at least one long codeword owns a block
/// of `2^width` slots (`width = max_len - lut_bits`), indexed by the bits after
/// the prefix. Replaces a bit-at-a-time scan over the whole book, which cost
/// ~17,000 instructions per long codeword (`decode_linear`, kept as the oracle).
struct LongLut {
    width: u32,
    /// Per first-level prefix:
    /// 1 + its block number,
    /// or 0 for no long codeword.
    block: Vec<u16>,
    slots: Vec<LutSlot>,
}

impl HuffBook {
    #[must_use]
    pub const fn new(
        codes: &'static [u16],
        lens: &'static [u8],
    ) -> Self {
        let mut max = 0u8;
        let mut i = 0;
        while i < lens.len() {
            if lens[i] > max {
                max = lens[i];
            }
            i += 1;
        }
        let lut_bits = if max < LUT_BITS_CAP {
            max
        } else {
            LUT_BITS_CAP
        };
        return Self {
            codes,
            lens,
            max_len: max,
            lut_bits,
            lut: OnceLock::new(),
            long: OnceLock::new(),
        };
    }

    /// Build (once) the [`LongLut`].
    /// Prefix-freeness means a long codeword's
    /// slots are never claimed by another codeword,
    /// so each slot is either
    /// exactly one codeword's `(symbol, length)` or empty (no codeword).
    // Symbol indices are below 256 and block counts below 2^lut_bits.
    #[allow(clippy::cast_possible_truncation)]
    fn long_lut(&self) -> &LongLut {
        return self.long.get_or_init(|| {
            let lb = u32::from(self.lut_bits);
            let width = u32::from(self.max_len) - lb;
            let mut block = vec![0u16; 1usize << lb];
            let mut slots = Vec::new();
            for (i, (&code, &len)) in self.codes.iter().zip(self.lens.iter()).enumerate() {
                let len_bits = u32::from(len);
                if len_bits <= lb {
                    continue; // empty, or resolved by the first level
                }
                let rest = len_bits - lb;
                let code_bits = u32::from(code);
                let prefix = (code_bits >> rest) as usize;
                if block[prefix] == 0 {
                    slots.resize(
                        slots.len() + (1usize << width),
                        LutSlot {
                            sym: 0,
                            len: 0,
                        },
                    );
                    block[prefix] = (slots.len() >> width) as u16;
                }
                let base = (usize::from(block[prefix]) - 1) << width;
                let shift = width - rest;
                let start = base + (((code_bits & ((1 << rest) - 1)) as usize) << shift);
                for slot in &mut slots[start..start + (1usize << shift)] {
                    *slot = LutSlot {
                        sym: i as u16,
                        len: len_bits as u8,
                    };
                }
            }
            return LongLut {
                width,
                block,
                slots,
            };
        });
    }

    /// Build (once) the peek table:
    /// every `lut_bits`-bit prefix maps to its
    /// codeword's `(symbol, length)`,
    /// or stays an escape if it heads a longer
    /// codeword.
    /// Prefix-freeness guarantees no short code overwrites a long one's
    /// prefix region,
    /// so escapes are exactly the long-code / invalid prefixes.
    // `i` indexes a codebook (at most 256 codes), so `i as u16` is exact.
    #[allow(clippy::cast_possible_truncation)]
    fn lut(&self) -> &[LutSlot] {
        return self.lut.get_or_init(|| {
            let bits = u32::from(self.lut_bits);
            let mut t = vec![
                LutSlot {
                    sym: 0,
                    len: 0
                };
                1usize << bits
            ];
            for (i, (&code, &len)) in self.codes.iter().zip(self.lens.iter()).enumerate() {
                if len == 0 || u32::from(len) > bits {
                    continue; // empty slot / resolved by the linear fallback
                }
                let shift = bits - u32::from(len);
                let start = (code as usize) << shift;
                for slot in &mut t[start..start + (1usize << shift)] {
                    *slot = LutSlot {
                        sym: i as u16,
                        len,
                    };
                }
            }
            return t;
        });
    }

    /// Decode the next codeword MSB-first,
    /// returning its symbol index,
    /// or `None`
    /// if the bits match no codeword (corrupt stream).
    /// One table lookup for the
    /// common short codes;
    /// a linear scan only for codewords past `lut_bits`.
    pub fn decode_index(
        &self,
        r: &mut BitReader,
    ) -> Option<usize> {
        if self.codes.is_empty() {
            return Some(0); // the empty book (table 0) codes a constant 0 pair.
        }
        let slot = self.lut()[r.peek(u32::from(self.lut_bits)) as usize];
        if slot.len != 0 {
            r.skip(u32::from(slot.len));
            return Some(slot.sym as usize);
        }
        return self.decode_long(r);
    }

    /// The escape path:
    /// a codeword longer than `lut_bits`,
    /// or none at all.
    /// Same symbol and same bits consumed as [`decode_linear`](Self::decode_linear):
    /// the codeword's length on a match,
    /// and `max_len` bits on no match (the
    /// scan reads one bit per length before giving up).
    /// Pinned by
    /// `long_lut_matches_linear_scan`.
    #[cold]
    #[inline(never)]
    fn decode_long(
        &self,
        r: &mut BitReader,
    ) -> Option<usize> {
        let t = self.long_lut();
        let window = r.peek(u32::from(self.max_len));
        let b = t.block[(window >> t.width) as usize];
        if b != 0 {
            let slot = t.slots
                [((usize::from(b) - 1) << t.width) | (window & ((1 << t.width) - 1)) as usize];
            if slot.len != 0 {
                r.skip(u32::from(slot.len));
                return Some(slot.sym as usize);
            }
        }
        r.skip(u32::from(self.max_len));
        return None;
    }

    /// Bit-by-bit decode over the whole book:
    /// the original escape path,
    /// kept as
    /// the oracle [`decode_long`](Self::decode_long) is gated against.
    #[cfg(test)]
    fn decode_linear(
        &self,
        r: &mut BitReader,
    ) -> Option<usize> {
        let mut code = 0u32;
        for len in 1..=self.max_len {
            code = (code << 1) | r.read(1);
            // Kept verbatim as the oracle, so it stays an indexed scan.
            for i in 0..self.codes.len() {
                if self.lens[i] == len && u32::from(self.codes[i]) == code {
                    return Some(i);
                }
            }
        }
        return None;
    }

    /// Encode side:
    /// the `(codeword, bit-length)` for symbol index `idx` (the
    /// inverse of [`decode_index`](Self::decode_index)).
    /// The empty book (table 0) codes index 0 as a
    /// zero-length word.
    /// Returns `None` if `idx` is outside the book.
    pub fn code_len(
        &self,
        idx: usize,
    ) -> Option<(u16, u8)> {
        if self.codes.is_empty() {
            return if idx == 0 { Some((0, 0)) } else { None };
        }
        // Fetch BOTH through `get`. Indexing `lens[idx]` after a successful
        // `codes.get(idx)` still carries its own bounds check -- the compiler
        // cannot know the two vectors are the same length -- and this runs per
        // cell per candidate table in the encoder's table search.
        match (self.codes.get(idx), self.lens.get(idx)) {
            (Some(&c), Some(&l)) => return Some((c, l)),
            _ => return None,
        }
    }

    #[cfg(test)]
    pub fn kraft_sum(&self) -> f64 {
        return self
            .lens
            .iter()
            .map(|&l| return 2f64.powi(-i32::from(l)))
            .sum();
    }

    #[cfg(test)]
    pub fn is_prefix_free(&self) -> bool {
        for a in 0..self.codes.len() {
            for b in (a + 1)..self.codes.len() {
                let (la, lb) = (self.lens[a], self.lens[b]);
                let (short, long, ls, ll) = if la <= lb {
                    (self.codes[a], self.codes[b], la, lb)
                } else {
                    (self.codes[b], self.codes[a], lb, la)
                };
                if (u32::from(long) >> (ll - ls)) == u32::from(short) {
                    return false; // `short` is a prefix of `long`
                }
            }
        }
        return true;
    }
}

/// A `big_values` pair table:
/// a book plus its square dimension and linbits.
pub struct PairTable {
    pub book: HuffBook,
    pub dim: u8,
    pub linbits: u8,
}

impl PairTable {
    /// Decode one (x,
    /// y) pair:
    /// Huffman index → coordinates,
    /// linbits escape on the
    /// max coordinate,
    /// then a sign bit for each non-zero coordinate.
    // `idx - x * d` is the remainder `y < d <= 16`, and a linbits escape reads at
    // most 13 bits (the static codebooks' maximum; the stream only selects among
    // them), so every narrowing below is exact.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    fn read(
        &self,
        r: &mut BitReader,
    ) -> (i32, i32) {
        if self.dim == 0 {
            return (0, 0);
        }
        let Some(idx) = self.book.decode_index(r) else {
            return (0, 0);
        };
        // **D7** — `idx / dim` and `idx % dim` used to run PER CODEWORD. Integer
        // division is 20-40 cycles on x86 and a few minutes of audio carries tens
        // of millions of pair codewords, on a stage that is now ~40% of decode.
        // `dim <= 16` and `idx < dim*dim <= 256`, so the quotient is a small
        // compile-time table; the remainder is then one multiply-subtract.
        // A const table, not a OnceLock+Vec: that would trade the division for an
        // atomic load and a pointer chase, which is not obviously cheaper.
        let d = self.dim as usize;
        // The inner index is already masked; the OUTER one was not. `d` is
        // `self.dim as usize` -- a `u8`, so 0..=255 to the compiler -- against a
        // 17-row table, which is a bounds check on every decoded pair in the stage
        // that is ~42% of decode. A mask will not do (16 is a legal dim, so `& 15`
        // would fold it onto 0); `.min(16)` is a cmov and exact for every real dim.
        let mut x = i32::from(DIV_TAB[d.min(16)][idx & 0xFF]);
        let mut y = (idx - x as usize * d) as i32;
        let maxc = i32::from(self.dim) - 1;
        if self.linbits > 0 && x == maxc {
            x += r.read(u32::from(self.linbits)) as i32;
        }
        if x != 0 && r.read(1) == 1 {
            x = -x;
        }
        if self.linbits > 0 && y == maxc {
            y += r.read(u32::from(self.linbits)) as i32;
        }
        if y != 0 && r.read(1) == 1 {
            y = -y;
        }
        return (x, y);
    }
}

/// A `count1` quad table:
/// a 16-entry book whose index is the 4 value bits.
pub struct QuadTable {
    pub book: HuffBook,
}

impl QuadTable {
    /// Decode one (v,
    /// w,
    /// x,
    /// y) quad:
    /// index bits give magnitudes (0/1),
    /// each
    /// non-zero followed by a sign bit.
    /// The reference for the count1 LUT.
    #[cfg(any(test, fuzzing))]
    fn read(
        &self,
        r: &mut BitReader,
    ) -> (i32, i32, i32, i32) {
        let idx = self.book.decode_index(r).unwrap_or(0);
        let mut q = [
            i32::from(idx & 8 != 0),
            i32::from(idx & 4 != 0),
            i32::from(idx & 2 != 0),
            i32::from(idx & 1 != 0),
        ];
        for v in &mut q {
            if *v != 0 && r.read(1) == 1 {
                *v = -*v;
            }
        }
        return q.into();
    }
}

/// Big-value region boundaries (line indices) for one granule/channel.
fn region_bounds(
    gi: &GranuleSideInfo,
    sfb_long: &[u16; 23],
    bv2: usize,
    sample_rate: u32,
) -> (usize, usize) {
    if gi.window_switching && gi.block_type != BlockType::Long {
        // Window-switching blocks have an IMPLIED region0 (region counts aren't coded),
        // and it differs by block type (matched to minimp3 + FFmpeg, ALL bit-exact):
        //   • PURE short: region0 = 36 lines (fixed, all rates).
        //   • START/STOP/mixed (long windows): region0 = the 8th long-band offset
        //     `sfb_long[8]`. At 44.1 kHz that IS 36 — which is why a single hardcoded 36
        //     was bit-exact for MPEG-1 but WRONG for LSF, where `sfb_long[8] ≠ 36`. This
        //     was the whole LSF short-block bug: Start/Stop got 36 instead of sfb_long[8].
        // region1 spans the rest; region2 is empty.
        let r0 = if gi.block_type == BlockType::Short && !gi.mixed_block {
            // pure short: region0 = 3 · the 4th short-band offset. That's 36 at every
            // rate where the low short bands are 4 wide (sfb_short[3]=12), but 72 at
            // 8 kHz where they're 8 wide (sfb_short[3]=24) — another 44.1k-masked const.
            3 * tables::sfb_short_offsets(sample_rate)[3] as usize
        } else {
            sfb_long[8] as usize // START/STOP/mixed: first 8 long bands (= 36 at 44.1 kHz)
        };
        return (r0.min(bv2), bv2);
    } else {
        let i1 = (gi.region0_count as usize + 1).min(22);
        let i2 = (gi.region0_count as usize + gi.region1_count as usize + 2).min(22);
        let r1 = (sfb_long[i1] as usize).min(bv2);
        let r2 = (sfb_long[i2] as usize).min(bv2).max(r1);
        return (r1, r2);
    }
}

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
/// [`super::requantize::apply`] uses for a non-short block -- so the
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
        *s = super::requantize::band_scale(gain, gi.scalefac_scale, i32::from(sf.long[b]) + pre);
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

/// Where decoded values go:
/// coefficients ([`IntSink`]) or dequantized lines
/// ([`DeqSink`]).
/// Monomorphised,
/// so the integer path is the code it was.
trait LineSink {
    fn put(
        &mut self,
        i: usize,
        v: i32,
    );
    /// [`put`](Self::put) for lines `i` and `i + 1` from a plain pair entry `e`.
    #[inline]
    fn put_pair(
        &mut self,
        i: usize,
        e: u16,
    ) {
        let entry = i32::from(e);
        self.put(i, (entry << 22) >> 27);
        self.put(i + 1, (entry << 17) >> 27);
    }
    /// The same for the four lines,
    /// each -1,
    /// 0 or +1,
    /// of a quad entry.
    #[inline]
    fn put_quad(
        &mut self,
        i: usize,
        e: u16,
    ) {
        let entry = i32::from(e);
        self.put(i, (entry << 26) >> 30);
        self.put(i + 1, (entry << 24) >> 30);
        self.put(i + 2, (entry << 22) >> 30);
        self.put(i + 3, (entry << 20) >> 30);
    }
    /// Zero `i..i + 4` again (the dropped straddling quad).
    fn clear4(
        &mut self,
        i: usize,
    );
    /// Write zeros to `from..to` (a region coded with the empty book).
    fn zero(
        &mut self,
        from: usize,
        to: usize,
    );
}

struct IntSink<'a>(&'a mut [i32; GRANULE_LINES]);

impl LineSink for IntSink<'_> {
    #[inline]
    fn put(
        &mut self,
        i: usize,
        v: i32,
    ) {
        self.0[i] = v;
    }
    fn clear4(
        &mut self,
        i: usize,
    ) {
        self.0[i..i + 4].fill(0);
    }
    fn zero(
        &mut self,
        from: usize,
        to: usize,
    ) {
        self.0[from..to].fill(0);
    }
}

/// The four values of a quad entry,
/// by its bits above the length.
static UNITS: [[f32; 4]; 256] = {
    let of = [0.0, 1.0, 0.0, -1.0];
    let mut t = [[0.0; 4]; 256];
    let mut e = 0;
    while e < 256 {
        t[e] = [of[e & 3], of[e >> 2 & 3], of[e >> 4 & 3], of[e >> 6]];
        e += 1;
    }
    t
};

/// `sign(v) * |v|^(4/3)` for the 5-bit two's-complement values of a pair entry.
fn small_powers() -> &'static [f64; 32] {
    static T: OnceLock<[f64; 32]> = OnceLock::new();
    return T.get_or_init(|| {
        let pow = powers::low();
        return std::array::from_fn(|v| {
            if v < 16 {
                return pow[v];
            } else {
                return -pow[32 - v];
            }
        });
    });
}

/// [`small_powers`] of both values of plain pair entry `e`.
#[inline]
fn pair_powers(
    small: &[f64; 32],
    e: u16,
) -> [f64; 2] {
    let at = |shift: u32| return small[usize::from(e >> shift) & 31];
    return [at(5), at(10)];
}

struct DeqSink<'a> {
    out: &'a mut [f32; GRANULE_LINES],
    pow: &'static [f64; LOW],
    small: &'static [f64; 32],
    scales: [f64; 22],
    off: &'static [u16; 23],
    /// The scalefactor band of the last line written,
    /// and its end.
    /// Lines arrive
    /// in increasing order,
    /// so the band only ever moves up.
    band: usize,
    band_end: usize,
}

impl DeqSink<'_> {
    /// The scale of line `i`'s band.
    #[inline]
    fn scale(
        &mut self,
        i: usize,
    ) -> f64 {
        while i >= self.band_end && self.band < 21 {
            self.band += 1;
            self.band_end = self.off[self.band + 1] as usize;
        }
        return self.scales[self.band];
    }
}

impl LineSink for DeqSink<'_> {
    #[inline]
    fn put(
        &mut self,
        i: usize,
        v: i32,
    ) {
        let scale = self.scale(i);
        self.out[i] = super::requantize::dequant(v, self.pow, scale);
    }
    #[inline]
    #[allow(clippy::cast_possible_truncation)] // the output precision, as in `dequant`
    fn put_pair(
        &mut self,
        i: usize,
        e: u16,
    ) {
        let scale = self.scale(i);
        if i + 2 > self.band_end {
            let entry = i32::from(e);
            self.put(i, (entry << 22) >> 27);
            self.put(i + 1, (entry << 17) >> 27);
            return;
        }
        let [x, y] = pair_powers(self.small, e);
        if let Some(o) = self.out.get_mut(i..i + 2) {
            o[0] = (x * scale) as f32;
            o[1] = (y * scale) as f32;
        }
    }
    /// `|v|^(4/3)` is `|v|` for -1,
    /// 0 and +1,
    /// and `v * scale` rounds as `scale` does.
    #[inline]
    #[allow(clippy::cast_possible_truncation)]
    fn put_quad(
        &mut self,
        i: usize,
        e: u16,
    ) {
        let scale = self.scale(i);
        if i + 4 > self.band_end {
            let entry = i32::from(e);
            for (k, v) in [entry << 26, entry << 24, entry << 22, entry << 20]
                .into_iter()
                .enumerate()
            {
                self.put(i + k, v >> 30);
            }
            return;
        }
        if let Some(o) = self
            .out
            .get_mut(i..)
            .and_then(|o| return o.first_chunk_mut::<4>())
        {
            *o = UNITS[usize::from(e >> 4) & 0xFF].map(|v| return v * scale as f32);
        }
    }
    fn clear4(
        &mut self,
        i: usize,
    ) {
        self.out[i..i + 4].fill(0.0);
    }
    fn zero(
        &mut self,
        from: usize,
        to: usize,
    ) {
        self.out[from..to].fill(0.0);
    }
}

/// [`decode_dequant_coded`] for a short block,
/// which is also reordered on the way:
/// each value goes straight to the line [`super::requantize::apply`] would put it on.
/// `out` must be all +0.0.
/// Returns the rzero count and the line `out` is still zero
/// from.
/// Pinned by `fused_short_blocks_match_two_pass`.
pub(crate) fn decode_dequant_short(
    main: &[u8],
    bit_pos: &mut usize,
    part2_3_end: usize,
    header: &FrameHeader,
    gi: &GranuleSideInfo,
    sf: &ScaleFactors,
    out: &mut [f32; GRANULE_LINES],
) -> (usize, usize) {
    let (runs, count) = super::requantize::short_runs(header, gi, sf);
    let mut sink = ShortSink {
        out,
        pow: powers::low(),
        small: small_powers(),
        runs: &runs,
        at: 0,
        run: runs[0],
    };
    let nz = decode_into(main, bit_pos, part2_3_end, header, gi, &mut sink);
    // The reorder interleaves the windows, so a band that is only partly coded still
    // reaches its own end.
    let last = runs[..count].iter().find(|r| return nz <= r.end);
    return (
        nz,
        last.map_or(nz, |r| return r.top).max(nz).min(GRANULE_LINES),
    );
}

/// Where a short block's values go:
/// see [`decode_dequant_short`].
struct ShortSink<'a> {
    out: &'a mut [f32; GRANULE_LINES],
    pow: &'static [f64; LOW],
    small: &'static [f64; 32],
    runs: &'a [Run; Run::MOST],
    /// The run of the last line written,
    /// which only ever moves up,
    /// and its number.
    at: usize,
    run: Run,
}

impl ShortSink<'_> {
    /// Where line `i` goes,
    /// and its scale.
    #[inline]
    fn place(
        &mut self,
        i: usize,
    ) -> (usize, f64) {
        while i >= self.run.end {
            self.at += 1;
            let Some(&run) = self.runs.get(self.at) else {
                return (GRANULE_LINES, 0.0);
            };
            self.run = run;
        }
        let Run {
            step,
            less,
            scale,
            ..
        } = self.run;
        return ((i * step).wrapping_sub(less), scale);
    }

    #[inline]
    #[allow(clippy::cast_possible_truncation)] // the output precision, as in `dequant`
    fn set(
        &mut self,
        i: usize,
        x: f64,
    ) {
        let (to, scale) = self.place(i);
        if let Some(line) = self.out.get_mut(to) {
            *line = (x * scale) as f32;
        }
    }
}

impl LineSink for ShortSink<'_> {
    #[inline]
    fn put(
        &mut self,
        i: usize,
        v: i32,
    ) {
        let x = f64::from(v.signum()) * powers::power(self.pow, v.unsigned_abs());
        self.set(i, x);
    }
    #[inline]
    #[allow(clippy::cast_possible_truncation)]
    fn put_pair(
        &mut self,
        i: usize,
        e: u16,
    ) {
        let (to, scale) = self.place(i);
        let [x, y] = pair_powers(self.small, e);
        if i + 2 > self.run.end {
            self.set(i, x);
            self.set(i + 1, y);
            return;
        }
        let next = to + self.run.step;
        if next < GRANULE_LINES && to < GRANULE_LINES {
            self.out[to] = (x * scale) as f32;
            self.out[next] = (y * scale) as f32;
        }
    }
    fn clear4(
        &mut self,
        i: usize,
    ) {
        self.at = 0;
        self.run = self.runs[0];
        for index in i..i + 4 {
            self.set(index, 0.0);
        }
    }
    /// They are zero already.
    fn zero(
        &mut self,
        _: usize,
        _: usize,
    ) {
    }
}

/// The decode body shared by the sinks;
/// returns the rzero count.
#[inline]
fn decode_into<S: LineSink>(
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

/// Pair-LUT entry layout (`u16`):
/// bits 0..5 = bits to consume,
/// bits 5..10 = x,
/// bits 10..15 = y,
/// bit 15 = [`E_CODE`].
/// A plain entry has its sign bits folded
/// in:
/// x and y are final,
/// signed 5-bit values.
/// An `E_CODE` entry covers only the
/// codeword (its linbits escape and/or sign bits did not fit in the table
/// width):
/// x and y are magnitudes,
/// and the caller reads the rest.
/// Length 0 =
/// the codeword is longer than the table,
/// decoded by the reference path.
const E_CODE: u16 = 1 << 15;
/// Pair table width cap.
/// `max_len + 2` for the small books (every pair,
/// signs
/// included,
/// resolves in one lookup);
/// 11 bits (4 KB) for the big ones.
const PAIR_BITS_CAP: u32 = 11;
/// The count1 table width:
/// the longest quad codeword (6) plus four sign bits.
const QUAD_BITS: u32 = 10;
/// The most bits an [`E_CODE`] pair reads after its codeword:
/// two 13-bit
/// linbits fields and two sign bits.
/// The cache is refilled before a lookup only
/// when it holds less than one table width,
/// and again here when needed,
/// rather
/// than keeping a whole worst-case pair available before every lookup.
const PAIR_ESCAPE_BITS: u32 = 2 * 13 + 2;

/// One pair book's flat decode table (empty for the zero-dimension books).
struct FastPair {
    lut: Box<[u16]>,
    bits: u32,
}

/// The decode table of pair table `t`,
/// built when a stream first uses the book.
/// 17 to 23 are 16,
/// and 25 to 31 are 24,
/// with other `linbits`,
/// which an entry does
/// not hold.
fn fast_pair(t: usize) -> &'static FastPair {
    static T: [OnceLock<FastPair>; 32] = [const { OnceLock::new() }; 32];
    let table = if t < 16 { t } else { t & 0x18 };
    return T[table].get_or_init(|| return build_pair(PAIR_TABLES[table]));
}

/// The decode table of the quads,
/// `b` or a.
fn fast_quad(b: bool) -> &'static [u16; 1 << QUAD_BITS] {
    static T: [OnceLock<Box<[u16; 1 << QUAD_BITS]>>; 2] = [const { OnceLock::new() }; 2];
    return T[usize::from(b)].get_or_init(|| return build_quad(if b { &QUAD_B } else { &QUAD_A }));
}

/// Fill the `2^(bits - len)` slots whose top `len` bits are `prefix`.
fn fill(
    lut: &mut [u16],
    bits: u32,
    prefix: u32,
    len: u32,
    e: u16,
) {
    let shift = bits - len;
    let start = (prefix as usize) << shift;
    lut[start..start + (1usize << shift)].fill(e);
}

/// The sign bits of a pair or quad follow its codeword MSB-first,
/// one per
/// non-zero value,
/// in value order.
/// `mags` are the magnitudes and `signs` the `s`
/// sign bits;
/// returns the signed values.
fn apply_signs<const N: usize>(
    mags: [i32; N],
    signs: u32,
    s: u32,
) -> [i32; N] {
    let mut out = mags;
    let mut k = s;
    for v in &mut out {
        if *v != 0 {
            k -= 1;
            if (signs >> k) & 1 == 1 {
                *v = -*v;
            }
        }
    }
    return out;
}

// Codebook indices are < 256 and values <= 15 in magnitude, so every narrowing
// below is exact (signed values are stored as 5-bit two's complement).
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]
fn build_pair(t: &PairTable) -> FastPair {
    if t.dim == 0 || t.book.codes.is_empty() {
        return FastPair {
            lut: Box::new([]),
            bits: 0,
        };
    }
    let bits = (u32::from(t.book.max_len) + 2).min(PAIR_BITS_CAP);
    let mut lut = vec![0u16; 1 << bits];
    let d = usize::from(t.dim);
    let maxc = i32::from(t.dim) - 1;
    for (idx, (&code, &len)) in t.book.codes.iter().zip(t.book.lens.iter()).enumerate() {
        let len_bits = u32::from(len);
        if len_bits == 0 || len_bits > bits {
            continue; // long codeword: its slots stay 0 -> the reference path
        }
        let (x, y) = ((idx / d) as i32, (idx % d) as i32);
        let esc = t.linbits > 0 && (x == maxc || y == maxc);
        let s = u32::from(x != 0) + u32::from(y != 0);
        if !esc && len_bits + s <= bits {
            for sb in 0..(1u32 << s) {
                let [vx, vy] = apply_signs([x, y], sb, s);
                let e = (len_bits + s) as u16 | ((vx as u16 & 31) << 5) | ((vy as u16 & 31) << 10);
                fill(&mut lut, bits, (u32::from(code) << s) | sb, len_bits + s, e);
            }
        } else {
            let e = E_CODE | len_bits as u16 | ((x as u16) << 5) | ((y as u16) << 10);
            fill(&mut lut, bits, u32::from(code), len_bits, e);
        }
    }
    return FastPair {
        lut: lut.into_boxed_slice(),
        bits,
    };
}

// Quad indices are < 16 and values in {-1, 0, 1} (stored as 2-bit two's
// complement), so every narrowing below is exact.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn build_quad(q: &QuadTable) -> Box<[u16; 1 << QUAD_BITS]> {
    let mut lut = Box::new([0u16; 1 << QUAD_BITS]);
    for (idx, (&code, &len)) in q.book.codes.iter().zip(q.book.lens.iter()).enumerate() {
        let len_bits = u32::from(len);
        let mags = [
            i32::from(idx & 8 != 0),
            i32::from(idx & 4 != 0),
            i32::from(idx & 2 != 0),
            i32::from(idx & 1 != 0),
        ];
        let s = (idx as u32).count_ones();
        for sb in 0..(1u32 << s) {
            let v = apply_signs(mags, sb, s);
            let mut e = (len_bits + s) as u16;
            for (k, &vk) in v.iter().enumerate() {
                e |= (vk as u16 & 3) << (4 + 2 * k);
            }
            fill(
                &mut *lut,
                QUAD_BITS,
                (u32::from(code) << s) | sb,
                len_bits + s,
                e,
            );
        }
    }
    return lut;
}

/// Decode pairs into `out[*i..end]` while the bit budget lasts.
// A linbits field is at most 13 bits, so `take(linbits) as i32` is exact.
#[allow(clippy::cast_possible_wrap)]
#[inline]
fn decode_pairs<S: LineSink>(
    r: &mut BitCache,
    fast: &FastPair,
    table: &PairTable,
    out: &mut S,
    i: &mut usize,
    end: usize,
    part2_3_end: usize,
) {
    if fast.bits == 0 {
        // The empty book codes (0, 0) in zero bits: the reference loop walks the
        // whole region without moving the cursor. The region is written as zeros
        // like any other decoded line, so every line below the returned rzero
        // count has been written and a sink need not start zeroed.
        if *i < end && r.pos < part2_3_end {
            out.zero(*i, end);
            *i = end;
        }
        return;
    }
    let lut = &*fast.lut;
    let mask = lut.len() - 1;
    let linbits = u32::from(table.linbits);
    let maxc = i32::from(table.dim) - 1;
    while *i < end && r.pos < part2_3_end {
        if r.avail < PAIR_BITS_CAP {
            r.refill();
        }
        let e = lut[r.peek(fast.bits) as usize & mask];
        let len = u32::from(e & 31);
        if e & E_CODE == 0 && len != 0 {
            r.consume(len);
            out.put_pair(*i, e);
            *i += 2;
            continue;
        }
        let (x, y) = if len != 0 {
            r.consume(len);
            if r.avail < PAIR_ESCAPE_BITS {
                r.refill();
            }
            let mut x = i32::from((e >> 5) & 31);
            let mut y = i32::from((e >> 10) & 31);
            if linbits > 0 && x == maxc {
                x += r.take(linbits) as i32;
            }
            if x != 0 && r.take(1) == 1 {
                x = -x;
            }
            if linbits > 0 && y == maxc {
                y += r.take(linbits) as i32;
            }
            if y != 0 && r.take(1) == 1 {
                y = -y;
            }
            (x, y)
        } else {
            // A codeword longer than the table: the reference decoder, from the
            // same bit position. Rare (large values in the 13/15/16 books).
            let mut br = BitReader::new(r.data);
            br.seek_bits(r.pos);
            let xy = table.read(&mut br);
            r.seek(br.bit_pos());
            xy
        };
        out.put(*i, x);
        out.put(*i + 1, y);
        *i += 2;
    }
}

/// A 64-bit MSB-first bit cache over `data`:
/// `cache` holds the next `avail`
/// bits left-aligned (the bits below them are zero).
/// Bits past the end of
/// `data` read as zero,
/// exactly as [`BitReader::peek`] does.
struct BitCache<'a> {
    data: &'a [u8],
    /// Absolute bit position of the next unread bit.
    pos: usize,
    cache: u64,
    avail: u32,
}

impl<'a> BitCache<'a> {
    fn new(
        data: &'a [u8],
        pos: usize,
    ) -> Self {
        let mut c = Self {
            data,
            pos,
            cache: 0,
            avail: 0,
        };
        c.refill();
        return c;
    }

    /// Reload the cache from `pos`;
    /// at least 57 bits are available afterwards.
    #[inline]
    fn refill(&mut self) {
        let b = self.pos >> 3;
        let word = if let Some(w) = self.data.get(b..b + 8) {
            u64::from_be_bytes(w.try_into().unwrap_or([0; 8]))
        } else {
            let start = b.min(self.data.len());
            let take = (self.data.len() - start).min(8);
            let mut buf = [0u8; 8];
            buf[..take].copy_from_slice(&self.data[start..start + take]);
            u64::from_be_bytes(buf)
        };
        #[allow(clippy::cast_possible_truncation)] // `pos & 7` is 0..=7
        let off = (self.pos & 7) as u32;
        self.cache = word << off;
        self.avail = 64 - off;
    }

    fn seek(
        &mut self,
        pos: usize,
    ) {
        self.pos = pos;
        self.refill();
    }

    /// The next `n` bits,
    /// for `1 <= n <= 32` and `n <= avail`.
    #[inline]
    fn peek(
        &self,
        n: u32,
    ) -> u32 {
        #[allow(clippy::cast_possible_truncation)] // shifted down to <= 32 bits
        let v = (self.cache >> (64 - n)) as u32;
        return v;
    }

    #[inline]
    fn consume(
        &mut self,
        n: u32,
    ) {
        self.cache <<= n;
        self.avail -= n;
        self.pos += n as usize;
    }

    #[inline]
    fn take(
        &mut self,
        n: u32,
    ) -> u32 {
        let v = self.peek(n);
        self.consume(n);
        return v;
    }
}

/// The pre-D9 decode,
/// verbatim -- the oracle [`decode`] is gated against,
/// in
/// the tests and in the `huffman` fuzz target.
#[cfg(any(test, fuzzing))]
pub fn decode_reference(
    main: &[u8],
    bit_pos: &mut usize,
    part2_3_end: usize,
    header: &FrameHeader,
    gi: &GranuleSideInfo,
) -> ([i32; GRANULE_LINES], usize) {
    let mut r = BitReader::new(main);
    r.seek_bits(*bit_pos);
    let mut out = [0i32; GRANULE_LINES];

    let sfb_long = tables::sfb_long_offsets(header.sample_rate);
    let bv2 = (gi.big_values as usize * 2).min(GRANULE_LINES);
    let (r1, r2) = region_bounds(gi, sfb_long, bv2, header.sample_rate);

    // big_values: pairs, choosing the table by region.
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

    // count1: quads until the part2_3 budget is spent.
    let quad = if gi.count1table_select {
        &QUAD_B
    } else {
        &QUAD_A
    };
    let count1_start = i;
    while i + 3 < GRANULE_LINES && r.bit_pos() < part2_3_end {
        let (v, w, x, y) = quad.read(&mut r);
        out[i] = v;
        out[i + 1] = w;
        out[i + 2] = x;
        out[i + 3] = y;
        i += 4;
    }
    // A quad whose codeword ENDS past part2_3_end was not coded by the encoder:
    // some encoders (shine, measured) size part2_3_length so that the last quad
    // straddles the budget, and the bits it reads belong to the next granule.
    // FFmpeg and minimp3 both drop it ("overread" in mpegaudiodec); keeping it put
    // up to four spurious +-1 lines at the top of the count1 region and disagreed
    // with FFmpeg by up to 861 LSB on 119 of 162 shine streams.
    //
    // Only when the loop stopped on the BIT budget: a quad that fills the spectrum
    // to line 576 is kept even if it overran, because FFmpeg's loop exits on the
    // line limit before it ever re-tests the position (`while s_index <= 572`).
    // Dropping that one too left 10 shine streams still disagreeing.
    if i > count1_start && i + 3 < GRANULE_LINES && r.bit_pos() > part2_3_end {
        i -= 4;
        out[i..i + 4].fill(0);
    }

    let nonzero = i.min(GRANULE_LINES);
    // The granule's main-data ends at part2_3_end regardless of overrun/stuffing.
    *bit_pos = part2_3_end;
    return (out, nonzero);
}

// The 32 pair-tables + 2 count1 quad-tables are the canonical ISO codebooks,
// generated into `codebooks.rs` and imported above.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::header::MpegVersion;

    /// Build a main-data buffer from a list of (value,
    /// bit-length) tokens.
    fn pack(tokens: &[(u32, u32)]) -> Vec<u8> {
        let mut w = crate::bitio::BitWriter::new();
        for &(v, n) in tokens {
            w.write(v, n);
        }
        return w.finish();
    }

    /// The two-level escape path against the whole-book scan it replaced,
    /// on
    /// every book:
    /// each codeword followed by random bits,
    /// random windows,
    /// and
    /// all-ones windows (prefixes that head no codeword).
    /// Same symbol,
    /// same bits
    /// consumed,
    /// including the `max_len` bits a no-match consumes.
    #[test]
    #[cfg_attr(
        miri,
        ignore = "exhaustive: too slow to interpret under Miri (> 55 min)"
    )]
    fn long_lut_matches_linear_scan() {
        // The ISO books are complete codes, so no window misses them. This one is
        // not: `0`, then two 14-bit codewords under the `1` prefix and a 15-bit one
        // under another, leaving most `1...` windows (all-ones included) unmatched,
        // in both a block that has codewords and prefixes that have none.
        static GAP_C: [u16; 4] = [
            0,
            0b10_0000_0000_0000,
            0b10_0000_0000_0001,
            0b110_0000_0000_0000,
        ];
        static GAP_L: [u8; 4] = [1, 14, 14, 15];
        static GAP: HuffBook = HuffBook::new(&GAP_C, &GAP_L);
        let books = PAIR_TABLES.iter().map(|t| return &t.book).chain([
            &super::super::codebooks::QUAD_A.book,
            &super::super::codebooks::QUAD_B.book,
            &GAP,
        ]);
        let mut s = 0x6A09_E667u32;
        let mut rng = move || {
            s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            return s;
        };
        let (mut long_hits, mut misses) = (0usize, 0usize);
        for book in books {
            if book.codes.is_empty() {
                continue;
            }
            let mut windows: Vec<u32> = (0..4000).map(|_| return rng()).collect();
            windows.push(u32::MAX);
            for (&code, &len) in book.codes.iter().zip(book.lens) {
                if len > 0 {
                    let len_bits = u32::from(len);
                    windows.push((u32::from(code) << (32 - len_bits)) | (rng() >> len_bits));
                }
            }
            for w in windows {
                let bytes = [w.to_be_bytes(), rng().to_be_bytes()].concat();
                let (mut a, mut b) = (BitReader::new(&bytes), BitReader::new(&bytes));
                // The whole decode (first level, then the escape path), as
                // production runs it; `decode_long` alone only sees escapes.
                let fast = book.decode_index(&mut a);
                let slow = book.decode_linear(&mut b);
                assert_eq!(fast, slow, "symbol for window {w:#010x}");
                assert_eq!(
                    a.bit_pos(),
                    b.bit_pos(),
                    "bits consumed for window {w:#010x}"
                );
                match fast {
                    Some(i) if book.lens[i] > book.lut_bits => long_hits += 1,
                    None => misses += 1,
                    _ => {}
                }
            }
        }
        // The fixture must reach both outcomes the escape path exists for.
        assert!(long_hits > 1000, "{long_hits} long codewords decoded");
        assert!(misses > 0, "no invalid prefix exercised");
    }

    #[test]
    fn all_codebooks_complete_and_prefix_free() {
        // Every canonical ISO codebook must be a complete (Kraft = 1) prefix code.
        for (n, t) in PAIR_TABLES.iter().enumerate() {
            if t.dim == 0 {
                continue; // tables 0, 4, 14 are unused/empty
            }
            let k = t.book.kraft_sum();
            assert!((k - 1.0).abs() < 1e-9, "pair table {n}: Kraft = {k}");
            assert!(t.book.is_prefix_free(), "pair table {n} not prefix-free");
        }
        for (name, q) in [("A", &QUAD_A), ("B", &QUAD_B)] {
            let k = q.book.kraft_sum();
            assert!((k - 1.0).abs() < 1e-9, "count1 table {name}: Kraft = {k}");
            assert!(
                q.book.is_prefix_free(),
                "count1 table {name} not prefix-free"
            );
        }
    }

    #[test]
    fn pair_decode_with_signs() {
        // Real table 1: codeword "000" → (1,1); each non-zero gets a sign bit.
        // sign x = 1 (negative), sign y = 0 (positive) → (-1, 1).
        let bits = pack(&[(0b000, 3), (1, 1), (0, 1)]);
        let mut r = BitReader::new(&bits);
        assert_eq!(PAIR_TABLES[1].read(&mut r), (-1, 1));

        // Codeword "1" → (0,0), no sign bits.
        let zero_bits = pack(&[(0b1, 1)]);
        let mut zero_reader = BitReader::new(&zero_bits);
        assert_eq!(PAIR_TABLES[1].read(&mut zero_reader), (0, 0));
    }

    /// [`fast_pair`] gives books 16 to 31 two tables between them.
    #[test]
    fn books_of_a_family_have_one_table() {
        for (t, table) in PAIR_TABLES.iter().enumerate() {
            let (own, shared) = (build_pair(table), fast_pair(t));
            assert_eq!(own.bits, shared.bits, "table {t}");
            assert_eq!(own.lut, shared.lut, "table {t}");
        }
    }

    #[test]
    fn pair_decode_with_linbits() {
        // A synthetic 2×2 table with linbits=4: (1,1) is "000"; x==max(1) so read
        // 4 linbits then sign; same for y.
        static TL: PairTable = PairTable {
            book: HuffBook::new(&[0b1, 0b001, 0b01, 0b000], &[1, 3, 2, 3]),
            dim: 2,
            linbits: 4,
        };
        // (1,1) code "000"; x: +5 via linbits 0b0100=4 → x=1+4=5, sign 0 → +5;
        // y: linbits 0b0001=1 → y=1+1=2, sign 1 → -2.
        let bits = pack(&[(0b000, 3), (0b0100, 4), (0, 1), (0b0001, 4), (1, 1)]);
        let mut r = BitReader::new(&bits);
        assert_eq!(TL.read(&mut r), (5, -2));
    }

    #[test]
    fn quad_decode_bits_and_signs() {
        // count1 table B codes index i as the 4 bits of 15-i. Index 10 = (1,0,1,0)
        // → codeword 0b0101; then v=1 sign1→-1, x=1 sign0→+1.
        let bits = pack(&[(0b0101, 4), (1, 1), (0, 1)]);
        let mut r = BitReader::new(&bits);
        assert_eq!(QUAD_B.read(&mut r), (-1, 0, 1, 0));
    }

    fn mono_44k() -> FrameHeader {
        return FrameHeader {
            version: crate::header::MpegVersion::V1,
            crc_protected: false,
            bitrate_kbps: 128,
            sample_rate: 44100,
            padding: false,
            channel_mode: crate::frame::ChannelMode::Mono,
            copyright: false,
            original: false,
            emphasis: 0,
        };
    }

    /// count1 table B codes quad index i as the 4 bits of 15-i,
    /// so the zero quad
    /// is `1111` and (1,0,0,0) is `0111` plus one sign bit.
    const ZERO_QUAD: (u32, u32) = (0b1111, 4);

    #[test]
    fn count1_quad_straddling_the_budget_is_dropped() {
        // Budget 6 bits: the zero quad ends at bit 4, then a (-1,0,0,0) quad starts
        // inside the budget and ENDS at bit 9 -- past it. FFmpeg and minimp3 drop it.
        let bits = pack(&[ZERO_QUAD, (0b0111, 4), (1, 1), ZERO_QUAD, ZERO_QUAD]);
        let gi = GranuleSideInfo {
            count1table_select: true,
            ..Default::default()
        };
        let mut pos = 0;
        let (out, nz) = decode(&bits, &mut pos, 6, &mono_44k(), &gi);
        assert_eq!(out[4], 0, "the straddling quad must not be decoded");
        assert_eq!(nz, 4);
        assert_eq!(pos, 6, "the cursor still ends at the granule's budget");
    }

    #[test]
    fn count1_quad_reaching_line_576_is_kept_even_if_it_overruns() {
        // 143 zero quads fill lines 0..572; the 144th starts at bit 572, inside a
        // 574-bit budget, and ends at 577. The loop stops on the LINE limit, which
        // FFmpeg tests before the bit position, so this quad is kept.
        let mut toks = vec![ZERO_QUAD; 143];
        toks.extend([(0b0111, 4), (0, 1)]);
        let bits = pack(&toks);
        let gi = GranuleSideInfo {
            count1table_select: true,
            ..Default::default()
        };
        let mut pos = 0;
        let (out, nz) = decode(&bits, &mut pos, 574, &mono_44k(), &gi);
        assert_eq!(out[572], 1, "a quad that completes the spectrum is kept");
        assert_eq!(nz, 576);
    }

    /// The LUT decode must be bit-identical to the reference linear scan:
    /// for
    /// every codeword in every book,
    /// both return the same symbol and consume the
    /// same number of bits — under several trailing-bit contexts (so escapes and
    /// the buffer boundary are exercised).
    /// This is the bit-exact gate for the LUT.
    #[test]
    #[cfg_attr(
        miri,
        ignore = "end-to-end / exhaustive: too slow to interpret under Miri (> 5 min)"
    )]
    fn lut_matches_linear_for_every_codeword() {
        fn check(book: &HuffBook) {
            for (i, &len) in book.lens.iter().enumerate() {
                if len == 0 {
                    continue;
                }
                let code = book.codes[i];
                for &filler in &[0u32, 0xFFFF_FFFF, 0xAAAA_AAAA, 0x5555_5555] {
                    let mut w = crate::bitio::BitWriter::new();
                    w.write(u32::from(code), u32::from(len));
                    w.write(filler, 24); // plenty of trailing bits to peek into
                    let bits = w.finish();

                    let mut rl = BitReader::new(&bits);
                    let sym_lin = book.decode_linear(&mut rl);
                    let mut ru = BitReader::new(&bits);
                    let sym_lut = book.decode_index(&mut ru);

                    assert_eq!(sym_lin, Some(i), "linear must decode its own codeword");
                    assert_eq!(sym_lut, sym_lin, "LUT vs linear symbol (book idx {i})");
                    assert_eq!(
                        ru.bit_pos(),
                        rl.bit_pos(),
                        "LUT vs linear bits consumed (book idx {i})"
                    );
                    assert_eq!(rl.bit_pos(), len as usize, "consumed == codeword length");
                }
            }
        }
        for t in &PAIR_TABLES {
            if t.dim != 0 {
                check(&t.book);
            }
        }
        check(&QUAD_A.book);
        check(&QUAD_B.book);
    }

    #[test]
    fn region_bounds_long_and_short() {
        use crate::frame::GranuleSideInfo;
        let sfb = tables::sfb_long_offsets(44100);
        // Long: region0_count=7, region1_count=2 → i1=8 (sfb[8]=36), i2=11 (sfb[11]=62).
        let mut gi = GranuleSideInfo {
            big_values: 100,
            region0_count: 7,
            region1_count: 2,
            ..Default::default()
        };
        assert_eq!(region_bounds(&gi, sfb, 200, 44100), (36, 62));
        // Pure short window-switched: region0 fixed at 36.
        gi.window_switching = true;
        gi.block_type = BlockType::Short;
        assert_eq!(region_bounds(&gi, sfb, 200, 44100), (36, 200));
        // Start/Stop: region0 = sfb_long[8] (36 at 44.1 kHz, but rate-specific for LSF).
        gi.block_type = BlockType::Start;
        assert_eq!(region_bounds(&gi, sfb, 200, 44100), (36, 200));
        assert_eq!(
            region_bounds(&gi, tables::sfb_long_offsets(22050), 200, 22050).0,
            tables::sfb_long_offsets(22050)[8] as usize
        );
    }

    /// D16 gate:
    /// the fused long-block decode+dequant equals `decode` followed
    /// by `requantize::apply`,
    /// as f32 bit patterns,
    /// with the same rzero count
    /// and cursor -- every long-window block type (mixed flag too),
    /// all gains,
    /// scalefactors,
    /// preflag and `scalefac_scale`,
    /// at every sample rate.
    /// Short and mixed blocks at every rate,
    /// over random bits:
    /// the values,
    /// the rzero
    /// count and the untouched top against decoding and requantizing in turn.
    #[test]
    #[cfg_attr(miri, ignore = "randomised sweep: too slow to interpret under Miri")]
    #[allow(clippy::cast_possible_truncation)] // `rnd(n)` is below `n`
    fn fused_short_blocks_match_two_pass() {
        let mut s = 0x9E37_79B9_7F4A_7C15u64;
        let mut rnd = move |n: u64| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            return s % n;
        };
        let rates = [
            (44100, MpegVersion::V1),
            (48000, MpegVersion::V1),
            (32000, MpegVersion::V1),
            (22050, MpegVersion::V2),
            (24000, MpegVersion::V2),
            (16000, MpegVersion::V2),
            (11025, MpegVersion::V2_5),
            (12000, MpegVersion::V2_5),
            (8000, MpegVersion::V2_5),
        ];
        let mut hdr = mono_44k();
        for trial in 0..20_000u32 {
            (hdr.sample_rate, hdr.version) = rates[rnd(9) as usize];
            let gi = GranuleSideInfo {
                big_values: rnd(320) as u16,
                global_gain: rnd(256) as u8,
                table_select: [rnd(32) as u8, rnd(32) as u8, rnd(32) as u8],
                region0_count: rnd(16) as u8,
                region1_count: rnd(8) as u8,
                count1table_select: rnd(2) == 1,
                window_switching: true,
                block_type: BlockType::Short,
                mixed_block: rnd(3) == 0,
                subblock_gain: [rnd(8) as u8, rnd(8) as u8, rnd(8) as u8],
                preflag: rnd(2) == 1,
                scalefac_scale: rnd(2) == 1,
                ..Default::default()
            };
            let mut sf = ScaleFactors::default();
            for v in &mut sf.long {
                *v = rnd(16) as u8;
            }
            for v in sf.short.iter_mut().flatten() {
                *v = rnd(16) as u8;
            }
            let main: Vec<u8> = (0..rnd(600)).map(|_| return rnd(256) as u8).collect();
            let start = rnd(64) as usize;
            let end = start + rnd(4096) as usize;
            let (mut p, mut q) = (start, start);
            let mut out = [0f32; GRANULE_LINES];
            let (nz, top) = decode_dequant_short(&main, &mut p, end, &hdr, &gi, &sf, &mut out);
            let (coeffs, want_nz) = decode(&main, &mut q, end, &hdr, &gi);
            let mut want = [0f32; GRANULE_LINES];
            let want_top =
                super::super::requantize::apply_coded(&hdr, &gi, &sf, &coeffs, want_nz, &mut want);
            assert_eq!((nz, p), (want_nz, q), "trial {trial}");
            assert!(top <= want_top && want[top..].iter().all(|x| return x.to_bits() == 0));
            assert_eq!(
                out.map(f32::to_bits),
                want.map(f32::to_bits),
                "trial {trial}"
            );
        }
    }

    #[test]
    #[cfg_attr(miri, ignore = "randomised sweep: too slow to interpret under Miri")]
    // Test-only: `rnd(n)` is below `n`, which fits every target type.
    #[allow(clippy::cast_possible_truncation)]
    fn fused_dequant_matches_two_pass() {
        let mut s = 0xD1B5_4A32_D192_ED03u64;
        let mut rnd = move |n: u64| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            return s % n;
        };
        let rates = [44100, 48000, 32000, 22050, 24000, 16000, 11025, 12000, 8000];
        let blocks = [BlockType::Long, BlockType::Start, BlockType::Stop];
        let mut hdr = mono_44k();
        let mut coded = 0usize;
        for trial in 0..20_000u32 {
            hdr.sample_rate = rates[rnd(rates.len() as u64) as usize];
            let bt = blocks[rnd(3) as usize];
            let gi = GranuleSideInfo {
                big_values: rnd(320) as u16,
                global_gain: rnd(256) as u8,
                table_select: [rnd(32) as u8, rnd(32) as u8, rnd(32) as u8],
                region0_count: rnd(16) as u8,
                region1_count: rnd(8) as u8,
                count1table_select: rnd(2) == 1,
                window_switching: bt != BlockType::Long,
                block_type: bt,
                mixed_block: bt != BlockType::Long && rnd(2) == 1,
                preflag: rnd(2) == 1,
                scalefac_scale: rnd(2) == 1,
                ..Default::default()
            };
            let mut sf = ScaleFactors::default();
            for v in &mut sf.long {
                *v = rnd(16) as u8;
            }
            let len = rnd(520) as usize;
            let main: Vec<u8> = (0..len)
                .map(|_| match trial % 4 {
                    0 => return (rnd(256) & rnd(256) & rnd(256)) as u8,
                    1 => return 0xFF,
                    _ => return rnd(256) as u8,
                })
                .collect();
            let start = rnd(80) as usize;
            let end = start + rnd(4200) as usize;
            let (mut pa, mut pb) = (start, start);
            let mut got = [1f32; GRANULE_LINES];
            let na = decode_dequant_long(&main, &mut pa, end, &hdr, &gi, &sf, &mut got);
            let (coeffs, nb) = decode(&main, &mut pb, end, &hdr, &gi);
            let mut want = [0f32; GRANULE_LINES];
            crate::decode::requantize::apply(&hdr, &gi, &sf, &coeffs, nb, &mut want);
            assert_eq!(na, nb, "rzero count, trial {trial}");
            assert_eq!(pa, pb, "cursor, trial {trial}");
            for i in 0..GRANULE_LINES {
                assert_eq!(
                    got[i].to_bits(),
                    want[i].to_bits(),
                    "line {i}, trial {trial}"
                );
            }
            coded += na;
        }
        assert!(coded > 500_000, "{coded} coded lines");
    }

    /// D9 gate:
    /// the table decode must equal the reference decode -- the same 576
    /// coefficients,
    /// the same rzero count and the same cursor -- for every table,
    /// region layout and block type,
    /// on random,
    /// all-zero,
    /// all-one and truncated
    /// main data (the last exercises the zero-past-the-end rule),
    /// with budgets that
    /// end anywhere,
    /// including inside a codeword.
    #[test]
    #[cfg_attr(miri, ignore = "randomised sweep: too slow to interpret under Miri")]
    // Test-only: `rnd(n)` is below `n`, which fits every target type.
    #[allow(clippy::cast_possible_truncation)]
    fn fast_decode_matches_reference() {
        let mut s = 0x9E37_79B9_7F4A_7C15u64;
        let mut rnd = move |n: u64| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            return s % n;
        };
        let rates = [44100, 48000, 32000, 22050, 24000, 16000, 11025, 12000, 8000];
        let blocks = [
            BlockType::Long,
            BlockType::Start,
            BlockType::Short,
            BlockType::Stop,
        ];
        let mut hdr = mono_44k();
        let (mut coded, mut long_codes) = (0usize, 0usize);
        for trial in 0..40_000u32 {
            hdr.sample_rate = rates[rnd(rates.len() as u64) as usize];
            let ws = rnd(3) == 0;
            let gi = GranuleSideInfo {
                big_values: rnd(320) as u16,
                table_select: [rnd(32) as u8, rnd(32) as u8, rnd(32) as u8],
                region0_count: rnd(16) as u8,
                region1_count: rnd(8) as u8,
                count1table_select: rnd(2) == 1,
                window_switching: ws,
                block_type: if ws {
                    blocks[rnd(4) as usize]
                } else {
                    BlockType::Long
                },
                mixed_block: ws && rnd(2) == 1,
                ..Default::default()
            };
            let len = rnd(520) as usize;
            let mode = trial % 5;
            let main: Vec<u8> = (0..len)
                .map(|_| match mode {
                    0 => return 0,
                    1 => return 0xFF,
                    // Sparse ones: long runs of short codewords and small values.
                    2 => return (rnd(256) & rnd(256) & rnd(256)) as u8,
                    _ => return rnd(256) as u8,
                })
                .collect();
            let start = rnd(80) as usize;
            let end = start + rnd(4200) as usize;
            let (mut pa, mut pb) = (start, start);
            let (a, na) = decode(&main, &mut pa, end, &hdr, &gi);
            let (b, nb) = decode_reference(&main, &mut pb, end, &hdr, &gi);
            assert_eq!(na, nb, "rzero count, trial {trial}");
            assert_eq!(pa, pb, "cursor, trial {trial}");
            assert!(a == b, "coefficients, trial {trial}");
            coded += na;
            long_codes += a.iter().filter(|&&c| return c.unsigned_abs() > 15).count();
        }
        // The sweep must actually reach the coded paths, linbits escapes included.
        assert!(coded > 1_000_000, "{coded} coded lines");
        assert!(long_codes > 10_000, "{long_codes} escaped values");
    }
}
