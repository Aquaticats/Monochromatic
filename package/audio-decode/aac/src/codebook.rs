//! What:
//!     AAC spectral Huffman codebook metadata and the index-to-coefficient decode
//!     (ISO/IEC 14496-3 section 4.6.3,
//!     Tables 4.A.2 to 4.A.13).
//!     Each codebook decodes a Huffman symbol index into a 2- or 4-tuple of quantized spectral coefficients:
//!     for example book 5 has 2 values,
//!     signed,
//!     largest magnitude 4,
//!     and modulus `2 * 4 + 1 = 9`;
//!     symbol index 56 is `56 = 6 * 9 + 2`,
//!     so its digits are `(6, 2)` and offsetting by -4 gives `(2, -2)`.
//!     This module owns the logic independent of the raw codeword tables:
//!     unpacking an index into base-`modulo` digits,
//!     applying sign bits for the unsigned books,
//!     and the book-11 escape sequence.
//!     The codeword tables themselves (`HuffBook` per codebook) are fixed standard data in `tables.rs`.
//! Why:
//!     Turning a matched codeword into the right quantized integers is the first step of AAC decoding;
//!     a wrong modulus,
//!     sign order or escape replacement shifts the whole spectrum and is audible immediately.
//!     The fast tuple table in `spectral_fast_table.rs` is precomputed from this module's rules,
//!     and the tests compare it against the digit-by-digit decode here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Codebook = { dim: number; unsigned: boolean; lav: number; esc: boolean };
//! export const CODEBOOKS: Codebook[12];
//! export function tupleTable(codebook: number): Int8Array[];
//! export function finishTuple(cb: Codebook, r: BitReader, out: Int32Array): void;
//! ```

// Untrusted input: narrowing casts are lint-enforced here (H-17).
#![warn(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]

/// What:
///     `BitReader` reads bits MSB-first from the compressed frame and checks bounds.
/// Why:
///     `finish_tuple` reads sign bits and `read_escape` reads the escape code through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BitReader } from './bits.ts';
/// ```
use crate::bits::BitReader;
/// What:
///     `HuffBook` is the two-level Huffman codebook type used only by the test-only `decode_tuple` oracle;
///     the `#[cfg(test)]` attribute compiles this import out of release builds.
/// Why:
///     `decode_tuple` names `&HuffBook` in its signature,
///     so the import is needed whenever tests are built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HuffBook } from './huffman.ts';
/// ```
#[cfg(test)]
use crate::huffman::HuffBook;
/// What:
///     `Error` is this package's error enum whose `invalid` constructor marks corrupt input;
///     `Result<T>` is the alias `Result<T, Error>`.
/// Why:
///     Every function in this module can meet a truncated bitstream or a runaway escape
///     and returns one of these errors so the decoder can reject the packet without panicking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Error, Result } from './error.ts';
/// ```
use crate::{
    Error,
    Result,
};

/// What:
///     `Codebook` describes one spectral Huffman codebook's row in the standard's table:
///     `dim` is how many coefficients one symbol decodes into (`u8`:
///     8-bit unsigned integer,
///     chosen because the value 2 or 4 fits a byte;
///     siblings `u16` and `usize` are wider and would widen the struct),
///     `unsigned` is `true` for magnitude-only books whose nonzero values each read a sign bit,
///     `lav` is the largest directly coded magnitude (0 to 16),
///     and `esc` is `true` for book 11,
///     which replaces magnitudes equal to `lav` with an escape sequence.
///     `#[derive(Debug, Clone, Copy)]` generates printing,
///     deep copy and cheap bit copy:
///     `Copy` is why a `Codebook` can be passed by value into the hot loops without moving ownership.
/// Why:
///     Decoding needs all four properties together,
///     and one small `Copy` struct keeps them in a register-friendly value.
///     The four fields are read together by both the digit unpacker and the fast table builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Codebook = { dim: number; unsigned: boolean; lav: number; esc: boolean };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Codebook {
    /// What:
    ///     `dim: u8` is the tuple size decoded per codeword:
    ///     4 for books 1 to 4,
    ///     2 for books 5 to 11,
    ///     and 0 for the zero book.
    ///     `u8` holds 0 to 255;
    ///     its siblings `u16`,
    ///     `u32` and `usize` are wider than a two-bit field.
    /// Why:
    ///     The unpacker runs `dim` digits and the tuple table has `modulo^dim` entries;
    ///     a byte is enough and keeps the row small.
    pub dim: u8,
    /// What:
    ///     `unsigned: bool` is `true` when the codeword carries magnitudes only and each nonzero result
    ///     is followed by a sign bit in the stream;
    ///     `false` for signed books whose digits already encode the sign.
    ///     `bool` is a one-byte true/false value with no TS surprises.
    /// Why:
    ///     The sign step and the modulus (`lav + 1` vs `2 * lav + 1`) both depend on it.
    pub unsigned: bool,
    /// What:
    ///     `lav: u8` is the largest absolute value the book codes directly (for example 4 in book 5,
    ///     16 in book 11);
    ///     escapes for book 11 may exceed it.
    ///     `u8` holds 0 to 16;
    ///     its siblings `u16` and `usize` are wider.
    /// Why:
    ///     The modulus and the signed-book offset use `lav`,
    ///     and the escape replacement compares magnitudes to it.
    pub lav: u8,
    /// What:
    ///     `esc: bool` is `true` only for book 11,
    ///     whose magnitude `lav` (16) is replaced by a variable-length escape value.
    /// Why:
    ///     Only book 11 reads escape bits after the sign bits;
    ///     the flag keeps that check from running for other books.
    pub esc: bool,
}

