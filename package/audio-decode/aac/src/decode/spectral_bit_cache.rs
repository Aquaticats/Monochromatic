//! What:
//!     A 64-bit bit cache and tuple step over the bit reader for decoding a run of spectral Huffman tuples.
//!     The next bits of the stream sit left-aligned in a `u64` register `buf`,
//!     so a flat-table index is one shift `buf >> (64 - 11)` rather than an unaligned eight-byte load per codeword.
//!     A reload from the stream happens only when fewer than 11 valid bits remain,
//!     about every five to eight codewords.
//!     `tuple` reads one entry from the flat table:
//!     a `KIND_FULL` entry is consumed and its two or four signed lanes sign-extended from the packed bits;
//!     the rare escape and slow entries hand the position to a `BitReader`.
//! Why:
//!     Spectral bands contain many short Huffman codewords in a row.
//!     Keeping the upcoming bits in a register saves a load per codeword,
//!     and handing only rare symbols back to `BitReader` keeps the generic code untouched as the oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class Cache { buf: bigint; pos: number; valid: number; /* ... */ }
//! export function tuple(dim: 2 | 4, codebook: number, cb: Codebook, lut: Uint32Array, c: Cache): Int32Array;
//! ```

// Untrusted input: narrowing casts are lint-enforced here (H-17).
#![warn(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]

/// What:
///     `Result` is the package's result alias and `BitReader` is the reader over the frame bytes;
///     `Codebook` is one codebook's metadata;
///     `FAST_BITS`,
///     `FastBook`,
///     `KIND_MASK`,
///     `KIND_FULL`,
///     `ESC` are the flat-table layout from `spectral_fast_table.rs`;
///     `slow_tuple` and `escapes` are the generic fallbacks from `spectral_generic.rs`.
/// Why:
///     The cache reads the flat table's entry bits,
///     then either consumes a FULL tuple or calls the matching fallback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Result } from '../error.ts';
/// import { BitReader } from '../bits.ts';
/// import { Codebook } from '../codebook.ts';
/// import { FAST_BITS, FastBook, KIND_FULL, KIND_MASK, ESC } from './spectral_fast_table.ts';
/// import { slowTuple, escapes } from './spectral_generic.ts';
/// ```
/// What:
///     `spectral_fast_table` is the sibling module that builds and describes the flat 2048-entry tables.
///     `ESC`,
///     `FAST_BITS`,
///     `FastBook`,
///     `KIND_FULL` and `KIND_MASK` are the table's entry-layout constants and type.
/// Why:
///     The tuple step indexes the table by the `FAST_BITS`-wide window and decodes the entry's `KIND_FULL` and `ESC` bits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ESC, FAST_BITS, FastBook, KIND_FULL, KIND_MASK } from './spectral_fast_table.ts';
/// ```
use super::spectral_fast_table::{
    ESC,
    FAST_BITS,
    FastBook,
    KIND_FULL,
    KIND_MASK,
};
/// What:
///     `spectral_generic` is the sibling module holding the generic fallback decoders;
///     `escapes` applies book-11 escape values and `slow_tuple` decodes long or sign-spilling symbols.
/// Why:
///     A FULL entry with the `ESC` flag calls `escapes`;
///     any other non-FULL entry calls `slow_tuple`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { escapes, slowTuple } from './spectral_generic.ts';
/// ```
use super::spectral_generic::{
    escapes,
    slow_tuple,
};
/// What:
///     `Result<T>` is the package's `Result<T, Error>` alias.
/// Why:
///     `consume`,
///     `tuple` and the fallbacks return errors when the bitstream is truncated.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Result } from '../error.ts';
/// ```
use crate::Result;
/// What:
///     `BitReader` is the checked MSB-first reader over the compressed frame bytes.
/// Why:
///     A reload asks it for its 64-bit window and the rare fallbacks hand it the bit position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BitReader } from '../bits.ts';
/// ```
use crate::bits::BitReader;
/// What:
///     `Codebook` is one codebook's metadata row (tuple size,
///     signedness,
///     largest direct magnitude,
///     escape flag).
/// Why:
///     The tuple step passes it to the generic fallback which needs the tuple size and escape rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Codebook } from '../codebook.ts';
/// ```
use crate::codebook::Codebook;

