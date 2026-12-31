// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! The tables of parametric stereo in Subpart 8 of ISO/IEC 14496-3,
//! as
//! printed:
//! its Huffman tables (Annex 8.B,
//! Tables 8.B.17 to 8.B.21),
//! its
//! quantization grids (8.5.2,
//! Tables 8.25,
//! 8.26,
//! 8.28 and 8.31),
//! the
//! prototype filters of the hybrid filterbanks (8.6.5.3,
//! Tables 8.37 and
//! 8.38),
//! the constants of the decorrelator (8.6.5.5,
//! Tables 8.39 to 8.43)
//! and the mappings of parameters (8.6.5.6,
//! Tables 8.45,
//! 8.46,
//! 8.48 and
//! 8.49).
//!
//! Each row of a Huffman table is `(value, codeword)`,
//! the codeword in
//! binary as printed;
//! that the rows run in order of value,
//! and that each
//! table is a complete prefix code,
//! are checked at compile time.

use crate::Error;
use crate::bitstream::BitReader;
use crate::huffman::{Codeword, decode, tree};

/// The rows as codewords,
/// checking that they run in order of value from
/// `first` and that each codeword is of 1 to 20 binary digits.
const fn codewords<const N: usize>(first: i32, rows: [(i32, &str); N]) -> [Codeword; N] {
    let mut out = [Codeword { bits: 0, len: 0 }; N];
    let mut i = 0;
    while i < N {
        let (value, digits) = rows[i];
        assert!(value == first + i as i32, "rows out of order");
        let digits = digits.as_bytes();
        assert!(
            !digits.is_empty() && digits.len() <= 20,
            "a codeword's length"
        );
        let mut bits = 0;
        let mut j = 0;
        while j < digits.len() {
            assert!(digits[j] == b'0' || digits[j] == b'1', "a binary digit");
            bits = (bits << 1) | (digits[j] - b'0') as u32;
            j += 1;
        }
        out[i] = Codeword {
            bits,
            len: digits.len() as u32,
        };
        i += 1;
    }
    out
}

/// A Huffman table of Annex 8.B,
/// whose first row codes `first`.
#[derive(Debug)]
pub struct Codebook {
    first: i32,
    nodes: &'static [[u16; 2]],
}

impl Codebook {
    /// `ssc_huff_dec()`:
    /// reads a codeword,
    /// and gives the value it codes.
    pub fn read(&self, r: &mut BitReader<'_>) -> Result<i32, Error> {
        Ok(decode(r, self.nodes)? as i32 + self.first)
    }
}

/// Table 8.B.17,
/// `huff_iid_df[1]`.
pub static IID_DF_FINE: Codebook = Codebook {
    first: -30,
    nodes: &IID_DF_FINE_TREE,
};

static IID_DF_FINE_TREE: [[u16; 2]; 60] = tree(&IID_DF_FINE_CODEWORDS);

const IID_DF_FINE_CODEWORDS: [Codeword; 61] = codewords(
    -30,
    [
        (-30, "011111111010110100"),
        (-29, "011111111010110101"),
        (-28, "011111110101110110"),
        (-27, "011111110101110111"),
        (-26, "011111110101110100"),
        (-25, "011111110101110101"),
        (-24, "011111111010001010"),
        (-23, "011111111010001011"),
        (-22, "011111111010001000"),
        (-21, "01111111010000000"),
        (-20, "011111111010110110"),
        (-19, "01111111010000010"),
        (-18, "01111111010111000"),
        (-17, "0111111101000010"),
        (-16, "0111111110101110"),
        (-15, "011111110101111"),
        (-14, "01111111010001"),
        (-13, "01111111101001"),
        (-12, "0111111101001"),
        (-11, "011111101010"),
        (-10, "011111111011"),
        (-9, "01111111011"),
        (-8, "0111111011"),
        (-7, "0111111111"),
        (-6, "01111100"),
        (-5, "0111100"),
        (-4, "011100"),
        (-3, "01100"),
        (-2, "0000"),
        (-1, "001"),
        (0, "1"),
        (1, "010"),
        (2, "0001"),
        (3, "01101"),
        (4, "011101"),
        (5, "0111101"),
        (6, "01111101"),
        (7, "011111100"),
        (8, "0111111100"),
        (9, "01111111100"),
        (10, "01111110100"),
        (11, "011111101011"),
        (12, "0111111101010"),
        (13, "01111111101010"),
        (14, "01111111010110"),
        (15, "011111111010000"),
        (16, "0111111110101111"),
        (17, "0111111101000011"),
        (18, "01111111010111001"),
        (19, "01111111010000011"),
        (20, "011111111010110111"),
        (21, "01111111010000001"),
        (22, "011111111010001001"),
        (23, "011111111010001110"),
        (24, "011111111010001111"),
        (25, "011111111010001100"),
        (26, "011111111010001101"),
        (27, "011111111010110010"),
        (28, "011111111010110011"),
        (29, "011111111010110000"),
        (30, "011111111010110001"),
    ],
);

