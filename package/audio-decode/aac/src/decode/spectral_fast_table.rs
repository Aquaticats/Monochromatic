//! What:
//!     The flat per-book decode table for AAC spectral Huffman codebooks 1 to 11.
//!     An AAC spectral band stores each group of 2 or 4 quantized spectral values as one Huffman codeword,
//!     followed for unsigned books by one sign bit per nonzero value.
//!     For example in book 7 (2 values per codeword,
//!     magnitudes 0 to 7),
//!     the symbol index 24 unpacks in base 8 as magnitudes `(3, 0)`,
//!     and a following sign bit `1` makes the pair `(-3, 0)`.
//!     This file builds,
//!     for each book,
//!     a 2048-entry table indexed by the next 11 bits of the bitstream:
//!     when the codeword and all its sign bits fit in those 11 bits,
//!     the entry already holds the final signed tuple and the number of bits to consume;
//!     otherwise it records that the generic decoder in `spectral_generic.rs` must handle the symbol.
//! Why:
//!     The generic route reads a two-level codeword table,
//!     unpacks a digit tuple and then branches on each sign bit
//!     (a data-dependent misprediction per random sign).
//!     One table load and one shift produce the same integer tuple with no per-sign branch,
//!     which is what makes AAC entropy decoding fast enough for the player's speed requirement (D203).
//!     Both routes return the same integers bit for bit;
//!     `fast_tables_match_generic_decode` compares them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type FastBook = { lut: Uint32Array }; // 2048 entries per spectral book
//! export function fastBook(codebook: number): FastBook;
//! ```

// Untrusted input: narrowing casts are lint-enforced here (H-17).
#![warn(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]

/// What:
///     `CODEBOOKS` is the metadata array indexed by codebook number,
///     giving each book's tuple size,
///     signedness,
///     largest direct magnitude and escape flag;
///     `tuple_table` supplies the unpacked coefficient tuples for each symbol index;
///     `spectral_book` returns the codeword and bit-length table of one codebook.
/// Why:
///     The table builder iterates every symbol of a codebook,
///     needs its codeword and tuple,
///     and reads the book's metadata to know sign bits and escapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CODEBOOKS, tupleTable } from '../codebook.ts';
/// import { spectralBook } from '../tables.ts';
/// ```
use crate::codebook::{
    CODEBOOKS,
    tuple_table,
};
/// What:
///     `spectral_book` returns the codeword and bit-length table of one spectral codebook.
/// Why:
///     The table builder needs each symbol's codeword bits and length to fill its 11-bit windows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spectralBook } from '../tables.ts';
/// ```
use crate::tables::spectral_book;
/// What:
///     `OnceLock` is the standard library's thread-safe single-initialization cell;
///     `std::sync::OnceLock<T>` holds one `T` and lets any thread store it once.
/// Why:
///     `fast_book` keeps one built table per codebook for the process lifetime in twelve `OnceLock` slots.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, but there is no single-assignment cell; a module-level array of optional values does the job.
/// ```
use std::sync::OnceLock;

/// What:
///     `FAST_BITS = 11` is the width in bits of the lookup window:
///     each flat table has `2^11 = 2048` entries of four bytes,
///     8 KiB,
///     and is indexed by the next 11 bits of the stream.
///     `u32` is a 32-bit unsigned integer,
///     chosen because 11 and table entry bit fields fit a word;
///     its siblings `u8` (8-bit) and `usize` (address-sized) are either too narrow for bit masks or wider than needed.
/// Why:
///     Eleven bits covers every codeword and its sign bits for almost all spectral symbols:
///     the longest spectral codeword is 16 bits for a few rare symbols (which fall back to the generic path),
///     while most codewords are shorter than 11 bits.
///     The bit count 11 was measured as a good table size;
///     see the `pub const` comment in the history of `spectral.rs`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FAST_BITS = 11;
/// ```
pub(super) const FAST_BITS: u32 = 11;