/// What:
///     `Cache<'a>`,
///     borrowing the frame bytes for lifetime `'a`,
///     keeps the 64-bit look-ahead window and its position.
///     `data` is the whole frame byte slice;
///     `pos` is the absolute bit position of `buf`'s first bit;
///     `buf` holds the next bits left-aligned;
///     `valid` is how many bits in `buf` are real stream bits
///     (or zero padding past the end);
///     `limit` is `8 * data.len()`,
///     the first bit past the data.
///     `'a` is a lifetime marker tying the borrow to the frame buffer,
///     like a borrowed view in TS.
/// Why:
///     The cache walks forward only,
///     and `limit` lets `consume` reject a read past the end with the same boundary as `BitReader::skip`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Cache = { data: Uint8Array; pos: number; buf: bigint; valid: number; limit: number };
/// ```
pub(super) struct Cache<'a> {
    /// What:
    ///     `data: &'a [u8]` borrows the whole compressed frame bytes,
    ///     shared read-only with the caller's reader.
    /// Why:
    ///     A reload needs a fresh 64-bit window at any bit offset;
    ///     borrowing avoids copying the packet.
    pub data: &'a [u8],
    /// What:
    ///     `pos: usize` is the absolute bit offset of the first bit in `buf`;
    ///     `usize` is the address-wide unsigned integer Rust uses for slice indices and lengths,
    ///     its siblings `u32` and `u64` are fixed-width and would need casts at every `BitReader` call.
    /// Why:
    ///     `BitReader::set_position` and `position` also use `usize`,
    ///     so no conversion sits in the hot loop.
    pub pos: usize,
    /// What:
    ///     `buf: u64` is the 64-bit look-ahead word with the next stream bit in its high bit;
    ///     `u64` is the unsigned 64-bit integer,
    ///     chosen for a full register;
    ///     `u32` is half as wide and `u128` is two registers.
    /// Why:
    ///     Each consume shifts `buf` left by the number of bits used;
    ///     a full 64-bit word holds at least 57 valid bits
    ///     after a byte-aligned reload,
    ///     enough for several 11-bit lookups without another load.
    pub buf: u64,
    /// What:
    ///     `valid: u32` is the count of real or zero-padded bits still in `buf`;
    ///     a reload sets it to `64 - skew`
    ///     where `skew` is `pos % 8`.
    ///     `u32` fits counts up to 64;
    ///     `u8` would be too narrow for the arithmetic.
    /// Why:
    ///     The tuple step checks `valid < FAST_BITS` before indexing,
    ///     so it never reads bits that were consumed.
    pub valid: u32,
    /// What:
    ///     `limit: usize` is `data.len() * 8`,
    ///     one past the last real bit.
    /// Why:
    ///     `consume` compares the new position against it to return the same "skip past end of data" error as `BitReader`.
    pub limit: usize,
}

/// What:
///     The `impl<'a> Cache<'a>` block holds the cache constructors and position handoff:
///     `new` creates a cache at the reader's current bit position,
///     `load` refills the 64-bit word,
///     `consume` advances by a number of bits checking the data limit,
///     and `reader` + `take_back` lend the position to a `BitReader` for rare symbols.
/// Why:
///     The cache has to agree with `BitReader` at every boundary,
///     so all its bit movement is in these four short methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Cache {
///   static new(r: BitReader): Cache;
///   load(): void;
///   consume(n: number): void;
///   reader(): BitReader;
///   takeBack(r: BitReader): void;
/// }
/// ```
impl<'a> Cache<'a> {
    /// What:
    ///     `Cache::new(r)` creates a cache over the data of `r` at `r.position()`:
    ///     `data = r.data()` borrows the bytes,
    ///     `pos = r.position()` reads the current bit offset,
    ///     `buf = 0`,
    ///     `valid = 0`,
    ///     `limit = data.len() * 8`,
    ///     then `c.load()` fills the first window.
    ///     `r.data()` and `r.position()` are the reader's accessors;
    ///     `Cache::new` needs no `&mut BitReader`.
    /// Why:
    ///     Starting from the reader's position lets a run of tuples begin anywhere in a band
    ///     without copying or rewinding the stream.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const data = r.data();
    /// const c = { data, pos: r.position(), buf: 0n, valid: 0, limit: data.length * 8 };
    /// c.load();
    /// return c;
    /// ```
    #[inline(always)]
    pub(super) fn new(r: &BitReader<'a>) -> Self {
        let data = r.data();
        let pos = r.position();
        let mut c = Self {
            data,
            pos,
            buf: 0,
            valid: 0,
            limit: data.len() * 8,
        };
        c.load();
        return c;
    }

