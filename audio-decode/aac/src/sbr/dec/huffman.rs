//! What:
//!     The Huffman codebooks that read SBR envelope and noise levels from the bitstream.
//!     A Huffman code is a prefix code:
//!     the standard assigns short bit patterns to frequent differences (often 0) and longer patterns to rare ones,
//!     so an envelope level costs a few bits instead of eight.
//!     Each book is a table of symbols given as `(symbol, code length)` in canonical order:
//!     the canonical construction gives the first symbol the all-zero code,
//!     then each following symbol the next binary number of its length.
//!     A worked example in numbers:
//!     symbols `(1, 1)` then `(3, 2)` give `(1)` the code `0` (one bit),
//!     and after advancing by `1 << (32 - 1)` the 32-bit counter starts with `10`,
//!     so `(3)` has the two-bit code `10`;
//!     the code `11` is unused and decodes as an error.
//!     For speed the book also builds a 512-entry lookup table (`SBR_LUT_BITS = 9`):
//!     a code of length `l` fills `2^(9 - l)` entries,
//!     so one peek of 9 bits finds every code up to 9 bits long;
//!     longer codes scan the symbol list.
//! Why:
//!     Envelope levels are coded per band and per envelope on every frame;
//!     building the lookup table once keeps each level read to one shift,
//!     one index and one skip.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class SbrBook {
//!   entries: [number, number, number][]; // [code, length, value]
//!   lut: number[]; // 512 entries, index + 1 of a short code's symbol, 0 = longer code
//!   static new(tab: { syms: [number, number][]; offset: number }): SbrBook;
//!   decode(r: BitReader): number;
//! }
//! function books(): Books;
//! ```

/// What:
///     The ten SBR level Huffman tables from `../tables/huffman_codebooks.rs`:
///     `HUFF_ENV_1_5DB_T` and `_F` are the 1.5 dB envelope books (time and frequency delta),
///     `HUFF_ENV_3_0DB_T` and `_F` the 3.0 dB envelope books,
///     `HUFF_ENV_BAL_1_5DB_T` and `_F` and `HUFF_ENV_BAL_3_0DB_T` and `_F` the coupled
///     (balanced) pair-channel versions of those four,
///     and `HUFF_NOISE_3_0DB_T` and `HUFF_NOISE_BAL_3_0DB_T` the noise-level books.
///     Each table is a `(&[(u8, u8)], i32)` tuple:
///     a list of `(symbol, code length)` pairs and an offset added to every decoded symbol.
/// Why:
///     The envelope and noise readers pick one book from this group by channel coupling and amplitude resolution;
///     importing them here puts them under the code that builds them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HUFF_ENV_1_5DB_F, HUFF_ENV_1_5DB_T, HUFF_ENV_3_0DB_F, HUFF_ENV_3_0DB_T,
///          HUFF_ENV_BAL_1_5DB_F, HUFF_ENV_BAL_1_5DB_T, HUFF_ENV_BAL_3_0DB_F,
///          HUFF_ENV_BAL_3_0DB_T, HUFF_NOISE_3_0DB_T, HUFF_NOISE_BAL_3_0DB_T } from '../tables/huffman_codebooks.ts';
/// ```
use super::super::tables::{
    HUFF_ENV_1_5DB_F,
    HUFF_ENV_1_5DB_T,
    HUFF_ENV_3_0DB_F,
    HUFF_ENV_3_0DB_T,
    HUFF_ENV_BAL_1_5DB_F,
    HUFF_ENV_BAL_1_5DB_T,
    HUFF_ENV_BAL_3_0DB_F,
    HUFF_ENV_BAL_3_0DB_T,
    HUFF_NOISE_3_0DB_T,
    HUFF_NOISE_BAL_3_0DB_T,
};

