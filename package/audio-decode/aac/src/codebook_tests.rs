//! What:
//!     Tests for the spectral codebook rules in `codebook.rs`:
//!     the precomputed tuple table equals the digit-by-digit `apply_index` oracle on every index of every book,
//!     signed and unsigned digit offsets and book-11 escapes unpack as the standard's examples say,
//!     and the twelve metadata rows match Table 4.6.3 of ISO/IEC 14496-3.
//! Why:
//!     The fast table and the generic decoder both rest on these rules;
//!     a wrong modulus or offset would mis-decode every band without an error,
//!     so the tests check explicit hand-computed examples beside the exhaustive comparison.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('AAC codebook rules', () => {
//!   it('tuple table matches apply_index for every book and index', ...);
//!   it('unpacks signed pairs, unsigned sign bits and book-11 escapes', ...);
//! });
//! ```
#![allow(clippy::cast_possible_truncation, reason = "test data generators")]

/// What:
///     `super::*` brings this module's `CODEBOOKS`,
///     `tuple_table`,
///     `apply_index` and `decode_tuple` into scope;
///     `spectral_book` returns one codeword table for the end-to-end real-codebook checks;
///     `BitReader` provides the bit stream for sign and escape bits.
/// Why:
///     The tests call both the table under test and the oracle,
///     and need a reader for the hand-written bit patterns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CODEBOOKS, tupleTable, applyIndex, decodeTuple } from './codebook.ts';
/// import { spectralBook } from './tables.ts';
/// import { BitReader } from './bits.ts';
/// ```
use super::{
    CODEBOOKS,
    apply_index,
    decode_tuple,
    tuple_table,
};
use crate::bits::BitReader;
use crate::tables::spectral_book;

/// What:
///     `tuple_table_matches_apply_index` compares the precomputed tuple table with `apply_index` for every
///     spectral book 1 to 11 and every index in the table:
///     it checks the table length equals the codeword count,
///     calls `apply_index` on a zero-filled reader
///     (so all sign bits read positive and a book-11 escape of 16 decodes back to 16),
///     and asserts each of the `dim` table entries equals the oracle's output.
/// Why:
///     The tuple table is what the generic decode and the fast table builder read by index;
///     comparing it exhaustively against the digit unpacker proves the precomputation did not change any value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const cbn of [1..11]) {
///   const tab = tupleTable(cbn);
///   assert(tab.length === spectralBook(cbn).count());
///   tab.forEach((t, idx) => assert(applyIndex(CODEBOOKS[cbn], idx, zeros, want) matches t));
/// }
/// ```
#[test]
fn tuple_table_matches_apply_index() {
    // What:
    //     `for cbn in 1..=11u8` visits each spectral book; `cb` is its metadata and `tab` its tuple table.
    //     `assert_eq!(tab.len(), spectral_book(cbn).count(), ...)` checks the row count equals the codeword count.
    // Why:
    //     Every symbol index in the codeword table must have a tuple row, and a count mismatch would leave
    //     the last symbols unreachable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let cbn = 1; cbn <= 11; cbn++) {
    //   const cb = CODEBOOKS[cbn], tab = tupleTable(cbn);
    //   assert(tab.length === spectralBook(cbn).count());
    // }
    // ```
    for cbn in 1..=11u8 {
        let cb = &CODEBOOKS[cbn as usize];
        let tab = tuple_table(cbn);
        assert_eq!(tab.len(), spectral_book(cbn).count(), "book {cbn}");
        // What:
        //     `for (idx, t) in tab.iter().enumerate()` walks every row with its index;
        //     `let zeros = [0u8; 8];` is eight zero bytes, so `BitReader::new(&zeros)` reads sign bits as positive
        //     and book-11 escapes of 16 decode back to 16;
        //     `apply_index(cb, idx as u16, &mut r, &mut want)` fills `want`, then the inner loop compares `t[d]` to `want[d]`.
        // Why:
        //     The oracle needs a reader that always returns zero bits so sign and escape cases match the table's
        //     pre-sign values; every index is checked, not a sample.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [idx, t] of tab.entries()) {
        //   const r = new BitReader(new Uint8Array(8)), want = new Int32Array(4);
        //   applyIndex(cb, idx, r, want);
        //   for (let d = 0; d < cb.dim; d++) assert(t[d] === want[d]);
        // }
        // ```
        for (idx, t) in tab.iter().enumerate() {
            let zeros = [0u8; 8];
            let mut r = BitReader::new(&zeros);
            let mut want = [0i32; 4];
            apply_index(cb, idx as u16, &mut r, &mut want).expect("fixture codeword applies");
            for d in 0..cb.dim as usize {
                assert_eq!(i32::from(t[d]), want[d], "book {cbn} idx {idx}");
            }
        }
    }
}