/// What:
///     `CODEBOOKS` is the 12-row properties table indexed by codebook number 0 to 11,
///     transcribed from ISO/IEC 14496-3 Table 4.6.3 (the spectral Huffman codebooks):
///     row 0 is `ZERO_HCB` (a special marker,
///     never used as a Huffman book),
///     rows 1 to 4 are four-value books with signed or unsigned pairs (books 1 and 2 signed with lav 1,
///     books 3 and 4 unsigned with lav 2),
///     rows 5 and 6 are two-value signed books with lav 4,
///     rows 7 and 8 two-value unsigned books with lav 7,
///     rows 9 and 10 two-value unsigned books with lav 12,
///     and row 11 a two-value unsigned book with lav 16 and escapes.
///     `[Codebook; 12]` is a fixed array of twelve `Copy` rows,
///     the sibling of `Vec<Codebook>` (growable heap) and `&[Codebook]` (borrowed).
/// Why:
///     The number of spectral codebooks is fixed by the standard at twelve;
///     a compile-time array indexed by codebook number avoids a map and bounds the lookup to exactly the legal books.
///     Each row's four numbers are the standard's Table 4.6.3 values,
///     and every decoder must agree on them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CODEBOOKS: Codebook[] = [
///   /* 0 */ { dim: 0, unsigned: false, lav: 0, esc: false },
///   /* 1 */ { dim: 4, unsigned: false, lav: 1, esc: false },
///   /* 2 */ { dim: 4, unsigned: false, lav: 1, esc: false },
///   /* 3 */ { dim: 4, unsigned: true,  lav: 2, esc: false },
///   /* 4 */ { dim: 4, unsigned: true,  lav: 2, esc: false },
///   /* 5 */ { dim: 2, unsigned: false, lav: 4, esc: false },
///   /* 6 */ { dim: 2, unsigned: false, lav: 4, esc: false },
///   /* 7 */ { dim: 2, unsigned: true,  lav: 7, esc: false },
///   /* 8 */ { dim: 2, unsigned: true,  lav: 7, esc: false },
///   /* 9 */ { dim: 2, unsigned: true,  lav: 12, esc: false },
///   /* 10 */ { dim: 2, unsigned: true, lav: 12, esc: false },
///   /* 11 */ { dim: 2, unsigned: true, lav: 16, esc: true },
/// ];
/// ```
pub const CODEBOOKS: [Codebook; 12] = [
    // What:
    //     Row 0 is `ZERO_HCB`: no coefficients are coded for a zero band, so it has dim 0 and no values.
    // Why:
    //     Keeping a placeholder row at index 0 lets code index `CODEBOOKS[cb]` directly for every marker codebook.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { dim: 0, unsigned: false, lav: 0, esc: false }, // 0 ZERO
    // ```
    Codebook {
        dim: 0,
        unsigned: false,
        lav: 0,
        esc: false,
    }, // 0 ZERO
    // What:
    //     Row 1 is spectral book 1: four signed values of magnitude at most 1 (value -1, 0 or 1 each).
    // Why:
    //     Same metadata as book 2; two books with identical range but different codeword tables let the encoder pick cheaper codes per band.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { dim: 4, unsigned: false, lav: 1, esc: false }, // 1
    // ```
    Codebook {
        dim: 4,
        unsigned: false,
        lav: 1,
        esc: false,
    }, // 1
    // What:
    //     Row 2 is spectral book 2: four signed values with lav 1, same range as book 1 with another codeword table.
    // Why:
    //     Pairs of codebooks with equal range (1/2, 3/4, 5/6, 7/8, 9/10) let an encoder adapt probabilities.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { dim: 4, unsigned: false, lav: 1, esc: false }, // 2
    // ```
    Codebook {
        dim: 4,
        unsigned: false,
        lav: 1,
        esc: false,
    }, // 2
    // What:
    //     Row 3 is spectral book 3: four unsigned magnitudes up to 2, each nonzero value followed by a sign bit.
    // Why:
    //     Magnitude-only coding shrinks the codeword table when signs are equally likely, and lav 2 covers values -2 to 2.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { dim: 4, unsigned: true, lav: 2, esc: false }, // 3
    // ```
    Codebook {
        dim: 4,
        unsigned: true,
        lav: 2,
        esc: false,
    }, // 3
    // What:
    //     Row 4 is spectral book 4: four unsigned magnitudes up to 2, the alternate table to book 3.
    // Why:
    //     Same range as book 3 with a different Huffman distribution for varying coefficients.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { dim: 4, unsigned: true, lav: 2, esc: false }, // 4
    // ```
    Codebook {
        dim: 4,
        unsigned: true,
        lav: 2,
        esc: false,
    }, // 4
    // What:
    //     Row 5 is spectral book 5: two signed values with lav 4 (values -4 to 4), modulus `2 * 4 + 1 = 9`.
    // Why:
    //     Pair books code higher amplitudes with shorter bands; signed digits carry the sign inside the symbol index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { dim: 2, unsigned: false, lav: 4, esc: false }, // 5
    // ```
    Codebook {
        dim: 2,
        unsigned: false,
        lav: 4,
        esc: false,
    }, // 5
    // What:
    //     Row 6 is spectral book 6: two signed values with lav 4, the alternate table to book 5.
    // Why:
    //     Same range as book 5 with a different probability model.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { dim: 2, unsigned: false, lav: 4, esc: false }, // 6
    // ```
    Codebook {
        dim: 2,
        unsigned: false,
        lav: 4,
        esc: false,
    }, // 6
    // What:
    //     Row 7 is spectral book 7: two unsigned magnitudes up to 7 (modulus 8), each nonzero read with a sign bit.
    // Why:
    //     Books 7 and 8 cover mid amplitudes without paying symbol space for signs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { dim: 2, unsigned: true, lav: 7, esc: false }, // 7
    // ```
    Codebook {
        dim: 2,
        unsigned: true,
        lav: 7,
        esc: false,
    }, // 7
    // What:
    //     Row 8 is spectral book 8: two unsigned magnitudes up to 7, the alternate table to book 7.
    // Why:
    //     Same range as book 7 with a second codeword distribution.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { dim: 2, unsigned: true, lav: 7, esc: false }, // 8
    // ```
    Codebook {
        dim: 2,
        unsigned: true,
        lav: 7,
        esc: false,
    }, // 8
    // What:
    //     Row 9 is spectral book 9: two unsigned magnitudes up to 12 (modulus 13), with sign bits.
    // Why:
    //     Higher energy bands need magnitudes up to 12; this book pairs with book 10 for probability choice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { dim: 2, unsigned: true, lav: 12, esc: false }, // 9
    // ```
    Codebook {
        dim: 2,
        unsigned: true,
        lav: 12,
        esc: false,
    }, // 9
    // What:
    //     Row 10 is spectral book 10: two unsigned magnitudes up to 12, the alternate table to book 9.
    // Why:
    //     Same range as book 9 with a second distribution.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { dim: 2, unsigned: true, lav: 12, esc: false }, // 10
    // ```
    Codebook {
        dim: 2,
        unsigned: true,
        lav: 12,
        esc: false,
    }, // 10
    // What:
    //     Row 11 is spectral book 11: two unsigned values with lav 16 (modulus 17) and escapes enabled.
    //     Magnitudes below 16 are coded directly; a magnitude of 16 is a marker followed by the escape sequence.
    // Why:
    //     The loudest bands need magnitudes far above 16, and escape coding keeps the table at 289 symbols.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { dim: 2, unsigned: true, lav: 16, esc: true }, // 11
    // ```
    Codebook {
        dim: 2,
        unsigned: true,
        lav: 16,
        esc: true,
    }, // 11
];

