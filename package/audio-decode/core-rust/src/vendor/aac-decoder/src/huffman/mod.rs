// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! The Huffman codebooks of Annex A with the parameters of Table 59,
//! and the
//! decoding of their codewords (clause 9.3).

mod tables;

use crate::Error;
use crate::bitstream::BitReader;

/// A Huffman codeword:
/// the low `len` bits of `bits`,
/// sent most significant
/// first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Codeword {
    pub(crate) bits: u32,
    pub(crate) len: u32,
}

/// Builds a codebook from `(index, length, codeword)` rows,
/// which must run
/// over the indexes in order.
pub(crate) const fn codewords<const N: usize>(rows: [(usize, u32, u32); N]) -> [Codeword; N] {
    let mut codewords = [Codeword { bits: 0, len: 0 }; N];
    let mut i = 0;
    while i < N {
        let (index, len, bits) = rows[i];
        assert!(index == i, "row out of order");
        // Table 18 and Table 20 bound codewords at 19 and 16 bits, and the
        // Huffman tables of SBR at 20 (ISO/IEC 14496-3, 4.A.6.1).
        assert!(len >= 1 && len <= 20, "length out of range");
        assert!(bits >> len == 0, "codeword longer than its length");
        codewords[i] = Codeword { bits, len };
        i += 1;
    }
    codewords
}

/// Marks a child of a [`tree`] node that is a leaf,
/// whose low bits are a
/// codeword index,
/// rather than another node.
const LEAF: u16 = 0x8000;

/// The binary tree that decodes `codewords` bit by bit,
/// as its nodes:
/// the
/// root first,
/// each node's children for a 0 and a 1 either another node,
/// by its place,
/// or a [`LEAF`].
///
/// Fails to compile unless the codewords form a complete prefix code,
/// of
/// which no codeword begins another and every string of bits begins one,
/// whose tree has a node fewer than it has codewords.
pub(crate) const fn tree<const C: usize, const N: usize>(
    codewords: &[Codeword; C],
) -> [[u16; 2]; N] {
    assert!(N + 1 == C, "a node fewer than codewords");
    // No child is the root, so a child of 0 is one not yet set.
    let mut nodes = [[0u16; 2]; N];
    let mut used = 1;
    let mut i = 0;
    while i < C {
        let codeword = codewords[i];
        let mut node = 0;
        let mut bit = codeword.len;
        while bit > 1 {
            bit -= 1;
            let branch = ((codeword.bits >> bit) & 1) as usize;
            let child = nodes[node][branch];
            if child == 0 {
                assert!(used < N, "more nodes than a complete prefix code has");
                nodes[node][branch] = used as u16;
                node = used;
                used += 1;
            } else {
                assert!(child & LEAF == 0, "a codeword begins another");
                node = child as usize;
            }
        }
        let branch = (codeword.bits & 1) as usize;
        assert!(nodes[node][branch] == 0, "a codeword begins another");
        nodes[node][branch] = LEAF | i as u16;
        i += 1;
    }
    let mut node = 0;
    while node < N {
        assert!(
            nodes[node][0] != 0 && nodes[node][1] != 0,
            "a string of bits that no codeword begins"
        );
        node += 1;
    }
    nodes
}

/// Reads a codeword of the code whose [`tree`] is `nodes`,
/// and gives its
/// index.
pub(crate) fn decode(r: &mut BitReader<'_>, nodes: &[[u16; 2]]) -> Result<usize, Error> {
    let mut node = 0;
    loop {
        let child = nodes[node][r.read(1)? as usize];
        if child & LEAF != 0 {
            return Ok(usize::from(child & !LEAF));
        }
        node = usize::from(child);
    }
}

/// Table A.1,
/// the scalefactor codebook.
static SCALEFACTOR: [[u16; 2]; 120] = tree(&tables::SCALEFACTOR);

/// `index_offset` (Table 58).
const INDEX_OFFSET: i32 = -60;

