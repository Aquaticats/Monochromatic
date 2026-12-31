//! What:
//!     Tests for the Huffman codebook decoder in `huffman.rs`:
//!     a tiny synthetic prefix-free book decodes a bit sequence to the expected symbols,
//!     the two-level table agrees with the bit-serial scan on every codeword of every spectral and scalefactor book
//!     (including the bit position after each code),
//!     and the synthetic book's Kraft sum and prefix freedom are checked.
//! Why:
//!     The table is an optimisation over the scan,
//!     and every CAC spectral and scalefactor decode depends on it;
//!     checking every codeword of every real book with arbitrary following bits proves the table cannot mis-decode a stream.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('Huffman codebook decoder', () => {
//!   it('decodes a prefix-free sequence', ...);
//!   it('table decoder matches the bit-serial scan on every book', ...);
//! });
//! ```
#![allow(clippy::cast_possible_truncation, reason = "test data generators")]

/// What:
///     `super::*` brings `HuffBook` and the test constants into scope;
///     `Spectrum` tables come through `crate::tables::SCALEFACTOR_BOOK` and `crate::tables::spectral_book` inside the test.
/// Why:
///     The tests construct books and call both decoders;
///     the spectral books live in `crate::tables`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HuffBook } from './huffman.ts';
/// import { SCALEFACTOR_BOOK, spectralBook } from './tables.ts';
/// ```
use super::*;

/// What:
///     `TEST_CODES` is a four-symbol synthetic Huffman book's codewords:
///     `[0b0, 0b10, 0b110, 0b111]` (binary literals:
///     `0b` prefix writes bits directly).
///     `TEST_LENS` holds their bit lengths `[1, 2, 3, 3]`.
///     `&[u32]` and `&[u8]` are borrowed static slices;
///     `static` gives them program lifetime so `HuffBook::new` can borrow them.
/// Why:
///     A tiny known book lets the tests verify bit order and returns without depending on the large standard tables,
///     while the table is still a legal complete prefix code (Kraft sum 1).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TEST_CODES = [0b0, 0b10, 0b110, 0b111];
/// const TEST_LENS = [1, 2, 3, 3];
/// ```
// A tiny prefix-free book: index 0→"0", 1→"10", 2→"110", 3→"111".
static TEST_CODES: &[u32] = &[0b0, 0b10, 0b110, 0b111];
static TEST_LENS: &[u8] = &[1, 2, 3, 3];

/// What:
///     `decodes_prefix_free_sequence` decodes the bit sequence `0 10 110 111 0` from bytes `0x5B 0x80`:
///     the five codes concatenate to `0101_1011 10....` = `0x5B 0x80` with zero padding.
///     It creates `book = HuffBook::new(TEST_CODES, TEST_LENS)`,
///     a reader on those bytes,
///     decodes five symbols with `book.decode(&mut r)` (each expected to succeed)
///     and asserts the indices are `[0, 1, 2, 3, 0]`.
/// Why:
///     This hand-written bit sequence crosses all four code lengths and a return to the shortest code,
///     so a wrong bit order or skip length fails it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const book = new HuffBook(TEST_CODES, TEST_LENS);
/// const r = new BitReader(new Uint8Array([0x5B, 0x80]));
/// assert.deepEqual(Array.from({ length: 5 }, () => book.decode(r)), [0, 1, 2, 3, 0]);
/// ```
#[test]
fn decodes_prefix_free_sequence() {
    // What:
    //     `let book = HuffBook::new(TEST_CODES, TEST_LENS);` builds the synthetic codebook;
    //     `let mut r = BitReader::new(&[0x5B, 0x80]);` positions a reader over the packed bits.
    // Why:
    //     Both decoders and the bit reader need to start from the same bytes for the hand-checked sequence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const book = new HuffBook(TEST_CODES, TEST_LENS);
    // const r = new BitReader([0x5B, 0x80]);
    // ```
    let book = HuffBook::new(TEST_CODES, TEST_LENS);
    // What:
    //     `let mut r = BitReader::new(&[0x5B, 0x80]);` creates the bit reader at bit zero.
    // Why:
    //     The stream `0 10 110 111 0` packs into these two bytes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const r = new BitReader([0x5B, 0x80]);
    // ```
    // Stream 0 10 110 111 0 → indices 0 1 2 3 0
    // bits: 0 10 110 111 0 → 0101 1011 10.. = 0x5B 0x80
    let mut r = BitReader::new(&[0x5B, 0x80]);
    // What:
    //     `let got: Vec<u16> = (0..5).map(|_| return book.decode(&mut r).expect("fixture codeword decodes")).collect();`
    //     decodes five codewords, unwrapping each result with a message if the fixture is malformed,
    //     and collects them into a `Vec<u16>` of symbol indices.
    // Why:
    //     The five symbols exhaust the hand-packed bytes and let one assertion compare the whole sequence.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const got = Array.from({ length: 5 }, () => book.decode(r));
    // ```
    let got: Vec<u16> = (0..5)
        .map(|_| return book.decode(&mut r).expect("fixture codeword decodes"))
        .collect();
    // What:
    //     `assert_eq!(got, vec![0, 1, 2, 3, 0]);` compares the decoded indices with the expected sequence.
    // Why:
    //     The sequence 0, 1, 2, 3, 0 crosses each code length and returns to the one-bit code,
    //     which catches a wrong skip length after a longer code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert.deepEqual(got, [0, 1, 2, 3, 0]);
    // ```
    assert_eq!(got, vec![0, 1, 2, 3, 0]);
}

