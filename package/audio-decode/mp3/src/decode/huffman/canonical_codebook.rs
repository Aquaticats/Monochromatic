use std::sync::OnceLock;

use crate::bitio::BitReader;

/// Root LUT width cap.
/// Codewords up to this length resolve in one table lookup;
/// the (rare,
/// large-coefficient) longer codes fall back to a linear scan.
/// Bounds
/// each book's table at `2^12 = 4096` entries.
const LUT_BITS_CAP: u8 = 12;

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
    pub(super) codes: &'static [u16],
    pub(super) lens: &'static [u8],
    pub(super) max_len: u8,
    /// Peek width for the LUT = `min(max_len, LUT_BITS_CAP)`.
    pub(super) lut_bits: u8,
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
    pub(super) fn decode_linear(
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
