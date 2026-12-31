//! What:
//!     The 32 ISO/IEC 11172-3 pair codebooks assembled from the raw code arrays.
//!     Each pair table has a square grid side `dim` from 2 through 16,
//!     and a `linbits` escape width from 0 through 13.
//!     Pair tables 16 through 23 share the codebook of table 13 and differ only in linbits;
//!     tables 24 through 31 share the codebook of table 14 and differ only in linbits.
//!     For example table 13 maps a 16 by 16 grid with no escape,
//!     while table 16 uses that same grid with a 1-bit linbits escape.
//!     Table indices 0 and 4 and 14 are empty placeholders.
//! Why:
//!     Big-value decoding selects one of these 32 tables per region by its 5-bit side-information index.
//!     Keeping the per-table metadata here beside the code arrays makes the selected grid and escape width one lookup.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const PAIR_TABLES: PairTable[];
//! ```

/// What:
///     `HuffBook` is the prefix-free codebook type inside every pair table;
///     `PairTable` adds the grid dimension and linbits escape width.
/// Why:
///     Each table static packs one `HuffBook` and those two numbers into a `PairTable`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { HuffBook, PairTable } from '../huffman.ts';
/// ```
use super::super::huffman::{
    HuffBook,
    PairTable,
};
/// What:
///     `pair_codebook_data` exports the 28 raw `HC_` codeword arrays and `HL_` length arrays.
///     The glob import brings every array into this file.
/// Why:
///     Each `PairTable` below borrows its two arrays by name for its `HuffBook`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as data from './pair_codebook_data.ts';
/// ```
use super::pair_codebook_data::*;