/// What:
///     `KIND_SLOW = 0` marks a table entry whose codeword or signs do not fit the 11-bit window,
///     so the generic decoder must read the symbol from the bitstream.
///     It is the zero bit pattern,
///     the value every table cell starts as.
/// Why:
///     A fresh table is zero-filled and only fitting symbols overwrite their cells;
///     using zero for "slow" makes table creation one allocation with no fill loop.
///     `u32` holds the entry's packed bit fields;
///     its siblings `u16` and `u64` would be narrower or wider.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KIND_SLOW = 0;
/// ```
pub(super) const KIND_SLOW: u32 = 0;
/// What:
///     `KIND_FULL = 1 << 5` (bit 5 set) marks an entry that holds the final signed tuple and a bit count:
///     the codeword and every sign bit are inside the 11-bit window.
///     `1 << 5` shifts a 1 bit five places left,
///     giving the mask of entry kind value 1.
///     Bit 5 is the first of two bits (5 and 6) that hold the kind.
/// Why:
///     The decode loop tests `e & KIND_MASK == KIND_FULL` once to know whether it can consume and store
///     without calling the generic path.
///     Two bits leave three kind values and a spare.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KIND_FULL = 1 << 5;
/// ```
pub(super) const KIND_FULL: u32 = 1 << 5;
/// What:
///     `KIND_SYM = 2 << 5` (bit 6 set,
///     bit 5 clear) marks an entry whose codeword fit the window
///     but whose sign bits run past it;
///     the entry carries the symbol index and codeword length,
///     and the generic decoder reads the sign bits from the bitstream.
/// Why:
///     Sign bits follow the codeword in the stream,
///     not inside the 11-bit window,
///     so the symbol is known but its sign extension is deferred.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KIND_SYM = 2 << 5;
/// ```
pub(super) const KIND_SYM: u32 = 2 << 5;
/// What:
///     `KIND_MASK = 3 << 5` selects bits 5 and 6 of an entry,
///     the two-bit kind field.
/// Why:
///     Both `KIND_FULL`,
///     `KIND_SYM` and `KIND_SLOW` are compared after `entry & KIND_MASK`,
///     clearing the length,
///     escape and payload bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KIND_MASK = 3 << 5;
/// ```
pub(super) const KIND_MASK: u32 = 3 << 5;
/// What:
///     `ESC = 1 << 7` (bit 7 set) marks a book-11 entry that holds a magnitude 16:
///     an escape sequence follows the sign bits and replaces that magnitude.
/// Why:
///     Book 11 codes magnitudes up to 16 directly and escapes any magnitude equal to 16;
///     the flag lets the decode loop run its escape helper only for those tuples
///     instead of calling the generic path for every book-11 value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ESC = 1 << 7;
/// ```
pub(super) const ESC: u32 = 1 << 7;

/// What:
///     `FastBook` holds one codebook's flat decode table `lut`:
///     a `Vec<u32>` of 2048 entries,
///     each four bytes,
///     indexed directly by the next 11 bits of the bitstream.
///     An entry packs,
///     from low bit to high:
///     bits 0 to 4 the number of bits to consume (codeword plus signs for FULL,
///     codeword for SYM);
///     bits 5 and 6 the kind (`KIND_SLOW`,
///     `KIND_FULL` or `KIND_SYM`);
///     bit 7 the escape flag (`ESC`,
///     FULL only);
///     bits 8 to 23 the payload:
///     for FULL the two or four signed values packed as bytes for dim 2 or nibbles for dim 4,
///     for SYM the symbol index.
///     A `Vec<u32>` owns a growable heap list of 32-bit words,
///     the sibling of `&[u32]` (borrowed) and `[u32; N]` (fixed compile-time length).
/// Why:
///     The table is built at run time when a codebook is first used and then never changed;
///     `Vec<u32>` is the natural owned buffer for a 2048-entry array,
///     and `u32` is wide enough for the length,
///     kind,
///     escape and payload bits.
///     The field is public so the decode loop in `spectral_dequant.rs` can index it directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FastBook = { lut: Uint32Array };
/// ```
pub struct FastBook {
    /// What:
    ///     `lut` is the 2048-entry `u32` lookup table whose entry layout is described in the type comments.
    /// Why:
    ///     The decode loop indexes it with one shift of the bit cache and reads the packed tuple or kind.
    pub lut: Vec<u32>,
}

