//! What:
//!     Tests that the flat spectral table and the generic Huffman decoder produce the same integers and bit positions,
//!     and that the fused decode-plus-dequantisation writes bit-identical floats to decoding integers then dequantising.
//!     Every codeword of every spectral book (1 to 11) is followed by several fixed tail patterns;
//!     a fuzz-like stream of every codeword plus pseudo-random tail bits is decoded at five scalefactors.
//! Why:
//!     The fast table is an optimisation that must not change a single sample.
//!     These two tests cover the complete codebook space rather than a fixture sample,
//!     so a wrong lane shift or table fill fails before any audio reaches a listener.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('spectral fast tables', () => {
//!   it('match the generic decode on every codeword', ...);
//!   it('fused dequant matches the two-pass path bit for bit', ...);
//! });
//! ```
#![allow(clippy::cast_possible_truncation, reason = "test data generators")]

/// What:
///     `fast_book`,
///     `decode_run`,
///     `decode_run_dequant` and `SmallPow43` are the production entry points re-exported from `spectral.rs`;
///     `BitReader` is the frame bit reader;
///     `CODEBOOKS`,
///     `decode_tuple` and `tuple_table` are the codebook metadata and generic tuple oracle;
///     `spectral_book` returns one codeword table.
/// Why:
///     The tests call the production table and run functions and compare them with the generic codebook decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fastBook, decodeRun, decodeRunDequant, SmallPow43 } from './spectral.ts';
/// import { BitReader } from '../bits.ts';
/// import { CODEBOOKS, decodeTuple, tupleTable } from '../codebook.ts';
/// import { spectralBook } from '../tables.ts';
/// ```
use super::{
    SmallPow43,
    decode_run,
    decode_run_dequant,
    fast_book,
};
use crate::bits::BitReader;
use crate::codebook::{
    CODEBOOKS,
    decode_tuple,
    tuple_table,
};
use crate::tables::spectral_book;

