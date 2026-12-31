//! What:
//!     Builders and caches for the flat lookup table of one pair codebook.
//!     A pair table entry packs everything the hot decoder needs into one `u16`:
//!     bits 0 through 4 hold how many bits to consume,
//!     bits 5 through 9 hold `x`,
//!     bits 10 through 14 hold `y`,
//!     and bit 15 is the `E_CODE` flag.
//!     A plain entry has signs already folded into `x` and `y`,
//!     stored as signed five-bit values.
//!     An `E_CODE` entry stores magnitudes only because linbits or sign bits did not fit in the table width;
//!     the caller reads the rest from the stream.
//!     A slot whose length is zero falls back to the slow codebook path.
//! Why:
//!     Most pair codewords and their signs resolve in one array lookup;
//!     building the table once per book keeps that lookup fast for every frame.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type FastPair = { lut: Uint16Array; bits: number };
//! function fastPair(tableIndex: number): FastPair;
//! function buildPair(table: PairTable): FastPair;
//! ```

/// What:
///     `OnceLock` is a cell that stores the built fast table on first use.
///     Its siblings `LazyLock` and `static mut` also hold process-wide state,
///     but `OnceLock` accepts a closure and returns a shared reference safely.
/// Why:
///     Each codebook's flat table is built lazily and then shared by every call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built into JavaScript's lazy module state for a cached table per codebook.
/// ```
use std::sync::OnceLock;

/// What:
///     `PAIR_TABLES` is the array of 32 ISO pair codebooks this module builds flat tables from.
/// Why:
///     Table selection by region picks an index into this array and the builder needs its codebook and linbits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { PAIR_TABLES } from '../codebooks.ts';
/// ```
use super::super::codebooks::PAIR_TABLES;

/// What:
///     `apply_signs` turns magnitudes into signed pair coordinates from sign bits;
///     `fill` writes a codeword entry into every table slot matching its prefix.
/// Why:
///     The pair builder precomputes signed entries and fills table ranges with the shared helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { applySigns, fill } from './lut_filling.ts';
/// ```
use super::lut_filling::{
    apply_signs,
    fill,
};

/// What:
///     `PairTable` is the canonical pair codebook whose codes and dimensions are expanded here.
/// Why:
///     The builder reads its `dim` and `linbits` and codebook arrays to produce the flat entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { PairTable } from './pair_table.ts';
/// ```
use super::pair_table::PairTable;

/// What:
///     `E_CODE: u16` is bit 15 of a pair table entry,
///     marking an entry that needs extra bits read after the codeword.
///     `1 << 15` puts a one in that top bit of a sixteen-bit unsigned integer.
/// Why:
///     A plain entry never uses bit 15 because its values fit in the lower fifteen bits;
///     this sentinel tells the decoder to take the escape path without a second array.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const E_CODE = 1 << 15;
/// ```
pub(super) const E_CODE: u16 = 1 << 15;

/// What:
///     `PAIR_BITS_CAP: u32` caps a pair table at 11 bits and 2048 entries.
///     Its siblings `u16` and `usize` are pointer or count widths;
///     `u32` matches shifts and bit masks used for the table width.
/// Why:
///     Small books get a table just wide enough for their longest code plus signs;
///     large books cap the first level at 11 bits so each table stays a few kilobytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PAIR_BITS_CAP = 11;
/// ```
pub(super) const PAIR_BITS_CAP: u32 = 11;

/// What:
///     `PAIR_ESCAPE_BITS: u32` is the largest number of bits one escaped pair can read after its codeword:
///     two 13-bit linbits fields plus two sign bits.
/// Why:
///     The decoder refills its cache only when it has fewer bits than the next step needs;
///     sizing this constant to the worst escape avoids keeping a huge window for every plain lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PAIR_ESCAPE_BITS = 2 * 13 + 2;
/// ```
pub(super) const PAIR_ESCAPE_BITS: u32 = 2 * 13 + 2;

/// What:
///     `FastPair` is one pair book's flat decode table:
///     `lut` holds `2^bits` packed entries and `bits` is the number of stream bits that index it.
///     `Box<[u16]>` is a heap-allocated fixed-size slice;
///     its siblings `Vec<u16>` (growable) and `&[u16]` (borrowed) would either keep spare capacity or need an owner,
///     while `Box` owns the table for the process lifetime.
///     `bits: u32` matches shift counts;
///     its sibling `u8` would also fit but need widening on every peek.
/// Why:
///     The hot loop reads `fast.bits` to peek and indexes `fast.lut` to decode a pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FastPair = { lut: Uint16Array; bits: number };
/// ```
pub(super) struct FastPair {
    /// What:
    ///     `lut` stores the packed entries indexed by the next `bits` stream bits.
    /// Why:
    ///     One array load resolves a plain pair or flags an escape.
    pub(super) lut: Box<[u16]>,
    /// What:
    ///     `bits` is the table width used for the peek and mask.
    /// Why:
    ///     The decoder must peek exactly the number of bits the table index expects.
    pub(super) bits: u32,
}