/// What:
///     `is_nonzero(value: &i8) -> u32` returns `1` when the byte tuple value is nonzero and `0` when it is zero.
///     `&i8` is a borrowed eight-bit signed integer (values -16 to 16 here);
///     the sibling `i32` is wider and would need an extra cast at the call.
/// Why:
///     The table builder counts nonzero magnitudes with `.map(is_nonzero).sum()`;
///     a named function pointer fits `map`'s callback type with no captured state and no closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isNonzero = (value: number): number => value !== 0 ? 1 : 0;
/// ```
fn is_nonzero(value: &i8) -> u32 {
    // What:
    //     `return u32::from(*value != 0);` dereferences the borrowed byte, compares it with zero,
    //     and widens the boolean to a `u32` count of 0 or 1.
    // Why:
    //     Each map step contributes one to the count when the magnitude is nonzero, which is the number of sign bits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return value !== 0 ? 1 : 0;
    // ```
    return u32::from(*value != 0);
}

/// What:
///     `has_escape_magnitude(vals, dim, lav)` returns `true` when any of the first `dim` signed values has
///     absolute value equal to `lav` (the book's largest directly coded magnitude,
///     16 for book 11).
///     `vals` is a borrowed fixed array of four `i32` values,
///     `dim` is a `usize` count and `lav` is `u32`.
/// Why:
///     A magnitude equal to `lav` in book 11 is replaced by an escape sequence,
///     so the table entry must carry the `ESC` flag;
///     `unsigned_abs` catches both `+16` and `-16`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasEscapeMagnitude(vals: ArrayLike<number>, dim: number, lav: number): boolean {
///   for (let k = 0; k < dim; k++) if (Math.abs(vals[k]) === lav) return true;
///   return false;
/// }
/// ```
fn has_escape_magnitude(
    vals: &[i32; 4],
    dim: usize,
    lav: u32,
) -> bool {
    // What:
    //     `for value in vals.iter().take(dim)` visits the first `dim` tuple values,
    //     and `if value.unsigned_abs() == lav { return true; }` stops at the first matching magnitude;
    //     `return false;` is reached when none matches.
    // Why:
    //     The comparison needs the `lav` value; a four-element loop with an early return keeps the check
    //     in one pass without a closure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let k = 0; k < dim; k++) if (Math.abs(vals[k]) === lav) return true;
    // return false;
    // ```
    for value in vals.iter().take(dim) {
        if value.unsigned_abs() == lav {
            return true;
        }
    }
    return false;
}

