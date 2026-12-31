//! What:
//!     One prefix-free Huffman codebook and its lookup tables.
//!     MP3 stores a list of symbol numbers and gives the most common ones short bit codes.
//!     A codebook is two parallel arrays:
//!     `codes[i]` is symbol `i`'s bit pattern and `lens[i]` is how many bits it uses.
//!     Because no code is the start of another code (the book is prefix-free),
//!     reading bits from the most significant end finds exactly one symbol.
//!     For example the small test book maps index 0 to code `0` (1 bit),
//!     index 1 to `10` (2 bits),
//!     index 2 to `110` (3 bits) and index 3 to `111` (3 bits).
//!     The first table turns the next `lut_bits` stream bits into a symbol and length in one array load.
//!     Codes longer than `lut_bits` share a second table keyed by the remaining bits,
//!     and the slow bit-by-bit scan stays as the test oracle.
//! Why:
//!     Every MP3 frame decodes hundreds of these symbols;
//!     the tables are built once from the fixed ISO books and then read for the rest of the process.
//!     Keeping the slow scan beside the fast table lets the tests prove the table matches the definition.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type HuffBook = { codes: Uint16Array; lens: Uint8Array; maxLen: number; lut?: LutSlot[]; long?: LongLut };
//! function decodeIndex(book: HuffBook, r: BitReader): number | undefined;
//! ```

/// What:
///     `OnceLock` is a cell that starts empty and lets the first caller store a value.
///     Later callers borrow that same stored value from any thread.
///     Its siblings are a plain `static` value (which needs a compile-time initializer),
///     `LazyLock` (which runs a closure on first read),
///     and `static mut` (which needs unsafe code and can race).
///     `OnceLock::get_or_init` gives one immutable table shared by every frame.
/// Why:
///     Building a lookup table costs a loop over the codebook;
///     the stream may never select that book,
///     and when it does every later decode reuses the one built table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built into JavaScript's lazy module state: let cached: Lut | undefined;
/// // function lut(book) { return cached ??= buildLut(book); }
/// ```
use std::sync::OnceLock;

/// What:
///     `BitReader` is the crate's MSB-first bit cursor over a frame's main-data bytes.
///     Its siblings are `BitWriter` (which packs bits for tests and the encoder)
///     and the fast `BitCache` used by the production decode loop (which peeks 64 bits at once).
/// Why:
///     The slow reference decoder and the long-code fallback read bits one field at a time through this reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BitReader } from '../bitio.ts';
/// ```
use crate::bitio::BitReader;

/// What:
///     `LUT_BITS_CAP: u8` is the widest first-level table at 12 bits.
///     A `u8` holds 12 directly;
///     its siblings `u32` and `usize` are wider than the bit count needs;
///     `u8` matches `lens`.
/// Why:
///     A 12-bit table has 4096 entries and covers every short ISO codeword in one lookup;
///     capping the width keeps each book's table small,
///     while very long codes use the second-level table instead of a linear scan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LUT_BITS_CAP = 12;
/// ```
const LUT_BITS_CAP: u8 = 12;

/// What:
///     `LutSlot` is one entry of the first-level lookup table:
///     `sym` is the symbol's index in the codebook and `len` is its bit length.
///     `sym: u16` fits codebook indices below 256;
///     its sibling `u8` also fits those indices but leaves no room for the escape sentinel,
///     and `u32` is wider than needed.
///     `len: u8` holds a bit length up to 32;
///     its sibling `u16` is wider than needed.
///     A `len` of 0 marks an escape:
///     either a code longer than the table's width or an invalid prefix.
/// Why:
///     One array load of `(symbol, length)` answers the common case;
///     the length tells the reader how many bits to skip.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LutSlot = { sym: number; len: number };
/// ```
#[derive(Clone, Copy)]
struct LutSlot {
    /// What:
    ///     `sym` is the index of the symbol this table region stands for.
    /// Why:
    ///     The caller turns this index into a pair or quad coordinate.
    sym: u16,
    /// What:
    ///     `len` is how many bits the codeword uses,
    ///     or zero when this slot points at the escape path.
    /// Why:
    ///     The reader skips exactly this many bits after a hit.
    len: u8,
}

