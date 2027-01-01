//! What:
//!     A reader that pulls fields from an AAC bitstream most-significant bit first:
//!     bit 0 is the high bit of the first byte.
//!     A tiny example:
//!     the bytes `0xB2, 0xC1` are the bits `10110010 11000001`,
//!     so reading 4 bits gives `1011` (11),
//!     then 4 more gives `0010` (2),
//!     then 3 bits gives `110` (6).
//!     AAC fields are packed back to back with arbitrary widths from 1 to 32 bits,
//!     so a cursor measured in bits is the natural reader.
//! Why:
//!     Every header,
//!     scale-factor and spectral field of the decoder comes out of this one reader,
//!     and reading a single bit at a time was too slow;
//!     the fast path loads one 64-bit big-endian window and shifts it,
//!     while the original bit loop stays as the test oracle.
//!     The inner `#![warn]` attribute at the top makes narrowing casts show a warning because the input is untrusted.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class BitReader {
//!   private pos = 0;
//!   constructor(private data: Uint8Array) {}
//!   readBits(n: number): number { /* MSB-first */ }
//!   skip(n: number): void { /* ... */ }
//! }
//! ```

/// What:
///     `use crate::{Error, Result}` imports the crate error and its short result alias for every fallible read.
/// Why:
///      A read past the end of the data returns `InvalidData`,
/// and the alias keeps each signature short.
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
///     `BitReader<'a>` is the bit cursor over a borrowed byte slice.
///     `'a` is a lifetime:
///     it says the slice `data` keeps its bytes alive and the reader must not outlive them.
///     The sibling design with a `Vec<u8>` would own a copy of the packet;
///     the decoder reads straight from its caller's buffer and never needs one.
/// Why:
///     One cursor holds the data and the absolute bit position,
///     so every field read starts where the previous one stopped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class BitReader {
///   constructor(private data: Uint8Array, private pos = 0) {}
/// }
/// ```
pub struct BitReader<'a> {
    /// What:
    ///     `data: &'a [u8]` borrows the packet bytes;
    ///     its siblings `Vec<u8>` and `[u8; N]` would own or fix the length,
    ///     and AAC packets vary in length.
    /// Why:
    ///     Reads index bytes directly without copying the packet.
    data: &'a [u8],
    /// What:
    ///     `pos: usize` is the absolute bit position from the start of `data`,
    ///     not the byte index;
    ///     `usize` is the machine's memory-sized unsigned
    ///     integer because positions index slices and its siblings `u32` and `u64` would need casts at those indexes.
    /// Why:
    ///     Any width of read or skip advances this one counter,
    ///     so bit-level fields never need a byte-plus-bit pair.
    pos: usize,
}

/// What:
///     `impl<'a> BitReader<'a>` is the block of methods on the borrowed bit cursor.
/// Why:
///     Every reader method shares the same `data` and `pos` fields and checks end of data the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class BitReader { /* methods */ }
/// ```
impl<'a> BitReader<'a> {
    /// What:
    ///     `new(data)` starts a reader at bit 0 of the borrowed `data`.
    ///     `#[must_use]` warns when the built reader is dropped unused.
    /// Why:
    ///     Every packet parse begins at the first bit,
    ///     and one constructor keeps the starting position explicit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newBitReader(data: Uint8Array): BitReader { return new BitReader(data, 0); }
    /// ```
    #[must_use]
    pub fn new(data: &'a [u8]) -> Self {
        return BitReader {
            data,
            pos: 0,
        };
    }

    /// What:
    ///     `bits_left()` returns how many bits remain between `pos` and the end of `data`,
    ///     never below zero.
    ///     `&self` borrows the reader only to read,
    ///     so a caller can ask without moving it;
    ///     the sibling `&mut self` would forbid asking while another borrow is live.
    /// Why:
    ///     The config parser loops over optional extensions only while bits remain,
    ///     and a negative count would be meaningless.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bitsLeft(): number { return Math.max(0, this.data.length * 8 - this.pos); }
    /// ```
    #[must_use]
    pub fn bits_left(&self) -> usize {
        return (self.data.len() * 8).saturating_sub(self.pos);
    }