/// What:
///     `Result` is this crate's standard result type alias,
///     `Result<T, crate::Error>`,
///     used by every fallible function in the decoder.
///     Its sibling `std::result::Result` is the same type with the error spelled out;
///     the alias keeps every signature bound to the crate's one error type.
/// Why:
///     `SbrBook::decode` fails when a bit pattern matches no codeword,
///     and the decoder reports that as the crate's invalid-data error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: TypeScript functions throw an Error instead of returning a Result.
/// ```
use crate::Result;

/// What:
///     `BitReader` is this crate's bit-level reader from `bits.rs`:
///     it holds a byte slice and a bit position,
///     with `peek_bits` to look ahead without moving
///     and `skip` to advance.
/// Why:
///     Huffman decoding peeks at the next bits to find a codeword and then skips its length,
///     so the reader must not consume bits until the codeword is known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { BitReader } from '../../bits.ts';
/// ```
use crate::bits::BitReader;

/// What:
///     `OnceLock` is a cell written once and then read-only,
///     safe to share across threads.
///     Its siblings `static mut` (unsafe mutable global) and `LazyLock` differ in what they allow;
///     `OnceLock::get_or_init` lets the first caller build the books and every later caller borrow the same value.
///     A plain `static` needs a constant initializer,
///     and building the books is not constant.
/// Why:
///     Building the ten books' lookup tables costs thousands of operations once per process,
///     and every frame of every stream reuses the same books.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let cachedBooks: Books | undefined;
/// function books(): Books { return cachedBooks ??= buildBooks(); }
/// ```
use std::sync::OnceLock;

/// What:
///     `SbrBook` is one compiled Huffman book:
///     `entries` lists every codeword as `(code, length, value)`,
///     and `lut` is the 512-entry fast lookup indexed by the next 9 bits.
///     `pub` exposes it inside the crate through the `dec` module's re-export;
///     Parametric Stereo uses the same type for its own books.
/// Why:
///     One type holds both the canonical code list for long codes and the fast table for short codes,
///     so every level read goes through one `decode` method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SbrBook {
///   entries: [number, number, number][];
///   lut: number[];
/// }
/// ```
pub struct SbrBook {
    /// What:
    ///     `entries` holds one `(code, length, value)` triple per symbol,
    ///     in the order the canonical code assigns them:
    ///     `code` is the bit pattern right-aligned in a `u32`
    ///     (an unsigned 32-bit integer,
    ///     siblings `u16`,
    ///     `u64`,
    ///     `usize`),
    ///     `length` is the code length in bits in a `u8` (unsigned 8-bit integer,
    ///     siblings `u16`,
    ///     usize),
    ///     and `value` is the decoded signed symbol in an `i32` (signed 32-bit,
    ///     siblings `i64`,
    ///     `isize`) because differences can be negative.
    ///     `Vec<(u32, u8, i32)>` is a heap-allocated growable array of those triples;
    ///     its siblings are a fixed slice `&[(u32, u8, i32)]` and separate arrays per field;
    ///     a `Vec` is used because the length is known only from the table passed to `new` and the
    ///     book owns its entries.
    /// Why:
    ///     Codes longer than 9 bits do not fit the lookup table and are matched against this list,
    ///     and the test checks the code lengths here for prefix completeness.
    pub(super) entries: Vec<(u32, u8, i32)>,
    /// What:
    ///     `lut` is the fast lookup table indexed by the next 9 bits:
    ///     entry `i` stores the `entries` index plus one of the short codeword covering that pattern,
    ///     and 0 means "no short codeword,
    ///     scan `entries`".
    ///     `Vec<u16>` is a heap array of unsigned 16-bit integers (siblings `u8`,
    ///     `u32`,
    ///     `usize`);
    ///     `u16` is wide enough for a codebook index and doubles the entries a cache line holds compared with `u32`.
    ///     The stored value is index + 1 because 0 is a valid index and 0 is the "miss" marker.
    /// Why:
    ///     One array index replaces scanning the symbol list for the common short codes.
    pub(super) lut: Vec<u16>,
}