/// What:
///     `HuffBook` is one compile-time codebook:
///     borrowed `'static` slices of codewords and bit lengths,
///     the longest code length `max_len`,
///     the first-level table width `lut_bits`,
///     and two lazily filled lookup tables (`lut` and `long`).
///     The slices are `&'static [u16]` and `&'static [u8]`;
///     their siblings are owned `Vec<u16>` (heap allocated at runtime) and fixed arrays `[u16; N]` (known size),
///     while `'static` borrows the static ISO tables that live for the whole program without copying them.
/// Why:
///     Each of the 34 ISO books is static data;
///     one small value carries its shape and builds its lookup tables on first use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HuffBook = { codes: Uint16Array; lens: Uint8Array; maxLen: number; lutBits: number; lut?: LutSlot[]; long?: LongLut };
/// ```
pub struct HuffBook {
    /// What:
    ///     `codes` holds every symbol's codeword right-aligned in its low `lens[i]` bits.
    /// Why:
    ///     The table builder and the bit-by-bit oracle read each symbol's bits from it.
    pub(super) codes: &'static [u16],
    /// What:
    ///     `lens` holds each symbol's bit length,
    ///     index for index with `codes`.
    /// Why:
    ///     The builder needs to know where each codeword starts and ends in the bit stream.
    pub(super) lens: &'static [u8],
    /// What:
    ///     `max_len` is the largest value in `lens` computed in `new`.
    /// Why:
    ///     A failed lookup consumes `max_len` bits and the second-level table is sized from it.
    pub(super) max_len: u8,
    /// What:
    ///     `lut_bits` is the first-level table width,
    ///     `min(max_len, LUT_BITS_CAP)`.
    /// Why:
    ///     Small books need only a small table;
    ///     the decode peeks and indexes by exactly this many bits.
    pub(super) lut_bits: u8,
    /// What:
    ///     `lut` holds the first-level lookup table once it is built.
    /// Why:
    ///     Keeping it in the book means the table is built once for all frames.
    lut: OnceLock<Vec<LutSlot>>,
    /// What:
    ///     `long` holds the second-level table for codes longer than `lut_bits`.
    /// Why:
    ///     Rare long codes still resolve in two table loads instead of a bit-at-a-time scan.
    long: OnceLock<LongLut>,
}

/// What:
///     `LongLut` is the second-level table for codewords longer than `lut_bits`.
///     `width` is how many bits remain after a first-level prefix,
///     `max_len - lut_bits`.
///     `block` maps each first-level prefix to 0 (no long code),
///     or to one plus the block number of its `2^width` slots in `slots`.
///     `Vec<u16>` and `Vec<LutSlot>` are owned growable arrays;
///     their siblings `&[u16]` and `&[LutSlot]` borrow memory that must outlive the table,
///     which a lazily built table cannot borrow until it is built.
/// Why:
///     Before this table a code longer than 12 bits paid a scan over the whole book;
///     a block per long prefix turns that into one index and one load.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LongLut = { width: number; block: Uint16Array; slots: LutSlot[] };
/// ```
struct LongLut {
    /// What:
    ///     `width` is the number of bits after the first-level prefix,
    ///     so each block holds `1 << width` slots.
    /// Why:
    ///     The decode shifts the peeked window right by this amount to find the block.
    width: u32,
    /// What:
    ///     `block` maps each of the `1 << lut_bits` prefixes to its block number plus one,
    ///     or zero when no long code starts with that prefix.
    /// Why:
    ///     The zero sentinel avoids a separate presence array.
    block: Vec<u16>,
    /// What:
    ///     `slots` holds every block back to back,
    ///     each slot carrying the symbol index and full codeword length for the bits after the prefix.
    /// Why:
    ///     After finding the block one mask and one load return the decoded symbol.
    slots: Vec<LutSlot>,
}