/// What:
///     `build(cbn)` builds the [`FastBook`] table for spectral codebook `cbn` (1 to 11).
///     `cb = &CODEBOOKS[cbn as usize]` is that book's metadata row,
///     `book = spectral_book(cbn)` its `(codeword, bit length)` table,
///     and `tuples = tuple_table(cbn)` its unpacked coefficient tuples.
///     `n = FAST_BITS` is 11;
///     `lut` starts as 2048 copies of `KIND_SLOW`.
///     For each symbol `(sym, t)` of the tuple table:
///     `len` is its codeword length in bits (zero-length entries skipped);
///     a codeword longer than 11 bits stays slow.
///     For every `(n - len)`-bit suffix below the codeword's 11-bit prefix,
///     `suffix` walks all possible following bits:
///     `nz` is the number of nonzero magnitudes in the tuple (zero for signed books),
///     and when `len + nz <= n` all sign bits also fit in the window.
///     In that case the code extracts the sign bits from `suffix`,
///     applies them in tuple order
///     (the first nonzero value takes the first sign bit),
///     packs the signed values into bits 8 to 23,
///     sets `KIND_FULL`,
///     sets `ESC` when `cb.esc` and a magnitude equals `cb.lav`,
///     and stores the entry at `code << (n - len) | suffix`.
///     Otherwise the entry is `KIND_SYM | len | (symbol_index << 8)`,
///     so the decode loop knows the codeword length and the symbol but must read sign bits from the stream.
/// Why:
///     Filling a whole 11-bit window for each codeword makes decoding one shift and one load.
///     The suffix loop is the work of turning "the next bits may be anything" into a table entry
///     whose tuple is already final;
///     doing it once per codebook costs a few milliseconds at first use.
///     Book 11's escape values cannot be known from the sign suffix alone,
///     so only the flag is set here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function build(codebook: number): FastBook {
///   const lut = new Uint32Array(1 << 11); // KIND_SLOW
///   for (const [sym, tuple] of tupleTable(codebook).entries()) { /* fill suffixes */ }
///   return { lut };
/// }
/// ```
fn build(cbn: u8) -> FastBook {
    // What:
    //     `CODEBOOKS[cbn as usize]` reads the metadata row; `as usize` widens the codebook number
    //     to an index (`usize` is address-width, the only type Rust indexes slices with).
    // Why:
    //     The table builder needs the book's tuple size, signedness, largest directly coded magnitude and escape flag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cb = CODEBOOKS[codebook];
    // ```
    let cb = &CODEBOOKS[cbn as usize];
    // What:
    //     `book` is the Huffman `(codeword, length)` table and `tuples` the tuple for every symbol index.
    // Why:
    //     Each symbol's codeword and its already-unpacked digits seed the 11-bit window fill.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const book = spectralBook(codebook);
    // const tuples = tupleTable(codebook);
    // ```
    let book = spectral_book(cbn);
    let tuples = tuple_table(cbn);
    // What:
    //     `n = FAST_BITS` is the window width (11 bits) and `lut` is a 2048-element `Vec<u32>`
    //     initialized to `KIND_SLOW`.
    // Why:
    //     `vec![KIND_SLOW; 1 << n]` allocates and fills the table with the slow marker in one operation;
    //     entries for fitting symbols overwrite their ranges later.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const n = 11;
    // const lut = new Uint32Array(1 << n).fill(KIND_SLOW);
    // ```
    let n = FAST_BITS;
    let mut lut = vec![KIND_SLOW; 1 << n];
    // What:
    //     `for (sym, t) in tuples.iter().enumerate()` visits every symbol index and its four-element tuple `[i8; 4]`.
    //     `book.code(sym)` returns `(code, raw_len)` in bits; `len` is that length widened to `u32`.
    // Why:
    //     Each symbol fills the table cells for all 11-bit windows that start with its codeword.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let sym = 0; sym < tuples.length; sym++) {
    //   const t = tuples[sym];
    //   const [code, rawLen] = book.code(sym);
    //   const len = rawLen;
    // }
    // ```
    for (sym, t) in tuples.iter().enumerate() {
        let (code, raw_len) = book.code(sym);
        let len = u32::from(raw_len);
        // What:
        //     `if len == 0 || len > n { continue; }` leaves empty symbols and codewords longer than 11 bits as `KIND_SLOW`.
        // Why:
        //     A codeword that does not fit the lookup window cannot be decoded from 11 bits;
        //     those few symbols take the generic path, where the bit reader supplies more bits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (len === 0 || len > n) continue;
        // ```
        if len == 0 || len > n {
            continue; // longer codes: the generic decoder (entry stays SLOW)
        }
        // What:
        //     `dim = cb.dim as usize` is the tuple size (4 for books 1 to 4, 2 for books 5 to 11).
        //     `nz` counts how many of the tuple's first `dim` values are nonzero; for signed books it is 0
        //     because signed codewords carry their signs in the index and need no sign bits.
        //     On unsigned books `t[..dim].iter().map(is_nonzero).sum::<u32>()` counts them:
        //     `.map(is_nonzero)` passes the named function `is_nonzero` by path and `.sum::<u32>()` adds the results.
        // Why:
        //     The count of nonzero magnitudes is the number of sign bits that follow the codeword in unsigned books,
        //     and decides whether codeword plus signs fit the 11-bit window;
        //     the iterator chain is a fixed four-element pass over a stack array with no allocation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const dim = cb.dim;
        // const nz = cb.unsigned ? t.slice(0, dim).filter((v) => v !== 0).length : 0;
        // ```
        let dim = cb.dim as usize;
        let nz = if cb.unsigned {
            t[..dim].iter().map(is_nonzero).sum::<u32>()
        } else {
            0
        };
        // What:
        //     `base = (code << (n - len)) as usize` is the index of the first 11-bit window whose top `len` bits
        //     equal `code`: shifting the codeword left to fill the top bits of the window.
        // Why:
        //     Every suffix of the remaining `n - len` bits shares this codeword,
        //     so the suffix loop fills the contiguous block `base..base + 2^(n - len)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const base = code << (n - len);
        // ```
        let base = (code << (n - len)) as usize;
        // What:
        //     `for suffix in 0..(1u32 << (n - len))` walks all bit patterns that may follow the codeword inside the window.
        // Why:
        //     The flat table must answer for every possible 11-bit window, not only for the codeword bits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let suffix = 0; suffix < (1 << (n - len)); suffix++) { ... }
        // ```
        for suffix in 0..(1u32 << (n - len)) {
            // What:
            //     `let e = if len + nz <= n { ... } else { ... };` computes the table entry to store:
            //     the FULL branch builds the signed tuple when the sign bits fit, and the else branch
            //     stores `KIND_SYM | len | (sym << 8)` when they do not.
            // Why:
            //     The two cases are the fast path's whole difference: a final tuple in the entry,
            //     or a symbol whose signs must come from the stream.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const e = len + nz <= n ? buildFull(...) : (KIND_SYM | len | (sym << 8));
            // ```
            let e = if len + nz <= n {
                // What:
                //     `signs = suffix >> (n - len - nz)` leaves only the top `nz` bits of the suffix,
                //     which are the sign bits of the nonzero magnitudes in stream order.
                //     `vals = [0i32; 4]` starts the signed tuple.
                //     The loop `for k in (0..dim).rev()` fills values from the last to the first,
                //     taking `v = i32::from(t[k])`; for unsigned books and a nonzero `v` it takes one bit of `signs`
                //     (`neg = signs & 1 != 0`, then `signs >>= 1`) and negates `v` when set;
                //     signed books copy `v` unchanged.
                // Why:
                //     Sign bits appear after the codeword in the order of the tuple's nonzero values,
                //     and packing them into the table entry removes the per-sign branch from every decode.
                //     Reading `signs` from low bit upward while walking the tuple in order matches the stream's LSB rule.
                // Gotcha:
                //     `suffix` is left-aligned inside the 11-bit window, so the sign bits sit in its top `nz` positions.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // let signs = suffix >>> (n - len - nz);
                // const vals = [0, 0, 0, 0];
                // for (let k = dim - 1; k >= 0; k--) {
                //   let v = t[k];
                //   if (cb.unsigned && v !== 0) { const neg = (signs & 1) !== 0; signs >>>= 1; if (neg) v = -v; }
                //   vals[k] = v;
                // }
                // ```
                let mut signs = suffix >> (n - len - nz);
                let mut vals = [0i32; 4];
                for k in (0..dim).rev() {
                    let v = i32::from(t[k]);
                    vals[k] = if cb.unsigned && v != 0 {
                        let neg = signs & 1 != 0;
                        signs >>= 1;
                        if neg { -v } else { v }
                    } else {
                        v
                    };
                }
                // What:
                //     `let mut e = KIND_FULL | (len + nz);` starts the entry with the FULL kind and total bit count.
                //     `if cb.esc && has_escape_magnitude(&vals, dim, u32::from(cb.lav)) { e |= ESC; }`
                //     asks the named helper whether any magnitude equals `lav` (16 for book 11),
                //     and sets the escape flag when it does.
                // Why:
                //     The decode loop consumes `len + nz` bits at once; the escape flag routes those tuples
                //     to the escape reader that replaces the 16s with the following escape values.
                // Gotcha:
                //     The helper takes `lav` as a parameter instead of capturing `cb`,
                //     so it is a named function with the same four-element scan.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // let e = KIND_FULL | (len + nz);
                // if (cb.esc && vals.some((v) => Math.abs(v) === cb.lav)) e |= ESC;
                // ```
                let mut e = KIND_FULL | (len + nz);
                if cb.esc && has_escape_magnitude(&vals, dim, u32::from(cb.lav)) {
                    e |= ESC;
                }
                // What:
                //     The two `for` loops pack the signed values into bits 8 to 23 of `e`:
                //     for dim 4 each value occupies a 4-bit nibble (`& 0xF` then `<< (8 + 4*k)`),
                //     for dim 2 each occupies an 8-bit byte (`& 0xFF` then `<< (8 + 8*k)`).
                //     `*v as u32` converts the `i32` to unsigned two's-complement bits so the sign is preserved in the lane.
                // Why:
                //     Two's-complement lanes let `spectral_dequant.rs` sign-extend an entry with two shifts
                //     instead of storing values in a separate array.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (dim === 4) for (let k = 0; k < 4; k++) e |= (vals[k] & 0xF) << (8 + 4 * k);
                // else for (let k = 0; k < 2; k++) e |= (vals[k] & 0xFF) << (8 + 8 * k);
                // ```
                // What:
                //     The disjoint `if dim == 4 { ... } else { ... }` fills the two lane widths,
                //     guarded by an attribute that allows the sign-loss cast because it is a deliberate
                //     two's-complement lane packing.
                // Why:
                //     Both branches preserve every signed value exactly and no other width can occur
                //     (all spectral books have dim 2 or 4).
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // // same packing as in the nibble branch
                // ```
                #[allow(
                    clippy::cast_sign_loss,
                    reason = "two's-complement packing of small signed lanes"
                )]
                if dim == 4 {
                    for (k, v) in vals.iter().enumerate() {
                        e |= ((*v as u32) & 0xF) << (8 + 4 * k);
                    }
                } else {
                    for (k, v) in vals[..2].iter().enumerate() {
                        e |= ((*v as u32) & 0xFF) << (8 + 8 * k);
                    }
                }
                e
            } else {
                // What:
                //     `sym as u32` is the symbol index; the entry is `KIND_SYM | len | (s << 8)`,
                //     with bits 0 to 4 holding the codeword length and bits 8 onward the symbol index.
                //     The `#[allow(clippy::cast_possible_truncation)]` says the index is below 289 and fits 16 bits.
                // Why:
                //     A symbol whose codeword fits but whose signs do not needs the decode loop to skip only the codeword
                //     and pass the symbol to the generic sign reader; this entry carries exactly that information.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const s = sym;
                // KIND_SYM | len | (s << 8);
                // ```
                #[allow(
                    clippy::cast_possible_truncation,
                    reason = "a symbol index (< 289) fits in the 16-bit field"
                )]
                let s = sym as u32;
                KIND_SYM | len | (s << 8)
            };
            // What:
            //     `lut[base + suffix as usize] = e;` stores the computed entry at its window index.
            // Why:
            //     Every possible suffix of this codeword's window now maps to its final tuple or its deferred symbol.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // lut[base + suffix] = e;
            // ```
            lut[base + suffix as usize] = e;
        }
    }
    // What:
    //     `FastBook { lut }` wraps the finished table in the struct the decode path holds.
    //     The tail expression returns it with no semicolon.
    // Why:
    //     The caller stores this value in a `OnceLock` and reads it on every later tuple.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { lut };
    // ```
    return FastBook {
        lut,
    };
}