/// Reads an `hcod_sf[]` codeword, and gives the difference it codes, from
/// -60 to 60 (Table 58).
pub fn scalefactor(r: &mut BitReader<'_>) -> Result<i32, Error> {
    Ok(decode(r, &SCALEFACTOR)? as i32 + INDEX_OFFSET)
}

/// `ESC_FLAG`:
/// the magnitude by which `ESC_HCB` signals an escape sequence.
const ESC_FLAG: i32 = 16;

/// The most ones of an `escape_prefix`:
/// "the length of the escape_sequence
/// is always less than 22 bits" (clause 9.3),
/// as the largest magnitude of a
/// quantized coefficient is 8191 (clause 10.3).
const MAX_ESCAPE_PREFIX: u32 = 8;

/// A spectrum Huffman codebook,
/// with its row of Table 59.
#[derive(Debug)]
pub struct SpectrumCodebook {
    /// `unsigned_cb`:
    /// whether the codeword codes magnitudes,
    /// each nonzero
    /// one followed by its sign bit.
    unsigned: bool,
    /// The coefficients of each n-tuple:
    /// 4 or 2.
    dimension: usize,
    lav: i32,
    escapes: bool,
    nodes: &'static [[u16; 2]],
}

impl SpectrumCodebook {
    /// The coefficients that each codeword codes:
    /// 4 up to codebook 4,
    /// 2 from
    /// `FIRST_PAIR_HCB` on.
    pub fn dimension(&self) -> usize {
        self.dimension
    }

    /// Reads an n-tuple of quantized coefficients into the first
    /// [`dimension`](Self::dimension) of `tuple`:
    /// its codeword,
    /// sign bits
    /// and escape sequences (Table 20,
    /// clause 9.3).
    pub fn read(&self, r: &mut BitReader<'_>, tuple: &mut [i32; 4]) -> Result<(), Error> {
        let mut index = decode(r, self.nodes)? as i32;
        let (modulus, offset) = match self.unsigned {
            true => (self.lav + 1, 0),
            false => (2 * self.lav + 1, self.lav),
        };
        // The digits of the index in base `modulus`, first coefficient
        // most significant.
        for coefficient in tuple[..self.dimension].iter_mut().rev() {
            *coefficient = index % modulus - offset;
            index /= modulus;
        }
        if self.unsigned {
            // quad_sign_bits or pair_sign_bits: lower frequencies first.
            for coefficient in &mut tuple[..self.dimension] {
                if *coefficient != 0 && r.read_bool()? {
                    *coefficient = -*coefficient;
                }
            }
        }
        if self.escapes {
            // hcod_esc_y, then hcod_esc_z.
            for coefficient in &mut tuple[..self.dimension] {
                if coefficient.abs() == ESC_FLAG {
                    *coefficient = coefficient.signum() * escape_code(r)?;
                }
            }
        }
        Ok(())
    }
}

/// Reads an `escape_sequence` and gives its `escape_code`,
/// `2^(N+4) +
/// escape_word` (clause 9.2.2).
fn escape_code(r: &mut BitReader<'_>) -> Result<i32, Error> {
    let mut n = 0;
    // escape_prefix, up to its escape_separator.
    while r.read_bool()? {
        n += 1;
        if n > MAX_ESCAPE_PREFIX {
            return Err(Error::invalid("an escape_sequence of 22 bits or more"));
        }
    }
    Ok((1 << (n + 4)) + r.read(n + 4)? as i32)
}

/// A spectrum codebook from its row of Table 59 and its table of Annex A.
macro_rules! spectrum_codebook {
    ($unsigned:literal, $dimension:literal, $lav:literal, $codewords:ident) => {{
        static NODES: [[u16; 2]; tables::$codewords.len() - 1] = tree(&tables::$codewords);
        SpectrumCodebook {
            unsigned: $unsigned,
            dimension: $dimension,
            lav: $lav,
            escapes: false,
            nodes: &NODES,
        }
    }};
}