    /// What:
    ///     `load` refills `buf` with the 64 bits starting at bit `pos` of `data`
    ///     through `BitReader::window_at(self.data, self.pos)` (which zero-pads past the end),
    ///     and sets `valid = 64 - skew` where `skew = (pos % 8) as u32` is the bit offset inside the first byte.
    /// Why:
    ///     A reload at an arbitrary bit offset has `8 - skew` bits left in the current byte
    ///     followed by seven whole bytes,
    ///     so `64 - skew` bits are valid;
    ///     the `#[allow(clippy::cast_possible_truncation)]` records that `skew` is below 8.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// c.buf = windowAt(c.data, c.pos);
    /// c.valid = 64 - (c.pos % 8);
    /// ```
    #[inline(always)]
    pub(super) fn load(&mut self) {
        self.buf = BitReader::window_at(self.data, self.pos);
        #[allow(
            clippy::cast_possible_truncation,
            reason = "a bit offset within a byte (< 8)"
        )]
        let skew = (self.pos % 8) as u32;
        self.valid = 64 - skew;
    }

    /// What:
    ///     `consume(n)` advances by `n` bits:
    ///     shifts `buf` left by `n` so the next bit becomes the high bit,
    ///     subtracts `n` from `valid` and adds `n` to `pos`;
    ///     if `pos > limit`
    ///     (the read went past the data),
    ///     returns `Err(crate::Error::invalid("aac: skip past end of data"))`.
    /// Why:
    ///     The FULL path knows from its table entry how many codeword and sign bits to skip;
    ///     it consumes them in one shift and one addition,
    ///     and the limit check keeps the same error as the generic reader.
    ///     The `?`-free explicit `return Err` lets the hot path stay branch-predicted when the stream is valid.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// c.buf <<= BigInt(n); c.valid -= n; c.pos += n;
    /// if (c.pos > c.limit) return failure(Error.invalid('aac: skip past end of data'));
    /// ```
    #[inline(always)]
    pub(super) fn consume(
        &mut self,
        n: u32,
    ) -> Result<()> {
        self.buf <<= n;
        self.valid -= n;
        self.pos += n as usize;
        if self.pos > self.limit {
            return Err(crate::Error::invalid("aac: skip past end of data"));
        }
        return Ok(());
    }

    /// What:
    ///     `reader(&self)` returns a `BitReader` over the same frame bytes positioned at `self.pos`,
    ///     so a fallback can read bits with the generic reader's checked operations.
    /// Why:
    ///     Rare tuples call the Huffman table or escape reader which take a `&mut BitReader`;
    ///     making one at the current position keeps the cache as the source of truth.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const r = new BitReader(c.data);
    /// r.setPosition(c.pos);
    /// return r;
    /// ```
    #[inline(always)]
    pub(super) fn reader(&self) -> BitReader<'a> {
        let mut r = BitReader::new(self.data);
        r.set_position(self.pos);
        return r;
    }

    /// What:
    ///     `take_back(&mut self, r)` copies `r.position()` back into `self.pos` and reloads the 64-bit window
    ///     with `self.load()`.
    /// Why:
    ///     After a fallback read bits through its own `BitReader`,
    ///     the cache must resume at the new position;
    ///     reloading here saves a separate call in every fallback branch.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// c.pos = r.position();
    /// c.load();
    /// ```
    #[inline(always)]
    pub(super) fn take_back(
        &mut self,
        r: &BitReader<'a>,
    ) {
        self.pos = r.position();
        self.load();
    }
}

