use crate::bitio::BitReader;
use super::bit_cache::BitCache;
use super::fast_pair_table::{
    E_CODE,
    FastPair,
    PAIR_BITS_CAP,
    PAIR_ESCAPE_BITS,
};
use super::line_sinks::LineSink;
use super::pair_table::PairTable;

/// Decode pairs into `out[*i..end]` while the bit budget lasts.
// A linbits field is at most 13 bits, so `take(linbits) as i32` is exact.
#[allow(clippy::cast_possible_wrap)]
#[inline]
pub(super) fn decode_pairs<S: LineSink>(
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
