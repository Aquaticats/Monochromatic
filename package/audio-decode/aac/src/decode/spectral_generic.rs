//! What:
//!     The generic spectral Huffman decode path:
//!     the fallback when the flat 11-bit table in
//!     `spectral_fast_table.rs` cannot hold a symbol's codeword or sign bits,
//!     and the oracle the table is checked against.
//!     `slow_tuple` reads a symbol through the two-level Huffman table (or takes a symbol the table already matched),
//!     unpacks its digit tuple,
//!     applies sign bits and book-11 escapes;
//!     `escapes` applies escape values to a tuple the fast table already decoded.
//! Why:
//!     Most symbols need one table load,
//!     but a few long codewords and long sign runs spill past the 11-bit window.
//!     Keeping the generic step as two small functions that the hot loop calls only when needed
//!     costs nothing in the common case and guarantees the same integers on every path.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function slowTuple(codebook: number, cb: Codebook, r: BitReader, entry: number, out: Int32Array): void;
//! export function escapes(r: BitReader, out: Int32Array): void;
//! ```

// Untrusted input: narrowing casts are lint-enforced here (H-17).
#![warn(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]

/// What:
///     `Result` is the package's `Result<T, Error>` alias;
///     `BitReader` is the MSB-first bit reader over the compressed frame;
///     `Codebook` is one codebook's metadata row and `finish_tuple` applies sign bits and escapes;
///     `tuple_table` returns the unpacked digits for each codebook index.
/// Why:
///     The generic path needs the same codebook metadata and finishing rule as the fast table,
///     plus the bit reader to fetch bits the table did not cover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Result } from '../error.ts';
/// import { BitReader } from '../bits.ts';
/// import { Codebook, finishTuple, tupleTable } from '../codebook.ts';
/// ```
/// What:
///     `KIND_MASK` and `KIND_SYM` are bits 5 and 6 of a flat-table entry and its symbol-known kind marker
///     from `spectral_fast_table.rs`.
/// Why:
///     `slow_tuple` tests the entry's kind to know whether the codeword was already consumed by the table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KIND_MASK, KIND_SYM } from './spectral_fast_table.ts';
/// ```
use super::spectral_fast_table::{
    KIND_MASK,
    KIND_SYM,
};
/// What:
///     `Result<T>` is the package's `Result<T, Error>` alias.
/// Why:
///     Both fallback functions return a bitstream error when the stream is truncated or the symbol is out of range.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Result } from '../error.ts';
/// ```
use crate::Result;
/// What:
///     `BitReader` is the checked MSB-first reader over the compressed frame.
/// Why:
///     `slow_tuple` skips or decodes a codeword through it and `escapes` reads the escape bits through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BitReader } from '../bits.ts';
/// ```
use crate::bits::BitReader;
/// What:
///     `Codebook` is a codebook's metadata row,
///     `finish_tuple` applies sign bits and escapes,
///     and `tuple_table` returns the unpacked digit tuples.
/// Why:
///     After finding the symbol,
///     both functions need the tuple digits and the finishing rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Codebook, finishTuple, tupleTable } from '../codebook.ts';
/// ```
use crate::codebook::{
    Codebook,
    finish_tuple,
    tuple_table,
};
/// What:
///     `spectral_book` returns the codeword and bit-length table of one spectral codebook.
/// Why:
///     A long codeword that did not fit the flat table is decoded through this table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spectralBook } from '../tables.ts';
/// ```
use crate::tables::spectral_book;