/// What:
///     `SBR_LUT_BITS` is the number of leading bits the fast lookup table indexes:
///     9.
///     It is a `u32` (unsigned 32-bit integer,
///     siblings `usize`,
///     `u8`,
///     `u64`) because it is used in shifts and bit counts with `u32` operands.
/// Why:
///     A 9-bit table has 512 entries and covers all codes up to 9 bits long;
///     the ten SBR books' short codes all fit,
///     which makes the common decode one lookup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SBR_LUT_BITS = 9;
/// ```
const SBR_LUT_BITS: u32 = 9;

/// What:
///     `SbrBook` has two methods:
///     `new` compiles one Huffman table into its code list and lookup table,
///     and `decode` reads one symbol from a bit reader.
/// Why:
///     Building and reading are the only operations the decoder and Parametric Stereo need.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on class SbrBook
/// ```
impl SbrBook {
    /// What:
    ///     `new` takes one table `(symbols, offset)` and builds a `SbrBook`:
    ///     it walks the `(symbol, length)` pairs,
    ///     extracts each codeword from the canonical counter `acc`,
    ///     stores `(code, length, symbol + offset)`,
    ///     then fills the lookup table for every code of length at most 9.
    ///     `&(&[(u8, u8)], i32)` is a borrowed reference to the table tuple:
    ///     `&[(u8, u8)]` is a slice of `(symbol, length)` pairs,
    ///     `i32` the value offset,
    ///     and the outer `&` only lends the static table without copying it.
    ///     `pub(in crate::sbr)` makes the constructor visible inside the SBR module,
    ///     which includes the decoder and the Parametric Stereo books.
    /// Why:
    ///     Ten books and eight PS books are built the same way from their static tables;
    ///     one constructor keeps the canonical code assignment in a single tested place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(tab: [[number, number][], number]): SbrBook
    /// ```
    pub(in crate::sbr) fn new(tab: &(&[(u8, u8)], i32)) -> Self {
        // What:     `*tab` dereferences the borrowed tuple and copies its two simple fields
        //           (a slice reference and an integer) into `syms` and `off`.
        // Why:      The loop below reads the symbol list repeatedly; local names make the two
        //           parts of the table clearer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [syms, off] = tab;
        // ```
        let (syms, off) = *tab;
        // What:     `acc` is the canonical code counter as a `u64` (unsigned 64-bit integer,
        //           siblings `u32`, `usize`), starting at 0.
        // Why:      A `u64` leaves room to shift the next `add` without overflowing for a
        //           32-bit window; the code lengths are at most 20 bits in the SBR books.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let acc = 0n;
        // ```
        let mut acc: u64 = 0;
        // What:     `entries` is built with `Vec::with_capacity(syms.len())`:
        //           it allocates exactly the number of triples the table has, so `push` never
        //           reallocates during the loop.
        // Why:      The symbol count is known up front and every iteration pushes one entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entries = [];
        // ```
        let mut entries = Vec::with_capacity(syms.len());
        // What:     `for &(s, l) in syms` iterates over the slice's `(symbol, length)` pairs;
        //           the `&` pattern copies the two small integers out of the borrowed pair.
        // Why:      Every symbol of the table needs its canonical code computed and stored.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [s, l] of syms) {
        // ```
        for &(s, l) in syms {
            // What:     `code` is the top `l` bits of the 32-bit window of `acc`:
            //           the shift `acc >> (32 - l)` moves the next `l` highest bits down to the
            //           low end, and `as u32` narrows the counter to 32 bits.
            //           `u32::from(l)` widens the 8-bit length to shift by it.
            // Why:      The canonical code is read from the most significant end, so each new
            //           codeword takes the next available bit prefix in numeric order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const code = Number((acc >> BigInt(32 - l)) & 0xffffffffn) >>> 0;
            // ```
            let code = (acc >> (32 - u32::from(l))) as u32;
            // What:     This pushes the triple `(code, length, symbol + offset)` into `entries`,
            //           converting the unsigned `u8` symbol to signed `i32` with `i32::from` and
            //           adding the table's offset so frequency-difference books share one table.
            //           `push` appends to the `Vec`.
            // Why:      `decode` returns the converted value directly, and the offset lets a
            //           negative difference use the same unsigned code assignments.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // entries.push([code, l, s + off]);
            // ```
            entries.push((code, l, i32::from(s) + off));
            // What:     `acc += 1u64 << (32 - u32::from(l))` adds one count in the current
            //           length's binary place to the canonical counter:
            //           a length-3 code advances the counter by `2^(32-3) = 2^29`,
            //           which moves the 32-bit window on by one 3-bit pattern.
            // Why:      This is the canonical Huffman rule: every symbol takes the next code of
            //           its length, and the counter carries into a shorter length's place.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // acc += 1n << BigInt(32 - l);
            // ```
            acc += 1u64 << (32 - u32::from(l));
        }
        // What:     `lut` is allocated as `vec![0u16; 1 << SBR_LUT_BITS]`:
        //           the `vec!` macro fills 512 (`1 << 9`) entries with `0u16`, the "miss" marker.
        // Why:      A miss means "scan the long codes"; every short code will overwrite its slots.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lut = new Uint16Array(1 << SBR_LUT_BITS);
        // ```
        let mut lut = vec![0u16; 1 << SBR_LUT_BITS];
        // What:     `.iter().enumerate()` walks `entries` with each entry's index `i`;
        //           `&(c, l, _)` destructures the borrowed triple, ignoring its value.
        // Why:      Every entry of length at most 9 fills the lookup slots that start with its code.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < entries.length; i++) {
        // ```
        for (i, &(c, l, _)) in entries.iter().enumerate() {
            // What:     The condition keeps only entries whose code fits in 9 bits.
            // Why:      A longer code cannot be recognised from 9 bits alone, so `decode` scans it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (l <= SBR_LUT_BITS) {
            // ```
            if u32::from(l) <= SBR_LUT_BITS {
                // What:     `span` is how many consecutive table entries share this prefix:
                //           for a 3-bit code, `1 << (9 - 3) = 64` entries.
                //           `usize` is used because it multiplies into an array index.
                // Why:      All continuations after a short code decode to the same symbol.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const span = 1 << (SBR_LUT_BITS - l);
                // ```
                let span = 1usize << (SBR_LUT_BITS - u32::from(l));
                // What:     `base` is where those entries start: the code shifted left by the
                //           free low bits `9 - l`. `c as usize` widens the `u32` code to an index.
                // Why:      A 9-bit peek whose top `l` bits equal the code falls inside this span.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const base = c << (SBR_LUT_BITS - l);
                // ```
                let base = (c as usize) << (SBR_LUT_BITS - u32::from(l));
                // What:     `lut[base..base + span]` slices the lookup slots covered by the code;
                //           `.fill(i as u16 + 1)` writes the entry index plus one into every slot.
                //           `fill` is a slice method that writes one value across a range;
                //           `i as u16` narrows the `usize` index, and `+ 1` leaves 0 as the miss mark.
                // Why:      One call replaces the per-entry write loop and stores `i + 1` because
                //           entry 0 must not look like a miss.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // lut.fill(i + 1, base, base + span);
                // ```
                lut[base..base + span].fill(i as u16 + 1);
            }
        }
        // What:     The tail expression builds `Self { entries, lut }` by moving both locals into
        //           the struct; no `;` returns it.
        // Why:      The caller gets the compiled book with its two tables.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new SbrBook(entries, lut);
        // ```
        return Self {
            entries,
            lut,
        };
    }

