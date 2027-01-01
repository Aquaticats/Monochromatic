//! What:
//!     The two ISO/IEC 11172-3 count1 quad codebooks.
//!     Each maps a 4-bit quad index to a codeword and its length;
//!     the index's four bits are the magnitudes of `(v, w, x, y)`.
//!     Table A is the standard's variable-length count1 table:
//!     for example index 0 has codeword `1` in 1 bit and index 11 has `000000` in 6 bits.
//!     Table B is the simpler fixed 4-bit table where index `i` has the bitwise complement of `i` as its codeword:
//!     for example index 10 has `0101` in 4 bits.
//! Why:
//!     The count1 table-selection bit picks one of these two books;
//!     the fast quad builder expands them into flat lookup tables and the tests check both are complete and prefix-free.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const QUAD_A: QuadTable;
//! export const QUAD_B: QuadTable;
//! ```

/// What:
///     `HuffBook` is the shared prefix-free codebook type built from the two arrays below;
///     `QuadTable` wraps that book as a count1 quad table.
/// Why:
///     Both quad tables store a `HuffBook` and the decoder refers to them by `QuadTable`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { HuffBook, QuadTable } from '../huffman.ts';
/// ```
use super::super::huffman::{
    HuffBook,
    QuadTable,
};

/// What:
///     `QUAD_A_C` holds the 16 codewords of count1 table A right-aligned;
///     `[u16; 16]` is a fixed array of 16 sixteen-bit numbers.
/// Why:
///     It is the codeword half of the standard table that `QUAD_A` reads.
// The values are ISO/IEC 11172-3 Table B.7 count1 table A codewords.
static QUAD_A_C: [u16; 16] = [1, 5, 4, 5, 6, 5, 4, 4, 7, 3, 6, 0, 7, 2, 3, 1];
/// What:
///     `QUAD_A_L` holds the bit length of each count1 table A codeword;
///     `[u8; 16]` is a fixed array of 16 bytes because lengths fit in one byte.
/// Why:
///     The codebook needs each code's length beside its bits.
// The values are ISO/IEC 11172-3 Table B.7 count1 table A lengths.
static QUAD_A_L: [u8; 16] = [1, 4, 4, 5, 4, 6, 5, 6, 4, 5, 5, 6, 5, 6, 6, 6];
/// What:
///     `QUAD_A` is the count1 quad table built from `QUAD_A_C` and `QUAD_A_L`.
///     It is selected when the count1 table bit is zero.
/// Why:
///     The decoder and tests name the selected count1 book through this static value.
// The table is ISO/IEC 11172-3 Table B.7 count1 table A.
pub static QUAD_A: QuadTable = QuadTable {
    book: HuffBook::new(&QUAD_A_C, &QUAD_A_L),
};
/// What:
///     `QUAD_B_C` holds the 16 codewords of count1 table B;
///     index `i` has codeword `15 - i`.
/// Why:
///     It is the codeword half of the fixed-length count1 table that `QUAD_B` reads.
// The values are ISO/IEC 11172-3 Table B.7 count1 table B codewords.
static QUAD_B_C: [u16; 16] = [15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0];
/// What:
///     `QUAD_B_L` holds the bit length of every count1 table B codeword;
///     all 16 entries are four bits.
/// Why:
///     The codebook needs the length array beside the codeword array.
// The values are ISO/IEC 11172-3 Table B.7 count1 table B lengths.
static QUAD_B_L: [u8; 16] = [4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4];
/// What:
///     `QUAD_B` is the count1 quad table built from `QUAD_B_C` and `QUAD_B_L`.
///     It is selected when the count1 table bit is one.
/// Why:
///     The decoder and tests name the selected count1 book through this static value.
// The table is ISO/IEC 11172-3 Table B.7 count1 table B.
pub static QUAD_B: QuadTable = QuadTable {
    book: HuffBook::new(&QUAD_B_C, &QUAD_B_L),
};