/// Table 8.B.17,
/// `huff_iid_dt[1]`.
pub static IID_DT_FINE: Codebook = Codebook {
    first: -30,
    nodes: &IID_DT_FINE_TREE,
};

static IID_DT_FINE_TREE: [[u16; 2]; 60] = tree(&IID_DT_FINE_CODEWORDS);

const IID_DT_FINE_CODEWORDS: [Codeword; 61] = codewords(
    -30,
    [
        (-30, "0100111011010100"),
        (-29, "0100111011010101"),
        (-28, "0100111011001110"),
        (-27, "0100111011001111"),
        (-26, "0100111011001100"),
        (-25, "0100111011010110"),
        (-24, "0100111011011000"),
        (-23, "0100111101000110"),
        (-22, "0100111101100000"),
        (-21, "010011100011000"),
        (-20, "010011100011001"),
        (-19, "010011101100100"),
        (-18, "010011101100101"),
        (-17, "010011101101101"),
        (-16, "010011110110001"),
        (-15, "01001110110111"),
        (-14, "01001111010110"),
        (-13, "0100111000111"),
        (-12, "0100111101001"),
        (-11, "0100111101101"),
        (-10, "010011101110"),
        (-9, "010011110111"),
        (-8, "01001111000"),
        (-7, "0100111001"),
        (-6, "010011010"),
        (-5, "010011111"),
        (-4, "0100000"),
        (-3, "010001"),
        (-2, "01010"),
        (-1, "011"),
        (0, "1"),
        (1, "00"),
        (2, "01011"),
        (3, "010010"),
        (4, "0100001"),
        (5, "01001100"),
        (6, "010011011"),
        (7, "0100111010"),
        (8, "01001111001"),
        (9, "01001110000"),
        (10, "010011101111"),
        (11, "010011100010"),
        (12, "0100111101010"),
        (13, "0100111011000"),
        (14, "01001111010111"),
        (15, "01001111010000"),
        (16, "010011110110010"),
        (17, "010011110100010"),
        (18, "010011100011010"),
        (19, "010011100011011"),
        (20, "0100111101100110"),
        (21, "0100111101100111"),
        (22, "0100111101100001"),
        (23, "0100111101000111"),
        (24, "0100111011011001"),
        (25, "0100111011010111"),
        (26, "0100111011001101"),
        (27, "0100111011010010"),
        (28, "0100111011010011"),
        (29, "0100111011010000"),
        (30, "0100111011010001"),
    ],
);

/// Table 8.B.18,
/// `huff_iid_df[0]`.
pub static IID_DF: Codebook = Codebook {
    first: -14,
    nodes: &IID_DF_TREE,
};

static IID_DF_TREE: [[u16; 2]; 28] = tree(&IID_DF_CODEWORDS);

const IID_DF_CODEWORDS: [Codeword; 29] = codewords(
    -14,
    [
        (-14, "11111111111111011"),
        (-13, "11111111111111100"),
        (-12, "11111111111111101"),
        (-11, "11111111111111010"),
        (-10, "1111111111111100"),
        (-9, "111111111111100"),
        (-8, "1111111111101"),
        (-7, "1111111110"),
        (-6, "111111110"),
        (-5, "1111110"),
        (-4, "111100"),
        (-3, "11101"),
        (-2, "1101"),
        (-1, "101"),
        (0, "0"),
        (1, "100"),
        (2, "1100"),
        (3, "11100"),
        (4, "111101"),
        (5, "111110"),
        (6, "11111110"),
        (7, "11111111110"),
        (8, "1111111111100"),
        (9, "11111111111100"),
        (10, "11111111111101"),
        (11, "111111111111101"),
        (12, "11111111111111110"),
        (13, "111111111111111110"),
        (14, "111111111111111111"),
    ],
);