/// What:
///     `lut_matches_scan_on_every_book` checks the table decoder agrees with the bit-serial scan
///     for every codeword of the scalefactor book and every spectral book 1 to 11,
///     each followed by 23 alternating tail bits (`k % 3 == 0` makes ones):
///     for each `(code, len)` in a book,
///     it builds the bit vector of the code MSB-first plus the tail,
///     packs them into bytes with one extra zero byte,
///     creates two readers on the same bytes,
///     decodes with `book.decode` and `book.decode_scan`,
///     asserts both return the symbol index `i as u16`,
///     and asserts both readers end at the same bit position.
/// Why:
///     A wrong table entry could still decode the exact codeword but consume a wrong number of bits or fail on a tail;
///     comparing positions after each code catches both value and alignment errors across the standard's real tables.
///     The `#[cfg_attr(miri, ignore = ...)]` skips it under Miri because interpreting every codeword takes minutes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const book of allBooks()) for (let i = 0; i < book.count(); i++) {
///   const bytes = packBits(book.code(i), tailBits);
///   const a = new BitReader(bytes), b = new BitReader(bytes);
///   assert(book.decode(a) === i && book.decodeScan(b) === i && a.position() === b.position());
/// }
/// ```
#[test]
#[cfg_attr(miri, ignore = "too slow to interpret: over 2 minutes under Miri")]
fn lut_matches_scan_on_every_book() {
    // What:
    //     `let mut books: Vec<&HuffBook> = vec![&crate::tables::SCALEFACTOR_BOOK];` starts a list of borrowed books
    //     with the scalefactor book; `for cb in 1..=11u8 { books.push(crate::tables::spectral_book(cb)); }`
    //     appends every spectral book as a `&'static HuffBook`.
    // Why:
    //     `Vec<&HuffBook>` lets one loop walk the scalefactor book and all eleven spectral books with uniform access.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const books = [SCALEFACTOR_BOOK, ...Array.from({ length: 11 }, (_, k) => spectralBook(k + 1))];
    // ```
    let mut books: Vec<&HuffBook> = vec![&crate::tables::SCALEFACTOR_BOOK];
    // What:
    //     `for cb in 1..=11u8` appends the eleven spectral books to the vector.
    // Why:
    //     The spectral codebooks are indexed 1 to 11; book 0 is the zero codebook with no codewords.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let cb = 1; cb <= 11; cb++) books.push(spectralBook(cb));
    // ```
    for cb in 1..=11u8 {
        books.push(crate::tables::spectral_book(cb));
    }
    // What:
    //     `for book in books` visits each borrowed codebook; `for i in 0..book.count()` visits every symbol index;
    //     `let (code, len) = book.code(i);` reads its codeword and length.
    // Why:
    //     Every symbol of every real book must decode identically by both routes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const book of books) for (let i = 0; i < book.count(); i++) {
    //   const [code, len] = book.code(i);
    // }
    // ```
    for book in books {
        for i in 0..book.count() {
            let (code, len) = book.code(i);
            // What:
            //     `let mut bitsv: Vec<u8> = (0..len).rev().map(|b| return ((code >> b) & 1) as u8).collect();`
            //     writes the codeword bits MSB-first into a byte vector of 0/1 values;
            //     `bitsv.extend((0..23).map(|k| return u8::from(k % 3 == 0)));` appends 23 tail bits.
            //     `let mut bytes = vec![0u8; bitsv.len().div_ceil(8) + 1];` allocates the packed bytes plus zero padding,
            //     and the loop ORs each bit into position `7 - k % 8` of byte `k / 8`.
            // Why:
            //     Both decoders need the same bytes; the tail exercises sign and escape bits in the spectral decoder,
            //     and the extra zero byte lets a 64-bit peek read past the final bit safely.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const bits = [];
            // for (let b = len - 1; b >= 0; b--) bits.push((code >>> b) & 1);
            // for (let k = 0; k < 23; k++) bits.push(k % 3 === 0 ? 1 : 0);
            // const bytes = new Uint8Array(Math.ceil(bits.length / 8) + 1);
            // bits.forEach((bit, k) => { bytes[k >> 3] |= bit << (7 - (k & 7)); });
            // ```
            // codeword, then a tail of alternating bits, MSB-first into bytes.
            let mut bitsv: Vec<u8> = (0..len)
                .rev()
                .map(|b| return ((code >> b) & 1) as u8)
                .collect();
            bitsv.extend((0..23).map(|k| return u8::from(k % 3 == 0)));
            let mut bytes = vec![0u8; bitsv.len().div_ceil(8) + 1];
            for (k, &b) in bitsv.iter().enumerate() {
                bytes[k / 8] |= b << (7 - k % 8);
            }
            // What:
            //     `let mut a = BitReader::new(&bytes); let mut b = BitReader::new(&bytes);` creates two readers on the bytes;
            //     `assert_eq!(book.decode(&mut a).expect(...), i as u16)` checks the table decoder returns symbol `i`;
            //     `assert_eq!(book.decode_scan(&mut b).expect(...), i as u16)` checks the scan returns the same;
            //     `assert_eq!(a.position(), b.position())` checks both consumed the same number of bits.
            // Why:
            //     Equal symbol indices plus equal positions prove the table is functionally the scan for this code.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const a = new BitReader(bytes), b = new BitReader(bytes);
            // assert(book.decode(a) === i);
            // assert(book.decodeScan(b) === i);
            // assert(a.position() === b.position());
            // ```
            let mut a = BitReader::new(&bytes);
            let mut b = BitReader::new(&bytes);
            assert_eq!(
                book.decode(&mut a).expect("fixture codeword decodes"),
                i as u16
            );
            assert_eq!(
                book.decode_scan(&mut b).expect("fixture codeword decodes"),
                i as u16
            );
            assert_eq!(a.position(), b.position());
        }
    }
}