/// What:
///     The `impl HuffBook` block holds the constructor,
///     the first- and second-level table builders,
///     both decoders,
///     the encode-side lookup,
///     and the test-only codebook checks.
/// Why:
///     All methods either read the static code arrays or the lazily built tables from those arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HuffBook {
///   constructor(codes: Uint16Array, lens: Uint8Array);
///   decodeIndex(r: BitReader): number | undefined;
///   codeLen(idx: number): [number, number] | undefined;
///   kraftSum(): number;
///   isPrefixFree(): boolean;
/// }
/// ```
impl HuffBook {
    /// What:
    ///     `HuffBook::new(codes, lens)` is a compile-time constructor for one codebook.
    ///     It walks `lens` with a plain `while` loop to find the maximum length `max`,
    ///     then packs the borrowed slices and both empty `OnceLock` cells into a `HuffBook`.
    ///     `const fn` can run while static tables are being built.
    /// Why:
    ///     The codebook statics in `codebooks.rs` are created before main runs;
    ///     computing `max_len` here keeps every book's table width and failure skip exact without repeating numbers in the table file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newHuffBook(codes: Uint16Array, lens: Uint8Array): HuffBook {
    ///   let max = 0; for (let i = 0; i < lens.length; i++) if (lens[i] > max) max = lens[i];
    ///   const lutBits = Math.min(max, LUT_BITS_CAP);
    ///   return { codes, lens, maxLen: max, lutBits, lut: new OnceLock(), long: new OnceLock() };
    /// }
    /// ```
    #[must_use]
    pub const fn new(
        codes: &'static [u16],
        lens: &'static [u8],
    ) -> Self {
        // What:
        //     `let mut max = 0u8; let mut i = 0; while i < lens.len() { ... i += 1; }` walks every length
        //     and keeps the largest in `max`.
        // Why:
        //     `max_len` bounds failed-lookup consumption and sizes the second-level table.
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
        //     `let lut_bits = if max < LUT_BITS_CAP { max } else { LUT_BITS_CAP };` chooses the smaller of the longest code
        //     and the 12-bit cap.
        // Why:
        //     Smaller books do not need a 4096-entry table;
        //     bigger books cap their first level and use the second level for the rest.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lutBits = Math.min(max, LUT_BITS_CAP);
        // ```
        let lut_bits = if max < LUT_BITS_CAP {
            max
        } else {
            LUT_BITS_CAP
        };
        // What:
        //     `Self { ... }` builds the struct value with borrowed slices,
        //     computed `max_len` and `lut_bits`, and two fresh `OnceLock::new()` cells.
        //     `OnceLock::new()` creates an empty cell without allocating table memory yet.
        // Why:
        //     The struct is a `const`, so it must contain only values that can exist at compile time;
        //     the tables are filled later on first decode.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { codes, lens, maxLen: max, lutBits, lut: new OnceLock(), long: new OnceLock() };
        // ```
        return Self {
            codes,
            lens,
            max_len: max,
            lut_bits,
            lut: OnceLock::new(),
            long: OnceLock::new(),
        };
    }