/// Table 59:
/// `unsigned_cb`,
/// dimension and LAV of codebooks 1 to 11,
/// with
/// each codebook's table.
static SPECTRUM: [SpectrumCodebook; 11] = [
    spectrum_codebook!(false, 4, 1, SPECTRUM_1),
    spectrum_codebook!(false, 4, 1, SPECTRUM_2),
    spectrum_codebook!(true, 4, 2, SPECTRUM_3),
    spectrum_codebook!(true, 4, 2, SPECTRUM_4),
    spectrum_codebook!(false, 2, 4, SPECTRUM_5),
    spectrum_codebook!(false, 2, 4, SPECTRUM_6),
    spectrum_codebook!(true, 2, 7, SPECTRUM_7),
    spectrum_codebook!(true, 2, 7, SPECTRUM_8),
    spectrum_codebook!(true, 2, 12, SPECTRUM_9),
    spectrum_codebook!(true, 2, 12, SPECTRUM_10),
    // ESC_HCB: its LAV of 16 is the escape flag.
    SpectrumCodebook {
        escapes: true,
        ..spectrum_codebook!(true, 2, 16, SPECTRUM_11)
    },
];

/// The spectrum Huffman codebook numbered `number`,
/// 1 to `ESC_HCB`.
pub fn spectrum(number: u8) -> Option<&'static SpectrumCodebook> {
    SPECTRUM.get(usize::from(number).checked_sub(1)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program_config::tests::bytes;

    /// The bits of a codeword,
    /// as binary digits.
    fn digits(codeword: Codeword) -> String {
        format!("{:0width$b}", codeword.bits, width = codeword.len as usize)
    }

    /// Every codeword of every codebook decodes to its index,
    /// read from
    /// among others.
    #[test]
    fn each_codeword_decodes_to_its_index() {
        let books: [(&[Codeword], &[[u16; 2]]); 12] = [
            (&tables::SCALEFACTOR, &SCALEFACTOR),
            (&tables::SPECTRUM_1, SPECTRUM[0].nodes),
            (&tables::SPECTRUM_2, SPECTRUM[1].nodes),
            (&tables::SPECTRUM_3, SPECTRUM[2].nodes),
            (&tables::SPECTRUM_4, SPECTRUM[3].nodes),
            (&tables::SPECTRUM_5, SPECTRUM[4].nodes),
            (&tables::SPECTRUM_6, SPECTRUM[5].nodes),
            (&tables::SPECTRUM_7, SPECTRUM[6].nodes),
            (&tables::SPECTRUM_8, SPECTRUM[7].nodes),
            (&tables::SPECTRUM_9, SPECTRUM[8].nodes),
            (&tables::SPECTRUM_10, SPECTRUM[9].nodes),
            (&tables::SPECTRUM_11, SPECTRUM[10].nodes),
        ];
        for (codewords, nodes) in books {
            let all: String = codewords.iter().map(|&c| digits(c)).collect();
            let data = bytes(&all);
            let mut r = BitReader::new(&data);
            for index in 0..codewords.len() {
                assert_eq!(decode(&mut r, nodes), Ok(index));
            }
            assert!(r.remaining() < 8);
        }
    }

    #[test]
    fn scalefactor_differences_are_offset_by_60() {
        // Table A.1: index 60 is "0", index 0 is 0x3ffe8 of 18 bits.
        let data = bytes("0 111111111111101000");
        let mut r = BitReader::new(&data);
        assert_eq!(scalefactor(&mut r), Ok(0));
        assert_eq!(scalefactor(&mut r), Ok(-60));
        assert_eq!(scalefactor(&mut BitReader::new(&[])), Err(Error::Truncated));
    }

    /// The codeword of `index` in codebook `number`,
    /// then `rest`.
    fn tuple(number: u8, index: usize, rest: &str) -> Result<[i32; 4], Error> {
        let codewords: &[Codeword] = match number {
            1 => &tables::SPECTRUM_1,
            3 => &tables::SPECTRUM_3,
            6 => &tables::SPECTRUM_6,
            11 => &tables::SPECTRUM_11,
            _ => unreachable!(),
        };
        let data = bytes(&[digits(codewords[index]), rest.to_owned()].concat());
        let mut r = BitReader::new(&data);
        let mut tuple = [0; 4];
        spectrum(number).unwrap().read(&mut r, &mut tuple)?;
        Ok(tuple)
    }

    #[test]
    fn indexes_are_translated_by_clause_9_3() {
        // Signed, 4 lines of LAV 1: index 0 is (-1, -1, -1, -1), 40 is
        // zeros, 80 is ones; 5 is (-1, -1, 0, 1).
        assert_eq!(tuple(1, 0, ""), Ok([-1, -1, -1, -1]));
        assert_eq!(tuple(1, 40, ""), Ok([0; 4]));
        assert_eq!(tuple(1, 80, ""), Ok([1; 4]));
        assert_eq!(tuple(1, 5, ""), Ok([-1, -1, 0, 1]));
        // Unsigned, LAV 2: index 1 * 27 + 2 * 3 + 0 is (1, 0, 2, 0), then
        // a sign bit for each of the two nonzero, lower first.
        assert_eq!(tuple(3, 33, "10"), Ok([-1, 0, 2, 0]));
        assert_eq!(tuple(3, 33, "01"), Ok([1, 0, -2, 0]));
        // Signed pairs, LAV 4: index 9 * 2 + 7 is (-2, 3).
        assert_eq!(tuple(6, 25, ""), Ok([-2, 3, 0, 0]));
    }

    #[test]
    fn escapes_follow_the_sign_bits() {
        // (16, 3): signs "0 1", then y's escape_sequence.
        let index = 16 * 17 + 3;
        // Clause 9.3: 00000 decodes as 16, 01111 as 31, 1000000 as 32,
        // 1011111 as 63.
        assert_eq!(tuple(11, index, "01 00000"), Ok([16, -3, 0, 0]));
        assert_eq!(tuple(11, index, "11 01111"), Ok([-31, -3, 0, 0]));
        assert_eq!(tuple(11, index, "00 1000000"), Ok([32, 3, 0, 0]));
        assert_eq!(tuple(11, index, "00 1011111"), Ok([63, 3, 0, 0]));
        // (0, 16): one sign bit, then z's.
        assert_eq!(tuple(11, 16, "1 00001"), Ok([0, -17, 0, 0]));
        // (16, 16): both.
        assert_eq!(tuple(11, 288, "00 00000 1000001"), Ok([16, 33, 0, 0]));
        // The longest: eight ones, a zero and 12 bits, 8191.
        let longest = "00 111111110 111111111111";
        assert_eq!(tuple(11, index, longest), Ok([8191, 3, 0, 0]));
        assert_eq!(
            tuple(11, index, "00 1111111110 0000000000000"),
            Err(Error::invalid("an escape_sequence of 22 bits or more"))
        );
    }

    #[test]
    fn codebooks_follow_table_59() {
        let rows = [
            (1, false, 4, 1),
            (2, false, 4, 1),
            (3, true, 4, 2),
            (4, true, 4, 2),
            (5, false, 2, 4),
            (6, false, 2, 4),
            (7, true, 2, 7),
            (8, true, 2, 7),
            (9, true, 2, 12),
            (10, true, 2, 12),
            (11, true, 2, 16),
        ];
        for (number, unsigned, dimension, lav) in rows {
            let book = spectrum(number).unwrap();
            assert_eq!(
                (book.unsigned, book.dimension(), book.lav, book.escapes),
                (unsigned, dimension, lav, number == 11)
            );
            let modulus = if unsigned { lav + 1 } else { 2 * lav + 1 };
            assert_eq!(
                book.nodes.len() + 1,
                (modulus as usize).pow(dimension as u32)
            );
        }
        assert!(spectrum(0).is_none());
        assert!(spectrum(12).is_none());
    }
}