/// What:
///     `fast_pair(t)` returns the cached `FastPair` for ISO pair table index `t`.
///     Tables 16 through 23 share one table and tables 24 through 31 share another,
///     because those families have the same codebook and grid and differ only in linbits,
///     which the caller reads from the selected `PairTable` instead of the entry.
///     The expression `if t < 16 { t } else { t & 0x18 }` maps a table index to its family's first index.
/// Why:
///     Building 32 tables when 18 distinct ones suffice saves memory and one-time work;
///     the lookup still keys on table selection exactly as the standard sends it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fastPair(t: number): FastPair {
///   const table = t < 16 ? t : (t & 0x18);
///   return caches[table].getOrInit(() => buildPair(PAIR_TABLES[table]));
/// }
/// ```
pub(super) fn fast_pair(t: usize) -> &'static FastPair {
    // What:
    //     `static T` is an array of 32 `OnceLock<FastPair>` cells initialized empty at compile time.
    //     `const { OnceLock::new() }` builds each empty cell without calling code at startup;
    //     `&'static FastPair` borrows the stored table for the rest of the program.
    // Why:
    //     One cache slot per codebook family keeps the built table alive and shared.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cache: OnceLock<FastPair>[] = Array.from({ length: 32 }, () => new OnceLock());
    // ```
    /// What:
    ///     `T` is the static array of 32 empty cache cells shared by every decode call.
    /// Why:
    ///     One cell per codebook family keeps the built table alive for the process.
    static T: [OnceLock<FastPair>; 32] = [const { OnceLock::new() }; 32];
    let table = if t < 16 { t } else { t & 0x18 };
    // What:
    //     `T[table].get_or_init(|| return build_pair(PAIR_TABLES[table]))` builds the table on first use
    //     and returns the cached reference;
    //     the closure captures `table` and the return makes its closure body's value explicit.
    // Why:
    //     The table depends on the chosen ISO codebook and must exist only once per family.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return T[table].getOrInit(() => buildPair(PAIR_TABLES[table]));
    // ```
    loop {
        if let Some(fast) = T[table].get() {
            return fast;
        }
        let _ = T[table].set(build_pair(PAIR_TABLES[table]));
    }
}

