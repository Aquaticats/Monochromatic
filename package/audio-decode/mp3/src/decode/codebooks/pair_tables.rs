use super::super::huffman::{
    HuffBook,
    PairTable,
};
use super::pair_codebook_data::*;

static PT_EMPTY: PairTable = PairTable {
    book: HuffBook::new(&[], &[]),
    dim: 0,
    linbits: 0,
};
static PT_1: PairTable = PairTable {
    book: HuffBook::new(&HC_0, &HL_0),
    dim: 2,
    linbits: 0,
};
static PT_2: PairTable = PairTable {
    book: HuffBook::new(&HC_1, &HL_1),
    dim: 3,
    linbits: 0,
};
static PT_3: PairTable = PairTable {
    book: HuffBook::new(&HC_2, &HL_2),
    dim: 3,
    linbits: 0,
};
static PT_5: PairTable = PairTable {
    book: HuffBook::new(&HC_3, &HL_3),
    dim: 4,
    linbits: 0,
};
static PT_6: PairTable = PairTable {
    book: HuffBook::new(&HC_4, &HL_4),
    dim: 4,
    linbits: 0,
};
static PT_7: PairTable = PairTable {
    book: HuffBook::new(&HC_5, &HL_5),
    dim: 6,
    linbits: 0,
};
static PT_8: PairTable = PairTable {
    book: HuffBook::new(&HC_6, &HL_6),
    dim: 6,
    linbits: 0,
};
static PT_9: PairTable = PairTable {
    book: HuffBook::new(&HC_7, &HL_7),
    dim: 6,
    linbits: 0,
};
static PT_10: PairTable = PairTable {
    book: HuffBook::new(&HC_8, &HL_8),
    dim: 8,
    linbits: 0,
};
static PT_11: PairTable = PairTable {
    book: HuffBook::new(&HC_9, &HL_9),
    dim: 8,
    linbits: 0,
};
static PT_12: PairTable = PairTable {
    book: HuffBook::new(&HC_10, &HL_10),
    dim: 8,
    linbits: 0,
};
static PT_13: PairTable = PairTable {
    book: HuffBook::new(&HC_11, &HL_11),
    dim: 16,
    linbits: 0,
};
static PT_15: PairTable = PairTable {
    book: HuffBook::new(&HC_12, &HL_12),
    dim: 16,
    linbits: 0,
};
static PT_16: PairTable = PairTable {
    book: HuffBook::new(&HC_13, &HL_13),
    dim: 16,
    linbits: 1,
};
static PT_17: PairTable = PairTable {
    book: HuffBook::new(&HC_13, &HL_13),
    dim: 16,
    linbits: 2,
};
static PT_18: PairTable = PairTable {
    book: HuffBook::new(&HC_13, &HL_13),
    dim: 16,
    linbits: 3,
};
static PT_19: PairTable = PairTable {
    book: HuffBook::new(&HC_13, &HL_13),
    dim: 16,
    linbits: 4,
};
static PT_20: PairTable = PairTable {
    book: HuffBook::new(&HC_13, &HL_13),
    dim: 16,
    linbits: 6,
};
static PT_21: PairTable = PairTable {
    book: HuffBook::new(&HC_13, &HL_13),
    dim: 16,
    linbits: 8,
};
static PT_22: PairTable = PairTable {
    book: HuffBook::new(&HC_13, &HL_13),
    dim: 16,
    linbits: 10,
};
static PT_23: PairTable = PairTable {
    book: HuffBook::new(&HC_13, &HL_13),
    dim: 16,
    linbits: 13,
};
static PT_24: PairTable = PairTable {
    book: HuffBook::new(&HC_14, &HL_14),
    dim: 16,
    linbits: 4,
};
static PT_25: PairTable = PairTable {
    book: HuffBook::new(&HC_14, &HL_14),
    dim: 16,
    linbits: 5,
};
static PT_26: PairTable = PairTable {
    book: HuffBook::new(&HC_14, &HL_14),
    dim: 16,
    linbits: 6,
};
static PT_27: PairTable = PairTable {
    book: HuffBook::new(&HC_14, &HL_14),
    dim: 16,
    linbits: 7,
};
static PT_28: PairTable = PairTable {
    book: HuffBook::new(&HC_14, &HL_14),
    dim: 16,
    linbits: 8,
};
static PT_29: PairTable = PairTable {
    book: HuffBook::new(&HC_14, &HL_14),
    dim: 16,
    linbits: 9,
};
static PT_30: PairTable = PairTable {
    book: HuffBook::new(&HC_14, &HL_14),
    dim: 16,
    linbits: 11,
};
static PT_31: PairTable = PairTable {
    book: HuffBook::new(&HC_14, &HL_14),
    dim: 16,
    linbits: 13,
};

pub static PAIR_TABLES: [&PairTable; 32] = [
    &PT_EMPTY, &PT_1, &PT_2, &PT_3, &PT_EMPTY, &PT_5, &PT_6, &PT_7, &PT_8, &PT_9, &PT_10, &PT_11,
    &PT_12, &PT_13, &PT_EMPTY, &PT_15, &PT_16, &PT_17, &PT_18, &PT_19, &PT_20, &PT_21, &PT_22,
    &PT_23, &PT_24, &PT_25, &PT_26, &PT_27, &PT_28, &PT_29, &PT_30, &PT_31,
];