/// What:
///     `ZERO_HCB = 0` is the codebook number that marks a band with no coded spectral values;
///     `NOISE_HCB = 13` marks perceptual noise substitution (PNS,
///     random noise generated instead of coefficients);
///     `INTENSITY_HCB2 = 14` and `INTENSITY_HCB = 15` mark intensity-stereo bands whose right-channel coefficients come from the left channel.
///     All four are `u8`,
///     the codebook number type;
///     its siblings `u16` and `usize` are wider than the 4-bit field in the stream.
/// Why:
///     A spectral band carries a 4-bit codebook number 0 to 15 in the stream:
///     values 1 to 11 index `CODEBOOKS`,
///     while 0 and 12 to 15 are special markers tools interpret.
///     Naming them keeps `channel.rs` and `decode/mod.rs` free of unexplained numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ZERO_HCB = 0, NOISE_HCB = 13, INTENSITY_HCB2 = 14, INTENSITY_HCB = 15;
/// ```
pub const ZERO_HCB: u8 = 0;
/// What:
///     `NOISE_HCB = 13` is the codebook number that marks a perceptual noise substitution band.
/// Why:
///     The channel decoder fills those bands with pseudo-random noise from a known generator instead of Huffman-decoded coefficients.
pub const NOISE_HCB: u8 = 13;
/// What:
///     `INTENSITY_HCB2 = 14` is the first of the two intensity-stereo codebook markers,
///     marking bands where the right channel's coefficients are scaled copies of the left channel's.
/// Why:
///     Intensity stereo can start at either of two ratio conventions;
///     the channel decoder checks both markers.
pub const INTENSITY_HCB2: u8 = 14;
/// What:
///     `INTENSITY_HCB = 15` is the second intensity-stereo codebook marker,
///     beside `INTENSITY_HCB2`.
/// Why:
///     Together with 14 it covers the two sign-flipped intensity ratio conventions of the standard.
pub const INTENSITY_HCB: u8 = 15;