    /// What:
    ///     `long_lut(&self)` builds the second-level table once and returns it.
    ///     For each codeword longer than `lut_bits`,
    ///     it finds the first-level prefix,
    ///     allocates that prefix's block if needed,
    ///     and fills every slot whose extra bits match the codeword.
    ///     Prefix freedom means no two codewords write the same slot.
    /// Why:
    ///     Very long ISO codewords used to be rare and slow;
    ///     a block per prefix makes each of them one extra table lookup.
    ///     Symbol indices are below 256 and block counts below `1 << lut_bits`,
    ///     so the two narrowing casts state their exact range.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function longLut(book: HuffBook): LongLut {
    ///   const lb = book.lutBits;
    ///   const width = book.maxLen - lb;
    ///   const block = new Uint16Array(1 << lb);
    ///   const slots: LutSlot[] = [];
    ///   for (let i = 0; i < book.codes.length; i++) {
    ///     const code = book.codes[i];
    ///     const len = book.lens[i];
    ///     if (len <= lb) continue;
    ///     const rest = len - lb;
    ///     const prefix = code >> rest;
    ///     if (block[prefix] === 0) {
    ///       const start = slots.length;
    ///       slots.length += 1 << width;
    ///       block[prefix] = (start >> width) + 1;
    ///     }
    ///     const base = (block[prefix] - 1) << width;
    ///     const shift = width - rest;
    ///     const start = base + ((code & ((1 << rest) - 1)) << shift);
    ///     for (let k = start; k < start + (1 << shift); k++) slots[k] = { sym: i, len };
    ///   }
    ///   return { width, block, slots };
    /// }
    /// ```
    #[allow(clippy::cast_possible_truncation)]
    fn long_lut(&self) -> &LongLut {
        // What:
        //     `self.long.get_or_init(|| { ... })` runs the closure on first call,
        //     stores its result in the `OnceLock`, and returns a reference to it.
        //     Later calls skip the closure and return the same reference.
        // Why:
        //     The table costs a loop over the book and must exist only once for every caller and thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return book.long.getOrInit(() => buildLongLut(book));
        // ```
        return self.long.get_or_init(|| {
            // What:
            //     `lb` is the first-level width; `width` is how many bits follow it in the longest code.
            // Why:
            //     Every second-level block is indexed by those remaining bits.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const lb = book.lutBits;
            // const width = book.maxLen - lb;
            // ```
            let lb = u32::from(self.lut_bits);
            let width = u32::from(self.max_len) - lb;
            // What:
            //     `block` is a `vec!` of `1 << lb` zeros, one per first-level prefix,
            //     and `slots` starts as an empty growable `Vec`.
            //     `vec![0u16; n]` allocates `n` copies of zero on the heap;
            //     `Vec::new()` starts empty and grows as blocks are reserved.
            // Why:
            //     A prefix with no long code keeps its zero sentinel;
            //     blocks are added only for prefixes that have a long codeword.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const block = new Uint16Array(1 << lb);
            // const slots: LutSlot[] = [];
            // ```
            let mut block = vec![0u16; 1usize << lb];
            let mut slots = Vec::new();
            // What:
            //     `self.codes.iter().zip(self.lens.iter()).enumerate()` walks code and length together
            //     and gives each symbol its index `i`.
            // Why:
            //     The code and its length share one position in the codebook,
            //     and the index is the symbol number the table stores.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let i = 0; i < book.codes.length; i++) { const code = book.codes[i]; const len = book.lens[i]; }
            // ```
            for (i, (&code, &len)) in self.codes.iter().zip(self.lens.iter()).enumerate() {
                // What:
                //     `len_bits` widens the length to `u32` for shifting;
                //     a code of this length or shorter is already answered by the first level.
                // Why:
                //     Skipping short codes avoids overwriting their first-level entries.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const lenBits = len;
                // if (lenBits <= lb) continue;
                // ```
                let len_bits = u32::from(len);
                if len_bits <= lb {
                    continue;
                }
                // What:
                //     `rest` is the bits left after the first-level prefix;
                //     `code_bits` holds the codeword as a `u32`.
                // Why:
                //     `rest` sizes the codeword's suffix pattern and its slot run.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const rest = lenBits - lb;
                // const codeBits = code;
                // ```
                let rest = len_bits - lb;
                let code_bits = u32::from(code);
                // What:
                //     `prefix` is the top `lb` bits of the codeword,
                //     found by shifting away the `rest` low bits.
                // Why:
                //     The first-level table stopped on this prefix and sent the reader here.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const prefix = codeBits >> rest;
                // ```
                let prefix = (code_bits >> rest) as usize;
                // What:
                //     `if block[prefix] == 0` sees a prefix with no block yet;
                //     `slots.resize` appends one zeroed `2^width` block,
                //     and `block[prefix] = (slots.len() >> width) as u16` stores its number plus one.
                // Why:
                //     Each long prefix needs its own block so suffixes of different codewords do not collide.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (block[prefix] === 0) {
                //   slots.length += 1 << width;
                //   block[prefix] = (slots.length >> width) + 1;
                // }
                // ```
                if block[prefix] == 0 {
                    slots.resize(
                        slots.len() + (1usize << width),
                        LutSlot {
                            sym: 0,
                            len: 0,
                        },
                    );
                    block[prefix] = (slots.len() >> width) as u16;
                }
                // What:
                //     `base` is the first slot of this prefix's block;
                //     `shift` is how many bits of this codeword are fixed inside the block;
                //     `start` is the first slot whose remaining `shift` bits are free for any suffix.
                //     The codeword fills `1 << shift` slots because those free low bits can be anything in the stream.
                // Why:
                //     A shorter code matches every continuation of its low bits until the full table width is filled.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const base = (block[prefix] - 1) << width;
                // const shift = width - rest;
                // const start = base + ((codeBits & ((1 << rest) - 1)) << shift);
                // ```
                let base = (usize::from(block[prefix]) - 1) << width;
                let shift = width - rest;
                let start = base + (((code_bits & ((1 << rest) - 1)) as usize) << shift);
                // What:
                //     `for slot in &mut slots[start..start + (1usize << shift)]` borrows each slot in the matched run
                //     as a mutable reference and stores this symbol and full length.
                //     `*slot = ...` writes through the reference;
                //     the `&mut` states that the loop is allowed to change the slots.
                // Why:
                //     Every slot in the run decodes to the same symbol and skips the same number of bits.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let k = start; k < start + (1 << shift); k++) slots[k] = { sym: i, len: lenBits };
                // ```
                for slot in &mut slots[start..start + (1usize << shift)] {
                    *slot = LutSlot {
                        sym: i as u16,
                        len: len_bits as u8,
                    };
                }
            }
            // What:
            //     `LongLut { width, block, slots }` packs the finished pieces into the returned value.
            // Why:
            //     The decode reads all three fields from this one stored struct.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { width, block, slots };
            // ```
            return LongLut {
                width,
                block,
                slots,
            };
        });
    }