    /// What:
    ///     `decode` reads one symbol from `r` and returns its value:
    ///     it peeks 9 bits at the current position and looks the pattern up in `lut`;
    ///     a nonzero slot gives the entry index,
    ///     whose length is skipped and value returned.
    ///     Otherwise it peeks 24 bits and scans `entries` for a code longer than 9 bits whose
    ///     bits match the top of the peek.
    ///     An unmatched pattern returns the crate's invalid-data error.
    ///     `&mut BitReader` is a mutable borrow:
    ///     the reader's bit position advances with `skip`.
    ///     `pub(in crate::sbr)` keeps it reachable inside the SBR module only.
    ///     The `#[warn(...)]` attribute re-enables the cast lints that the crate's `Cargo.toml` allows by default,
    ///     so each narrowing cast here must stay deliberate.
    /// Why:
    ///     Reading a level must consume exactly the codeword's bits and fail loudly on a corrupt
    ///     stream instead of returning a wrong loudness.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decode(r: BitReader): number
    /// ```
    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    pub(in crate::sbr) fn decode(
        &self,
        r: &mut BitReader,
    ) -> Result<i32> {
        // What:     `r.peek_bits(SBR_LUT_BITS)` returns the next 9 bits without consuming them;
        //           `as usize` widens the `u32` peek to index `lut`, and the lookup gives either
        //           an entry index plus one or 0 for a long code.
        // Why:      One indexed read decides the common case without walking the symbol list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const i = this.lut[r.peekBits(SBR_LUT_BITS)];
        // ```
        let i = self.lut[r.peek_bits(SBR_LUT_BITS) as usize];
        // What:     A nonzero lookup result means a short code matched.
        // Why:      Only a miss (0) needs the fallback scan below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (i !== 0) {
        // ```
        if i != 0 {
            // What:     `self.entries[i as usize - 1]` fetches the `(code, length, value)` triple;
            //           the pattern destructures only `l` and `v`, ignoring the code with `_`.
            //           `i` is `u16`, narrowed to `usize` to index, and minus one undoes the
            //           stored offset.
            // Why:      The short code's length tells the reader how many bits to consume.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [, l, v] = this.entries[i - 1];
            // ```
            let (_, l, v) = self.entries[i as usize - 1];
            // What:     `r.skip(l as usize)?` advances the bit reader past the codeword.
            //           The `?` operator returns early with the error if skipping runs past the
            //           payload.
            //           `l as usize` widens the 8-bit length to the reader's index type.
            // Why:      The codeword is consumed only after it matched, and a truncated payload
            //           is an error the caller must see.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // r.skip(l); // throws on truncation
            // ```
            r.skip(l as usize)?;
            // What:     `Ok(v)` wraps the decoded value in the success variant of `Result` and
            //           returns it as the function's tail expression.
            // Why:      The caller receives the level difference to add to the running value.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return v;
            // ```
            return Ok(v);
        }
        // What:     `peek` holds the next 24 bits as a `u32` for the long-code scan.
        // Why:      The longest SBR Huffman codeword is at most 24 bits, so one peek covers
        //           every code the table can hold.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const peek = r.peekBits(24);
        // ```
        let peek = r.peek_bits(24);
        // What:     `for &(c, l, v) in &self.entries` walks every entry of the book, copying its
        //           three small fields out of the borrowed triple.
        // Why:      Only entries longer than 9 bits reach here, and this loop finds the matching
        //           code by comparing its top bits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [c, l, v] of this.entries) {
        // ```
        for &(c, l, v) in &self.entries {
            // What:     The condition has two parts:
            //           `u32::from(l) > SBR_LUT_BITS` skips the short codes already handled by the
            //           table, and `(peek >> (24 - u32::from(l))) == c` shifts the next `l` bits
            //           of the 24-bit peek down to compare with the codeword.
            // Why:      A code matches only if its bits are the next bits in the stream.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (l > SBR_LUT_BITS && (peek >>> (24 - l)) === c) {
            // ```
            if u32::from(l) > SBR_LUT_BITS && (peek >> (24 - u32::from(l))) == c {
                // What:     On a match the reader skips the code's length; `?` propagates a
                //           truncation error.
                // Why:      The bits are consumed only after the code matched.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // r.skip(l);
                // ```
                r.skip(l as usize)?;
                // What:     Returns the symbol value wrapped in `Ok`.
                // Why:      The caller adds it to the running level.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return v;
                // ```
                return Ok(v);
            }
        }
        // What:     `Err(crate::Error::invalid("sbr: invalid Huffman codeword"))` constructs the
        //           crate's invalid-data error, `Err` being the failure variant of `Result`, and
        //           returns it. `"..."` is a borrowed string literal; `Error::invalid` builds the
        //           owned error value from it.
        // Why:      No codeword matched the next bits, so the payload is corrupt; returning an
        //           error stops the decoder from inventing a level.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error("sbr: invalid Huffman codeword");
        // ```
        return Err(crate::Error::invalid("sbr: invalid Huffman codeword"));
    }
}