/// Table 8.B.18,
/// `huff_iid_dt[0]`.
pub static IID_DT: Codebook = Codebook {
    first: -14,
    nodes: &IID_DT_TREE,
};

static IID_DT_TREE: [[u16; 2]; 28] = tree(&IID_DT_CODEWORDS);

const IID_DT_CODEWORDS: [Codeword; 29] = codewords(
    -14,
    [
        (-14, "1111111111111111001"),
        (-13, "1111111111111111010"),
        (-12, "1111111111111111011"),
        (-11, "11111111111111111000"),
        (-10, "11111111111111111001"),
        (-9, "11111111111111111010"),
        (-8, "11111111111111101"),
        (-7, "111111111111110"),
        (-6, "111111111110"),
        (-5, "1111111110"),
        (-4, "11111110"),
        (-3, "111110"),
        (-2, "1110"),
        (-1, "10"),
        (0, "0"),
        (1, "110"),
        (2, "11110"),
        (3, "1111110"),
        (4, "111111110"),
        (5, "11111111110"),
        (6, "1111111111110"),
        (7, "11111111111110"),
        (8, "11111111111111100"),
        (9, "1111111111111111000"),
        (10, "11111111111111111011"),
        (11, "11111111111111111100"),
        (12, "11111111111111111101"),
        (13, "11111111111111111110"),
        (14, "11111111111111111111"),
    ],
);

/// Table 8.B.19,
/// `huff_icc_df`.
pub static ICC_DF: Codebook = Codebook {
    first: -7,
    nodes: &ICC_DF_TREE,
};

static ICC_DF_TREE: [[u16; 2]; 14] = tree(&ICC_DF_CODEWORDS);

const ICC_DF_CODEWORDS: [Codeword; 15] = codewords(
    -7,
    [
        (-7, "11111111111111"),
        (-6, "11111111111110"),
        (-5, "111111111110"),
        (-4, "1111111110"),
        (-3, "1111110"),
        (-2, "11110"),
        (-1, "110"),
        (0, "0"),
        (1, "10"),
        (2, "1110"),
        (3, "111110"),
        (4, "11111110"),
        (5, "111111110"),
        (6, "11111111110"),
        (7, "1111111111110"),
    ],
);

/// Table 8.B.19,
/// `huff_icc_dt`.
pub static ICC_DT: Codebook = Codebook {
    first: -7,
    nodes: &ICC_DT_TREE,
};

static ICC_DT_TREE: [[u16; 2]; 14] = tree(&ICC_DT_CODEWORDS);

const ICC_DT_CODEWORDS: [Codeword; 15] = codewords(
    -7,
    [
        (-7, "11111111111110"),
        (-6, "1111111111110"),
        (-5, "11111111110"),
        (-4, "111111110"),
        (-3, "1111110"),
        (-2, "11110"),
        (-1, "110"),
        (0, "0"),
        (1, "10"),
        (2, "1110"),
        (3, "111110"),
        (4, "11111110"),
        (5, "1111111110"),
        (6, "111111111110"),
        (7, "11111111111111"),
    ],
);

/// Table 8.B.20,
/// `huff_ipd_df`.
pub static IPD_DF: Codebook = Codebook {
    first: 0,
    nodes: &IPD_DF_TREE,
};

static IPD_DF_TREE: [[u16; 2]; 7] = tree(&IPD_DF_CODEWORDS);

const IPD_DF_CODEWORDS: [Codeword; 8] = codewords(
    0,
    [
        (0, "1"),
        (1, "000"),
        (2, "0110"),
        (3, "0100"),
        (4, "0010"),
        (5, "0011"),
        (6, "0101"),
        (7, "0111"),
    ],
);

/// Table 8.B.20,
/// `huff_ipd_dt`.
pub static IPD_DT: Codebook = Codebook {
    first: 0,
    nodes: &IPD_DT_TREE,
};

static IPD_DT_TREE: [[u16; 2]; 7] = tree(&IPD_DT_CODEWORDS);

const IPD_DT_CODEWORDS: [Codeword; 8] = codewords(
    0,
    [
        (0, "1"),
        (1, "010"),
        (2, "0010"),
        (3, "00011"),
        (4, "00010"),
        (5, "0000"),
        (6, "0011"),
        (7, "011"),
    ],
);