/// What:
///     `build_fast_book_for<const CBN: u8>() -> FastBook` is the no-argument builder for codebook `CBN`,
///     used as an entry of `BUILDERS` inside `fast_book`.
///     `CBN` is a const generic parameter fixed at compile time,
///     so each codebook gets a distinct function item with its number baked in.
/// Why:
///     `OnceLock::get_or_init` can only call a function that takes no arguments;
///     fixing the codebook number in the function type lets the slot receive a named function path with no closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildFastBookFor(CBN: number): FastBook { return build(CBN); }
/// ```
fn build_fast_book_for<const CBN: u8>() -> FastBook {
    // What:
    //     `return build(CBN);` delegates to `build` with the compile-time codebook number.
    // Why:
    //     The table-building logic exists once in `build`; this wrapper provides the signature `OnceLock` calls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return build(CBN);
    // ```
    return build(CBN);
}

/// What:
///     `fast_book(cbn)` returns the flat table for spectral codebook `cbn` (1 to 11),
///     building it on first use and keeping it for the rest of the process.
///     `T` is an array of twelve `OnceLock<FastBook>` slots,
///     one per codebook number
///     (`OnceLock` is a cell that holds one value and lets any thread initialize it once).
/// Why:
///     Building a table fills 2048 entries;
///     doing that once per codebook and reusing it across frames and streams
///     makes decoding cheap after the first frame that uses that book.
///     The array is indexed by codebook number so no hash map lookup is needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tables: Array<{ value?: FastBook }> = Array.from({ length: 12 }, () => ({}));
/// export function fastBook(codebook: number): FastBook {
///   let slot = tables[codebook];
///   if (!slot.value) slot.value = build(codebook);
///   return slot.value;
/// }
/// ```
pub fn fast_book(cbn: u8) -> &'static FastBook {
    /// What:
    ///     `T` is the array of twelve process-wide `OnceLock` slots,
    ///     one per codebook number.
    /// Why:
    ///     Each slot holds that codebook's built flat table for every later frame and stream.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static const T = Array.from({ length: 12 }, () => new OnceLock<FastBook>());
    /// ```
    static T: [OnceLock<FastBook>; 12] = [const { OnceLock::new() }; 12];
    /// What:
    ///     `BUILDERS` is a fixed array of twelve function pointers `fn() -> FastBook`:
    ///     entry `i` is `build_fast_book_for::<i>`,
    ///     the builder for codebook number `i`.
    ///     `[fn() -> FastBook; 12]` is a compile-time array of function pointers,
    ///     the sibling of `Vec<fn() -> FastBook>` (growable heap) and a slice of functions.
    /// Why:
    ///     `OnceLock::get_or_init` needs a no-argument callback;
    ///     a function pointer implements that trait without capturing anything,
    ///     and indexing by `cbn` selects the right one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static const BUILDERS: Array<() => FastBook> = [() => buildFastBookFor(0), /* ... */, () => buildFastBookFor(11)];
    /// ```
    static BUILDERS: [fn() -> FastBook; 12] = [
        build_fast_book_for::<0>,
        build_fast_book_for::<1>,
        build_fast_book_for::<2>,
        build_fast_book_for::<3>,
        build_fast_book_for::<4>,
        build_fast_book_for::<5>,
        build_fast_book_for::<6>,
        build_fast_book_for::<7>,
        build_fast_book_for::<8>,
        build_fast_book_for::<9>,
        build_fast_book_for::<10>,
        build_fast_book_for::<11>,
    ];
    // What:
    //     `if let Some(table) = slot.get() { return table; }` returns the already-built table from one atomic read;
    //     otherwise `return slot.get_or_init(BUILDERS[cbn as usize]);` calls this codebook's named builder once.
    // Why:
    //     The early return avoids even loading the function-pointer array on the path every coded band takes;
    //     `get_or_init` on the cold path builds at most once under a race and takes a function path, not a closure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const table = slot.value;
    // if (table) return table;
    // return slot.getOrInit(BUILDERS[cbn]);
    // ```
    let slot = &T[cbn as usize];
    if let Some(table) = slot.get() {
        return table;
    }
    return slot.get_or_init(BUILDERS[cbn as usize]);
}
