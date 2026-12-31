use super::super::huffman::{
    HuffBook,
    QuadTable,
};

static QUAD_A_C: [u16; 16] = [1, 5, 4, 5, 6, 5, 4, 4, 7, 3, 6, 0, 7, 2, 3, 1];
static QUAD_A_L: [u8; 16] = [1, 4, 4, 5, 4, 6, 5, 6, 4, 5, 5, 6, 5, 6, 6, 6];
pub static QUAD_A: QuadTable = QuadTable {
    book: HuffBook::new(&QUAD_A_C, &QUAD_A_L),
};
static QUAD_B_C: [u16; 16] = [15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0];
static QUAD_B_L: [u8; 16] = [4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4, 4];
pub static QUAD_B: QuadTable = QuadTable {
    book: HuffBook::new(&QUAD_B_C, &QUAD_B_L),
};