/// Table 8.B.21,
/// `huff_opd_df`.
pub static OPD_DF: Codebook = Codebook {
    first: 0,
    nodes: &OPD_DF_TREE,
};

static OPD_DF_TREE: [[u16; 2]; 7] = tree(&OPD_DF_CODEWORDS);

const OPD_DF_CODEWORDS: [Codeword; 8] = codewords(
    0,
    [
        (0, "1"),
        (1, "001"),
        (2, "0110"),
        (3, "0100"),
        (4, "01111"),
        (5, "01110"),
        (6, "0101"),
        (7, "000"),
    ],
);

/// Table 8.B.21,
/// `huff_opd_dt`.
pub static OPD_DT: Codebook = Codebook {
    first: 0,
    nodes: &OPD_DT_TREE,
};

static OPD_DT_TREE: [[u16; 2]; 7] = tree(&OPD_DT_CODEWORDS);

const OPD_DT_CODEWORDS: [Codeword; 8] = codewords(
    0,
    [
        (0, "1"),
        (1, "010"),
        (2, "0001"),
        (3, "00111"),
        (4, "00110"),
        (5, "0000"),
        (6, "0010"),
        (7, "011"),
    ],
);

/// The IID of each index of the default quantization grid,
/// from -7,
/// in dB
/// (Table 8.25).
pub const IID_GRID: [f64; 15] = [
    -25.0, -18.0, -14.0, -10.0, -7.0, -4.0, -2.0, 0.0, 2.0, 4.0, 7.0, 10.0, 14.0, 18.0, 25.0,
];

/// The IID of each index of the fine quantization grid,
/// from -15,
/// in dB
/// (Table 8.26).
pub const IID_GRID_FINE: [f64; 31] = [
    -50.0, -45.0, -40.0, -35.0, -30.0, -25.0, -22.0, -19.0, -16.0, -13.0, -10.0, -8.0, -6.0, -4.0,
    -2.0, 0.0, 2.0, 4.0, 6.0, 8.0, 10.0, 13.0, 16.0, 19.0, 22.0, 25.0, 30.0, 35.0, 40.0, 45.0,
    50.0,
];

/// The ICC of each index,
/// from 0 (Table 8.28).
pub const ICC_GRID: [f64; 8] = [1.0, 0.937, 0.84118, 0.60092, 0.36764, 0.0, -0.589, -1.0];

/// The IPD and OPD of each index,
/// in multiples of pi (Table 8.31).
pub const PHASE_GRID: [f64; 8] = [0.0, 0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75];

/// The prototype filter `g0[n]` that splits QMF subband 0 into 8,
/// of 10
/// and 20 stereo bands (Table 8.37).
pub const G0_20: [f64; 13] = [
    0.00746082949812,
    0.02270420949825,
    0.04546865930473,
    0.07266113929591,
    0.09885108575264,
    0.11793710567217,
    0.125,
    0.11793710567217,
    0.09885108575264,
    0.07266113929591,
    0.04546865930473,
    0.02270420949825,
    0.00746082949812,
];

/// The prototype filter `g1,2[n]` that splits QMF subbands 1 and 2 into 2
/// each,
/// of 10 and 20 stereo bands (Table 8.37).
pub const G12_20: [f64; 13] = [
    0.0,
    0.01899487526049,
    0.0,
    -0.07293139167538,
    0.0,
    0.30596630545168,
    0.5,
    0.30596630545168,
    0.0,
    -0.07293139167538,
    0.0,
    0.01899487526049,
    0.0,
];

/// The prototype filter `g0[n]` that splits QMF subband 0 into 12,
/// of 34
/// stereo bands (Table 8.38).
pub const G0_34: [f64; 13] = [
    0.04081179924692,
    0.03812810994926,
    0.05144908135699,
    0.06399831151592,
    0.07428313801106,
    0.08100347892914,
    0.08333333333333,
    0.08100347892914,
    0.07428313801106,
    0.06399831151592,
    0.05144908135699,
    0.03812810994926,
    0.04081179924692,
];