/// What:
///     `decode_tuple(cb, book, r, out)` is the test-only generic decoder of one codeword:
///     it calls `book.decode(r)` to get the symbol index and then `apply_index(cb, idx, r, out)` to unpack it,
///     returning a `Result<()>`.
///     It is the oracle `spectral_tests.rs` compares the fast table against.
///     The `#[allow(clippy::trivially_copy_pass_by_ref)]` keeps the 4-byte `Codebook` passed by reference
///     because a measurement showed passing it by value cost extra instructions in the inlined loops.
/// Why:
///     Keeping the codeword-lookup-plus-unpack path as one call gives tests a direct reference implementation
///     of exactly what a codeword should produce.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeTuple(cb: Codebook, book: HuffBook, r: BitReader, out: Int32Array): void {
///   const idx = book.decode(r);
///   applyIndex(cb, idx, r, out);
/// }
/// ```
#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "measured: passing the 4-byte Codebook by value cost +0.7% encode / +1.4% decode instructions in the inlined hot loops"
)]
#[cfg(test)]
pub fn decode_tuple(
    cb: &Codebook,
    book: &HuffBook,
    r: &mut BitReader,
    out: &mut [i32],
) -> Result<()> {
    // What:
    //     `let idx = book.decode(r)?;` reads the next codeword and gets its symbol index, propagating a truncated-stream error;
    //     `return apply_index(cb, idx, r, out);` unpacks that index and returns the result.
    // Why:
    //     This separates codeword lookup from coefficient unpacking for tests while still driving both in the real order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const idx = book.decode(r);
    // return applyIndex(cb, idx, r, out);
    // ```
    let idx = book.decode(r)?;
    return apply_index(cb, idx, r, out);
}

/// What:
///     `apply_index(cb, idx, r, out)` turns symbol index `idx` (`u16`,
///     16-bit unsigned integer,
///     sibling of `u32` and `usize`;
///     a spectral symbol index is below 289 so 16 bits are enough) into the first `cb.dim` signed coefficients in `out`.
///     `modulo` is `lav + 1` for unsigned books (magnitudes 0 to lav) or `2 * lav + 1` for signed books (values -lav to lav).
///     `let mut v = u32::from(idx)` and `digits = [0u32; 4]`:
///     `for d in (0..dim).rev()` fills the digits from the last to the first (`digits[d] = v % modulo; v /= modulo;`),
///     which puts the most significant base-`modulo` digit in slot 0.
///     Then `for i in 0..dim` writes each digit to `out[i]`:
///     unsigned books keep the digit,
///     signed books subtract `lav` so the range becomes `-lav..=lav`.
///     `finish_tuple(cb, r, out)` then applies sign bits and escapes.
/// Why:
///     The standard defines the symbol index as the base-`modulo` number formed by the tuple's digits;
///     unpacking in this direction reproduces the tuple exactly,
///     and tests call this function directly with explicit indices.
///     The `#[allow(clippy::cast_possible_wrap)]` notes the deliberate signed offset cast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function applyIndex(cb: Codebook, idx: number, r: BitReader, out: Int32Array): void {
///   const dim = cb.dim, modulo = cb.unsigned ? cb.lav + 1 : 2 * cb.lav + 1;
///   let v = idx;
///   const digits = [0, 0, 0, 0];
///   for (let d = dim - 1; d >= 0; d--) { digits[d] = v % modulo; v = Math.floor(v / modulo); }
///   for (let i = 0; i < dim; i++) out[i] = cb.unsigned ? digits[i] : digits[i] - cb.lav;
///   finishTuple(cb, r, out);
/// }
/// ```
#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "measured: passing the 4-byte Codebook by value cost +0.7% encode / +1.4% decode instructions in the inlined hot loops"
)]
#[cfg(test)]
#[allow(
    clippy::cast_possible_wrap,
    reason = "test oracle: digits are below the codebook modulus (<= 17)"
)]
pub fn apply_index(
    cb: &Codebook,
    idx: u16,
    r: &mut BitReader,
    out: &mut [i32],
) -> Result<()> {
    // What:
    //     `let dim = cb.dim as usize;` widens the tuple size for indexing,
    //     and `let modulo = if cb.unsigned { u32::from(cb.lav) + 1 } else { 2 * u32::from(cb.lav) + 1 };`
    //     computes the base of the digit system: one more than lav for magnitudes, twice lav plus one for signed values.
    //     `u32` conversion gives the arithmetic enough width for small lav and its divisions.
    // Why:
    //     The digit base is the only place signedness changes the unpacking; computing it once selects both loops' range.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dim = cb.dim as number;
    // const modulo = cb.unsigned ? cb.lav + 1 : 2 * cb.lav + 1;
    // ```
    let dim = cb.dim as usize;
    let modulo = if cb.unsigned {
        u32::from(cb.lav) + 1
    } else {
        2 * u32::from(cb.lav) + 1
    };
    // What:
    //     `let mut v = u32::from(idx);` copies the symbol index into a working `u32`,
    //     and `let mut digits = [0u32; 4];` starts the four-element digit array.
    // Why:
    //     The loop divides `v` down by `modulo`; a temporary avoids mutating the caller's index value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let v = idx;
    // const digits = [0, 0, 0, 0];
    // ```
    let mut v = u32::from(idx);
    let mut digits = [0u32; 4];
    // What:
    //     `for d in (0..dim).rev()` visits slots from last to first:
    //     `digits[d] = v % modulo;` takes the least significant digit for the last slot;
    //     `v /= modulo;` shifts the remaining number down.
    //     The next comment line restates that digits fill from the last slot so the first slot ends most significant.
    // Why:
    //     Reading the remainder places the lowest-order digit last, matching the standard's tuple ordering.
    // Gotcha:
    //     For a signed book the digits are stored unsigned here and offset by -lav in the next loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let d = dim - 1; d >= 0; d--) { digits[d] = v % modulo; v = Math.floor(v / modulo); }
    // ```
    // Unpack the Huffman index into `dim` base-`modulo` digits (MSB first).
    for d in (0..dim).rev() {
        digits[d] = v % modulo;
        v /= modulo;
    }

    // What:
    //     `for i in 0..dim` writes each digit to `out[i]`: unsigned books copy the digit as `i32`,
    //     signed books write `digits[i] as i32 - i32::from(cb.lav)`, shifting the digit range down by lav.
    // Why:
    //     The signed books encode a value as its magnitude plus lav in base `2 * lav + 1`,
    //     so the offset turns 0..2*lav into -lav..+lav; the unsigned books encode magnitudes directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < dim; i++) out[i] = cb.unsigned ? digits[i] : digits[i] - cb.lav;
    // ```
    // Map digits to coefficients (signed books offset by -lav).
    for i in 0..dim {
        out[i] = if cb.unsigned {
            digits[i] as i32
        } else {
            digits[i] as i32 - i32::from(cb.lav)
        };
    }

    // What:
    //     `return finish_tuple(cb, r, out);` completes the tuple by reading sign bits and escapes and returns its result.
    // Why:
    //     Unpacking gives magnitudes; the following stream bits decide signs and escaped values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return finishTuple(cb, r, out);
    // ```
    return finish_tuple(cb, r, out);
}