/// What:
///     `slow_tuple(cbn, cb, r, e, out)` decodes one spectral tuple through the generic path.
///     `cbn` is the codebook number,
///     `cb` its metadata,
///     `r` the bit reader,
///     `e` the flat-table entry
///     that sent this symbol here,
///     and `out` the slice receiving `cb.dim` signed integer coefficients.
///     A `KIND_SYM` entry already matched the codeword:
///     `r.skip(e & 31)?` consumes it and `e >> 8` is the symbol.
///     Otherwise `spectral_book(cbn).decode(r)?` reads a full codeword.
///     `tuple_table(cbn)` then supplies the digits,
///     `finish_tuple` reads sign bits and escapes,
///     and `out.copy_from_slice` writes the first `out.len()` values.
///     The attributes `#[inline(never)]` and `#[cold]` keep this rare path out of the hot loop's instruction cache.
/// Why:
///     A codeword longer than 11 bits or a sign run that spills past the window cannot be decoded from the table entry;
///     this function handles those symbols once,
///     and the same code doubles as the oracle in `fast_tables_match_generic_decode`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function slowTuple(codebook: number, cb: Codebook, r: BitReader, e: number, out: Int32Array): void { /* skip, decode, unpack, finish */ }
/// ```
#[inline(never)]
#[cold]
pub(super) fn slow_tuple(
    cbn: u8,
    cb: Codebook,
    r: &mut BitReader,
    e: u32,
    out: &mut [i32],
) -> Result<()> {
    // What:
    //     `crate::prof::bump(crate::prof::Counter::SlowTuples, 1)` increments the profiler's slow-tuple counter.
    // Why:
    //     The fused table is only worth its size if slow tuples are rare; the profile mode reads this count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // prof.bump(Counter.SlowTuples, 1);
    // ```
    crate::prof::bump(crate::prof::Counter::SlowTuples, 1);
    // What:
    //     `tab = tuple_table(cbn)` borrows the unpacked tuple table; `tab.get(sym)` looks up one digit tuple.
    // Why:
    //     One lookup replaces dividing the symbol index by the codebook modulus digit by digit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tab = tupleTable(codebook);
    // ```
    let tab = tuple_table(cbn);
    // What:
    //     `let sym = if e & KIND_MASK == KIND_SYM { ... } else { ... };` picks how to find the symbol index:
    //     when the entry's kind is `KIND_SYM`, the codeword bits fit the window, so `r.skip(e & 31)?` consumes them
    //     (the `?` returns an error if the stream is shorter), `SymTuples` is counted, and `(e >> 8) as usize`
    //     extracts the symbol index;
    //     otherwise `spectral_book(cbn).decode(r)? as usize` reads a full codeword from the bitstream.
    // Why:
    //     Reusing the matched symbol avoids a second Huffman walk for the signs-outside-window case,
    //     while the generic `decode` handles the long codewords.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let sym: number;
    // if ((e & KIND_MASK) === KIND_SYM) { prof.bump(Counter.SymTuples, 1); r.skip(e & 31); sym = e >>> 8; }
    // else { sym = spectralBook(codebook).decode(r); }
    // ```
    let sym = if e & KIND_MASK == KIND_SYM {
        crate::prof::bump(crate::prof::Counter::SymTuples, 1);
        r.skip((e & 31) as usize)?;
        (e >> 8) as usize
    } else {
        spectral_book(cbn).decode(r)? as usize
    };
    // What:
    //     `let Some(t) = tab.get(sym) else { return Err(crate::Error::invalid("aac: bad spectral codeword")); };`
    //     extracts the tuple or returns an invalid-data error when `sym` is past the table.
    //     `Option<T>` is `T | undefined`, `let ... else` returns from the function on `None`
    //     instead of carrying an `undefined` through later code.
    // Why:
    //     A corrupt stream's symbol index must produce an error, not a panic on an out-of-range index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const t = tab[sym];
    // if (t === undefined) return failure(Error.invalid('aac: bad spectral codeword'));
    // ```
    let Some(t) = tab.get(sym) else {
        return Err(crate::Error::invalid("aac: bad spectral codeword"));
    };
    // What:
    //     `let mut tuple = [0i32; 4]` creates the four-element scratch tuple of `i32` values.
    // Why:
    //     `finish_tuple` needs a mutable `[i32; 4]`; the codebook's digits are `i8` and widen cleanly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tuple = new Int32Array(4);
    // ```
    let mut tuple = [0i32; 4];
    // What:
    //     `for (o, &v) in tuple.iter_mut().zip(t)` walks four output slots beside the tuple digits,
    //     and `*o = i32::from(v)` widens each `i8` digit to `i32` through the mutable borrow.
    // Why:
    //     A plain loop matches the fixed four lanes and needs no closure; widening makes negated escapes fit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let k = 0; k < 4; k++) tuple[k] = t[k];
    // ```
    for (o, &v) in tuple.iter_mut().zip(t) {
        *o = i32::from(v);
    }
    // What:
    //     `finish_tuple(&cb, r, &mut tuple)?` reads sign bits and book-11 escapes into the tuple;
    //     `out.copy_from_slice(&tuple[..out.len()])` copies exactly the `dim` values the caller asked for;
    //     `return Ok(())` reports success.
    // Why:
    //     The caller's slice length is the tuple size, and errors from `finish_tuple` propagate unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // finishTuple(cb, r, tuple);
    // out.set(tuple.subarray(0, out.length));
    // ```
    finish_tuple(&cb, r, &mut tuple)?;
    out.copy_from_slice(&tuple[..out.len()]);
    return Ok(());
}

