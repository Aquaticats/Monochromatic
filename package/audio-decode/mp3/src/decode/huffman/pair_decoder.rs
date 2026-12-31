//! What:
//!     The hot loop that decodes one region of big-value pairs from the bit cache.
//!     It repeats until the region's line end or the granule's bit budget is reached:
//!     peek `fast.bits` bits,
//!     index the flat pair table,
//!     and either consume a plain signed pair or take one of two escape paths.
//!     An `E_CODE` entry reads linbits and sign bits from the stream;
//!     a zero-length entry hands the prefix to the slow `PairTable::read`.
//!     For example table 1 code `000` plus sign bits `10` is decoded as `(-1, +1)` by one table load.
//! Why:
//!     Big-value pairs are the largest part of a Huffman frame;
//!     keeping the whole pair and its signs in one lookup avoids several dependant peeks per pair.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function decodePairs(r: BitCache, fast: FastPair, table: PairTable, out: LineSink, i: number, end: number, budget: number): void;
//! ```

/// What:
///     `BitReader` is the slow bit cursor used only by the long-code fallback in this file.
/// Why:
///     A rare codeword longer than the fast table is decoded by the canonical codebook's reference reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { BitReader } from '../bitio.ts';
/// ```
use crate::bitio::BitReader;

/// What:
///     `BitCache` is the 64-bit left-aligned window over the frame's main-data bytes.
/// Why:
///     The pair loop peeks and consumes several fields per codeword without re-reading the slice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { BitCache } from './bit_cache.ts';
/// ```
use super::bit_cache::BitCache;

/// What:
///     `E_CODE` marks an entry whose linbits or signs were not folded into the table;
///     `FastPair` carries the table and width;
///     `PAIR_BITS_CAP` is the minimum cache fill needed before a table lookup;
///     `PAIR_ESCAPE_BITS` is the most bits an escaped pair can take after its codeword.
/// Why:
///     The loop needs all four constants and types to decode plain and escaped entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { E_CODE, FastPair, PAIR_BITS_CAP, PAIR_ESCAPE_BITS } from './fast_pair_table.ts';
/// ```
use super::fast_pair_table::{
    E_CODE,
    FastPair,
    PAIR_BITS_CAP,
    PAIR_ESCAPE_BITS,
};

/// What:
///     `LineSink` is the destination trait whose `put` and `put_pair` methods receive decoded pairs.
/// Why:
///     The same loop writes either integer coefficients or dequantized floats through a generic sink.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { LineSink } from './line_sinks.ts';
/// ```
use super::line_sinks::LineSink;

/// What:
///     `PairTable` is the canonical table whose `linbits` and grid maximum the escape path needs.
/// Why:
///     A shared fast table stores only magnitudes for escapes;
///     the selected canonical table supplies the escape width and maximum coordinate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { PairTable } from './pair_table.ts';
/// ```
use super::pair_table::PairTable;