/// What:
///     `PT_EMPTY` is the empty placeholder used at table indices 0 and 4 and 14.
///     It codes the zero pair in zero bits.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_EMPTY: PairTable = PairTable {
    book: HuffBook::new(&[], &[]),
    dim: 0,
    linbits: 0,
};
/// What:
///     `PT_1` is pair table 1 which is a 2 by 2 grid (`dim = 2`) with no linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_1: PairTable = PairTable {
    book: HuffBook::new(&HC_0, &HL_0),
    dim: 2,
    linbits: 0,
};
/// What:
///     `PT_2` is pair table 2 which is a 3 by 3 grid (`dim = 3`) with no linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_2: PairTable = PairTable {
    book: HuffBook::new(&HC_1, &HL_1),
    dim: 3,
    linbits: 0,
};
/// What:
///     `PT_3` is pair table 3 which is a 3 by 3 grid (`dim = 3`) with no linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_3: PairTable = PairTable {
    book: HuffBook::new(&HC_2, &HL_2),
    dim: 3,
    linbits: 0,
};
/// What:
///     `PT_5` is pair table 5 which is a 4 by 4 grid (`dim = 4`) with no linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_5: PairTable = PairTable {
    book: HuffBook::new(&HC_3, &HL_3),
    dim: 4,
    linbits: 0,
};
/// What:
///     `PT_6` is pair table 6 which is a 4 by 4 grid (`dim = 4`) with no linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_6: PairTable = PairTable {
    book: HuffBook::new(&HC_4, &HL_4),
    dim: 4,
    linbits: 0,
};
/// What:
///     `PT_7` is pair table 7 which is a 6 by 6 grid (`dim = 6`) with no linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_7: PairTable = PairTable {
    book: HuffBook::new(&HC_5, &HL_5),
    dim: 6,
    linbits: 0,
};
/// What:
///     `PT_8` is pair table 8 which is a 6 by 6 grid (`dim = 6`) with no linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_8: PairTable = PairTable {
    book: HuffBook::new(&HC_6, &HL_6),
    dim: 6,
    linbits: 0,
};
/// What:
///     `PT_9` is pair table 9 which is a 6 by 6 grid (`dim = 6`) with no linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_9: PairTable = PairTable {
    book: HuffBook::new(&HC_7, &HL_7),
    dim: 6,
    linbits: 0,
};
/// What:
///     `PT_10` is pair table 10 which is an 8 by 8 grid (`dim = 8`) with no linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_10: PairTable = PairTable {
    book: HuffBook::new(&HC_8, &HL_8),
    dim: 8,
    linbits: 0,
};
/// What:
///     `PT_11` is pair table 11 which is an 8 by 8 grid (`dim = 8`) with no linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_11: PairTable = PairTable {
    book: HuffBook::new(&HC_9, &HL_9),
    dim: 8,
    linbits: 0,
};
/// What:
///     `PT_12` is pair table 12 which is an 8 by 8 grid (`dim = 8`) with no linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_12: PairTable = PairTable {
    book: HuffBook::new(&HC_10, &HL_10),
    dim: 8,
    linbits: 0,
};
/// What:
///     `PT_13` is pair table 13 which is a 16 by 16 grid (`dim = 16`) with no linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_13: PairTable = PairTable {
    book: HuffBook::new(&HC_11, &HL_11),
    dim: 16,
    linbits: 0,
};
/// What:
///     `PT_15` is pair table 15 which is a 16 by 16 grid (`dim = 16`) with no linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_15: PairTable = PairTable {
    book: HuffBook::new(&HC_12, &HL_12),
    dim: 16,
    linbits: 0,
};
/// What:
///     `PT_16` is pair table 16 which is a 16 by 16 grid with a 1-bit linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_16: PairTable = PairTable {
    book: HuffBook::new(&HC_13, &HL_13),
    dim: 16,
    linbits: 1,
};
/// What:
///     `PT_17` is pair table 17 which is a 16 by 16 grid with a 2-bit linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_17: PairTable = PairTable {
    book: HuffBook::new(&HC_13, &HL_13),
    dim: 16,
    linbits: 2,
};
/// What:
///     `PT_18` is pair table 18 which is a 16 by 16 grid with a 3-bit linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_18: PairTable = PairTable {
    book: HuffBook::new(&HC_13, &HL_13),
    dim: 16,
    linbits: 3,
};
/// What:
///     `PT_19` is pair table 19 which is a 16 by 16 grid with a 4-bit linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_19: PairTable = PairTable {
    book: HuffBook::new(&HC_13, &HL_13),
    dim: 16,
    linbits: 4,
};
/// What:
///     `PT_20` is pair table 20 which is a 16 by 16 grid with a 6-bit linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_20: PairTable = PairTable {
    book: HuffBook::new(&HC_13, &HL_13),
    dim: 16,
    linbits: 6,
};
/// What:
///     `PT_21` is pair table 21 which is a 16 by 16 grid with an 8-bit linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_21: PairTable = PairTable {
    book: HuffBook::new(&HC_13, &HL_13),
    dim: 16,
    linbits: 8,
};
/// What:
///     `PT_22` is pair table 22 which is a 16 by 16 grid with a 10-bit linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_22: PairTable = PairTable {
    book: HuffBook::new(&HC_13, &HL_13),
    dim: 16,
    linbits: 10,
};
/// What:
///     `PT_23` is pair table 23 which is a 16 by 16 grid with a 13-bit linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_23: PairTable = PairTable {
    book: HuffBook::new(&HC_13, &HL_13),
    dim: 16,
    linbits: 13,
};
/// What:
///     `PT_24` is pair table 24 which is a 16 by 16 grid with a 4-bit linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_24: PairTable = PairTable {
    book: HuffBook::new(&HC_14, &HL_14),
    dim: 16,
    linbits: 4,
};
/// What:
///     `PT_25` is pair table 25 which is a 16 by 16 grid with a 5-bit linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_25: PairTable = PairTable {
    book: HuffBook::new(&HC_14, &HL_14),
    dim: 16,
    linbits: 5,
};
/// What:
///     `PT_26` is pair table 26 which is a 16 by 16 grid with a 6-bit linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_26: PairTable = PairTable {
    book: HuffBook::new(&HC_14, &HL_14),
    dim: 16,
    linbits: 6,
};
/// What:
///     `PT_27` is pair table 27 which is a 16 by 16 grid with a 7-bit linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_27: PairTable = PairTable {
    book: HuffBook::new(&HC_14, &HL_14),
    dim: 16,
    linbits: 7,
};
/// What:
///     `PT_28` is pair table 28 which is a 16 by 16 grid with an 8-bit linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_28: PairTable = PairTable {
    book: HuffBook::new(&HC_14, &HL_14),
    dim: 16,
    linbits: 8,
};
/// What:
///     `PT_29` is pair table 29 which is a 16 by 16 grid with a 9-bit linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_29: PairTable = PairTable {
    book: HuffBook::new(&HC_14, &HL_14),
    dim: 16,
    linbits: 9,
};
/// What:
///     `PT_30` is pair table 30 which is a 16 by 16 grid with an 11-bit linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_30: PairTable = PairTable {
    book: HuffBook::new(&HC_14, &HL_14),
    dim: 16,
    linbits: 11,
};
/// What:
///     `PT_31` is pair table 31 which is a 16 by 16 grid with a 13-bit linbits escape.
/// Why:
///     The decoder selects this table by its index in the side information.
static PT_31: PairTable = PairTable {
    book: HuffBook::new(&HC_14, &HL_14),
    dim: 16,
    linbits: 13,
};

/// What:
///     `PAIR_TABLES` is the 32-entry array of borrowed pair tables indexed by the stream's 5-bit table selection.
/// Why:
///     Indices 0 and 4 and 14 point at the empty table;
///     the other indices point at their canonical book.
// The array mirrors the ISO/IEC 11172-3 Table B.7 pair-table index order.
pub static PAIR_TABLES: [&PairTable; 32] = [
    &PT_EMPTY, &PT_1, &PT_2, &PT_3, &PT_EMPTY, &PT_5, &PT_6, &PT_7, &PT_8, &PT_9, &PT_10, &PT_11,
    &PT_12, &PT_13, &PT_EMPTY, &PT_15, &PT_16, &PT_17, &PT_18, &PT_19, &PT_20, &PT_21, &PT_22,
    &PT_23, &PT_24, &PT_25, &PT_26, &PT_27, &PT_28, &PT_29, &PT_30, &PT_31,
];