    /// What:
    ///     `read_bit()` returns the next bit as 0 or 1 and advances one bit.
    ///     # Errors Returns `Error::InvalidData` when `pos` is already at the end,
    ///     because there is no bit to read rather than a zero bit.
    /// Why:
    ///     One-bit flags such as `protection_absent` and window shape are
    ///     common in AAC, and this is the reference step the fast path tested against.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readBit(): number { /* throw at end */ }
    /// ```
    pub fn read_bit(&mut self) -> Result<u32> {
        // What:     `self.pos / 8` is the byte holding the next bit and `self.pos % 8` is the bit within it; `if` returns an `Err` when that byte is past the slice.
        // Why:      Bit order is most significant first, so the bit's shift down from the top is `7 - (pos % 8)`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const byte = Math.floor(this.pos / 8);
        // if (byte >= this.data.length) throw invalid('...');
        // ```
        let byte = self.pos / 8;
        if byte >= self.data.len() {
            // What:     `Err(Error::invalid(...))` builds the failure value of `Result` with an owned message.
            // Why:      Reading past the end is a truncated stream, not a zero bit.
            // In TS you'd write (pseudocode):
            // ```ts
            // throw invalid('aac: bit reader past end of data');
            // ```
            return Err(Error::invalid("aac: bit reader past end of data"));
        }
        // `7 - (self.pos % 8)` shifts the byte so the wanted bit lands at bit 0; `& 1` keeps only that bit.
        let shift = 7 - (self.pos % 8);
        let bit = (self.data[byte] >> shift) & 1;
        // `self.pos += 1` advances the cursor by one bit.
        self.pos += 1;
        // What:     `Ok(u32::from(bit))` wraps the bit as the success value; `u32::from` widens the `u8` bit without a cast.
        // Why:      The caller expects a `u32` bit value.
        // In TS you'd write (pseudocode):
        // ```ts
        // return bit;
        // ```
        return Ok(u32::from(bit));
    }

