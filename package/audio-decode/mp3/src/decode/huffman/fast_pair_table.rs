use std::sync::OnceLock;

use super::super::codebooks::PAIR_TABLES;
use super::lut_filling::{
    apply_signs,
    fill,
};
use super::pair_table::PairTable;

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
pub(super) const E_CODE: u16 = 1 << 15;
/// Pair table width cap.
/// `max_len + 2` for the small books (every pair,
/// signs
/// included,
/// resolves in one lookup);
/// 11 bits (4 KB) for the big ones.
pub(super) const PAIR_BITS_CAP: u32 = 11;

/// The most bits an [`E_CODE`] pair reads after its codeword:
/// two 13-bit
/// linbits fields and two sign bits.
/// The cache is refilled before a lookup only
/// when it holds less than one table width,
/// and again here when needed,
/// rather
/// than keeping a whole worst-case pair available before every lookup.
pub(super) const PAIR_ESCAPE_BITS: u32 = 2 * 13 + 2;

/// One pair book's flat decode table (empty for the zero-dimension books).
pub(super) struct FastPair {
    pub(super) lut: Box<[u16]>,
    pub(super) bits: u32,
}

/// The decode table of pair table `t`,
/// built when a stream first uses the book.
/// 17 to 23 are 16,
/// and 25 to 31 are 24,
/// with other `linbits`,
/// which an entry does
/// not hold.
pub(super) fn fast_pair(t: usize) -> &'static FastPair {
    static T: [OnceLock<FastPair>; 32] = [const { OnceLock::new() }; 32];
    let table = if t < 16 { t } else { t & 0x18 };
    return T[table].get_or_init(|| return build_pair(PAIR_TABLES[table]));
}

// Codebook indices are < 256 and values <= 15 in magnitude, so every narrowing
// below is exact (signed values are stored as 5-bit two's complement).
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]
pub(super) fn build_pair(t: &PairTable) -> FastPair {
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