/// What:
///     `tuple_table(cbn)` returns the process-wide unpacked tuple for every symbol index of spectral book `cbn` (1 to 11):
///     an array of `[i8; 4]` digit tuples (`i8` is an 8-bit signed integer holding -16 to 16;
///     its siblings `i32` (32-bit) and `u8` (unsigned) would be wider or misrepresent negatives).
///     The table is built once per codebook by `build_tuple_table` and stored in one of twelve `OnceLock` slots `T`;
///     the slot is initialized with `BUILDERS[cbn]`,
///     a table of twelve no-argument builder functions,
///     so `OnceLock::get_or_init` receives a named function path rather than a closure.
///     `return` hands the shared slice back for the process lifetime.
/// Why:
///     The generic decoder and the fast table builder look tuples up by symbol index instead of dividing the index
///     into digits for every codeword;
///     building once per book makes that lookup a pointer plus index.
///     The `Vec<[i8; 4]>` owns the rows,
///     and `&'static [[i8; 4]]` borrows them for the process lifetime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const T: Array<{ value?: Int8Array[] }> = Array.from({ length: 12 }, () => ({}));
/// export function tupleTable(cbn: number): Int8Array[] {
///   if (!T[cbn].value) T[cbn].value = BUILDERS[cbn]();
///   return T[cbn].value!;
/// }
/// ```
pub fn tuple_table(cbn: u8) -> &'static [[i8; 4]] {
    /// What:
    ///     `T` is the array of twelve process-wide `OnceLock` slots,
    ///     one per codebook number,
    ///     each holding that book's unpacked tuple rows after first use.
    /// Why:
    ///     One shared copy per codebook serves every decode without rebuilding the rows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static const T = Array.from({ length: 12 }, () => new OnceLock<Int8Array[]>());
    /// ```
    static T: [std::sync::OnceLock<Vec<[i8; 4]>>; 12] = [const { std::sync::OnceLock::new() }; 12];
    /// What:
    ///     `BUILDERS` is a fixed array of twelve function pointers `fn() -> Vec<[i8; 4]>`:
    ///     entry `i` is `build_tuple_table_for::<i>`,
    ///     the builder for codebook number `i`.
    ///     `fn() -> Vec<[i8; 4]>` is a plain function pointer type;
    ///     `[T; 12]` is a compile-time array,
    ///     the sibling of `Vec<T>` and `&[T]`.
    /// Why:
    ///     `OnceLock::get_or_init` requires an `FnOnce() -> Vec<[i8; 4]>` with no arguments;
    ///     a function pointer implements that trait without capturing anything;
    ///     indexing the array by `cbn` selects the builder for that codebook,
    ///     with no branch or closure allocation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static const BUILDERS: Array<() => Int8Array[]> = [() => buildFor(0), /* ... */, () => buildFor(11)];
    /// ```
    static BUILDERS: [fn() -> Vec<[i8; 4]>; 12] = [
        build_tuple_table_for::<0>,
        build_tuple_table_for::<1>,
        build_tuple_table_for::<2>,
        build_tuple_table_for::<3>,
        build_tuple_table_for::<4>,
        build_tuple_table_for::<5>,
        build_tuple_table_for::<6>,
        build_tuple_table_for::<7>,
        build_tuple_table_for::<8>,
        build_tuple_table_for::<9>,
        build_tuple_table_for::<10>,
        build_tuple_table_for::<11>,
    ];
    // What:
    //     `if let Some(rows) = slot.get() { return rows; }` takes the already-built table in one atomic read;
    //     otherwise `return slot.get_or_init(BUILDERS[cbn as usize]);` calls this codebook's named builder once.
    // Why:
    //     The check keeps the hot path to a single atomic load without even touching the function-pointer array;
    //     the cold path still uses `get_or_init` so a race cannot build twice into the stored slot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows = slot.value;
    // if (rows) return rows;
    // return slot.getOrInit(BUILDERS[cbn]);
    // ```
    let slot = &T[cbn as usize];
    if let Some(rows) = slot.get() {
        return rows;
    }
    return slot.get_or_init(BUILDERS[cbn as usize]);
}