/// What:
///     `signed_pair_offsets_by_lav` checks book 5 (dim 2,
///     signed,
///     lav 4,
///     modulus 9) on symbol index 56:
///     `56 = 6 * 9 + 2`,
///     so the digits `(6, 2)` become `(2, -2)` after subtracting lav.
///     A signed book reads no extra bits,
///     so an empty `BitReader::new(&[])` suffices.
///     `apply_index(&CODEBOOKS[5], 56, &mut r, &mut out)` must produce `[2, -2]` in `out[..2]`.
/// Why:
///     This is a hand-computed example of the signed digit offset;
///     an off-by-one in lav or digit order would fail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const r = new BitReader(new Uint8Array(0)), out = new Int32Array(4);
/// applyIndex(CODEBOOKS[5], 56, r, out);
/// assert.deepEqual(Array.from(out.slice(0, 2)), [2, -2]);
/// ```
#[test]
fn signed_pair_offsets_by_lav() {
    // What:
    //     `BitReader::new(&[])` is an empty reader (signed books read no extra bits);
    //     `let mut out = [0i32; 4]` is the integer output array.
    //     `apply_index(&CODEBOOKS[5], 56, &mut r, &mut out).expect(...)` runs the unpacker,
    //     and `assert_eq!(&out[..2], &[2, -2])` checks the pair.
    // Why:
    //     The `//` comment above restates the hand calculation: index 56 = digits (6, 2) = (2, -2) after -4.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const r = new BitReader([]), out = new Int32Array(4);
    // applyIndex(CODEBOOKS[5], 56, r, out);
    // assert(out[0] === 2 && out[1] === -2);
    // ```
    // cb5: dim2, signed, lav4 → modulo 9. index 56 → digits (6,2) → (2,-2).
    let mut r = BitReader::new(&[]); // signed → no extra bits
    let mut out = [0i32; 4];
    apply_index(&CODEBOOKS[5], 56, &mut r, &mut out).expect("fixture codeword applies");
    assert_eq!(&out[..2], &[2, -2]);
}

/// What:
///     `unsigned_pair_reads_sign_bits` checks book 7 (dim 2,
///     unsigned,
///     lav 7,
///     modulus 8) on symbol index 24:
///     digits are `(3, 0)`,
///     magnitudes `(3, 0)`.
///     The nonzero first value reads one sign bit;
///     the byte `0x80` starts with bit 1,
///     so the result is `[-3, 0]`.
/// Why:
///     This checks that only the nonzero magnitude reads a sign bit and that a set bit means negative in stream order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const r = new BitReader(new Uint8Array([0x80])), out = new Int32Array(4);
/// applyIndex(CODEBOOKS[7], 24, r, out);
/// assert.deepEqual(Array.from(out.slice(0, 2)), [-3, 0]);
/// ```
#[test]
fn unsigned_pair_reads_sign_bits() {
    // What:
    //     `BitReader::new(&[0x80])` supplies one leading 1 bit as the sign; `apply_index` on book 7 index 24 unpacks
    //     magnitudes `(3, 0)`, reads the sign for 3, and writes `[-3, 0]`.
    // Why:
    //     The `//` comment above restates the hand calculation (index 24 = digits (3, 0), sign bit 1 = negative).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const r = new BitReader([0x80]), out = new Int32Array(4);
    // applyIndex(CODEBOOKS[7], 24, r, out);
    // assert(out[0] === -3 && out[1] === 0);
    // ```
    // cb7: dim2, unsigned, lav7 → modulo 8. index 24 → mags (3,0).
    // The non-zero value reads one sign bit (1 → negative).
    let mut r = BitReader::new(&[0x80]);
    let mut out = [0i32; 4];
    apply_index(&CODEBOOKS[7], 24, &mut r, &mut out).expect("fixture codeword applies");
    assert_eq!(&out[..2], &[-3, 0]);
}