/// What:
///     `Books` groups the ten SBR level books the decoder picks from:
///     four 1.5 dB and four 3.0 dB envelope books (`env_` uncoupled,
///     `bal_` coupled pair channel) in time (`_t`) and frequency (`_f`) delta form,
///     plus the two noise books
///     (`noise_t` uncoupled,
///     `noise_bal_t` coupled).
/// Why:
///     The envelope and noise readers index the group by coupling and resolution;
///     keeping all ten in one struct means the lazy initializer builds them together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Books = { env15T: SbrBook; env15F: SbrBook; bal15T: SbrBook; bal15F: SbrBook;
///   env30T: SbrBook; env30F: SbrBook; bal30T: SbrBook; bal30F: SbrBook;
///   noiseT: SbrBook; noiseBalT: SbrBook };
/// ```
pub(super) struct Books {
    /// What:
    ///     `env_1_5_t` is the 1.5 dB uncoupled envelope book for time-delta coding.
    /// Why:
    ///     A single channel with 1.5 dB resolution and differential coding over time reads this.
    pub(super) env_1_5_t: SbrBook,
    /// What:
    ///     `env_1_5_f` is the 1.5 dB uncoupled envelope book for frequency-delta coding.
    /// Why:
    ///     A single channel with 1.5 dB resolution and no time-delta flag reads this.
    pub(super) env_1_5_f: SbrBook,
    /// What:
    ///     `bal_1_5_t` is the 1.5 dB coupled-channel envelope book for time-delta coding.
    /// Why:
    ///     The right channel of a coupled pair at 1.5 dB reads this.
    pub(super) bal_1_5_t: SbrBook,
    /// What:
    ///     `bal_1_5_f` is the 1.5 dB coupled-channel envelope book for frequency-delta coding.
    /// Why:
    ///     The right channel of a coupled pair at 1.5 dB without time deltas reads this.
    pub(super) bal_1_5_f: SbrBook,
    /// What:
    ///     `env_3_0_t` is the 3.0 dB uncoupled envelope book for time-delta coding.
    /// Why:
    ///     A single channel at the header's default 3.0 dB resolution uses this for time deltas.
    pub(super) env_3_0_t: SbrBook,
    /// What:
    ///     `env_3_0_f` is the 3.0 dB uncoupled envelope book for frequency-delta coding.
    /// Why:
    ///     A single channel at 3.0 dB resolution without time deltas uses this.
    pub(super) env_3_0_f: SbrBook,
    /// What:
    ///     `bal_3_0_t` is the 3.0 dB coupled-channel envelope book for time-delta coding.
    /// Why:
    ///     The right channel of a coupled pair at 3.0 dB reads this.
    pub(super) bal_3_0_t: SbrBook,
    /// What:
    ///     `bal_3_0_f` is the 3.0 dB coupled-channel envelope book for frequency-delta coding.
    /// Why:
    ///     The right channel of a coupled pair at 3.0 dB without time deltas reads this.
    pub(super) bal_3_0_f: SbrBook,
    /// What:
    ///     `noise_t` is the noise-level book for an uncoupled channel.
    /// Why:
    ///     Noise levels are coded separately per noise floor;
    ///     a single channel reads this.
    pub(super) noise_t: SbrBook,
    /// What:
    ///     `noise_bal_t` is the noise-level book for the right channel of a coupled pair.
    /// Why:
    ///     A coupled pair codes its noise panning differently,
    ///     and this book decodes it.
    pub(super) noise_bal_t: SbrBook,
}