/// What:
///     `escapes(r, out)` replaces escape-coded magnitudes in a pair that the fast table decoded and flagged `ESC`.
///     It copies the two values from `out` into a four-element scratch array `t`,
///     constructs an escape-only `Codebook { dim: 2, unsigned: false, lav: 16, esc: true }`,
///     calls `finish_tuple` to read one escape sequence per magnitude-16 value while keeping the sign,
///     and copies the two results back to `out`.
///     `#[inline(never)]` and `#[cold]` keep it out of the hot loop.
/// Why:
///     Book 11 codes magnitudes up to 16 directly and escapes 16 and larger with a variable-length code.
///     The table cannot know the escaped value from the 11-bit window,
///     so only flagged book-11 tuples call this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function escapes(r: BitReader, out: Int32Array): void { /* finishTuple with escape-only book */ }
/// ```
#[inline(never)]
#[cold]
pub(super) fn escapes(
    r: &mut BitReader,
    out: &mut [i32],
) -> Result<()> {
    // What:
    //     `crate::prof::bump(crate::prof::Counter::EscTuples, 1)` counts this rare case for the profiler.
    // Why:
    //     The fraction of tuples taking escapes tells whether book 11 dominates decode time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // prof.bump(Counter.EscTuples, 1);
    // ```
    crate::prof::bump(crate::prof::Counter::EscTuples, 1);
    // What:
    //     `let mut t = [0i32; 4]` is the scratch tuple and `t[..2].copy_from_slice(out)` copies the pair into its first half.
    // Why:
    //     `finish_tuple` takes a four-element tuple even for a dim-2 book, and `out` may be shorter than four.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const t = new Int32Array(4);
    // t.set(out.subarray(0, 2));
    // ```
    let mut t = [0i32; 4];
    t[..2].copy_from_slice(out);
    // What:
    //     The `let esc_only = Codebook { ... }` literal describes a two-value book with no sign bits
    //     (`unsigned: false`), largest direct magnitude 16 and escapes on (`esc: true`).
    //     And the trailing comment restates that signs are already applied, so only the escape half of
    //     `finish_tuple` runs.
    // Why:
    //     Running the unsigned sign reader again would read bits that are not sign bits;
    //     this book's flags select exactly the escape step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const escOnly = { dim: 2, unsigned: false, lav: 16, esc: true };
    // ```
    // Signs are already applied, so only the escape half of `finish_tuple` runs.
    let esc_only = Codebook {
        dim: 2,
        unsigned: false,
        lav: 16,
        esc: true,
    };
    // What:
    //     `finish_tuple(&esc_only, r, &mut t)?` reads the escape sequences and replaces magnitude-16 entries;
    //     `out.copy_from_slice(&t[..2])` writes the final pair back; `return Ok(())` succeeds.
    // Why:
    //     The escape bits come from the bit reader, and a truncated stream returns an error to the frame loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // finishTuple(escOnly, r, t);
    // out.set(t.subarray(0, 2));
    // ```
    finish_tuple(&esc_only, r, &mut t)?;
    out.copy_from_slice(&t[..2]);
    return Ok(());
}