/// The prototype filter `g1[n]` that splits QMF subband 1 into 8,
/// of 34
/// stereo bands (Table 8.38).
pub const G1_34: [f64; 13] = [
    0.01565675600122,
    0.03752716391991,
    0.05417891378782,
    0.08417044116767,
    0.10307344158036,
    0.12222452249753,
    0.12500000000000,
    0.12222452249753,
    0.10307344158036,
    0.08417044116767,
    0.05417891378782,
    0.03752716391991,
    0.01565675600122,
];

/// The prototype filter `g2,3,4[n]` that splits QMF subbands 2,
/// 3 and 4
/// into 4 each,
/// of 34 stereo bands (Table 8.38).
pub const G234_34: [f64; 13] = [
    -0.05908211155639,
    -0.04871498374946,
    0.0,
    0.07778723915851,
    0.16486303567403,
    0.23279856662996,
    0.25000000000000,
    0.23279856662996,
    0.16486303567403,
    0.07778723915851,
    0.0,
    -0.04871498374946,
    -0.05908211155639,
];

/// The all-pass filters' coefficients `a(m)` (Table 8.39).
pub const ALLPASS_COEFFICIENTS: [f64; 3] = [0.65143905753106, 0.56471812200776, 0.48954165955695];

/// The all-pass filters' delays `d(m)`,
/// in QMF subband samples (Table
/// 8.39).
pub const ALLPASS_DELAYS: [usize; 3] = [3, 4, 5];

/// The fractional delay lengths `q(m)` (Table 8.42).
pub const FRACTIONAL_DELAYS: [f64; 3] = [0.43, 0.75, 0.347];

/// `fcenter_20(k)` of the sub subbands of 10 and 20 stereo bands below 10
/// (Table 8.40).
pub const CENTER_20: [f64; 10] = [
    -3.0 / 8.0,
    -1.0 / 8.0,
    1.0 / 8.0,
    3.0 / 8.0,
    5.0 / 8.0,
    7.0 / 8.0,
    5.0 / 4.0,
    7.0 / 4.0,
    9.0 / 4.0,
    11.0 / 4.0,
];

/// `fcenter_34(k)` of the sub subbands of 34 stereo bands below 32 (Table
/// 8.41).
pub const CENTER_34: [f64; 32] = [
    1.0 / 12.0,
    3.0 / 12.0,
    5.0 / 12.0,
    7.0 / 12.0,
    9.0 / 12.0,
    11.0 / 12.0,
    13.0 / 12.0,
    15.0 / 12.0,
    17.0 / 12.0,
    -5.0 / 12.0,
    -3.0 / 12.0,
    -1.0 / 12.0,
    17.0 / 8.0,
    19.0 / 8.0,
    5.0 / 8.0,
    7.0 / 8.0,
    9.0 / 8.0,
    11.0 / 8.0,
    13.0 / 8.0,
    15.0 / 8.0,
    9.0 / 4.0,
    11.0 / 4.0,
    13.0 / 4.0,
    7.0 / 4.0,
    17.0 / 4.0,
    11.0 / 4.0,
    13.0 / 4.0,
    15.0 / 4.0,
    17.0 / 4.0,
    19.0 / 4.0,
    21.0 / 4.0,
    15.0 / 4.0,
];

/// The peak decay factor `alpha` (Table 8.43).
pub const PEAK_DECAY: f64 = 0.76592833836465;

/// A stereo band `b(k)`,
/// and whether a sub subband takes the complex
/// conjugates of its coefficients,
/// marked `*` in Tables 8.48 and 8.49.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Band {
    pub band: u8,
    pub conjugate: bool,
}

const fn bands<const N: usize>(rows: &[(usize, usize, u8, bool)]) -> [Band; N] {
    let mut out = [Band {
        band: 0,
        conjugate: false,
    }; N];
    let mut next = 0;
    let mut i = 0;
    while i < rows.len() {
        let (first, last, band, conjugate) = rows[i];
        assert!(first == next && last >= first, "rows out of order");
        let mut k = first;
        while k <= last {
            out[k] = Band { band, conjugate };
            k += 1;
        }
        next = last + 1;
        i += 1;
    }
    assert!(next == N, "rows that do not cover the sub subbands");
    out
}