    /// What:
    ///     `lut(&self)` builds the first-level table once and returns its slice.
    ///     Every `lut_bits`-bit prefix gets the symbol and length of the codeword that starts with it,
    ///     or stays an escape (zero length) when it heads a longer code or no code.
    /// Why:
    ///     Prefix freedom guarantees a short code never overwrites a long code's prefix region,
    ///     so one table lookup resolves every common short codeword.
    ///     The `i as u16` cast is exact because every ISO book has at most 256 symbols.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function lut(book: HuffBook): LutSlot[] {
    ///   const bits = book.lutBits;
    ///   const t: LutSlot[] = new Array(1 << bits).fill({ sym: 0, len: 0 });
    ///   for (let i = 0; i < book.codes.length; i++) {
    ///     const code = book.codes[i];
    ///     const len = book.lens[i];
    ///     if (len === 0 || len > bits) continue;
    ///     const shift = bits - len;
    ///     const start = code << shift;
    ///     for (let k = start; k < start + (1 << shift); k++) t[k] = { sym: i, len };
    ///   }
    ///   return t;
    /// }
    /// ```
    #[allow(clippy::cast_possible_truncation)]
    fn lut(&self) -> &[LutSlot] {
        // What:
        //     `self.lut.get_or_init(|| { ... })` builds the table on first call
        //     and returns a borrowed slice `&[LutSlot]` of the stored `Vec`.
        // Why:
        //     Every decode uses the same table;
        //     one shared build avoids repeating the fill loop per codeword.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return book.lut.getOrInit(() => buildLut(book));
        // ```
        return self.lut.get_or_init(|| {
            // What:
            //     `bits` is the table width;
            //     `t` allocates `1 << bits` escape slots (symbol 0, length 0).
            // Why:
            //     Empty slots mean "not a short code", which sends the reader to the long-code path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const bits = book.lutBits;
            // const t = new Array(1 << bits).fill({ sym: 0, len: 0 });
            // ```
            let bits = u32::from(self.lut_bits);
            let mut t = vec![
                LutSlot {
                    sym: 0,
                    len: 0
                };
                1usize << bits
            ];
            // What:
            //     The loop walks each codebook entry with its index `i`.
            // Why:
            //     Each short code fills the table range for every continuation of its bits.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let i = 0; i < book.codes.length; i++) { const code = book.codes[i]; const len = book.lens[i]; }
            // ```
            for (i, (&code, &len)) in self.codes.iter().zip(self.lens.iter()).enumerate() {
                // What:
                //     An empty slot or a code longer than the table width is skipped.
                // Why:
                //     Empty slots are not codes,
                //     and longer codes are resolved by the second-level table.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (len === 0 || len > bits) continue;
                // ```
                if len == 0 || u32::from(len) > bits {
                    continue;
                }
                // What:
                //     `shift` is the number of low bits this short code leaves free;
                //     `start` is the first table slot whose prefix is this codeword.
                // Why:
                //     All slots from `start` to `start + (1 << shift)` share this symbol and length.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const shift = bits - len;
                // const start = code << shift;
                // ```
                let shift = bits - u32::from(len);
                let start = (code as usize) << shift;
                // What:
                //     The `for` loop fills that contiguous run with this symbol and length.
                //     `code as usize` widens the code for the array index.
                // Why:
                //     One lookup on any stream prefix in this range returns the symbol.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let k = start; k < start + (1 << shift); k++) t[k] = { sym: i, len };
                // ```
                for slot in &mut t[start..start + (1usize << shift)] {
                    *slot = LutSlot {
                        sym: i as u16,
                        len,
                    };
                }
            }
            // What:
            //     `return t;` hands the built vector to `OnceLock`, which stores it and returns the slice.
            // Why:
            //     The table must outlive this closure and stay borrowed by every later decode.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return t;
            // ```
            return t;
        });
    }

