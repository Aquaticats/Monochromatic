//! What:
//!     A generic canonical-prefix Huffman decoder for the AAC spectral and scalefactor codebooks
//!     (ISO/IEC 14496-3 section 4.A.3).
//!     Each codebook is two parallel `'static` arrays:
//!     `codes[i]` is the codeword bits and `lens[i]` its bit length,
//!     exactly the form the standard's tables ship in.
//!     For example the tiny test book in `huffman_tests.rs` maps index 0 to codeword `0` (1 bit),
//!     index 1 to `10` (2 bits),
//!     index 2 to `110` (3 bits) and index 3 to `111` (3 bits).
//!     Decoding reads bits most-significant-first until a `(length, code)` pair matches;
//!     the codes are prefix-free,
//!     so the first match is the symbol,
//!     and `decode` returns its array index `i`.
//!     The codebook layer then unpacks that index into spectral coefficients or a scalefactor delta.
//!     The slow bit-serial scan is `O(max_len * count)` per codeword;
//!     codebooks are small,
//!     and a two-level lookup table built on first use answers almost every codeword in one load.
//! Why:
//!     Scalefactors and SBR Huffman fields decode through this type on every frame,
//!     and it is the oracle the spectral fast table is tested against.
//!     Keeping the literal scan beside the table proves the table matches the standard's definition.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class HuffBook {
//!   constructor(codes: Uint32Array, lens: Uint8Array);
//!   decode(r: BitReader): number;
//!   decodeScan(r: BitReader): number;
//! }
//! ```

// Untrusted input: narrowing casts are lint-enforced here (H-17).
#![warn(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]

/// What:
///     `BitReader` reads MSB-first bits from the frame and reports bounds errors.
/// Why:
///     The Huffman scan and table lookup both peek and skip bits through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BitReader } from './bits.ts';
/// ```
use crate::bits::BitReader;
/// What:
///     `Error` is this package's error enum and `Result<T>` is `Result<T, Error>`;
///     `Error::invalid("aac: invalid Huffman codeword")` is what the scan returns when no code matches.
/// Why:
///     A corrupt stream can contain a bit pattern no codeword covers;
///     the decoder returns an invalid-data error instead of looping or panicking.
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
///     `HuffBook` is one Huffman codebook:
///     two borrowed `'static` arrays of codewords and lengths,
///     the longest code's bit length `max_len`,
///     and a lazily built two-level lookup table `lut`.
///     `codes: &'static [u32]` borrows the table's 32-bit codeword array baked into the binary
///     (sibling of `Vec<u32>`,
///     which owns heap memory,
///     and `[u32; N]`,
///     fixed at compile time);
///     `'static` means the data lives for the whole program,
///     which static tables do.
///     `lens: &'static [u8]` borrows their bit lengths as bytes (0 to 32).
///     `max_len: u8` is the maximum length so the scan knows where to stop.
///     `lut: std::sync::OnceLock<Lut>` is a cell that starts empty and holds the built lookup table after first use;
///     it is not `const`-constructible with a value,
///     so `new` leaves it empty.
/// Why:
///     Borrowing the static tables avoids copying the standard's data at start-up;
///     the lazy lookup table is only built for books the stream actually uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HuffBook = { codes: Uint32Array; lens: Uint8Array; maxLen: number; lut?: Lut };
/// ```
pub struct HuffBook {
    /// What:
    ///     `codes` holds the codeword bits for each symbol index,
    ///     right-aligned (the low `lens[i]` bits are the code).
    /// Why:
    ///     Both the building loop and the bit-serial scan read each symbol's code from this array.
    codes: &'static [u32],
    /// What:
    ///     `lens` holds the bit length of each symbol's codeword,
    ///     matching `codes` index for index;
    ///     zero marks an unused slot.
    /// Why:
    ///     The length tells the scan how many bits to shift and the table builder where the code ends.
    lens: &'static [u8],
    /// What:
    ///     `max_len` is the largest value in `lens`,
    ///     computed in the const constructor.
    /// Why:
    ///     The bit-serial scan reads at most this many bits before declaring a bit pattern invalid.
    max_len: u8,
    /// What:
    ///     `lut` is the `OnceLock<Lut>` holding the two-level decode table,
    ///     built on first decode.
    /// Why:
    ///     Most codewords are answered by one table load;
    ///     holding the table in the book means it is built once per codebook for all frames and threads.
    lut: std::sync::OnceLock<Lut>,
}