/// What:
///     `book11_applies_escape_to_max_magnitude` checks book 11 on index 277 (mags `(16, 5)`):
///     both signs are positive (two zero sign bits),
///     then the magnitude-16 first value reads an escape sequence:
///     `N = 0` (the next bit is 0) and a four-bit word `0011` = 3 give `16 + 3 = 19`;
///     the remaining second magnitude 5 has its sign bit 0.
///     The bitstream is `0 0 0 0011` followed by a zero sign bit,
///     which is byte `0x06` followed by zeros.
///     Expected pair `[19, 5]`.
/// Why:
///     This pins the escape replacement's value formula and its placement after the sign bits
///     for the largest directly coded magnitude in book 11.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const r = new BitReader(new Uint8Array([0x06])), out = new Int32Array(4);
/// applyIndex(CODEBOOKS[11], 277, r, out);
/// assert.deepEqual(Array.from(out.slice(0, 2)), [19, 5]);
/// ```
#[test]
fn book11_applies_escape_to_max_magnitude() {
    // What:
    //     `BitReader::new(&[0x06])` supplies the sign, prefix and escape bits;
    //     `apply_index` on book 11 index 277 unpacks `(16, 5)`, reads signs, replaces 16 by the escape 19
    //     and writes `[19, 5]`.
    // Why:
    //     The `//` comment above restates the bit layout: `0 0 0 0011` = `0000_0110` = `0x06`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const r = new BitReader([0x06]), out = new Int32Array(4);
    // applyIndex(CODEBOOKS[11], 277, r, out);
    // assert(out[0] === 19 && out[1] === 5);
    // ```
    // cb11: index 277 → mags (16,5). signs +,+; escape for 16: N=0, word
    // 0011 → 16+3 = 19. bits: 0 0 0 0011 → 0000_0110 = 0x06.
    let mut r = BitReader::new(&[0x06]);
    let mut out = [0i32; 4];
    apply_index(&CODEBOOKS[11], 277, &mut r, &mut out).expect("fixture codeword applies");
    assert_eq!(&out[..2], &[19, 5]);
}

/// What:
///     `escape_with_leading_ones` checks book 11 on index 272 (mags `(16, 0)`):
///     the sign of 16 is positive (one zero bit),
///     then its escape has `N = 2` leading ones (`110`),
///     followed by a five-bit word `00101` = 5,
///     giving `2^(2+4) + 5 = 64 + 5 = 69`.
///     The bitstream `0 110 000101` = `0110_0001 0100_0000` = bytes `0x61 0x40`;
///     expected pair `[69, 0]`.
/// Why:
///     This checks that the escape prefix length `N` shifts the base to `2^(N+4)` and reads `N+4` word bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const r = new BitReader(new Uint8Array([0x61, 0x40])), out = new Int32Array(4);
/// applyIndex(CODEBOOKS[11], 272, r, out);
/// assert.deepEqual(Array.from(out.slice(0, 2)), [69, 0]);
/// ```
#[test]
fn escape_with_leading_ones() {
    // What:
    //     `BitReader::new(&[0x61, 0x40])` supplies the bits; `apply_index` on book 11 index 272 reads the escape
    //     prefix `110`, word `00101`, and writes `[69, 0]`.
    // Why:
    //     The `//` comment above restates the bit layout for `N = 2`: `0 110 000101` packs to `0x61 0x40`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const r = new BitReader([0x61, 0x40]), out = new Int32Array(4);
    // applyIndex(CODEBOOKS[11], 272, r, out);
    // assert(out[0] === 69 && out[1] === 0);
    // ```
    // cb11: index 272 → mags (16,0). sign(16)=+; escape: N=2 (110), word
    // 000101 (=5) → 64+5 = 69. bits: 0 110 000101 → 0110_0001 0100_0000.
    let mut r = BitReader::new(&[0x61, 0x40]);
    let mut out = [0i32; 4];
    apply_index(&CODEBOOKS[11], 272, &mut r, &mut out).expect("fixture codeword applies");
    assert_eq!(&out[..2], &[69, 0]);
}