    /// What:
    ///     `decode_index(&self, r)` reads the next codeword from `r` and returns its symbol index,
    ///     or `None` when the bits match no codeword.
    ///     `r: &mut BitReader` borrows the reader as mutable so the method can advance its bit position.
    ///     An empty book returns `Some(0)` without consuming bits because ISO table 0 codes the pair `(0, 0)` in zero bits.
    /// Why:
    ///     Pair and quad readers both ask this book which symbol comes next;
    ///     one lookup handles the common case and the long-code path handles the rest.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function decodeIndex(book: HuffBook, r: BitReader): number | undefined {
    ///   if (book.codes.length === 0) return 0;
    ///   const slot = book.lut()[r.peek(book.lutBits)];
    ///   if (slot.len !== 0) { r.skip(slot.len); return slot.sym; }
    ///   return decodeLong(book, r);
    /// }
    /// ```
    pub fn decode_index(
        &self,
        r: &mut BitReader,
    ) -> Option<usize> {
        // What:
        //     `if self.codes.is_empty()` checks the empty book used for the unused ISO table indices;
        //     `return Some(0)` wraps zero in the present variant of `Option`.
        // Why:
        //     Table 0 represents a constant zero pair in zero bits,
        //     so no bit should move and symbol 0 is the answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (codes.length === 0) return 0;
        // ```
        if self.codes.is_empty() {
            return Some(0);
        }
        // What:
        //     `r.peek(n)` reads the next `n` bits from the top of the reader's cache without consuming them;
        //     `self.lut()[index]` looks up the slot for that prefix.
        //     `u32::from(self.lut_bits)` widens the width for the shift-based peek.
        // Why:
        //     The table lookup needs the upcoming bits before deciding how many to skip.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const slot = lut[r.peek(lutBits)];
        // ```
        let slot = self.lut()[r.peek(u32::from(self.lut_bits)) as usize];
        // What:
        //     `slot.len != 0` means the first level found a short codeword;
        //     `r.skip(...)` advances over its bits,
        //     and `Some(slot.sym as usize)` returns the symbol index wrapped as present.
        // Why:
        //     Short codewords are the common case and need no further lookup.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (slot.len !== 0) { r.skip(slot.len); return slot.sym; }
        // ```
        if slot.len != 0 {
            r.skip(u32::from(slot.len));
            return Some(slot.sym as usize);
        }
        // What:
        //     `return self.decode_long(r);` hands the escape prefix to the second-level table.
        //     The returned `Option<usize>` is either a symbol or `None` on invalid bits.
        // Why:
        //     A zero-length first-level slot means the code is longer than the table or invalid.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return decodeLong(book, r);
        // ```
        return self.decode_long(r);
    }

    /// What:
    ///     `decode_long(&self, r)` resolves an escaped prefix through the second-level table.
    ///     It peeks `max_len` bits,
    ///     finds the block for the top `lut_bits` bits,
    ///     indexes it with the remaining bits,
    ///     and skips the stored codeword length on a hit.
    ///     When no block or slot matches it consumes `max_len` bits and returns `None`,
    ///     exactly as the bit-by-bit scan does before giving up.
    /// Why:
    ///     Long codewords are rare,
    ///     so this path is kept out of line and cold;
    ///     matching the scan's failure consumption keeps the fast and reference decoders bit-identical.
    ///     The test `long_lut_matches_linear_scan` pins that.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function decodeLong(book: HuffBook, r: BitReader): number | undefined {
    ///   const t = book.longLut();
    ///   const window = r.peek(book.maxLen);
    ///   const b = t.block[window >> t.width];
    ///   if (b !== 0) {
    ///     const slot = t.slots[((b - 1) << t.width) | (window & ((1 << t.width) - 1))];
    ///     if (slot.len !== 0) { r.skip(slot.len); return slot.sym; }
    ///   }
    ///   r.skip(book.maxLen);
    ///   return undefined;
    /// }
    /// ```
    #[cold]
    #[inline(never)]
    fn decode_long(
        &self,
        r: &mut BitReader,
    ) -> Option<usize> {
        // What:
        //     `t` borrows the built second-level table;
        //     `window` peeks the next `max_len` bits,
        //     and `b` looks up the block number for the top `lut_bits` bits.
        // Why:
        //     The block number tells whether a long codeword can start at this prefix at all.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const t = book.longLut;
        // const window = r.peek(book.maxLen);
        // const b = t.block[window >> t.width];
        // ```
        let t = self.long_lut();
        let window = r.peek(u32::from(self.max_len));
        let b = t.block[(window >> t.width) as usize];
        // What:
        //     `if b != 0` checks for a block;
        //     `usize::from(b) - 1` turns the stored number back into its block index;
        //     the shifts and mask pick the slot for the bits after the prefix.
        // Why:
        //     A nonzero block means some long codeword starts here;
        //     zero means the bits cannot match any codeword.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (b !== 0) {
        //   const slot = t.slots[((b - 1) << t.width) | (window & ((1 << t.width) - 1))];
        //   ...
        // }
        // ```
        if b != 0 {
            let slot = t.slots
                [((usize::from(b) - 1) << t.width) | (window & ((1 << t.width) - 1)) as usize];
            // What:
            //     `slot.len != 0` means a codeword's suffix matched this slot.
            //     On a match the reader skips the full length stored in the slot and returns the symbol.
            // Why:
            //     The slot's length is the whole codeword length,
            //     even though the reader peeked enough bits for any codeword.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (slot.len !== 0) { r.skip(slot.len); return slot.sym; }
            // ```
            if slot.len != 0 {
                r.skip(u32::from(slot.len));
                return Some(slot.sym as usize);
            }
        }
        // What:
        //     `r.skip(max_len)` consumes the bits the failed scan would have read one at a time,
        //     and `return None` reports that no codeword matched.
        // Why:
        //     A corrupt stream must advance exactly like the oracle so the next field stays in step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // r.skip(book.maxLen);
        // return undefined;
        // ```
        r.skip(u32::from(self.max_len));
        return None;
    }