/// What:
///     `Lut` is the two-level decode table:
///     `prim` is a heap vector of `1 << bits` 32-bit entries indexed by the next `bits` bits of the stream;
///     `sub` is a second-level vector for longer codes that share one primary prefix;
///     `bits` is the width of the primary index (at most `LUT_BITS`,
///     11).
///     A primary entry is one of three forms:
///     `sym << 8 | len` for a code that fits,
///     where `len` is bits 0..7 and `sym` is bits 8..;
///     `SUB | offset << 5 | subbits` when longer codes share this primary prefix,
///     with the second-level index `sub[offset + (next subbits bits)]` holding `sym << 8 | len`;
///     or 0 for a prefix no codeword starts with (invalid).
///     `Vec<u32>` is an owned growable array of 32-bit words,
///     sibling of `&[u32]` (borrowed) and `[u32; N]` (fixed length).
/// Why:
///     A single 11-bit table per book would have to cover codes up to 20 bits long (the scalefactor book);
///     a second level allocated only for overflowing prefixes keeps the table small while keeping one load for common codes.
///     Entries need to hold a symbol index (below 289),
///     a length (below 32),
///     a table offset and a sub-width in one 32-bit word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Lut = { prim: Uint32Array; sub: Uint32Array; bits: number };
/// ```
struct Lut {
    /// What:
    ///     `prim` is the primary lookup table of `1 << bits` entries indexed by the leading stream bits.
    /// Why:
    ///     Most codes fit their length inside the primary width,
    ///     so one load and a mask answers them.
    prim: Vec<u32>,
    /// What:
    ///     `sub` is the second-level table:
    ///     slices of it belong to primary prefixes whose codes are longer than `bits`.
    /// Why:
    ///     Only the long-code prefixes allocate a sub-table range,
    ///     which keeps memory small for the 11 spectral books.
    sub: Vec<u32>,
    /// What:
    ///     `bits` is the primary width in bits,
    ///     `LUT_BITS.min(max_len)`;
    ///     at most 11 because that is the chosen table width and at least enough for the shortest book.
    /// Why:
    ///     A smaller book does not need a 2048-entry table,
    ///     and the decode shifts by `bits` to index it.
    bits: u32,
}

/// What:
///     `SUB = 1 << 31` is the top bit of a `u32` primary entry,
///     marking that the entry points into the second-level table.
///     `1 << 31` shifts a 1 into the sign bit position (bit 31).
/// Why:
///     A valid `sym << 8 | len` entry never reaches bit 31 (symbols are below 289 and lengths below 32),
///     so this one bit distinguishes a sub-table pointer from an answer without a second field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SUB = 1 << 31;
/// ```
const SUB: u32 = 1 << 31;

/// What:
///     `LUT_BITS = 11` is the primary lookup width:
///     `2^11 = 2048` entries,
///     8 KiB per book.
///     `u32` holds 11;
///     a `u8` would also fit but shifts and masks use `u32`.
/// Why:
///     Eleven bits covers the full codeword of most symbols in every spectral book
///     while keeping each book's table at 8 KiB;
///     longer codes use the second level.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LUT_BITS = 11;
/// ```
const LUT_BITS: u32 = 11;

/// What:
///     The `impl HuffBook` block holds the constructor,
///     code accessors,
///     table builder and both decoders
///     plus the test-only structural checks (`count`,
///     `kraft_sum`,
///     `is_prefix_free`).
/// Why:
///     Every method either reads the static tables or the lazy lookup table built from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HuffBook {
///   constructor(codes: Uint32Array, lens: Uint8Array);
///   code(i: number): [number, number];
///   decode(r: BitReader): number;
///   decodeScan(r: BitReader): number;
/// }
/// ```
impl HuffBook {
    /// What:
    ///     `HuffBook::new(codes, lens)` is a const constructor for one codebook:
    ///     it scans `lens` with a plain `while` loop to find the maximum length `max`,
    ///     then returns a `HuffBook` borrowing both slices with `max_len = max` and an empty `OnceLock` for `lut`.
    ///     `pub const fn` can run in a static initializer,
    ///     which is how `tables.rs` builds its codebooks at compile time.
    /// Why:
    ///     The static tables are created before any program code runs;
    ///     a const constructor lets them exist without a runtime allocation step,
    ///     and computing `max_len` here keeps the scan bound right for every book automatically.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newHuffBook(codes: Uint32Array, lens: Uint8Array): HuffBook {
    ///   let max = 0; for (const l of lens) if (l > max) max = l;
    ///   return { codes, lens, maxLen: max, lut: new OnceLock() };
    /// }
    /// ```
    pub const fn new(
        codes: &'static [u32],
        lens: &'static [u8],
    ) -> Self {
        // What:
        //     `let mut max = 0u8; let mut i = 0; while i < lens.len() { ... i += 1; }` walks the length slice,
        //     updating `max` whenever a longer code appears. A `while` loop is used because const functions
        //     did not support `for` over slices in the const evaluator at this crate's edition.
        // Why:
        //     `max_len` bounds `decode_scan`'s loop, so it must be exact for each book.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let max = 0;
        // for (let i = 0; i < lens.length; i++) { if (lens[i] > max) max = lens[i]; }
        // ```
        let mut max = 0u8;
        let mut i = 0;
        while i < lens.len() {
            if lens[i] > max {
                max = lens[i];
            }
            i += 1;
        }
        // What:
        //     `return Self { codes, lens, max_len: max, lut: std::sync::OnceLock::new() };`
        //     builds the struct with the borrowed tables, the computed maximum and an empty `OnceLock`.
        // Why:
        //     The `OnceLock` stays empty until the first `decode` call builds the lookup table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { codes, lens, maxLen: max, lut: new OnceLock() };
        // ```
        return Self {
            codes,
            lens,
            max_len: max,
            lut: std::sync::OnceLock::new(),
        };
    }