/// What:
///     `fast_tables_match_generic_decode` tries every codeword of every spectral book 1 to 11
///     with six fixed 32-bit tails (`0`,
///     all ones,
///     alternating bits and two sparse patterns).
///     For each `(cbn, sym, tail)` it builds the bitstream of the codeword plus the tail,
///     zero-padded,
///     decodes one tuple through `decode_run::<4 or 2>` into `got` and through
///     `crate::codebook::decode_tuple` into `want`,
///     asserts both succeed or both fail,
///     compares the integer tuples and compares the final bit positions.
///     A failure is tagged with `book {cbn} sym {sym} tail {tail:x}`.
/// Why:
///     The fast table handles a codeword and its signs only when they fit in 11 bits,
///     and falls back otherwise;
///     covering every codeword with all-ones and alternating tails reaches sign,
///     escape and long-code branches.
///     Comparing positions proves the table consumed exactly the bits the generic decoder would have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('fast tables match generic decode', () => {
///   for (let cbn = 1; cbn <= 11; cbn++) for (let sym = 0; sym < tupleTable(cbn).length; sym++)
///     for (const tail of [0, 0xFFFFFFFF, 0xA5A5A5A5, 0x5A5A5A5A, 0x0F0F0F0F, 0x80000001]) { ... }
/// });
/// ```
#[test]
#[cfg_attr(miri, ignore = "too slow to interpret")]
fn fast_tables_match_generic_decode() {
    // What:
    //     `for cbn in 1..=11u8` visits every spectral codebook number (0 is the zero codebook and never decoded).
    //     `cb`, `dim`, `book`, `fb` read its metadata, tuple size, codeword table and flat table.
    // Why:
    //     Every codebook has its own tuple size (2 or 4), signedness and escape rule,
    //     so the test must run all of them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let cbn = 1; cbn <= 11; cbn++) {
    //   const cb = CODEBOOKS[cbn], dim = cb.dim, book = spectralBook(cbn), fb = fastBook(cbn);
    // }
    // ```
    for cbn in 1..=11u8 {
        let cb = CODEBOOKS[cbn as usize];
        let dim = cb.dim as usize;
        let book = spectral_book(cbn);
        let fb = fast_book(cbn);
        // What:
        //     `for sym in 0..tuple_table(cbn).len()` visits every symbol index of this book;
        //     `book.code(sym)` returns its codeword bits and length.
        // Why:
        //     Each symbol's codeword is the prefix the bitstream builder writes next.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let sym = 0; sym < tupleTable(cbn).length; sym++) {
        //   const [code, len] = book.code(sym);
        // }
        // ```
        for sym in 0..tuple_table(cbn).len() {
            let (code, len) = book.code(sym);
            // What:
            //     `for tail in [...]` tries the six 32-bit tail patterns as the bits following the codeword.
            //     In the first pattern a `Vec<u8>` of zero/one bytes is built MSB-first from the codeword
            //     (`(0..len).rev().map(|b| ...).collect()`), then extended with the 32 tail bits,
            //     and then packed into bytes by `bytes[k / 8] |= b << (7 - k % 8)`.
            //     The byte vector has eight extra zero bytes at the end so `peek_bits` reads a full window.
            // Why:
            //     Sign bits and escapes are read from the bits after the codeword,
            //     and several tails make positive, negative, escaped and runaway paths happen.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const tail of [0, 0xFFFFFFFF, 0xA5A5A5A5, 0x5A5A5A5A, 0x0F0F0F0F, 0x80000001]) {
            //   const bits: number[] = [];
            //   for (let b = len - 1; b >= 0; b--) bits.push((code >>> b) & 1);
            //   for (let b = 31; b >= 0; b--) bits.push((tail >>> b) & 1);
            //   const bytes = new Uint8Array(Math.ceil(bits.length / 8) + 8);
            //   bits.forEach((bit, k) => { bytes[k >> 3] |= bit << (7 - (k & 7)); });
            // }
            // ```
            for tail in [
                0u32,
                0xFFFF_FFFF,
                0xA5A5_A5A5,
                0x5A5A_5A5A,
                0x0F0F_0F0F,
                0x8000_0001,
            ] {
                // What:
                //     `let mut bits: Vec<u8> = (0..len).rev().map(|b| return ((code >> b) & 1) as u8).collect();`
                //     writes the codeword MSB-first, and `bits.extend(...)` appends the 32 tail bits in the same order.
                //     `let mut bytes = vec![0u8; bits.len().div_ceil(8) + 8];` allocates the byte buffer
                //     with eight zero bytes of padding, and the loop packs each bit at `7 - k % 8` in byte `k / 8`.
                // Why:
                //     AAC reads bits most-significant-first; the padding lets a 64-bit peek read past the data safely.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const bits = [...]; const bytes = new Uint8Array((bits.length + 7) >> 3 + 8);
                // bits.forEach((bit, k) => { bytes[k >> 3] |= bit << (7 - (k & 7)); });
                // ```
                // codeword, then 32 tail bits, then zero padding.
                let mut bits: Vec<u8> = (0..len)
                    .rev()
                    .map(|b| return ((code >> b) & 1) as u8)
                    .collect();
                bits.extend((0..32).rev().map(|b| return ((tail >> b) & 1) as u8));
                let mut bytes = vec![0u8; bits.len().div_ceil(8) + 8];
                for (k, &b) in bits.iter().enumerate() {
                    bytes[k / 8] |= b << (7 - k % 8);
                }
                // What:
                //     `let mut a = BitReader::new(&bytes); let mut b = BitReader::new(&bytes);`
                //     creates two readers at position zero on the same bytes.
                //     `got` and `want` are four-element integer arrays receiving the fast and generic results.
                //     `dim == 4` selects `decode_run::<4>` on `got[..4]`, otherwise `decode_run::<2>` on `got[..2]`;
                //     `crate::codebook::decode_tuple(&cb, book, &mut b, &mut want)` decodes the same tuple generically.
                // Why:
                //     Two independent readers let the test compare both the values and how many bits each path consumed.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const a = new BitReader(bytes), b = new BitReader(bytes);
                // const got = new Int32Array(4), want = new Int32Array(4);
                // const ra = dim === 4 ? decodeRun(4, cbn, fb, a, got.subarray(0, 4)) : decodeRun(2, cbn, fb, a, got.subarray(0, 2));
                // const rb = decodeTuple(cb, book, b, want);
                // ```
                let mut a = BitReader::new(&bytes);
                let mut b = BitReader::new(&bytes);
                let mut got = [0i32; 4];
                let ra = if dim == 4 {
                    decode_run::<4>(cbn, fb, &mut a, &mut got[..4])
                } else {
                    decode_run::<2>(cbn, fb, &mut a, &mut got[..2])
                };
                let mut want = [0i32; 4];
                let rb = decode_tuple(&cb, book, &mut b, &mut want);
                // What:
                //     `assert_eq!(ra.is_ok(), rb.is_ok(), ...)` checks both paths accept or both refuse the stream;
                //     if both refused (`ra.is_err()`) the loop continues to the next tail.
                // Why:
                //     A runaway escape or truncated code may make both paths return the same error;
                //     comparing the error case's success flag keeps them aligned without needing the error text.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // assert((ra === undefined) === (rb === undefined));
                // if (ra === undefined) continue;
                // ```
                assert_eq!(ra.is_ok(), rb.is_ok(), "book {cbn} sym {sym}");
                if ra.is_err() {
                    continue; // e.g. a runaway escape: both refuse
                }
                // What:
                //     `assert_eq!(got[..dim], want[..dim], ...)` compares the integer tuples;
                //     `assert_eq!(a.position(), b.position(), ...)` compares the number of bits each path consumed.
                // Why:
                //     Equal values with different positions would desynchronise the next tuple and corrupt the band.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // assert(equal(got.subarray(0, dim), want.subarray(0, dim)));
                // assert(a.position() === b.position());
                // ```
                assert_eq!(
                    got[..dim],
                    want[..dim],
                    "book {cbn} sym {sym} tail {tail:x}"
                );
                assert_eq!(a.position(), b.position(), "book {cbn} sym {sym}");
            }
        }
    }
}