/// What:
///     `decode_pairs` decodes pairs from `r` into `out` at lines `*i` up to `end`,
///     stopping early when the granule bit position reaches `part2_3_end`.
///     `i: &mut usize` shares the current line index with the caller so the next region starts where this one stopped.
///     The generic parameter `S: LineSink` lets one loop write integers or floats without dynamic dispatch;
///     its sibling `&mut dyn LineSink` would add a virtual call per pair.
/// Why:
///     Three region tables run through this same loop;
///     sharing it keeps the bit-budget rule and table lookup identical for every region.
///     The linbits field is at most 13 bits so its narrowing to `i32` is exact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodePairs<S>(r: BitCache, fast: FastPair, table: PairTable, out: S, i: { value: number }, end: number, budget: number): void {
///   if (fast.bits === 0) { if (i.value < end && r.pos < budget) { out.zero(i.value, end); i.value = end; } return; }
///   const mask = fast.lut.length - 1;
///   const linbits = table.linbits;
///   const maxc = table.dim - 1;
///   while (i.value < end && r.pos < budget) {
///     if (r.avail < PAIR_BITS_CAP) r.refill();
///     const e = fast.lut[r.peek(fast.bits) & mask];
///     const len = e & 31;
///     if ((e & E_CODE) === 0 && len !== 0) { r.consume(len); out.putPair(i.value, e); i.value += 2; continue; }
///     let x: number; let y: number;
///     if (len !== 0) {
///       r.consume(len);
///       if (r.avail < PAIR_ESCAPE_BITS) r.refill();
///       x = (e >> 5) & 31; y = (e >> 10) & 31;
///       if (linbits > 0 && x === maxc) x += r.take(linbits);
///       if (x !== 0 && r.take(1) === 1) x = -x;
///       if (linbits > 0 && y === maxc) y += r.take(linbits);
///       if (y !== 0 && r.take(1) === 1) y = -y;
///     } else {
///       const br = new BitReader(r.data); br.seekBits(r.pos);
///       [x, y] = table.read(br); r.seek(br.bitPos());
///     }
///     out.put(i.value, x); out.put(i.value + 1, y); i.value += 2;
///   }
/// }
/// ```
// A linbits field is at most 13 bits and linbits is widened for the take call.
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
    // What:
    //     `if fast.bits == 0` detects the empty pair table;
    //     when there are still lines and budget the code writes zeros over `*i..end` and advances `*i` to `end`.
    //     `out.zero(*i, end)` asks the sink to write zeros;
    //     `*i` dereferences the shared line index to read or change it.
    // Why:
    //     ISO table 0 codes `(0, 0)` in zero bits;
    //     the reference loop walks the whole region without moving the cursor,
    //     and the fused sinks need every line below the returned watermark written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (fast.bits === 0) {
    //   if (i.value < end && r.pos < budget) { out.zero(i.value, end); i.value = end; }
    //   return;
    // }
    // ```
    if fast.bits == 0 {
        if *i < end && r.pos < part2_3_end {
            out.zero(*i, end);
            *i = end;
        }
        return;
    }
    // What:
    //     `lut` borrows the flat table entries;
    //     `mask` is its length minus one and masks a peek to a valid index;
    //     `linbits` is the current table's escape width and `maxc` its largest coordinate.
    //     `&*fast.lut` dereferences the boxed slice and borrows it read-only.
    // Why:
    //     The loop needs the table and the coordinate rule before entering its hot path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lut = fast.lut;
    // const mask = lut.length - 1;
    // const linbits = table.linbits;
    // const maxc = table.dim - 1;
    // ```
    let lut = &*fast.lut;
    let mask = lut.len() - 1;
    let linbits = u32::from(table.linbits);
    let maxc = i32::from(table.dim) - 1;
    // What:
    //     `while *i < end && r.pos < part2_3_end` repeats while the region has lines and the granule has bit budget.
    // Why:
    //     Both limits stop the loop independently;
    //     the reference checks the same two conditions per pair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (i.value < end && r.pos < budget) { ... }
    // ```
    while *i < end && r.pos < part2_3_end {
        // What:
        //     `if r.avail < PAIR_BITS_CAP` refills the cache before a lookup that needs a full table width.
        // Why:
        //     `peek(fast.bits)` needs `fast.bits` bits available;
        //     refilling only under that threshold keeps the cache mostly untouched.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (r.avail < PAIR_BITS_CAP) r.refill();
        // ```
        if r.avail < PAIR_BITS_CAP {
            r.refill();
        }
        // What:
        //     `lut[r.peek(fast.bits) as usize & mask]` peeks the table width bits and indexes the flat table;
        //     `let len = u32::from(e & 31)` extracts the low five bits as the bit count to consume.
        // Why:
        //     One peek and one array load give either a complete signed pair or an escape marker.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const e = lut[r.peek(fast.bits) & mask];
        // const len = e & 31;
        // ```
        let e = lut[r.peek(fast.bits) as usize & mask];
        let len = u32::from(e & 31);
        // What:
        //     `if e & E_CODE == 0 && len != 0` tests for a plain entry;
        //     `r.consume(len)` advances the bit cursor,
        //     `out.put_pair(*i, e)` hands the packed pair to the sink,
        //     `*i += 2` moves to the next two lines and `continue` restarts the loop.
        // Why:
        //     A plain entry carries both values and their signs already;
        //     it is the path most pairs take.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if ((e & E_CODE) === 0 && len !== 0) { r.consume(len); out.putPair(i.value, e); i.value += 2; continue; }
        // ```
        if e & E_CODE == 0 && len != 0 {
            r.consume(len);
            out.put_pair(*i, e);
            *i += 2;
            continue;
        }
        // What:
        //     `let (x, y) = if len != 0 { ... } else { ... };` computes the signed pair from either escape path:
        //     a nonzero length means an `E_CODE` entry with magnitudes in bits 5 through 14,
        //     and a zero length means the codeword was longer than the table.
        // Why:
        //     Both paths end with the same pair values so the sink and line update happen once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let x: number; let y: number;
        // if (len !== 0) { /* decode escape from table entry */ } else { /* reference decoder */ }
        // ```
        let (x, y) = if len != 0 {
            // What:
            //     `r.consume(len)` skips the codeword bits;
            //     `if r.avail < PAIR_ESCAPE_BITS { r.refill(); }` ensures the worst case linbits and signs are available.
            //     `x` and `y` read the stored unsigned magnitudes from bits 5 and 10 of the entry.
            // Why:
            //     The table only stored magnitudes because the values need stream bits after the codeword.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // r.consume(len);
            // if (r.avail < PAIR_ESCAPE_BITS) r.refill();
            // let x = (e >> 5) & 31; let y = (e >> 10) & 31;
            // ```
            r.consume(len);
            if r.avail < PAIR_ESCAPE_BITS {
                r.refill();
            }
            let mut x = i32::from((e >> 5) & 31);
            let mut y = i32::from((e >> 10) & 31);
            // What:
            //     `if linbits > 0 && x == maxc` adds `r.take(linbits)` to an escaped `x`;
            //     `x != 0 && r.take(1) == 1` reads and applies its sign bit.
            // Why:
            //     This mirrors `PairTable::read` for the coordinate whose escape did not fit in the table.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (linbits > 0 && x === maxc) x += r.take(linbits);
            // if (x !== 0 && r.take(1) === 1) x = -x;
            // ```
            if linbits > 0 && x == maxc {
                x += r.take(linbits) as i32;
            }
            if x != 0 && r.take(1) == 1 {
                x = -x;
            }
            // What:
            //     The next lines repeat the escape and sign rule for `y`.
            // Why:
            //     ISO sends `x`'s fields before `y`'s.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (linbits > 0 && y === maxc) y += r.take(linbits);
            // if (y !== 0 && r.take(1) === 1) y = -y;
            // ```
            if linbits > 0 && y == maxc {
                y += r.take(linbits) as i32;
            }
            if y != 0 && r.take(1) == 1 {
                y = -y;
            }
            // What:
            //     `(x, y)` is the tuple value of this `if` branch.
            // Why:
            //     The outer `let` binds both coordinates from whichever branch ran.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // [x, y];
            // ```
            (x, y)
        } else {
            // What:
            //     The `else` branch builds a slow `BitReader` at the same bit position,
            //     calls `table.read(&mut br)` to decode the long codeword and its fields,
            //     then seeks the cache to the reader's new position and returns `xy`.
            //     `BitReader::new(r.data)` borrows the same main-data slice;
            //     `br.seek_bits(r.pos)` starts at the current absolute bit;
            //     `r.seek(br.bit_pos())` copies the advanced position back into the cache.
            // Why:
            //     A codeword longer than the fast table is rare and the canonical codebook already knows it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const br = new BitReader(r.data);
            // br.seekBits(r.pos);
            // const xy = table.read(br);
            // r.seek(br.bitPos());
            // xy;
            // ```
            let mut br = BitReader::new(r.data);
            br.seek_bits(r.pos);
            let xy = table.read(&mut br);
            r.seek(br.bit_pos());
            xy
        };
        // What:
        //     `out.put(*i, x)` and `out.put(*i + 1, y)` write the pair to the two consecutive lines;
        //     `*i += 2` advances the shared line index.
        // Why:
        //     Every decoded pair occupies two spectrum lines regardless of which path read it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // out.put(i.value, x); out.put(i.value + 1, y); i.value += 2;
        // ```
        out.put(*i, x);
        out.put(*i + 1, y);
        *i += 2;
    }
}