    /// What:
    ///     `decode_linear(&self, r)` decodes one codeword bit by bit,
    ///     trying every code length from 1 to `max_len` and scanning the book for a match.
    ///     It is the original slow decoder and stays here only as the test oracle for `decode_long`.
    /// Why:
    ///     A direct implementation of the standard's definition is the reference the fast tables are checked against;
    ///     it may be slow because production never calls it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function decodeLinear(book: HuffBook, r: BitReader): number | undefined {
    ///   let code = 0;
    ///   for (let len = 1; len <= book.maxLen; len++) {
    ///     code = (code << 1) | r.read(1);
    ///     for (let i = 0; i < book.codes.length; i++) {
    ///       if (book.lens[i] === len && book.codes[i] === code) return i;
    ///     }
    ///   }
    ///   return undefined;
    /// }
    /// ```
    #[cfg(test)]
    pub(super) fn decode_linear(
        &self,
        r: &mut BitReader,
    ) -> Option<usize> {
        // What:
        //     `code` accumulates the next bits one at a time,
        //     shifted left and OR-ed with the new bit from `r.read(1)`.
        // What:
        //     The inner `for i in 0..self.codes.len()` checks every codebook entry of the current length;
        //     the outer loop runs `len` from 1 through `max_len`.
        // Why:
        //     This is the literal prefix-code definition: grow the candidate bit string and test it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let code = 0;
        // for (let len = 1; len <= book.maxLen; len++) {
        //   code = (code << 1) | r.read(1);
        //   for (let i = 0; i < book.codes.length; i++) {
        //     if (book.lens[i] === len && book.codes[i] === code) return i;
        //   }
        // }
        // ```
        let mut code = 0u32;
        for len in 1..=self.max_len {
            code = (code << 1) | r.read(1);
            for i in 0..self.codes.len() {
                if self.lens[i] == len && u32::from(self.codes[i]) == code {
                    return Some(i);
                }
            }
        }
        // What:
        //     `return None;` reports no codeword matched after reading `max_len` bits.
        // Why:
        //     The caller treats an unmatched bit pattern as a corrupt stream.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }

    /// What:
    ///     `code_len(&self, idx)` gives the codeword and bit length for symbol index `idx`.
    ///     It is the inverse of `decode_index` and returns `None` when `idx` is outside the book.
    ///     The empty book codes index 0 as a zero-length word.
    /// Why:
    ///     The encoder's table search asks which codeword a symbol would use;
    ///     one lookup through the same arrays keeps encoding and decoding in step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function codeLen(book: HuffBook, idx: number): [number, number] | undefined {
    ///   if (book.codes.length === 0) return idx === 0 ? [0, 0] : undefined;
    ///   return idx < book.codes.length ? [book.codes[idx], book.lens[idx]] : undefined;
    /// }
    /// ```
    pub fn code_len(
        &self,
        idx: usize,
    ) -> Option<(u16, u8)> {
        // What:
        //     `if self.codes.is_empty()` handles table 0;
        //     `if idx == 0 { Some((0, 0)) } else { None }` returns the zero-length code for symbol 0
        //     and no result for any other symbol.
        // Why:
        //     Table 0 has no stored bits but still represents the constant pair `(0, 0)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (codes.length === 0) return idx === 0 ? [0, 0] : undefined;
        // ```
        if self.codes.is_empty() {
            return if idx == 0 { Some((0, 0)) } else { None };
        }
        // What:
        //     `match (self.codes.get(idx), self.lens.get(idx))` fetches both arrays through bounds-checked `get`
        //     and destructures the matching pair of `Option` values;
        //     `(Some(&c), Some(&l))` returns the codeword and length wrapped in `Some`,
        //     while any missing side returns `None`.
        //     Fetching both with `get` avoids a second bounds check that indexing `lens[idx]` would add after checking `codes`.
        // Why:
        //     The encoder calls this per cell while searching tables,
        //     so one bounds check per entry matters.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (idx < codes.length) return [codes[idx], lens[idx]];
        // return undefined;
        // ```
        match (self.codes.get(idx), self.lens.get(idx)) {
            (Some(&c), Some(&l)) => return Some((c, l)),
            _ => return None,
        }
    }

    /// What:
    ///     `kraft_sum(&self)` returns the sum of `2^(-length)` over every symbol in the book.
    ///     A complete prefix code has a Kraft sum of exactly 1.
    /// Why:
    ///     The tests check every ISO book is complete,
    ///     which catches a missing or mistranscribed codeword before a real stream decodes to noise.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function kraftSum(book: HuffBook): number {
    ///   return book.lens.reduce((sum, l) => sum + 2 ** (-l), 0);
    /// }
    /// ```
    #[cfg(test)]
    pub fn kraft_sum(&self) -> f64 {
        // What:
        //     `self.lens.iter().map(|&l| ...).sum()` walks every bit length and adds its `2^(-l)` weight.
        //     `2f64.powi(-i32::from(l))` computes that power in double precision;
        //     the closure returns its value because the map closure body has no trailing semicolon.
        // Why:
        //     A complete code uses the whole probability space, so its Kraft sum is 1.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return book.lens.reduce((sum, l) => sum + 2 ** (-l), 0);
        // ```
        return self
            .lens
            .iter()
            .map(|&l| return 2f64.powi(-i32::from(l)))
            .sum();
    }

    /// What:
    ///     `is_prefix_free(&self)` checks that no codeword is the start of another.
    ///     It compares every pair of codes by shifting the longer one down to the shorter one's length.
    /// Why:
    ///     Prefix freedom is what lets a decoder stop at the first matching length;
    ///     a duplicate or prefix code would make two symbols ambiguous in the stream.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function isPrefixFree(book: HuffBook): boolean {
    ///   for (let a = 0; a < book.codes.length; a++)
    ///     for (let b = a + 1; b < book.codes.length; b++) {
    ///       const [short, long, ls, ll] = book.lens[a] <= book.lens[b]
    ///         ? [book.codes[a], book.codes[b], book.lens[a], book.lens[b]]
    ///         : [book.codes[b], book.codes[a], book.lens[b], book.lens[a]];
    ///       if ((long >> (ll - ls)) === short) return false;
    ///     }
    ///   return true;
    /// }
    /// ```
    #[cfg(test)]
    pub fn is_prefix_free(&self) -> bool {
        // What:
        //     The two nested loops pick every ordered pair of distinct entries `a` and `b`.
        // Why:
        //     Prefix freedom is a property of every pair;
        //     checking each unordered pair once is enough because the comparison sorts by length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let a = 0; a < book.codes.length; a++)
        //   for (let b = a + 1; b < book.codes.length; b++) { ... }
        // ```
        for a in 0..self.codes.len() {
            for b in (a + 1)..self.codes.len() {
                // What:
                //     `la` and `lb` are the two lengths;
                //     the `if la <= lb` tuple expression puts the shorter code in `short` and the longer in `long`.
                // Why:
                //     Shifting the longer code by `ll - ls` lines its top bits up with the shorter code,
                //     so one equality test tells whether the shorter is a prefix.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const [short, long, ls, ll] = la <= lb ? [codeA, codeB, la, lb] : [codeB, codeA, lb, la];
                // ```
                let (la, lb) = (self.lens[a], self.lens[b]);
                let (short, long, ls, ll) = if la <= lb {
                    (self.codes[a], self.codes[b], la, lb)
                } else {
                    (self.codes[b], self.codes[a], lb, la)
                };
                // What:
                //     `if (u32::from(long) >> (ll - ls)) == u32::from(short)` shifts the longer code right by the length difference
                //     and compares it with the shorter code;
                //     `return false` reports a prefix collision.
                // Why:
                //     One collision is enough to fail the codebook.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if ((long >> (ll - ls)) === short) return false;
                // ```
                if (u32::from(long) >> (ll - ls)) == u32::from(short) {
                    return false;
                }
            }
        }
        // What:
        //     `return true;` means no pair collided, so every codeword ends before another begins.
        // Why:
        //     The book can be decoded by the first matching codeword length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
        return true;
    }
}