/// What:
///     `build_tuple_table_for<const CBN: u8>() -> Vec<[i8; 4]>` is the no-argument builder for codebook `CBN`,
///     used as an entry of `BUILDERS`.
///     `CBN` is a const generic parameter fixed at compile time,
///     so `build_tuple_table_for::<5>` and `build_tuple_table_for::<11>` are distinct function items,
///     each with its codebook number baked in.
/// Why:
///     `OnceLock::get_or_init` can only call a function that takes no arguments;
///     baking the codebook number into the function type lets the slot receive a named function path with no closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildTupleTableFor(CBN: number): Int8Array[] { return buildTupleTable(CBN); }
/// ```
fn build_tuple_table_for<const CBN: u8>() -> Vec<[i8; 4]> {
    // What:
    //     `return build_tuple_table(CBN);` delegates to the loop builder with the compile-time codebook number.
    // Why:
    //     The build logic lives once in `build_tuple_table`; this wrapper only fixes the no-argument signature.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return buildTupleTable(CBN);
    // ```
    return build_tuple_table(CBN);
}

/// What:
///     `build_tuple_table(cbn)` fills the tuple table for spectral book `cbn`:
///     `cb = &CODEBOOKS[cbn as usize]` is its metadata,
///     `modulo` is `lav + 1` for unsigned books and `2 * lav + 1` for signed books,
///     and `n = modulo.pow(u32::from(cb.dim))` is the total number of symbol indices
///     (for example book 5 has `9^2 = 81` rows and book 11 has `17^2 = 289`).
///     It allocates `rows = Vec::with_capacity(n as usize)` and for each `idx` in `0..n`:
///     unpacks digits from the last slot to the first with the same base-`modulo` arithmetic as `apply_index`,
///     offsets signed digits by `-lav`,
///     narrows each to `i8`,
///     and pushes the four-byte row.
///     `return rows;` hands the finished vector to the slot.
/// Why:
///     Building the table once turns the per-codeword division into one array read;
///     the loop body is the same arithmetic as `apply_index` without sign and escape bits,
///     and the test `tuple_table_matches_apply_index` checks every row of every book against it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildTupleTable(cbn: number): Int8Array[] {
///   const cb = CODEBOOKS[cbn];
///   const modulo = cb.unsigned ? cb.lav + 1 : 2 * cb.lav + 1;
///   const n = modulo ** cb.dim;
///   const rows: Int8Array[] = [];
///   for (let idx = 0; idx < n; idx++) {
///     let v = idx; const t = new Int8Array(4);
///     for (let d = cb.dim - 1; d >= 0; d--) {
///       const digit = v % modulo; v = Math.floor(v / modulo);
///       t[d] = cb.unsigned ? digit : digit - cb.lav;
///     }
///     rows.push(t);
///   }
///   return rows;
/// }
/// ```
fn build_tuple_table(cbn: u8) -> Vec<[i8; 4]> {
    // What:
    //     `let cb = &CODEBOOKS[cbn as usize];` borrows the metadata row for `cbn`.
    // Why:
    //     The builder needs `unsigned`, `lav` and `dim` to compute the digit base and offsets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cb = CODEBOOKS[cbn];
    // ```
    let cb = &CODEBOOKS[cbn as usize];
    // What:
    //     `let modulo = if cb.unsigned { u32::from(cb.lav) + 1 } else { 2 * u32::from(cb.lav) + 1 };`
    //     is the base of the digit system, matching `apply_index`.
    // Why:
    //     Each symbol index is a base-`modulo` number; the base must match the generic decoder's exactly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const modulo = cb.unsigned ? cb.lav + 1 : 2 * cb.lav + 1;
    // ```
    let modulo = if cb.unsigned {
        u32::from(cb.lav) + 1
    } else {
        2 * u32::from(cb.lav) + 1
    };
    // What:
    //     `let n = modulo.pow(u32::from(cb.dim));` is the number of symbol indices for this codebook.
    // Why:
    //     The number of rows is exactly this count, which the tests also compare with the codeword table length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const n = modulo ** cb.dim;
    // ```
    let n = modulo.pow(u32::from(cb.dim));
    // What:
    //     `let mut rows = Vec::with_capacity(n as usize);` allocates an empty growable vector with room for `n` rows;
    //     `Vec::with_capacity` reserves memory without writing elements, and `as usize` converts the count for allocation.
    // Why:
    //     Reserving the exact count avoids reallocations while pushing rows in the loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows: Int8Array[] = [];
    // ```
    let mut rows = Vec::with_capacity(n as usize);
    // What:
    //     `for idx in 0..n` visits every symbol index; `let mut v = idx; let mut t = [0i8; 4];` starts the working
    //     number and a zeroed four-byte row.
    // Why:
    //     Each loop iteration produces exactly one row, and `v` steps down by the modulus inside.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let idx = 0; idx < n; idx++) { let v = idx; const t = new Int8Array(4); }
    // ```
    for idx in 0..n {
        let mut v = idx;
        let mut t = [0i8; 4];
        // What:
        //     `for d in (0..cb.dim as usize).rev()` unpacks digits from the last slot to the first:
        //     `digit = (v % modulo) as i32`, `v /= modulo`, signed books subtract `lav`,
        //     and `t[d] = narrow` stores the four-bit-range value in the row.
        // Why:
        //     Reading the remainder fills the last tuple slot first, matching `apply_index`'s order;
        //     the two `#[allow]` attributes record that a digit is below 17 and lies in `[-16, 16]`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let d = cb.dim - 1; d >= 0; d--) {
        //   const digit = v % modulo; v = Math.floor(v / modulo);
        //   t[d] = cb.unsigned ? digit : digit - cb.lav;
        // }
        // ```
        for d in (0..cb.dim as usize).rev() {
            #[allow(
                clippy::cast_possible_wrap,
                reason = "a digit below the codebook modulus (<= 17)"
            )]
            let digit = (v % modulo) as i32;
            v /= modulo;
            let signed = if cb.unsigned {
                digit
            } else {
                digit - i32::from(cb.lav)
            };
            #[allow(
                clippy::cast_possible_truncation,
                reason = "a tuple digit lies within [-16, 16]"
            )]
            let narrow = signed as i8;
            t[d] = narrow;
        }
        // What:
        //     `rows.push(t);` copies the finished four-byte row to the end of the vector.
        // Why:
        //     The table's row for this index is complete after the digit loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rows.push(t);
        // ```
        rows.push(t);
    }
    // What:
    //     `return rows;` returns the owned vector to the `OnceLock` slot.
    // Why:
    //     The caller stores it and hands out a borrowed slice to every decode.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rows;
    // ```
    return rows;
}