/// What:
///     `structural_helpers` checks the two structural predicates on the synthetic book:
///     `book.kraft_sum()` is within `1e-12` of 1.0 (a complete prefix code's code space),
///     and `book.is_prefix_free()` is `true`.
/// Why:
///     These helpers are the ones the codebook table tests use to validate the transcribed standard tables;
///     running them on a small known-good book confirms they accept a valid complete code before trusting a failure on a big one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const book = new HuffBook(TEST_CODES, TEST_LENS);
/// assert(Math.abs(book.kraftSum() - 1.0) < 1e-12);
/// assert(book.isPrefixFree());
/// ```
#[test]
fn structural_helpers() {
    // What:
    //     `let book = HuffBook::new(TEST_CODES, TEST_LENS);` reconstructs the four-symbol book for the predicate checks.
    // Why:
    //     Each test builds its own `HuffBook` so `OnceLock` and its tables start empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const book = new HuffBook(TEST_CODES, TEST_LENS);
    // ```
    let book = HuffBook::new(TEST_CODES, TEST_LENS);
    // What:
    //     `assert!((book.kraft_sum() - 1.0).abs() < 1e-12);` checks the Kraft sum is 1 within floating tolerance;
    //     `assert!(book.is_prefix_free());` checks no code is a prefix of another.
    // Why:
    //     The four codes `0`, `10`, `110`, `111` are a complete prefix code, so both checks must pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // assert(Math.abs(book.kraftSum() - 1.0) < 1e-12);
    // assert(book.isPrefixFree());
    // ```
    assert!((book.kraft_sum() - 1.0).abs() < 1e-12);
    assert!(book.is_prefix_free());
}