    /// What:
    ///     `count(&self)` returns the number of symbols as `usize`,
    ///     equal to `self.codes.len()`.
    ///     It is compiled only for tests (`#[cfg(test)]`),
    ///     where the codebook checks compare table sizes.
    /// Why:
    ///     The codebook tests ask each table for its symbol count without reaching into its private field;
    ///     keeping it test-only leaves the production struct's method set to what the decoder calls.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// count(): number { return this.codes.length; }
    /// ```
    #[cfg(test)]
    pub fn count(&self) -> usize {
        return self.codes.len();
    }

    /// What:
    ///     `code(&self, i)` returns the `(codeword, bit_length)` pair of symbol index `i`:
    ///     `self.codes[i]` is the right-aligned bits and `self.lens[i]` the length in bits.
    ///     `i` is a `usize` index,
    ///     the only type Rust slices accept.
    /// Why:
    ///     The encoder side and the tests need to know a symbol's codeword bits and length
    ///     to write a bitstream or to compare the fast table against the scan.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// code(i: number): [number, number] { return [this.codes[i], this.lens[i]]; }
    /// ```
    pub fn code(
        &self,
        i: usize,
    ) -> (u32, u8) {
        return (self.codes[i], self.lens[i]);
    }

    /// What:
    ///     `build_lut(&self)` builds the [`Lut`] two-level table from `codes` and `lens`:
    ///     `bits = LUT_BITS.min(u32::from(self.max_len))` is the primary width;
    ///     `prim` is a `vec![0u32; 1 << bits]` zeroed table;
    ///     `deepest` is a parallel vector recording for each primary prefix the longest overflow length below it.
    ///     In the first loop over `(i, (&c, &raw_len))`,
    ///     a zero length is skipped (unused slot);
    ///     when `l <= bits`,
    ///     `base = (c << (bits - l)) as usize` places the code at the top of its `bits`-wide window
    ///     and the `skip(base).take(1 << (bits - l))` range fills every suffix with `(i << 8) | l`
    ///     (symbol index in the high bits,
    ///     length in the low byte);
    ///     otherwise `p = (c >> (l - bits)) as usize` is the primary prefix and `deepest[p] = deepest[p].max(l - bits)`
    ///     records how many extra bits that prefix needs.
    ///     In the second loop over `deepest`,
    ///     each prefix with `sb > 0` gets a primary entry
    ///     `SUB | (sub.len() << 5) | sb` and a sub-table range of `1 << sb` entries is reserved with `resize`.
    ///     The third loop refills the sub-table ranges for codes longer than `bits`:
    ///     it reads `off` and `sb` from the primary entry,
    ///     computes `tail = l - bits`,
    ///     and fills `sub[base..base + (1 << (sb - tail))]` with `(i << 8) | l`,
    ///     where `base = off + ((c & ((1 << tail) - 1)) << (sb - tail))`.
    ///     Finally `return Lut { prim, sub, bits };` returns it.
    /// Why:
    ///     The two-level layout keeps one load for every code up to 11 bits and two loads for the longer
    ///     scalefactor codes,
    ///     without a 32-bit-wide table.
    ///     The first fill writes one entry range per codeword;
    ///     the second finds the deepest prefix,
    ///     and the third places each long code at its exact sub-table slot.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function buildLut(book: HuffBook): Lut {
    ///   const bits = Math.min(LUT_BITS, book.maxLen);
    ///   const prim = new Uint32Array(1 << bits), deepest = new Uint32Array(1 << bits);
    ///   book.codes.forEach((c, i) => { const l = book.lens[i]; /* fill prim or update deepest */ });
    ///   const sub: number[] = [];
    ///   deepest.forEach((sb, p) => { if (sb > 0) { prim[p] = SUB | (sub.length << 5) | sb; sub.length += 1 << sb; } });
    ///   book.codes.forEach((c, i) => { const l = book.lens[i]; if (l > bits) { /* fill sub range */ } });
    ///   return { prim: Uint32Array.from(prim), sub: Uint32Array.from(sub), bits };
    /// }
    /// ```
    fn build_lut(&self) -> Lut {
        // What:
        //     `let bits = LUT_BITS.min(u32::from(self.max_len));` chooses the narrower of the limit 11 and the longest code;
        //     `let mut prim = vec![0u32; 1 << bits];` allocates the zeroed primary table,
        //     and `let mut deepest = vec![0u32; 1 << bits];` the per-prefix overflow lengths.
        // Why:
        //     A book whose longest code is 9 bits needs only 512 primary entries;
        //     zeroed entries initially mean "invalid prefix" and the later loops overwrite valid ranges.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bits = Math.min(LUT_BITS, book.maxLen);
        // const prim = new Uint32Array(1 << bits);
        // const deepest = new Uint32Array(1 << bits);
        // ```
        let bits = LUT_BITS.min(u32::from(self.max_len));
        let mut prim = vec![0u32; 1 << bits];
        // What:
        //     `let mut deepest = vec![0u32; 1 << bits];` records the longest overflow below each primary prefix.
        // Why:
        //     The first pass learns which prefixes need a second-level table before any ranges are allocated.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const deepest = new Uint32Array(1 << bits);
        // ```
        // Longest code under each primary prefix that overflows the table.
        let mut deepest = vec![0u32; 1 << bits];
        // What:
        //     `for (i, (&c, &raw_len)) in self.codes.iter().zip(self.lens).enumerate()` walks every symbol with its index,
        //     pairing a codeword with its length by zipping the two arrays.
        //     `let l = u32::from(raw_len); if l == 0 { continue; }` skips unused slots (length zero).
        //     `if l <= bits` computes `base` and fills `prim.iter_mut().skip(base).take(1 << (bits - l))` with `(i << 8) | l`;
        //     the `#[allow(clippy::cast_possible_truncation)]` records that a symbol index below 289 fits in `u32`.
        //     Otherwise `let p = (c >> (l - bits)) as usize; deepest[p] = deepest[p].max(l - bits);` records the overflow.
        // Why:
        //     A short code covers every primary index sharing its bits, so the fill range is its full suffix space;
        //     a long code only marks how many extra bits its primary prefix needs.
        // Gotcha:
        //     `1 << (bits - l)` is the count of primary indices below this codeword; it is a shift amount, not a mask.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < book.codes.length; i++) {
        //   const c = book.codes[i], l = book.lens[i];
        //   if (l === 0) continue;
        //   if (l <= bits) { const base = c << (bits - l); prim.fill((i << 8) | l, base, base + (1 << (bits - l))); }
        //   else { const p = c >>> (l - bits); deepest[p] = Math.max(deepest[p], l - bits); }
        // }
        // ```
        for (i, (&c, &raw_len)) in self.codes.iter().zip(self.lens).enumerate() {
            let l = u32::from(raw_len);
            if l == 0 {
                continue;
            }
            if l <= bits {
                let base = (c << (bits - l)) as usize;
                for e in prim.iter_mut().skip(base).take(1 << (bits - l)) {
                    #[allow(
                        clippy::cast_possible_truncation,
                        reason = "a symbol index (< 289 entries) fits in u32"
                    )]
                    let v = ((i as u32) << 8) | l;
                    *e = v;
                }
            } else {
                let p = (c >> (l - bits)) as usize;
                deepest[p] = deepest[p].max(l - bits);
            }
        }
        // What:
        //     `let mut sub = Vec::new();` starts the empty second-level table.
        //     `for (p, &sb) in deepest.iter().enumerate()` visits each primary prefix with its overflow length;
        //     when `sb > 0`, `v = SUB | ((sub.len() as u32) << 5) | sb` encodes the kind bit, the sub-table offset in bits 5 and up,
        //     and the sub-width `sb` in bits 0..4; `prim[p] = v;` stores it, and
        //     `sub.resize(sub.len() + (1 << sb), 0);` reserves `2^sb` zeroed second-level slots.
        //     The cast allow records that the sub-table holds at most `2^16` entries.
        // Why:
        //     Each overflowing prefix gets a contiguous range in `sub`, and its primary entry stores the offset and width
        //     so the decode can index the right range with the following bits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sub: number[] = [];
        // deepest.forEach((sb, p) => {
        //   if (sb > 0) { prim[p] = SUB | (sub.length << 5) | sb; sub.length += 1 << sb; }
        // });
        // ```
        let mut sub = Vec::new();
        for (p, &sb) in deepest.iter().enumerate() {
            if sb > 0 {
                #[allow(
                    clippy::cast_possible_truncation,
                    reason = "the sub-table holds at most 2^16 entries"
                )]
                let v = SUB | ((sub.len() as u32) << 5) | sb;
                prim[p] = v;
                sub.resize(sub.len() + (1 << sb), 0);
            }
        }
        // What:
        //     The second pass over `(i, (&c, &raw_len))` skips every code with `l <= bits` (`continue`);
        //     for a long code it reads its primary entry `e = prim[(c >> (l - bits)) as usize]`,
        //     unpacks `off = (e & !SUB) >> 5` and `sb = e & 31`,
        //     sets `tail = l - bits` (bits below the primary prefix),
        //     computes `base = off + ((c & ((1 << tail) - 1)) << (sb - tail)) as usize`,
        //     and fills `sub[base..base + (1 << (sb - tail))]` with `(i << 8) | l`.
        // Why:
        //     A long code's suffix below the primary prefix is `tail` bits; the sub-table slots after it are free for any
        //     continuation, so the code fills its own slot and all shorter continuations share it.
        // Gotcha:
        //     `!(SUB)` clears the kind bit before shifting the offset out; `e & 31` takes the five-bit width field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < book.codes.length; i++) {
        //   const c = book.codes[i], l = book.lens[i];
        //   if (l <= bits) continue;
        //   const e = prim[c >>> (l - bits)];
        //   const off = (e & ~SUB) >>> 5, sb = e & 31, tail = l - bits;
        //   const base = off + ((c & ((1 << tail) - 1)) << (sb - tail));
        //   sub.fill((i << 8) | l, base, base + (1 << (sb - tail)));
        // }
        // ```
        for (i, (&c, &raw_len)) in self.codes.iter().zip(self.lens).enumerate() {
            let l = u32::from(raw_len);
            if l <= bits {
                continue;
            }
            let e = prim[(c >> (l - bits)) as usize];
            let (off, sb) = (((e & !SUB) >> 5) as usize, e & 31);
            let tail = l - bits; // bits of this code below the primary prefix
            let base = off + ((c & ((1 << tail) - 1)) << (sb - tail)) as usize;
            for x in sub.iter_mut().skip(base).take(1 << (sb - tail)) {
                #[allow(
                    clippy::cast_possible_truncation,
                    reason = "a symbol index (< 289 entries) fits in u32"
                )]
                let v = ((i as u32) << 8) | l;
                *x = v;
            }
        }
        // What:
        //     `return Lut { prim, sub, bits };` returns the filled two-level table.
        // Why:
        //     The `OnceLock` stores it for every future decode of this book.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { prim, sub, bits };
        // ```
        return Lut {
            prim,
            sub,
            bits,
        };
    }

    /// What:
    ///     `decode(&self, r)` decodes the next codeword and returns its symbol index as `u16`:
    ///     it first takes the cached `lut = self.lut.get()`,
    ///     or builds and stores one with `build_lut` when empty;
    ///     then `e = lut.prim[r.peek_bits(lut.bits) as usize]` indexes the primary table by the next `bits` bits.
    ///     If `e & SUB != 0`,
    ///     the entry points into the second level:
    ///     `sb = e & 31` is the extra width,
    ///     `idx = r.peek_bits(lut.bits + sb) & ((1 << sb) - 1)` takes the following bits,
    ///     and `e = lut.sub[((e & !SUB) >> 5) as usize + idx as usize]` looks up the second level.
    ///     If `e != 0`:
    ///     `r.skip((e & 0xFF) as usize)?` consumes the code length,
    ///     and `(e >> 8) as u16` is returned as the symbol.
    ///     Otherwise it returns `self.decode_scan(r)`,
    ///     the bit-serial fallback for invalid or uncovered prefixes.
    ///     `#[inline]` lets callers inline the one-load fast path.
    /// Why:
    ///     Almost every codeword fits 11 bits and is answered by one array load,
    ///     one shift and one skip;
    ///     the scan remains as the correct oracle for any bit pattern the table didn't cover.
    /// Gotcha:
    ///     An invalid prefix (entry 0) falls back to the scan rather than returning an error directly,
    ///     so the scan reads the same bits bit by bit and reports the standard's invalid-codeword error.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decode(r: BitReader): number {
    ///   const lut = this.getOrBuildLut();
    ///   let e = lut.prim[r.peekBits(lut.bits)];
    ///   if ((e & SUB) !== 0) { const sb = e & 31; const idx = r.peekBits(lut.bits + sb) & ((1 << sb) - 1); e = lut.sub[((e & ~SUB) >>> 5) + idx]; }
    ///   if (e !== 0) { r.skip(e & 0xFF); return e >>> 8; }
    ///   return this.decodeScan(r);
    /// }
    /// ```
    #[inline]
    pub fn decode(
        &self,
        r: &mut BitReader,
    ) -> Result<u16> {
        // What:
        //     `let lut = match self.lut.get() { Some(lut) => lut, None => { ... } };` matches on `Option<&Lut>`:
        //     `Some(lut)` borrows the cached table, while the `None` arm builds it once with `self.lut.set(self.build_lut())`
        //     and reads the stored reference back with `self.lut.get().expect("the Huffman table was built")`.
        // Why:
        //     This method decodes every scalefactor and SBR Huffman codeword; matching on `get()` takes one atomic read
        //     on the already-built path, the same single read `OnceLock::get_or_init` takes, so no closure is needed
        //     and no extra atomic load is paid.
        // Gotcha:
        //     `let _ =` discards the `set` result when two threads race; both tables are identical, so losing the race is safe.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let lut = this.lut.value;
        // if (!lut) { this.lut.set(this.buildLut()); lut = this.lut.value!; }
        // ```
        let lut = match self.lut.get() {
            Some(lut) => lut,
            None => {
                // What:
                //     `let _ = self.lut.set(self.build_lut());` builds the table and stores it in the slot;
                //     the discard handles the case where another thread stored an identical table first.
                // Why:
                //     The build is expensive and must happen once; `set` is thread-safe and returns the rejected value
                //     only when the slot was already full.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.lut.set(this.buildLut());
                // ```
                let _ = self.lut.set(self.build_lut());
                // What:
                //     `self.lut.get().expect("the Huffman table was built")` reads the stored reference back,
                //     panicking with the message only if the slot is mysteriously still empty.
                // Why:
                //     `Lut` is not `Copy` and this method needs a borrowed `&Lut` with the book's lifetime;
                //     the `expect` documents the invariant that the `set` just above filled the slot.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.lut.value!
                // ```
                self.lut.get().expect("the Huffman table was built")
            }
        };
        // What:
        //     `let mut e = lut.prim[r.peek_bits(lut.bits) as usize];` peeks the next `bits` bits without consuming them
        //     and loads the primary entry; `e` is `mut` because the second-level step replaces it.
        // Why:
        //     Peeking lets the table read the whole code before deciding how many bits its length field consumes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let e = lut.prim[r.peekBits(lut.bits)];
        // ```
        let mut e = lut.prim[r.peek_bits(lut.bits) as usize];
        // What:
        //     `if e & SUB != 0` checks the secondary-table marker bit;
        //     inside, `let sb = e & 31;` is the sub-width, `idx = r.peek_bits(lut.bits + sb) & ((1 << sb) - 1)` is the bits after
        //     the primary prefix, and `e = lut.sub[((e & !SUB) >> 5) as usize + idx as usize]` replaces `e` with the sub-table entry.
        //     The next comment line restates that this is a long code indexed by the bits after the prefix.
        // Why:
        //     A code longer than `bits` needs a second level; the primary entry's offset and width select its range.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if ((e & SUB) !== 0) {
        //   const sb = e & 31;
        //   const idx = r.peekBits(lut.bits + sb) & ((1 << sb) - 1);
        //   e = lut.sub[((e & ~SUB) >>> 5) + idx];
        // }
        // ```
        if e & SUB != 0 {
            // A long code: index the second level with the bits after the prefix.
            let sb = e & 31;
            let idx = r.peek_bits(lut.bits + sb) & ((1 << sb) - 1);
            e = lut.sub[((e & !SUB) >> 5) as usize + idx as usize];
        }
        // What:
        //     `if e != 0` means a valid entry was found: `r.skip((e & 0xFF) as usize)?` consumes the code's length bits
        //     (bits 0 to 7 of the entry), and the tail expression returns `Ok((e >> 8) as u16)`
        //     (the symbol index in bits 8 and up) with its cast allow note because the index is below 289.
        // Why:
        //     The length field is the number of bits to advance; the symbol index is what the caller unpacks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (e !== 0) { r.skip(e & 0xFF); return e >>> 8; }
        // ```
        if e != 0 {
            r.skip((e & 0xFF) as usize)?;
            #[allow(
                clippy::cast_possible_truncation,
                reason = "entries store a symbol index (< 289) above the length byte"
            )]
            let v = (e >> 8) as u16;
            return Ok(v);
        }
        // What:
        //     `return self.decode_scan(r);` falls back to the bit-serial decoder when the entry is 0,
        //     which either finds a code the table lacks or returns the invalid-codeword error.
        // Why:
        //     Correctness does not depend on the table covering every bit pattern, because the scan sees each bit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.decodeScan(r);
        // ```
        return self.decode_scan(r);
    }

    /// What:
    ///     `decode_scan(&self, r)` is the bit-serial scan decoder (test oracle and fallback):
    ///     `code = 0u32` accumulates bits;
    ///     `for len in 1..=self.max_len` reads one bit at a time
    ///     (`code = (code << 1) | r.read_bit()?`) and scans every symbol `i in 0..self.codes.len()`
    ///     for `self.lens[i] == len && self.codes[i] == code`;
    ///     the first match returns `Ok(i as u16)`
    ///     (the cast allow notes the index fits 16 bits).
    ///     If no length matches,
    ///     `return Err(Error::invalid("aac: invalid Huffman codeword"));`.
    /// Why:
    ///     This is the definition of a prefix-free Huffman code read bit by bit;
    ///     it is slow but exact,
    ///     and the tests compare the table decoder against it on every codeword of every book.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decodeScan(r: BitReader): number {
    ///   let code = 0;
    ///   for (let len = 1; len <= this.maxLen; len++) {
    ///     code = ((code << 1) | r.readBit());
    ///     for (let i = 0; i < this.codes.length; i++) if (this.lens[i] === len && this.codes[i] === code) return i;
    ///   }
    ///   return failure(Error.invalid('aac: invalid Huffman codeword'));
    /// }
    /// ```
    pub fn decode_scan(
        &self,
        r: &mut BitReader,
    ) -> Result<u16> {
        // What:
        //     `let mut code = 0u32;` starts the accumulator for the bits read so far.
        // Why:
        //     Each step shifts it left and inserts the next bit, building the codeword one bit at a time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let code = 0;
        // ```
        let mut code = 0u32;
        // What:
        //     `for len in 1..=self.max_len` tries code lengths from one bit up to the book's longest;
        //     `code = (code << 1) | r.read_bit()?;` shifts in the next bit, propagating a read error.
        // Why:
        //     Prefix-free codes are distinguished only by their length, so the loop grows the candidate code one bit at a time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let len = 1; len <= this.maxLen; len++) {
        //   code = ((code << 1) | r.readBit());
        // }
        // ```
        for len in 1..=self.max_len {
            code = (code << 1) | r.read_bit()?;
            // What:
            //     `for i in 0..self.codes.len()` scans every symbol; `if self.lens[i] == len && self.codes[i] == code`
            //     matches length and bits, then `let v = i as u16; return Ok(v);` returns the index.
            // Why:
            //     Linear scan is fine for small codebooks and avoids any table error; the cast allow notes the index fits in `u16`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let i = 0; i < this.codes.length; i++) if (this.lens[i] === len && this.codes[i] === code) return i;
            // ```
            for i in 0..self.codes.len() {
                if self.lens[i] == len && self.codes[i] == code {
                    #[allow(
                        clippy::cast_possible_truncation,
                        reason = "a symbol index (< 289 entries) fits in u16"
                    )]
                    let v = i as u16;
                    return Ok(v);
                }
            }
        }
        // What:
        //     `return Err(Error::invalid("aac: invalid Huffman codeword"));` reports that no code matched after `max_len` bits.
        // Why:
        //     A stream with an uncovered bit pattern is invalid input, and the error tells the frame decoder which step failed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return failure(Error.invalid('aac: invalid Huffman codeword'));
        // ```
        return Err(Error::invalid("aac: invalid Huffman codeword"));
    }

    /// What:
    ///     `kraft_sum(&self)` returns the Kraft sum `sum(2^-lens[i])` as `f64`:
    ///     for a complete prefix code it equals 1.0,
    ///     and for an incomplete code it is slightly less than 1.0.
    ///     `lens.iter().map(|&l| 2f64.powi(-i32::from(l))).sum()` maps each length to its term and sums them;
    ///     `f64` gives enough precision to compare against 1.0 with a small tolerance in the tests.
    /// Why:
    ///     The test `codebooks_are_structurally_valid` checks the transcribed tables are complete prefix codes
    ///     by asserting this sum is 1.0;
    ///     a transcription error shows up here before any stream decodes wrongly.
    ///     Only tests call it,
    ///     so it is compiled out of production.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// kraftSum(): number { return sum(this.lens.map((l) => 2 ** -l)); }
    /// ```
    #[cfg(test)]
    pub fn kraft_sum(&self) -> f64 {
        // What:
        //     The tail expression maps each length `&l` to `2f64.powi(-i32::from(l))` (2 to the power -length)
        //     and `.sum()` adds them into one `f64`.
        // Why:
        //     The Kraft inequality is the definition of a prefix code's total code-space; complete tables sum to exactly 1.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.lens.map((l) => 2 ** -l).reduce((a, b) => a + b, 0);
        // ```
        return self
            .lens
            .iter()
            .map(|&l| return 2f64.powi(-i32::from(l)))
            .sum();
    }

    /// What:
    ///     `is_prefix_free(&self)` returns `true` when no codeword is a prefix of another:
    ///     for every pair of symbols `a < b`,
    ///     it orders them by length (`la <= lb`),
    ///     and checks whether the longer code shifted right by the length difference equals the shorter code
    ///     (`long_c >> (long_l - short_l) == short_c`);
    ///     if so it returns `false`,
    ///     and otherwise `true`.
    /// Why:
    ///     A Huffman table is only decodable bit by bit when no code is a prefix of another;
    ///     the tests assert this for every transcribed table so a wrong bit or length is caught at test time.
    ///     Only tests call it,
    ///     so it is compiled out of production.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isPrefixFree(): boolean {
    ///   for (let a = 0; a < this.codes.length; a++) for (let b = a + 1; b < this.codes.length; b++) {
    ///     const [shortL, shortC, longL, longC] = orderByLength(this.lens[a], this.codes[a], this.lens[b], this.codes[b]);
    ///     if ((longC >>> (longL - shortL)) === shortC) return false;
    ///   }
    ///   return true;
    /// }
    /// ```
    #[cfg(test)]
    pub fn is_prefix_free(&self) -> bool {
        // What:
        //     `for a in 0..self.codes.len()` and `for b in (a + 1)..self.codes.len()` visit each unordered pair once.
        //     `(la, ca)` and `(lb, cb)` read the two lengths and codes; the `let (short_l, short_c, long_l, long_c) = if ...`
        //     swaps them so `short_l <= long_l`. Then `if long_c >> (long_l - short_l) == short_c { return false; }`.
        // Why:
        //     If the longer code's top bits equal the shorter code, a decoder could stop early at the shorter symbol,
        //     so the table would be ambiguous.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let a = 0; a < this.codes.length; a++) for (let b = a + 1; b < this.codes.length; b++) {
        //   const la = this.lens[a], ca = this.codes[a], lb = this.lens[b], cb = this.codes[b];
        //   const [sl, sc, ll, lc] = la <= lb ? [la, ca, lb, cb] : [lb, cb, la, ca];
        //   if ((lc >>> (ll - sl)) === sc) return false;
        // }
        // return true;
        // ```
        for a in 0..self.codes.len() {
            for b in (a + 1)..self.codes.len() {
                let (la, ca) = (self.lens[a], self.codes[a]);
                let (lb, cb) = (self.lens[b], self.codes[b]);
                let (short_l, short_c, long_l, long_c) = if la <= lb {
                    (la, ca, lb, cb)
                } else {
                    (lb, cb, la, ca)
                };
                if long_c >> (long_l - short_l) == short_c {
                    return false;
                }
            }
        }
        // What:
        //     `return true;` means no pair had one code as the prefix of another.
        // Why:
        //     The test can assert a clean structural property of the transcription.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
        return true;
    }
}

/// What:
///     The sidecar test module `huffman_tests` (file `huffman_tests.rs`) checks the table decoder against the scan
///     on a synthetic book and on every spectral and scalefactor codebook,
///     plus the Kraft sum and prefix freedom.
/// Why:
///     Tests live in sidecar files by repository rule and remain a child module so they can call private helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // built in: vitest imports the test file directly
/// ```
#[cfg(test)]
#[path = "huffman_tests.rs"]
mod huffman_tests;