/// The stereo band of each of the 71 sub subbands of 20 stereo bands
/// (Table 8.48),
/// from rows of `(first k, last k, b(k), *)`.
pub const BANDS_20: [Band; 71] = bands(&[
    (0, 0, 1, true),
    (1, 1, 0, true),
    (2, 2, 0, false),
    (3, 3, 1, false),
    (4, 4, 2, false),
    (5, 5, 3, false),
    (6, 6, 4, false),
    (7, 7, 5, false),
    (8, 8, 6, false),
    (9, 9, 7, false),
    (10, 10, 8, false),
    (11, 11, 9, false),
    (12, 12, 10, false),
    (13, 13, 11, false),
    (14, 14, 12, false),
    (15, 15, 13, false),
    (16, 17, 14, false),
    (18, 20, 15, false),
    (21, 24, 16, false),
    (25, 29, 17, false),
    (30, 41, 18, false),
    (42, 70, 19, false),
]);

/// The stereo band of each of the 91 sub subbands of 34 stereo bands
/// (Table 8.49),
/// from rows of `(first k, last k, b(k), *)`.
pub const BANDS_34: [Band; 91] = bands(&[
    (0, 0, 0, false),
    (1, 1, 1, false),
    (2, 2, 2, false),
    (3, 3, 3, false),
    (4, 4, 4, false),
    (5, 5, 5, false),
    (6, 7, 6, false),
    (8, 8, 7, false),
    (9, 9, 2, true),
    (10, 10, 1, true),
    (11, 11, 0, true),
    (12, 13, 10, false),
    (14, 14, 4, false),
    (15, 15, 5, false),
    (16, 16, 6, false),
    (17, 17, 7, false),
    (18, 18, 8, false),
    (19, 19, 9, false),
    (20, 20, 10, false),
    (21, 21, 11, false),
    (22, 22, 12, false),
    (23, 23, 9, false),
    (24, 24, 14, false),
    (25, 25, 11, false),
    (26, 26, 12, false),
    (27, 27, 13, false),
    (28, 28, 14, false),
    (29, 29, 15, false),
    (30, 30, 16, false),
    (31, 31, 13, false),
    (32, 32, 16, false),
    (33, 33, 17, false),
    (34, 34, 18, false),
    (35, 35, 19, false),
    (36, 36, 20, false),
    (37, 37, 21, false),
    (38, 39, 22, false),
    (40, 41, 23, false),
    (42, 43, 24, false),
    (44, 45, 25, false),
    (46, 47, 26, false),
    (48, 50, 27, false),
    (51, 53, 28, false),
    (54, 56, 29, false),
    (57, 59, 30, false),
    (60, 63, 31, false),
    (64, 67, 32, false),
    (68, 90, 33, false),
]);

/// Of each of 34 parameters,
/// the one or two of 20 parameters whose mean it
/// is,
/// by the mapping from 20 to 34 parameters (Table 8.45).
pub const FROM_20_TO_34: [(usize, usize); 34] = [
    (0, 0),
    (0, 1),
    (1, 1),
    (2, 2),
    (2, 3),
    (3, 3),
    (4, 4),
    (4, 4),
    (5, 5),
    (5, 5),
    (6, 6),
    (7, 7),
    (8, 8),
    (8, 8),
    (9, 9),
    (9, 9),
    (10, 10),
    (11, 11),
    (12, 12),
    (13, 13),
    (14, 14),
    (14, 14),
    (15, 15),
    (15, 15),
    (16, 16),
    (16, 16),
    (17, 17),
    (17, 17),
    (18, 18),
    (18, 18),
    (18, 18),
    (18, 18),
    (19, 19),
    (19, 19),
];

/// Of each of 20 parameters,
/// the weights of the 34 parameters whose
/// weighted mean it is,
/// by the mapping from 34 to 20 parameters (Table
/// 8.46):
/// `(first, weights)`,
/// a weight for each of the parameters from
/// `first`.
pub const FROM_34_TO_20: [(usize, &[i32]); 20] = [
    (0, &[2, 1]),
    (1, &[1, 2]),
    (3, &[2, 1]),
    (4, &[1, 2]),
    (6, &[1, 1]),
    (8, &[1, 1]),
    (10, &[1]),
    (11, &[1]),
    (12, &[1, 1]),
    (14, &[1, 1]),
    (16, &[1]),
    (17, &[1]),
    (18, &[1]),
    (19, &[1]),
    (20, &[1, 1]),
    (22, &[1, 1]),
    (24, &[1, 1]),
    (26, &[1, 1]),
    (28, &[1, 1, 1, 1]),
    (32, &[1, 1]),
];