/// What:
///     `tuple<const DIM: usize>(cbn, cb, lut, c)` decodes one spectral tuple into `[i32; DIM]`:
///     `DIM` is a const generic parameter,
///     a compile-time number so the same code compiles for the 4-value and 2-value spectral books,
///     and `[i32; DIM]` is the stack array of that length.
///     `cbn` identifies the codebook,
///     `cb` is its metadata,
///     `lut` the 2048-entry flat table,
///     `c` the bit cache.
///     If fewer than `FAST_BITS` bits remain in `c.valid`,
///     it reloads `c.buf`;
///     then `e = lut[(c.buf >> (64 - FAST_BITS)) as usize]` indexes the table by the next 11 bits.
///     For a `KIND_FULL` entry it consumes `e & 31` bits and sign-extends the four nibbles (DIM 4) or two bytes (DIM 2)
///     from bits 8 and up into `o`;
///     for DIM 2 an `ESC` flag sends `o` through `escapes` with a temporary reader.
///     Any other entry sends the position and entry to `slow_tuple` through a temporary reader.
/// Why:
///     One inline step per tuple is what makes the fast path fast;
///     splitting DIM at compile time removes a runtime tuple-size branch from the hot loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tuple<DIM extends 2 | 4>(cbn: number, cb: Codebook, lut: Uint32Array, c: Cache): number[] { ... }
/// ```
#[inline(always)]
pub(super) fn tuple<const DIM: usize>(
    cbn: u8,
    cb: Codebook,
    lut: &[u32; 1 << FAST_BITS],
    c: &mut Cache<'_>,
) -> Result<[i32; DIM]> {
    // What:
    //     `let mut o = [0i32; DIM]` is the output array of DIM integers;
    //     `if c.valid < FAST_BITS { c.load(); }` refills the cache when the 11-bit window is not fully valid;
    //     `let e = lut[(c.buf >> (64 - FAST_BITS)) as usize]` shifts the top 11 bits into an index and loads the entry.
    // Why:
    //     The top bits of `buf` are the next bits of the stream;
    //     the table entry tells whether the whole symbol (codeword and signs) is inside the window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const o = new Int32Array(DIM);
    // if (c.valid < FAST_BITS) c.load();
    // const e = lut[Number(c.buf >> BigInt(64 - FAST_BITS))];
    // ```
    let mut o = [0i32; DIM];
    if c.valid < FAST_BITS {
        c.load();
    }
    let e = lut[(c.buf >> (64 - FAST_BITS)) as usize];
    // What:
    //     `if e & KIND_MASK == KIND_FULL` tests whether the entry holds a final tuple.
    //     `c.consume(e & 31)?` advances past codeword and sign bits, propagating an overrun error.
    // Why:
    //     The common path is one test, one consume and the lane unpacking; everything else goes to the fallback below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ((e & KIND_MASK) === KIND_FULL) { c.consume(e & 31); /* unpack lanes */ }
    // else { /* slow path */ }
    // ```
    if e & KIND_MASK == KIND_FULL {
        c.consume(e & 31)?;
        // What:
        //     `if DIM == 4` selects the nibble unpacking: for each of four slots,
        //     `let x = ((e << (20 - 4 * k)) as i32) >> 28;` shifts the nibble to the top of a 32-bit word
        //     and arithmetic-shifts right by 28 to sign-extend it.
        //     The `#[allow(clippy::cast_possible_wrap)]` notes the deliberate two's-complement reinterpretation.
        // Why:
        //     The table stored each signed value in a four-bit lane; two shifts recover the original `-2..2` value
        //     (for example nibble `0xF` becomes `0xFFFFFFFF`, which is `-1`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = 0; k < 4; k++) o[k] = ((e << (20 - 4 * k)) | 0) >> 28;
        // ```
        if DIM == 4 {
            for (k, v) in o.iter_mut().enumerate() {
                #[allow(clippy::cast_possible_wrap, reason = "nibble sign extension")]
                let x = ((e << (20 - 4 * k)) as i32) >> 28;
                *v = x;
            }
        } else {
            // What:
            //     The DIM 2 branch unpacks two signed bytes with `((e << (16 - 8 * k)) as i32) >> 24`
            //     (byte `0xFF` becomes `-1`), and when `e & ESC != 0` opens a temporary reader,
            //     calls `escapes(r, &mut o)` and takes the reader's new position back into the cache.
            // Why:
            //     A pair tuple's values are wider (up to 16) than a nibble, and book-11 escapes need bits after the entry.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let k = 0; k < 2; k++) o[k] = ((e << (16 - 8 * k)) | 0) >> 24;
            // if ((e & ESC) !== 0) { const r = c.reader(); escapes(r, o); c.takeBack(r); }
            // ```
            for (k, v) in o.iter_mut().enumerate() {
                #[allow(clippy::cast_possible_wrap, reason = "byte sign extension")]
                let x = ((e << (16 - 8 * k)) as i32) >> 24;
                *v = x;
            }
            if e & ESC != 0 {
                // What:
                //     `let mut r = c.reader();` makes a reader at the cache position, `escapes(&mut r, &mut o)?`
                //     applies the escape sequences (propagating errors), and `c.take_back(&r)` copies the new position back.
                // Why:
                //     The escape reader needs checked bit reads and may return an error on a truncated stream.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const r = c.reader(); escapes(r, o); c.takeBack(r);
                // ```
                let mut r = c.reader();
                escapes(&mut r, &mut o)?;
                c.take_back(&r);
            }
        }
    } else {
        // What:
        //     The `else` branch calls the generic `slow_tuple(cbn, cb, r, e, &mut o)` through a temporary reader,
        //     then returns the position; `?` propagates a bad codeword or truncated stream error.
        // Why:
        //     Long codewords and sign bits outside the window are decoded by the generic table walk from the same position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const r = c.reader();
        // slowTuple(cbn, cb, r, e, o);
        // c.takeBack(r);
        // ```
        let mut r = c.reader();
        slow_tuple(cbn, cb, &mut r, e, &mut o)?;
        c.take_back(&r);
    }
    // What:
    //     `return Ok(o);` returns the decoded DIM integer tuple to the caller.
    // Why:
    //     The caller (either `decode_run` or the fused dequant loop) copies or dequantizes these values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return o;
    // ```
    return Ok(o);
}