/// What:
///     `finish_tuple(cb, r, out)` completes a tuple whose unsigned magnitudes (or signed values) are in `out[..cb.dim]`:
///     first,
///     if `cb.unsigned`,
///     each nonzero `out` value reads one sign bit (`r.read_bool()?`):
///     a `true` bit negates the value (`*o = -*o`);
///     then,
///     if `cb.esc` (book 11),
///     each value whose `unsigned_abs()` equals `lav` (16) is replaced by
///     `read_escape(r)?` with the original sign kept (`if *o < 0 { -mag } else { mag }`).
/// Why:
///     The standard puts sign bits after all magnitudes of a tuple,
///     but only for nonzero magnitudes and in tuple order;
///     book 11 replaces the largest directly coded magnitude with an escape value read after the sign bits.
///     This is the one rule both the generic decoder and the fast escape helper share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishTuple(cb: Codebook, r: BitReader, out: Int32Array): void {
///   if (cb.unsigned) for (let i = 0; i < cb.dim; i++) if (out[i] !== 0 && r.readBool()) out[i] = -out[i];
///   if (cb.esc) for (let i = 0; i < cb.dim; i++) if (Math.abs(out[i]) === cb.lav) { const mag = readEscape(r); out[i] = out[i] < 0 ? -mag : mag; }
/// }
/// ```
#[inline]
#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "measured: passing the 4-byte Codebook by value cost +0.7% encode / +1.4% decode instructions in the inlined hot loops"
)]
pub fn finish_tuple(
    cb: &Codebook,
    r: &mut BitReader,
    out: &mut [i32],
) -> Result<()> {
    // What:
    //     `let dim = cb.dim as usize;` is the number of tuple values to visit.
    // Why:
    //     Both loops stop at `dim` and must not touch slots beyond the tuple size.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dim = cb.dim;
    // ```
    let dim = cb.dim as usize;
    // What:
    //     `if cb.unsigned` enters the sign-bit loop: `for o in out.iter_mut().take(dim)` visits the tuple values mutably,
    //     and `if *o != 0 && r.read_bool()?` reads one bit only for a nonzero value (propagating a read error)
    //     and negates the value on a `true` bit.
    // Why:
    //     Each nonzero magnitude carries a sign bit in stream order; the short-circuit `&&` skips the read for zero values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (cb.unsigned) {
    //   for (let i = 0; i < dim; i++) if (out[i] !== 0 && r.readBool()) out[i] = -out[i];
    // }
    // ```
    // Unsigned books: one sign bit per non-zero magnitude, in order.
    if cb.unsigned {
        for o in out.iter_mut().take(dim) {
            if *o != 0 && r.read_bool()? {
                *o = -*o;
            }
        }
    }

    // What:
    //     `if cb.esc` enters the escape loop (book 11 only):
    //     for each value, `if o.unsigned_abs() == u32::from(cb.lav)` checks whether its magnitude equals 16;
    //     `let mag = read_escape(r)?;` reads the escape value, and
    //     `*o = if *o < 0 { -mag } else { mag };` reinstalls the original sign around it.
    // Why:
    //     An escaped value replaces the 16 marker; the escape stream value is always non-negative,
    //     so the sign bit already read must be reapplied.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (cb.esc) {
    //   for (let i = 0; i < dim; i++) if (Math.abs(out[i]) === cb.lav) {
    //     const mag = readEscape(r);
    //     out[i] = out[i] < 0 ? -mag : mag;
    //   }
    // }
    // ```
    // Book 11: any magnitude equal to lav (16) is replaced by an escape value.
    if cb.esc {
        for o in out.iter_mut().take(dim) {
            if o.unsigned_abs() == u32::from(cb.lav) {
                let mag = read_escape(r)?;
                *o = if *o < 0 { -mag } else { mag };
            }
        }
    }
    // What:
    //     `return Ok(());` reports that all sign and escape bits were read successfully.
    // Why:
    //     The caller continues with the next tuple only after this result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
///     `read_escape(r)` reads one book-11 escape value (ISO/IEC 14496-3 section 4.6.3.3):
///     `n` leading one bits (`while r.read_bool()?`),
///     then a zero bit ends the prefix;
///     a runaway prefix over 24 ones returns `Err(Error::invalid("aac: runaway escape sequence"))`;
///     then `bits = n + 4` bits are read as `word` (`r.read_bits(bits)?`),
///     and the value is `(1 << bits) + word`,
///     returned as `i32`.
///     For example `n = 0` and `word = 3` read from four bits (`0011`) give `16 + 3 = 19`;
///     `n = 2` (`110`) and a five-bit `word = 5` give `64 + 5 = 69`.
/// Why:
///     Book 11's escape codes grow exponentially:
///     each extra leading one doubles the base from 16 to 32 to 64,
///     so small magnitudes cost few bits and rare loud values fit in a 16-bit-like range.
///     The limit of 24 leading ones caps the value below `2^29` and rejects a corrupt stream that would loop forever.
///     The signed cast from `u32` is safe under that cap and recorded by the allow attribute.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readEscape(r: BitReader): number {
///   let n = 0;
///   while (r.readBool()) { n++; if (n > 24) throw Error.invalid('aac: runaway escape sequence'); }
///   const bits = n + 4;
///   return 2 ** bits + r.readBits(bits);
/// }
/// ```
fn read_escape(r: &mut BitReader) -> Result<i32> {
    // What:
    //     `let mut n = 0u32;` counts leading one bits in the escape prefix.
    // Why:
    //     `n` becomes part of the value's bit width and the runaway check bound.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let n = 0;
    // ```
    let mut n = 0u32;
    // What:
    //     `while r.read_bool()?` loops while the next bit is 1 (reading errors propagate);
    //     `n += 1; if n > 24 { return Err(Error::invalid("aac: runaway escape sequence")); }`
    //     counts each one and refuses a prefix longer than 24.
    // Why:
    //     The zero bit after the ones marks the end of the unary prefix;
    //     without the cap a corrupt all-ones stream would keep shifting past the legal value range.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (r.readBool()) { n++; if (n > 24) return failure(Error.invalid('aac: runaway escape sequence')); }
    // ```
    while r.read_bool()? {
        n += 1;
        if n > 24 {
            return Err(Error::invalid("aac: runaway escape sequence"));
        }
    }
    // What:
    //     `let bits = n + 4;` is the number of following value bits (`u32`),
    //     and `let word = r.read_bits(bits)?;` reads them into a `u32`, propagating a truncated-stream error.
    // Why:
    //     The standard's escape code gives a base of `2^(n + 4)` plus an `(n + 4)`-bit offset word.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bits = n + 4;
    // const word = r.readBits(bits);
    // ```
    let bits = n + 4;
    let word = r.read_bits(bits)?;
    // What:
    //     `let value = ((1u32 << bits) + word) as i32;` computes the escape magnitude:
    //     `1u32 << bits` is the power of two base and `+ word` adds the offset.
    //     The `#[allow(clippy::cast_possible_wrap)]` notes the cast is safe because `bits <= 28` (n <= 24 checked before the shift),
    //     so the value is below `2^29`, well inside `i32`'s range.
    //     `return Ok(value);` returns it.
    // Why:
    //     The escape stream carries a magnitude, so the result must be non-negative and is returned as `i32`
    //     so the caller can negate it without a separate unsigned type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ((1 << bits) + word);
    // ```
    #[allow(
        clippy::cast_possible_wrap,
        reason = "bits <= 28 (n <= 24 checked before the shift), so the value is below 2^29"
    )]
    let value = ((1u32 << bits) + word) as i32;
    return Ok(value);
}

/// What:
///     The sidecar test module `codebook_tests` (file `codebook_tests.rs`) checks the tuple table against `apply_index`,
///     the signed and unsigned digit offsets,
///     book-11 escapes and the metadata values against the standard's table.
/// Why:
///     Tests live in sidecar files by repository rule and remain a child module so they can reach the test-only oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // built in: vitest imports the test file directly
/// ```
#[cfg(test)]
#[path = "codebook_tests.rs"]
mod codebook_tests;