    /// What:
    ///     `read_bits(n)` reads `n` bits from 0 through 32 most-significant first into a `u32` and advances by `n`.
    ///     `n: u32` matches the width fields use and the largest shift count;
    ///     its siblings `u8` and `usize` would need casts at the shift.
    ///     A 64-bit window is read once and shifted, replacing a per-bit loop.
    ///     # Errors Returns `Error::InvalidData` if `n > 32` or fewer than `n` bits
    ///     remain; in that case `pos` is unchanged.
    /// Why:
    ///     Spectral and scale-factor fields are read millions of times,
    ///     and one load per field is much faster than one call per bit,
    ///     while the tail `read_bits_slow` stays as the test oracle.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readBits(n: number): number { /* peek 64 bits and shift */ }
    /// ```
    #[inline]
    pub fn read_bits(
        &mut self,
        n: u32,
    ) -> Result<u32> {
        // What:     The first `if` rejects `n` above 32 because a `u32` read cannot hold more bits.
        // Why:      A field wider than the return type is a caller bug, not stream data.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (n > 32) throw invalid('aac: read_bits > 32');
        // ```
        if n > 32 {
            return Err(Error::invalid("aac: read_bits > 32"));
        }
        // `n == 0` returns `Ok(0)` without moving the cursor, so a zero-width field reads nothing.
        if n == 0 {
            return Ok(0);
        }
        // What:     `self.pos + n as usize > self.data.len() * 8` checks that `n` bits remain; `as usize` widens the bit count for the comparison.
        // Why:      A read crossing the end is an error and leaves `pos` unchanged.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.pos + n > this.data.length * 8) throw invalid('...');
        // ```
        if self.pos + n as usize > self.data.len() * 8 {
            return Err(Error::invalid("aac: bit reader past end of data"));
        }
        // What:     `peek_window()` gets the next 64 bits left-aligned; the cursor advances by `n` only after the window is loaded.
        // Why:      The following shift picks the top `n` bits that were just checked to exist.
        // In TS you'd write (pseudocode):
        // ```ts
        // const v = this.peekWindow();
        // this.pos += n;
        // ```
        let v = self.peek_window();
        self.pos += n as usize;
        #[allow(
            clippy::cast_possible_truncation,
            reason = "a 64-bit window shifted right by 64 - n (n <= 32) fits in u32"
        )]
        let out = (v >> (64 - n)) as u32;
        return Ok(out);
    }

    /// What:
    ///     `peek_window()` returns the 64 bits starting at `pos`,
    ///     left-aligned in a `u64`;
    ///     bytes past the end are zero,
    ///     and the low bits of the window are the ones the read will drop.
    ///     `u64` holds a full 8-byte load;
    ///     its siblings `u32` and `u128` are too narrow for one load or wider than needed.
    /// Why:
    ///     One unaligned big-endian load and a shift serve every read width without a bit loop,
    ///     and zero padding lets a table peek near the end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// peekWindow(): bigint { /* read 8 bytes big-endian, shift by pos % 8 */ }
    /// ```
    #[inline]
    fn peek_window(&self) -> u64 {
        // `self.pos / 8` is the byte holding the window's first bit.
        let byte = self.pos / 8;
        // What:     `self.data.get(byte..byte + 8)` returns `Some` of exactly eight bytes when the window lies inside the data, so the fast path is one constant-length load.
        // Why:      Avoiding a runtime-length copy on the tail is cheaper, and every Huffman peek used to pay a real `memcpy` for it.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.data.length >= byte + 8) return loadBigEndian64(this.data, byte) << BigInt(this.pos % 8);
        // ```
        if let Some(w) = self.data.get(byte..byte + 8) {
            // Cannot fail: `get(byte..byte + 8)` returned exactly eight bytes.
            // What:     `try_into()` converts the borrowed slice into a fixed `[u8; 8]` array; `expect` unwraps it because the length is known.
            // Why:      `u64::from_be_bytes` takes an array by value, and the shift left by `pos % 8` discards the bits before the window.
            // In TS you'd write (pseudocode):
            // ```ts
            // const bytes = w; // 8 bytes
            // return fromBigEndian64(bytes) << BigInt(this.pos % 8);
            // ```
            let bytes: [u8; 8] = w.try_into().expect("an 8-byte slice");
            return u64::from_be_bytes(bytes) << (self.pos % 8);
        }
        // What:     `[0u8; 8]` is a fixed eight-byte zero buffer for the tail; the copy fills only the bytes still inside the data.
        // Why:      Missing bytes must read as zero so a peek near the end still has a defined value.
        // In TS you'd write (pseudocode):
        // ```ts
        // const buf = new Uint8Array(8);
        // ```
        let mut buf = [0u8; 8];
        let end = (byte + 8).min(self.data.len());
        if byte < end {
            // `copy_from_slice` copies the available tail bytes into the front of `buf`.
            buf[..end - byte].copy_from_slice(&self.data[byte..end]);
        }
        // `u64::from_be_bytes` turns the padded buffer into the window and the shift aligns the current bit.
        return u64::from_be_bytes(buf) << (self.pos % 8);
    }

    /// What:
    ///     `peek_bits(n)` returns the next `n` bits from 0 through 32 without advancing `pos`;
    ///     bits past the end read as zero.
    ///     `&self` allows the table-driven Huffman loop to look ahead many times
    ///     before consuming;
    ///     the sibling `&mut self` would stop that.
    /// Why:
    ///     A Huffman decoder compares a peeked prefix with a codeword and only
    ///     then advances by that codeword's length.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// peekBits(n: number): number { return Number(this.peekWindow() >> BigInt(64 - n)); }
    /// ```
    #[inline]
    #[must_use]
    pub fn peek_bits(
        &self,
        n: u32,
    ) -> u32 {
        if n == 0 {
            return 0;
        }
        #[allow(
            clippy::cast_possible_truncation,
            reason = "a 64-bit window shifted right by 64 - n (n <= 32) fits in u32"
        )]
        let out = (self.peek_window() >> (64 - n)) as u32;
        return out;
    }

    /// What:
    ///     `data()` borrows the whole byte slice this reader points into,
    ///     with the same lifetime `'a`;
    ///     `pub(crate)` keeps it internal to the crate.
    ///     The sibling `&[u8]` without the lifetime would lose the tie to the packet buffer.
    /// Why:
    ///     The fast spectral decoder keeps its own bit cache over the packet and reads bytes from here,
    ///     then hands its new position back with `set_position`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// data(): Uint8Array { return this.data; }
    /// ```
    #[inline]
    pub(crate) fn data(&self) -> &'a [u8] {
        return self.data;
    }

    /// What:
    ///     `window_at(data, pos)` is the same 64-bit left-aligned window as `peek_window`,
    ///     but takes the bytes and bit position as arguments instead of borrowing a reader;
    ///     `inline(always)` inlines it into the hot loop.
    ///     `pos: usize` is a bit position;
    ///     its siblings `u32` and `u64` would need casts for the byte index.
    /// Why:
    ///     The fast Huffman loop keeps its position in a local variable and does
    ///     not keep a `BitReader` on the hot path,
    ///     so it calls this free form.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function windowAt(data: Uint8Array, pos: number): bigint { /* ... */ }
    /// ```
    #[inline(always)]
    pub(crate) fn window_at(
        data: &[u8],
        pos: usize,
    ) -> u64 {
        let byte = pos / 8;
        if let Some(w) = data.get(byte..byte + 8) {
            // Cannot fail: `get(byte..byte + 8)` returned exactly eight bytes.
            let bytes: [u8; 8] = w.try_into().expect("an 8-byte slice");
            return u64::from_be_bytes(bytes) << (pos % 8);
        }
        let mut buf = [0u8; 8];
        let end = (byte + 8).min(data.len());
        if byte < end {
            buf[..end - byte].copy_from_slice(&data[byte..end]);
        }
        return u64::from_be_bytes(buf) << (pos % 8);
    }

    /// What:
    ///     `position()` returns the current absolute bit position from the first bit of the data.
    /// Why:
    ///     A decoder that caches bits must report where it stopped so the reader can resume,
    ///     and tests compare this position against the bit-loop oracle.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// position(): number { return this.pos; }
    /// ```
    #[must_use]
    pub fn position(&self) -> usize {
        return self.pos;
    }

    /// What:
    ///     `set_position(pos)` moves the cursor to bit `pos`,
    ///     clamped to the end of the data so a stale position cannot point past it.
    /// Why:
    ///     The spectral fast decoder reads a variable number of bits in its own
    ///     loop and hands the final position back here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// setPosition(pos: number): void { this.pos = Math.min(pos, this.data.length * 8); }
    /// ```
    pub fn set_position(
        &mut self,
        pos: usize,
    ) {
        // What:     `pos.min(self.data.len() * 8)` clamps the requested bit position to the total bits; `self.pos = ...` writes it back.
        // Why:      A cached decoder position can point past the end on a truncated packet, and clamping keeps later reads inside.
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pos = Math.min(pos, this.data.length * 8);
        // ```
        self.pos = pos.min(self.data.len() * 8);
    }

    /// What:
    ///     `read_bits_slow(n)` reads `n` bits one bit at a time,
    ///     the simple reference implementation kept only for tests.
    /// Why:
    ///     A randomized test checks the fast window reader against this loop on every width and alignment,
    ///     so a wrong shift or mask is caught.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function readBitsSlow(n: number): number { let v = 0; for (/* n */) v = (v << 1) | readBit(); }
    /// ```
    #[cfg(test)]
    fn read_bits_slow(
        &mut self,
        n: u32,
    ) -> Result<u32> {
        // What:     `v = 0u32` starts the accumulated value at zero; the loop shifts it left one bit at a time and ORs each read bit into the low position.
        // Why:      This is the simple MSB-first definition the fast path must match.
        // In TS you'd write (pseudocode):
        // ```ts
        // let v = 0;
        // for (let i = 0; i < n; i++) v = (v << 1) | this.readBit();
        // ```
        let mut v = 0u32;
        for _ in 0..n {
            // What:     `self.read_bit()?` reads one bit and propagates an end-of-data error with `?`.
            // Why:      The loop stops immediately on the first missing bit.
            // In TS you'd write (pseudocode):
            // ```ts
            // v = (v << 1) | this.readBit();
            // ```
            v = (v << 1) | self.read_bit()?;
        }
        // What:     `Ok(v)` wraps the accumulated bits as the success value.
        // Why:      The function returns a `Result`.
        // In TS you'd write (pseudocode):
        // ```ts
        // return v;
        // ```
        return Ok(v);
    }

    /// What:
    ///     `read_u8(n)` reads `n` bits where `n` is at most 8 and returns them as
    ///     a `u8`; the mask makes the narrowing safe.
    ///     `u8` is the smallest integer type; its siblings `u16` and `u32` would
    ///     carry unused high bits for an eight-bit field.
    ///     # Errors
    ///     As `read_bits`: an end-of-data read returns `InvalidData`.
    /// Why:
    ///     Config and side-information fields of 2, 4 and 8 bits are stored as
    ///     bytes, and this avoids a cast at every call site.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readU8(n: number): number { return this.readBits(n) & 0xff; }
    /// ```
    #[inline]
    pub fn read_u8(
        &mut self,
        n: u32,
    ) -> Result<u8> {
        // `debug_assert!` checks in test builds that the width fits a `u8`; release builds skip it.
        debug_assert!(n <= 8);
        // An `n`-bit read is below 2^n <= 256; the mask makes that local.
        // What:     `self.read_bits(n)?` reads the field and `& 0xFF` masks to eight bits before `as u8` narrows it; `?` returns early on an end-of-data error.
        // Why:      The mask guarantees the narrowing cast cannot drop a set bit.
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.readBits(n) & 0xff;
        // ```
        return Ok((self.read_bits(n)? & 0xFF) as u8);
    }

    /// What:
    ///     `read_u16(n)` reads at most 16 bits and returns them as a `u16`;
    ///     its siblings `u8` and `u32` cannot hold 16 bits or hold unused bits.
    ///     # Errors
    ///     As `read_bits`.
    /// Why:
    ///     ADTS and config fields of up to 16 bits (channel count, delay) are stored as `u16` without a cast.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readU16(n: number): number { return this.readBits(n) & 0xffff; }
    /// ```
    #[inline]
    pub fn read_u16(
        &mut self,
        n: u32,
    ) -> Result<u16> {
        // `debug_assert!` checks in test builds that the width fits a `u16`; release builds skip it.
        debug_assert!(n <= 16);
        // An `n`-bit read is below 2^n <= 65536; the mask makes that local.
        // What:     `self.read_bits(n)?` reads the field and `& 0xFFFF` masks to sixteen bits before `as u16` narrows it.
        // Why:      The mask guarantees the narrowing cast cannot drop a set bit.
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.readBits(n) & 0xffff;
        // ```
        return Ok((self.read_bits(n)? & 0xFFFF) as u16);
    }

    /// What:
    ///     `read_i32(n)` reads at most 31 bits and returns them as a non-negative
    ///     `i32`, with the sign bit clear by the mask.
    ///     `i32` is used where the caller's arithmetic expects a signed type;
    ///     its siblings `u32` and `i64` would need a cast or widen the value.
    ///     # Errors
    ///     As `read_bits`.
    /// Why:
    ///     Some side-information expressions compute differences in signed
    ///     arithmetic, and 31 bits keeps the value inside `i32`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readI32(n: number): number { return this.readBits(n) & 0x7fffffff; }
    /// ```
    #[inline]
    pub fn read_i32(
        &mut self,
        n: u32,
    ) -> Result<i32> {
        // `debug_assert!` checks in test builds that the width fits a non-negative `i32`; release builds skip it.
        debug_assert!(n <= 31);
        // An `n`-bit read is below 2^n <= 2^31; the mask makes that local.
        // What:     `self.read_bits(n)?` reads the field and `& 0x7FFF_FFFF` clears bit 31 so the value stays non-negative.
        // Why:      The `as i32` below then cannot wrap into a negative number.
        // In TS you'd write (pseudocode):
        // ```ts
        // const v = this.readBits(n) & 0x7fffffff;
        // ```
        let v = self.read_bits(n)? & 0x7FFF_FFFF;
        #[allow(
            clippy::cast_possible_wrap,
            reason = "masked to 31 bits, so the value is below 2^31"
        )]
        let out = v as i32;
        return Ok(out);
    }

    /// What:
    ///     `read_bool()` reads one bit and maps 0 to `false` and 1 to `true`.
    ///     # Errors Returns `Error::InvalidData` when no bit remains.
    /// Why:
    ///     AAC has many one-bit flags and a `bool` documents their meaning at the call site better than a number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readBool(): boolean { return this.readBit() !== 0; }
    /// ```
    pub fn read_bool(&mut self) -> Result<bool> {
        // What:     `self.read_bit()? != 0` reads one bit, propagates an error and compares it with zero; `Ok(...)` wraps the boolean.
        // Why:      AAC stores flags as 0 or 1, and `!= 0` is the direct test.
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.readBit() !== 0;
        // ```
        return Ok(self.read_bit()? != 0);
    }

    /// What:
    ///     `skip(n)` moves `pos` forward by `n` bits without returning a value;
    ///     `n: usize` is a bit count added to the `usize` position.
    ///     # Errors Returns `Error::InvalidData` when fewer than `n` bits remain,
    ///     leaving `pos` unchanged.
    /// Why:
    ///     Reserved, private and padding fields still need to be passed over,
    ///     and refusing a skip past the end catches truncated headers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// skip(n: number): void { if (this.pos + n > this.data.length * 8) throw invalid(); this.pos += n; }
    /// ```
    pub fn skip(
        &mut self,
        n: usize,
    ) -> Result<()> {
        // What:     `self.pos + n > self.data.len() * 8` checks the whole skip stays inside the data; the `if` returns an error without moving `pos`.
        // Why:      A partial skip would leave the caller at an unintended bit.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.pos + n > this.data.length * 8) throw invalid('aac: skip past end of data');
        // ```
        if self.pos + n > self.data.len() * 8 {
            return Err(Error::invalid("aac: skip past end of data"));
        }
        // `self.pos += n` advances the cursor by the checked bit count.
        self.pos += n;
        // What:     `Ok(())` is the unit success value; `()` is Rust's empty value like `void`.
        // Why:      The function returns `Result<()>`, so success carries no data.
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    ///     `byte_align()` advances `pos` to the next multiple of eight,
    ///     doing nothing when already aligned.
    /// Why:
    ///     AAC structures such as a program config element start their next field on a byte boundary,
    ///     and a misaligned read would parse the wrong bits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// byteAlign(): void { if (this.pos % 8 !== 0) this.pos += 8 - (this.pos % 8); }
    /// ```
    pub fn byte_align(&mut self) {
        // What:     When `pos % 8` is not zero, `self.pos += 8 - (self.pos % 8)` adds the remaining bits to reach the next byte.
        // Why:      The next field starts at a byte boundary, so a half-read byte is skipped.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.pos % 8 !== 0) this.pos += 8 - (this.pos % 8);
        // ```
        if self.pos % 8 != 0 {
            self.pos += 8 - (self.pos % 8);
        }
    }
}

/// What:
///     The tests read bits from fixed bytes and compare the fast window reader with the bit-loop oracle.
/// Why:
///     The linter asks unit tests to stay out of the source file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { describe, expect, it } from 'vitest';
/// describe('bits', () => { /* tests */ });
/// ```
#[cfg(test)]
#[allow(clippy::cast_possible_truncation, reason = "test data generators")]
#[path = "bits_tests.rs"]
mod tests;