/// What:
///     `books` returns the process-wide `Books` value,
///     building it on first call.
///     The process-wide value is a function-local `static B: OnceLock<Books>`;
///     `get_or_init(build_books)` passes the named builder function,
///     runs it only once even with concurrent callers,
///     and hands back a `&'static Books` borrowed reference.
/// Why:
///     Building ten lookup tables costs time once;
///     every envelope and noise read of every frame and stream reuses the same value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function books(): Books {
///   return cachedBooks ??= buildBooks();
/// }
/// ```
pub(super) fn books() -> &'static Books {
    /// What:
    ///     `static B` is a single `OnceLock<Books>` value for the whole program:
    ///     a static item lives for the program's lifetime and is initialized on first use.
    /// Why:
    ///     Building the books twice would waste work,
    ///     and a `OnceLock` makes concurrent first calls agree on one value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // module-level cache, initialized lazily by books()
    /// ```
    static B: OnceLock<Books> = OnceLock::new();
    // What:     `B.get_or_init(build_books)` returns `&Books`; because `B` is static,
    //           the reference is valid for the whole program (`'static`), and `return` gives it
    //           to the caller.
    //           `build_books` is a named function so no closure is created per call.
    // Why:      The caller only reads the books, so a shared borrow avoids copying them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (cachedBooks ??= buildBooks());
    // ```
    return B.get_or_init(build_books);
}