/// What:
///     `lut_of(fb)` converts `&FastBook`'s `Vec<u32>` slice into a borrowed fixed-size array reference
///     `&[u32; 1 << FAST_BITS]`,
///     which lets indexing skip the runtime bounds check in the hot loop.
///     `try_into().expect(...)` is the conversion:
///     a `Result` from checking the slice length,
///     unwrapped with the message "a full window table" for a bug that built a short table.
/// Why:
///     The table length is 2048 by construction,
///     and the fixed-size reference tells the compiler
///     so every `lut[i]` is a plain address computation instead of a bounds check per codeword.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lutOf(fb: FastBook): Uint32Array { if (fb.lut.length !== 2048) throw new Error('a full window table'); return fb.lut; }
/// ```
#[inline(always)]
pub(super) fn lut_of(fb: &FastBook) -> &[u32; 1 << FAST_BITS] {
    // What:
    //     `fb.lut[..].try_into()` turns the whole `Vec<u32>` slice into `Result<&[u32; 2048], _>`;
    //     `.expect("a full window table")` unwraps it or panics with that message if the table is not 2048 entries long.
    // Why:
    //     A table of exactly 2048 entries is an invariant of `build`, and this conversion removes bounds checks from decoding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (fb.lut.length !== 2048) throw new Error('a full window table');
    // return fb.lut;
    // ```
    return fb.lut[..].try_into().expect("a full window table");
}