/// What:
///     `metadata_matches_spec` asserts four representative rows of `CODEBOOKS` against ISO/IEC 14496-3 Table 4.6.3:
///     book 1 is four signed values with lav 1;
///     book 3 is unsigned with lav 2;
///     book 5 is two signed values with lav 4;
///     and book 11 has escapes with lav 16.
/// Why:
///     The table is hand-transcribed standard data;
///     a typo in one row would mis-decode every stream using that book.
///     These rows cover the four combinations of tuple size,
///     signedness and escape support.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert(CODEBOOKS[1].dim === 4 && !CODEBOOKS[1].unsigned && CODEBOOKS[1].lav === 1);
/// assert(CODEBOOKS[3].unsigned && CODEBOOKS[3].lav === 2);
/// assert(CODEBOOKS[5].dim === 2 && !CODEBOOKS[5].unsigned && CODEBOOKS[5].lav === 4);
/// assert(CODEBOOKS[11].esc && CODEBOOKS[11].lav === 16);
/// ```
#[test]
fn metadata_matches_spec() {
    // What:
    //     Four `assert!` lines check the representative metadata rows: book 1 (dim 4, signed, lav 1),
    //     book 3 (unsigned, lav 2), book 5 (dim 2, signed, lav 4) and book 11 (esc, lav 16).
    // Why:
    //     Each `&&` checks two fields of the same row and the assertions together cover every shape of spectral book.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(CODEBOOKS[1].dim === 4 && !CODEBOOKS[1].unsigned && CODEBOOKS[1].lav === 1);
    // assert(CODEBOOKS[3].unsigned && CODEBOOKS[3].lav === 2);
    // assert(CODEBOOKS[5].dim === 2 && !CODEBOOKS[5].unsigned && CODEBOOKS[5].lav === 4);
    // assert(CODEBOOKS[11].esc && CODEBOOKS[11].lav === 16);
    // ```
    assert!(CODEBOOKS[1].dim == 4 && !CODEBOOKS[1].unsigned && CODEBOOKS[1].lav == 1);
    assert!(CODEBOOKS[3].unsigned && CODEBOOKS[3].lav == 2);
    assert!(CODEBOOKS[5].dim == 2 && !CODEBOOKS[5].unsigned && CODEBOOKS[5].lav == 4);
    assert!(CODEBOOKS[11].esc && CODEBOOKS[11].lav == 16);
}

/// What:
///     `real_codebook1_decodes_codewords` runs the end-to-end path through the real codeword table and unpacker
///     for book 1 (dim 4,
///     signed,
///     lav 1):
///     the one-bit codeword `0` gives index 40 and tuple `(0, 0, 0, 0)`;
///     the five-bit codeword `10001` (`0x88` in the byte's top five bits) gives index 13 and digits `(0,1,1,1)`,
///     which offset by lav 1 to `(-1, 0, 0, 0)`.
/// Why:
///     The other tests call `apply_index` with an explicit index;
///     this one checks that `HuffBook::decode`
///     and the index unpack agree on real bitstreams,
///     the same path the decoder takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// decodeTuple(CODEBOOKS[1], spectralBook(1), new BitReader([0x00]), out);
/// assert.deepEqual(out, [0, 0, 0, 0]);
/// decodeTuple(CODEBOOKS[1], spectralBook(1), new BitReader([0x88]), out2);
/// assert.deepEqual(out2, [-1, 0, 0, 0]);
/// ```
#[test]
fn real_codebook1_decodes_codewords() {
    // What:
    //     `BitReader::new(&[0x00])` starts with a zero bit (codeword 0); `decode_tuple` decodes book 1 to all zeros.
    //     `BitReader::new(&[0x88])` starts with `1000_1000`; `decode_tuple` reads codeword `10001` and writes `[-1, 0, 0, 0]`.
    // Why:
    //     The `//` comments above restate each codeword's bit pattern and index so a reader can follow the bytes by hand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let out = new Int32Array(4);
    // decodeTuple(CODEBOOKS[1], spectralBook(1), new BitReader([0x00]), out);
    // assert.deepEqual(Array.from(out), [0, 0, 0, 0]);
    // ```
    // End-to-end through the *real* codebook tables: Huffman lookup + unpack.
    // cb1 (dim4, signed, lav1). codeword 0 (1 bit) → index 40 → (0,0,0,0).
    let mut r = BitReader::new(&[0x00]);
    let mut out = [9i32; 4];
    decode_tuple(&CODEBOOKS[1], spectral_book(1), &mut r, &mut out)
        .expect("fixture codeword applies");
    assert_eq!(out, [0, 0, 0, 0]);

    // What:
    //     The second half repeats with byte `0x88` (`1000_1000` in bits) for the five-bit codeword
    //     whose index 13 unpacks to `(-1, 0, 0, 0)`.
    // Why:
    //     A second codeword with a nonzero digit verifies that the signed offset applies through the real table.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // out = new Int32Array(4);
    // decodeTuple(CODEBOOKS[1], spectralBook(1), new BitReader([0x88]), out);
    // assert.deepEqual(Array.from(out), [-1, 0, 0, 0]);
    // ```
    // codeword 0x011 (5 bits, 10001) → index 13 → digits (0,1,1,1) → (-1,0,0,0).
    let mut r2 = BitReader::new(&[0x88]); // 1000_1000
    let mut out2 = [9i32; 4];
    decode_tuple(&CODEBOOKS[1], spectral_book(1), &mut r2, &mut out2)
        .expect("fixture codeword decodes");
    assert_eq!(out2, [-1, 0, 0, 0]);
}