/// What:
///     `build_books` compiles the ten level books from their tables,
///     one `SbrBook::new` per table,
///     and returns the `Books` struct.
/// Why:
///     `OnceLock::get_or_init` needs a function with no captures to initialize the static;
///     naming it keeps the initializer readable and free of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function buildBooks(): Books {
///   return {
///     env15T: SbrBook.new(HUFF_ENV_1_5DB_T), env15F: SbrBook.new(HUFF_ENV_1_5DB_F),
///     bal15T: SbrBook.new(HUFF_ENV_BAL_1_5DB_T), bal15F: SbrBook.new(HUFF_ENV_BAL_1_5DB_F),
///     env30T: SbrBook.new(HUFF_ENV_3_0DB_T), env30F: SbrBook.new(HUFF_ENV_3_0DB_F),
///     bal30T: SbrBook.new(HUFF_ENV_BAL_3_0DB_T), bal30F: SbrBook.new(HUFF_ENV_BAL_3_0DB_F),
///     noiseT: SbrBook.new(HUFF_NOISE_3_0DB_T), noiseBalT: SbrBook.new(HUFF_NOISE_BAL_3_0DB_T),
///   };
/// }
/// ```
fn build_books() -> Books {
    // What:     The `return` statement builds `Books` with one `SbrBook::new(&TABLE)` per field.
    //           Each `&TABLE` borrows the static table tuple so `new` reads without copying it.
    // Why:      Every field pairs a book name with its table so the readers can pick by name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { env15T: SbrBook.new(HUFF_ENV_1_5DB_T), /* ... nine more ... */ };
    // ```
    return Books {
        env_1_5_t: SbrBook::new(&HUFF_ENV_1_5DB_T),
        env_1_5_f: SbrBook::new(&HUFF_ENV_1_5DB_F),
        bal_1_5_t: SbrBook::new(&HUFF_ENV_BAL_1_5DB_T),
        bal_1_5_f: SbrBook::new(&HUFF_ENV_BAL_1_5DB_F),
        env_3_0_t: SbrBook::new(&HUFF_ENV_3_0DB_T),
        env_3_0_f: SbrBook::new(&HUFF_ENV_3_0DB_F),
        bal_3_0_t: SbrBook::new(&HUFF_ENV_BAL_3_0DB_T),
        bal_3_0_f: SbrBook::new(&HUFF_ENV_BAL_3_0DB_F),
        noise_t: SbrBook::new(&HUFF_NOISE_3_0DB_T),
        noise_bal_t: SbrBook::new(&HUFF_NOISE_BAL_3_0DB_T),
    };
}