/// What:
///     `fused_dequant_matches_two_pass` checks that `decode_run_dequant` writes exactly the same `f32` bits as
///     decoding integer tuples with `decode_run` and then computing `dsp::dequant_with(pow43, q) * gain`.
///     For every spectral book it builds one bitstream of all codewords each followed by 12 pseudo-random bits,
///     then for each scalefactor in `[0, 37, 100, 163, 255]` decodes up to `4 * tuple_count` tuples
///     with both paths until the first error (the random tails desynchronise the stream),
///     comparing the success flag and every `f32`'s `to_bits()` value.
/// Why:
///     The fused path is an optimisation on the hottest spectral loop;
///     bit equality of the floats proves it cannot change a listener's sample,
///     and the five scalefactors span gains far below and above unity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('fused dequant matches the two-pass path', () => { /* stream per book, five gains */ });
/// ```
#[test]
#[cfg_attr(miri, ignore = "too slow to interpret")]
fn fused_dequant_matches_two_pass() {
    // What:
    //     `pow43 = crate::dsp::pow43_table()` is the shared `|q|^(4/3)` table
    //     and `small = SmallPow43::get()` the shared small table passed to the fused decoder.
    // Why:
    //     The two-pass oracle uses `dequant_with(pow43, q)`, while the fused path uses `small.dequant(pow43, q)`;
    //     giving both the same table makes any difference a real bug.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pow43 = pow43Table(), small = SmallPow43.get();
    // ```
    let pow43 = crate::dsp::pow43_table();
    let small = SmallPow43::get();
    // What:
    //     `for cbn in 1..=11u8` visits every spectral book, reading its metadata, tuple size, codeword table and flat table.
    // Why:
    //     Each book has its own tuple width, signedness and escape rules that the fused lane lookup and fallback must both handle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let cbn = 1; cbn <= 11; cbn++) { const cb = CODEBOOKS[cbn], dim = cb.dim, book = spectralBook(cbn), fb = fastBook(cbn); }
    // ```
    for cbn in 1..=11u8 {
        let cb = CODEBOOKS[cbn as usize];
        let dim = cb.dim as usize;
        let book = spectral_book(cbn);
        let fb = fast_book(cbn);
        // What:
        //     `let mut bits: Vec<u8> = Vec::new(); let mut seed = 0x1234_5678u32;` sets up a bit buffer and LCG state.
        //     For every symbol it appends the codeword bits MSB-first and 12 pseudo-random bits from the LCG
        //     (`seed = seed.wrapping_mul(...).wrapping_add(...)`, high bit `(seed >> 31) as u8`).
        // Why:
        //     An LCG gives a deterministic varied tail so sign bits and escapes vary without a fixture.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bits: number[] = []; let seed = 0x12345678;
        // for (let sym = 0; sym < tupleTable(cbn).length; sym++) {
        //   const [code, len] = book.code(sym);
        //   for (let b = len - 1; b >= 0; b--) bits.push((code >>> b) & 1);
        //   for (let j = 0; j < 12; j++) { seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0; bits.push(seed >>> 31); }
        // }
        // ```
        // Every codeword, each followed by 12 pseudo-random bits.
        let mut bits: Vec<u8> = Vec::new();
        let mut seed = 0x1234_5678u32;
        for sym in 0..tuple_table(cbn).len() {
            let (code, len) = book.code(sym);
            bits.extend((0..len).rev().map(|b| return ((code >> b) & 1) as u8));
            for _ in 0..12 {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                bits.push((seed >> 31) as u8);
            }
        }
        // What:
        //     The `bits` vector is packed into bytes least-significant position `7 - k % 8` in byte `k / 8`,
        //     allocated with `bits.len().div_ceil(8) + 8` so a full 64-bit peek has zero padding.
        // Why:
        //     Both paths read from the same byte buffer and must see the same bit sequence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = new Uint8Array(((bits.length + 7) >> 3) + 8);
        // bits.forEach((bit, k) => { bytes[k >> 3] |= bit << (7 - (k & 7)); });
        // ```
        let mut bytes = vec![0u8; bits.len().div_ceil(8) + 8];
        for (k, &b) in bits.iter().enumerate() {
            bytes[k / 8] |= b << (7 - k % 8);
        }
        // What:
        //     `for sf in [0, 37, 100, 163, 255]` runs the stream at five scalefactor values;
        //     `gain = crate::dsp::sf_gain(sf)` computes `2^(0.25 * (sf - 100))`.
        //     Two readers `a` and `b` start at position zero on the same bytes.
        // Why:
        //     The gain is applied after dequantisation and must not change rounding;
        //     values from 0 to 255 include tiny and huge gains where a shared multiply would show.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const sf of [0, 37, 100, 163, 255]) {
        //   const gain = sfGain(sf); const a = new BitReader(bytes), b = new BitReader(bytes);
        // }
        // ```
        for sf in [0, 37, 100, 163, 255] {
            let gain = crate::dsp::sf_gain(sf);
            let (mut a, mut b) = (BitReader::new(&bytes), BitReader::new(&bytes));
            // What:
            //     `for _ in 0..4 * tuple_table(cbn).len()` tries that many tuples;
            //     `let (mut f, mut q) = ([0f32; 4], [0i32; 4])` are the float and integer scratch tuples.
            //     `ra` calls `decode_run_dequant::<4>` or `::<2>` on `f[..dim]`,
            //     `rb` calls `decode_run::<4>` or `::<2>` on `q[..dim]`.
            // Why:
            //     Decoding both streams in lockstep lets the test stop at the same first error.
            //     A single-call slice decodes one tuple per iteration.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let n = 0; n < 4 * tupleTable(cbn).length; n++) {
            //   const f = new Float32Array(4), q = new Int32Array(4);
            //   const ra = decodeRunDequant(dim, cbn, fb, a, f.subarray(0, dim), gain, small, pow43);
            //   const rb = decodeRun(dim, cbn, fb, b, q.subarray(0, dim));
            // }
            // ```
            // Decode until the first error (the random tails desynchronise
            // the stream, which is fine: both paths must agree throughout).
            for _ in 0..4 * tuple_table(cbn).len() {
                let (mut f, mut q) = ([0f32; 4], [0i32; 4]);
                let ra = if dim == 4 {
                    decode_run_dequant::<4>(cbn, fb, &mut a, &mut f[..4], gain, small, pow43)
                } else {
                    decode_run_dequant::<2>(cbn, fb, &mut a, &mut f[..2], gain, small, pow43)
                };
                let rb = if dim == 4 {
                    decode_run::<4>(cbn, fb, &mut b, &mut q[..4])
                } else {
                    decode_run::<2>(cbn, fb, &mut b, &mut q[..2])
                };
                // What:
                //     `assert_eq!(ra.is_ok(), rb.is_ok())` checks both paths agree on success or error;
                //     `if ra.is_err() { break; }` stops the loop once the random stream desynchronises.
                // Why:
                //     A differing error flag would mean one path consumed a different number of bits.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // assert((ra === undefined) === (rb === undefined));
                // if (ra === undefined) break;
                // ```
                assert_eq!(ra.is_ok(), rb.is_ok());
                if ra.is_err() {
                    break;
                }
                // What:
                //     `for k in 0..dim` computes `want = crate::dsp::dequant_with(pow43, q[k]) * gain`
                //     and asserts `f[k].to_bits() == want.to_bits()` with book, scalefactor and integer context.
                // Why:
                //     Bit equality of every output float is the contract the fused path makes with the two-pass path.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let k = 0; k < dim; k++) assert(floatBits(f[k]) === floatBits(dequantWith(pow43, q[k]) * gain));
                // ```
                for k in 0..dim {
                    let want = crate::dsp::dequant_with(pow43, q[k]) * gain;
                    assert_eq!(
                        f[k].to_bits(),
                        want.to_bits(),
                        "book {cbn} sf {sf} q {}",
                        q[k]
                    );
                }
            }
        }
    }
}