// Codebook indices are below 256 and values are at most 15 in magnitude,
// so every narrowing cast below is exact.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]
/// What:
///     `build_pair(t)` turns one `PairTable` into its flat `FastPair` lookup table.
///     An empty table returns a `bits = 0` table that the decoder recognizes as all zeros.
///     For each codeword it computes the grid coordinates,
///     checks whether the code needs a linbits escape,
///     and either writes every signed entry that fits in the table width
///     or writes one `E_CODE` entry and leaves the signs and linbits to the caller.
/// Why:
///     Precomputing the pair coordinates and signs moves the arithmetic out of the per-codeword hot loop.
///     For example a `(1, 1)` code with two sign bits fills four slots:
///     `(+1,+1)` and `(-1,+1)` and `(+1,-1)` and `(-1,-1)`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildPair(t: PairTable): FastPair {
///   if (t.dim === 0 || t.book.codes.length === 0) return { lut: new Uint16Array(0), bits: 0 };
///   const bits = Math.min(t.book.maxLen + 2, PAIR_BITS_CAP);
///   const lut = new Uint16Array(1 << bits);
///   const d = t.dim;
///   const maxc = t.dim - 1;
///   for (let idx = 0; idx < t.book.codes.length; idx++) {
///     const code = t.book.codes[idx]; const len = t.book.lens[idx];
///     if (len === 0 || len > bits) continue;
///     const x = Math.floor(idx / d); const y = idx % d;
///     const esc = t.linbits > 0 && (x === maxc || y === maxc);
///     const s = (x !== 0 ? 1 : 0) + (y !== 0 ? 1 : 0);
///     if (!esc && len + s <= bits) {
///       for (let sb = 0; sb < (1 << s); sb++) {
///         const [vx, vy] = applySigns([x, y], sb, s);
///         const e = (len + s) | ((vx & 31) << 5) | ((vy & 31) << 10);
///         fill(lut, bits, (code << s) | sb, len + s, e);
///       }
///     } else {
///       const e = E_CODE | len | (x << 5) | (y << 10);
///       fill(lut, bits, code, len, e);
///     }
///   }
///   return { lut, bits };
/// }
/// ```
pub(super) fn build_pair(t: &PairTable) -> FastPair {
    // What:
    //     `if t.dim == 0 || t.book.codes.is_empty()` detects an empty ISO table;
    //     `FastPair { lut: Box::new([]), bits: 0 }` returns an empty boxed slice and zero width.
    // Why:
    //     The empty table codes `(0, 0)` in zero bits;
    //     the decoder checks `bits == 0` and fills its region with zeros without a table lookup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (t.dim === 0 || t.book.codes.length === 0) return { lut: new Uint16Array(0), bits: 0 };
    // ```
    if t.dim == 0 || t.book.codes.is_empty() {
        return FastPair {
            lut: Box::new([]),
            bits: 0,
        };
    }
    // What:
    //     `bits` is the longest codeword plus up to two sign bits,
    //     capped by `PAIR_BITS_CAP`.
    //     `lut` allocates `1 << bits` zero entries;
    //     `d` widens the grid side and `maxc` is its maximum coordinate.
    // Why:
    //     Zero entries are the escape marker for long codewords and the fill step overwrites the rest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bits = Math.min(t.book.maxLen + 2, PAIR_BITS_CAP);
    // const lut = new Uint16Array(1 << bits);
    // const d = t.dim; const maxc = t.dim - 1;
    // ```
    let bits = (u32::from(t.book.max_len) + 2).min(PAIR_BITS_CAP);
    let mut lut = vec![0u16; 1 << bits];
    let d = usize::from(t.dim);
    let maxc = i32::from(t.dim) - 1;
    // What:
    //     `t.book.codes.iter().zip(t.book.lens.iter()).enumerate()` walks each symbol with its index `idx`.
    // Why:
    //     The symbol index splits into the square grid coordinates `x` and `y`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let idx = 0; idx < t.book.codes.length; idx++) { const code = t.book.codes[idx]; const len = t.book.lens[idx]; }
    // ```
    for (idx, (&code, &len)) in t.book.codes.iter().zip(t.book.lens.iter()).enumerate() {
        // What:
        //     `len_bits` widens the length;
        //     an empty or longer-than-table codeword is skipped to leave zero slots for the long-code fallback.
        // Why:
        //     A long codeword cannot index this table and must go to the second-level codebook decoder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lenBits = len; if (lenBits === 0 || lenBits > bits) continue;
        // ```
        let len_bits = u32::from(len);
        if len_bits == 0 || len_bits > bits {
            continue;
        }
        // What:
        //     `x` and `y` split `idx` into the row and column of the square grid;
        //     `esc` is true when linbits is nonzero and a coordinate reaches the maximum.
        //     `s` counts how many coordinates are nonzero and therefore need sign bits.
        // Why:
        //     Those three values decide whether signs and escapes fit in one table entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const x = Math.floor(idx / d); const y = idx % d;
        // const esc = t.linbits > 0 && (x === maxc || y === maxc);
        // const s = (x !== 0 ? 1 : 0) + (y !== 0 ? 1 : 0);
        // ```
        let (x, y) = ((idx / d) as i32, (idx % d) as i32);
        let esc = t.linbits > 0 && (x == maxc || y == maxc);
        let s = u32::from(x != 0) + u32::from(y != 0);
        // What:
        //     `if !esc && len_bits + s <= bits` checks that this pair has no escape and that its signs fit.
        //     The inner loop enumerates all `2^s` sign patterns as `sb`;
        //     `apply_signs` signs the magnitudes,
        //     and the packed entry combines length with signed five-bit values.
        //     `fill` puts that entry into every table slot matching its code and signs.
        // Why:
        //     Four sign combinations for a two-value pair are all precomputed;
        //     for example `code` bits plus sign pattern `01` select `(+, -)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!esc && lenBits + s <= bits) {
        //   for (let sb = 0; sb < (1 << s); sb++) {
        //     const [vx, vy] = applySigns([x, y], sb, s);
        //     const e = (lenBits + s) | ((vx & 31) << 5) | ((vy & 31) << 10);
        //     fill(lut, bits, (code << s) | sb, lenBits + s, e);
        //   }
        // }
        // ```
        if !esc && len_bits + s <= bits {
            for sb in 0..(1u32 << s) {
                let [vx, vy] = apply_signs([x, y], sb, s);
                let e =
                    (len_bits + s) as u16 | ((vx as u16 & 31) << 5) | ((vy as u16 & 31) << 10);
                fill(&mut lut, bits, (u32::from(code) << s) | sb, len_bits + s, e);
            }
        } else {
            // What:
            //     The `else` branch builds an `E_CODE` entry with only the codeword length and unsigned magnitudes,
            //     then fills the slots for the bare codeword.
            // Why:
            //     The caller reads linbits and sign bits from the stream when it sees `E_CODE`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const e = E_CODE | lenBits | (x << 5) | (y << 10);
            // fill(lut, bits, code, lenBits, e);
            // ```
            let e = E_CODE | len_bits as u16 | ((x as u16) << 5) | ((y as u16) << 10);
            fill(&mut lut, bits, u32::from(code), len_bits, e);
        }
    }
    // What:
    //     `FastPair { lut: lut.into_boxed_slice(), bits }` shrinks the growable vector into an owned boxed slice
    //     and pairs it with the table width.
    //     `.into_boxed_slice()` drops spare capacity and returns `Box<[u16]>`.
    // Why:
    //     The table is never resized again;
    //     a boxed slice stores only the entries.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { lut, bits };
    // ```
    return FastPair {
        lut: lut.into_boxed_slice(),
        bits,
    };
}
