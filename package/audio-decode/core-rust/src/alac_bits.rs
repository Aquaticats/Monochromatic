// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Read bit fields from an Apple Lossless packet and decode its adaptive Rice values.
//!     Bits are counted most-significant first inside each byte.
//! Why:
//!     An ALAC packet is a stream of fields of odd widths:
//!     three-bit element tags,
//!     twenty-bit audio headers,
//!     variable-width Rice codes and a separate store of low sample bytes.
//!     The port follows FFmpeg n9.1 `decode_scalar` and `rice_decompress` in `libavcodec/alac.c`,
//!     copyright (c) 2005 David Hammerton,
//!     original licence LGPL-2.1-or-later.
//!     Apple's `ag_dec.c` is compared for zero runs and the sign offset.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class Bits {
//!   constructor(data: Uint8Array);
//!   skip(count: number): void;
//!   take(width: number): number;
//!   signed(width: number): number;
//!   residuals(config: Config, multiplier: number, width: number, samples: Int32Array): boolean;
//! }
//! ```

/// What:
///     `Config` is the checked ALAC stream configuration from `alac_cookie.rs`.
///     It supplies the Rice history constants and limits this file's decoders read.
/// Why:
///     The bit reader and the residual decoder need the stream's Rice constants without re-checking the cookie.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Config } from './alac_cookie.ts';
/// ```
use super::Config;
/// What:
///     `invalid` builds the invalid-data error the parent `alac` module defines.
/// Why:
///     A truncated or impossible packet must fail with the same error shape as the rest of the decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Imported from ./alac.rs
/// throw Object.assign(new Error(message), { kind: 'InvalidData' });
/// ```
use super::invalid;
/// What:
///     `std::io` is Rust's standard input and output module,
///     used through `io::Result` and `io::Error`.
/// Why:
///     `Bits::skip`,
///     `take`,
///     `signed`,
///     `scalar` and `residuals` return `io::Result`
///     so a field that passes the packet end reaches `alac.rs` as an error rather than a panic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: throw an Error.
/// ```
use std::io;

/// What:
///     `Bits<'a>` is a cursor over one borrowed packet.
///     `'a` is a lifetime:
///     it ties the borrowed `data` slice to the packet buffer the caller keeps alive.
///     `#[derive(Clone, Copy)]` writes the code that copies all fields,
///     so a cursor can be saved and restored without copying the packet bytes.
/// Why:
///     The low sample bytes sit before the residuals and are read later through a saved copy of the cursor,
///     and copying a cursor is cheaper than copying the compressed audio.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Bits = { data: Uint8Array; at: number; end: number };
/// ```
#[derive(Clone, Copy)]
pub(super) struct Bits<'a> {
    /// What:
    ///     `data: &'a [u8]` borrows the packet bytes read-only.
    ///     `&[u8]` is a borrowed byte slice (its siblings `Vec<u8>` and `[u8; N]` own or fix the bytes);
    ///     borrowing avoids a copy of the whole packet.
    /// Why:
    ///     The cursor only reads fields and never owns the packet.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// data: Uint8Array;
    /// ```
    data: &'a [u8],
    /// What:
    ///     `at: usize` is the current bit position counted from the first bit of the packet.
    ///     `usize` is the memory-sized unsigned integer (its siblings `u32` and `u64` are fixed-width);
    ///     it indexes slices and needs no casts in length arithmetic.
    /// Why:
    ///     Every read advances this one position and checks it against `end`.
    at: usize,
    /// What:
    ///     `end: usize` is one past the packet's last bit.
    ///     It is `data.len() * 8`,
    ///     computed once when the cursor is created.
    /// Why:
    ///     Holding the limit beside `at` lets `skip` check one comparison for every read.
    end: usize,
}

/// What:
///     The `impl Bits<'_>` block holds every read method the ALAC decoder uses.
///     The `'_` means the methods work for any lifetime of the borrowed packet.
/// Why:
///     All bit-field reads share one bounds check,
///     so the decoding code never indexes a packet directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on Bits.
/// ```
impl<'a> Bits<'a> {
    /// What:
    ///     `new(data: &'a [u8]) -> io::Result<Self>` creates a cursor at bit zero
    ///     after computing the packet's last bit position.
    /// Why:
    ///     The multiplication `len * 8` could overflow `usize` only for an impossible slice
    ///     (and could on a 32-bit player for a 512 MiB packet),
    ///     so it is checked instead of wrapping around to a small end.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newBits(data: Uint8Array): Bits {
    ///   const end = checkedMultiply(data.length, 8);
    ///   return { data, at: 0, end };
    /// }
    /// ```
    pub(super) fn new(data: &'a [u8]) -> io::Result<Self> {
        // What:
        //     `data.len().checked_mul(u8::BITS as usize)` multiplies the byte count by eight
        //     and returns `Some(bits)` only when the product fits `usize`.
        //     `u8::BITS` is the constant 8 and `as usize` widens it for the multiplication.
        //     The `let Some(...) = ... else { ... }` returns the error when the product overflows.
        // Why:
        //     The cursor's `end` must be a real bit count,
        //     and a saturated or wrapped value would let reads pass the packet end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const end = data.length * 8;
        // if (!Number.isSafeInteger(end)) throw invalid("ALAC packet length overflows bit positions");
        // ```
        let Some(end) = data.len().checked_mul(u8::BITS as usize) else {
            return Err(invalid("ALAC packet length overflows bit positions"));
        };
        // What:
        //     `Ok(Self { data, at: 0, end })` wraps the new cursor:
        //     the same borrowed bytes,
        //     a bit position of zero and the computed end.
        // Why:
        //     Every new packet starts reading at its first bit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { data, at: 0, end };
        // ```
        return Ok(Self {
            data,
            at: 0,
            end,
        });
    }

    /// What:
    ///     `skip(&mut self, count: usize) -> io::Result<()>` advances the cursor by `count` bits without reading them.
    ///     `&mut self` is a mutable borrow:
    ///     the caller loans the cursor for the call so this method can change its position.
    /// Why:
    ///     Some fields are known lengths of bits the decoder does not need,
    ///     such as an escape literal's payload or saved low bytes,
    ///     and the caller must still be told when one runs past the packet end.
    ///     The check `count > self.end - self.at` also catches a huge count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// skip(count: number): void {
    ///   if (count > this.end - this.at) throw invalid("ALAC packet ends inside a field");
    ///   this.at += count;
    /// }
    /// ```
    #[inline]
    pub(super) fn skip(
        &mut self,
        count: usize,
    ) -> io::Result<()> {
        // What:
        //     The comparison checks whether the request passes the last bit.
        //     `self.end - self.at` is the number of bits left,
        //     and `count` is how many the caller wants.
        // Why:
        //     Failing before moving the cursor keeps a failed read from leaving a half-advanced position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (count > this.end - this.at) throw invalid("ALAC packet ends inside a field");
        // ```
        if count > self.end - self.at {
            return Err(invalid("ALAC packet ends inside a field"));
        }
        // Advance the cursor past the skipped bits.
        self.at += count;
        // What:
        //     `Ok(())` is the success result that carries no value (the unit value `()`).
        // Why:
        //     The caller only needs to know the skip stayed inside the packet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }

    /// What:
    ///     `align(&mut self) -> io::Result<()>` moves the cursor forward to the next whole byte.
    /// Why:
    ///     A data-stream element in the ALAC bitstream can ask to start at a byte boundary
    ///     before its size or padding bytes,
    ///     and the number of bits to skip is what remains of the current byte.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// align(): void {
    ///   this.skip((8 - (this.at % 8)) % 8);
    /// }
    /// ```
    pub(super) fn align(&mut self) -> io::Result<()> {
        // What:
        //     `self.at.wrapping_neg() & (u8::BITS as usize - 1)` is the number of bits left in the current byte.
        //     `wrapping_neg` negates modulo the integer width so zero stays zero instead of overflowing;
        //     `& 7` keeps the low three bits,
        //     which is the two's-complement remainder mod 8.
        // Why:
        //     Adding this count reaches the next multiple of eight with one arithmetic step.
        //     It is handed to `skip`, which checks the packet end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.skip((8 - (this.at % 8)) % 8);
        // ```
        return self.skip(self.at.wrapping_neg() & (u8::BITS as usize - 1));
    }

    /// What:
    ///     `restore_bytes` puts a mono channel's separately stored low bytes back under its decoded high parts.
    ///     `samples: &mut [i32]` is a mutable borrowed slice of the channel's samples,
    ///     which this method rewrites in place.
    ///     `i32` is the signed 32-bit sample type (its siblings `i16` and `i64` are narrower or wider),
    ///     chosen because ALAC samples combine into up to 32 bits inside the decoder.
    /// Why:
    ///     24-bit streams such as `seek.alac.m4a` store one unaligned low byte before the residuals for every sample,
    ///     and every low byte shares the same bit offset.
    ///     Reading overlapping two-byte windows lets the compiler use vectorized loads and shifts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// restoreBytes(samples: Int32Array): void {
    ///   const bytes = this.data.subarray(Math.floor(this.at / 8));
    ///   if (bytes.length < samples.length + 1) throw invalid("Truncated ALAC low bytes");
    ///   const shift = 8 - (this.at % 8);
    ///   for (let i = 0; i < samples.length; i++) {
    ///     samples[i] = (samples[i] << 8) | ((bytes[i] << 8 | bytes[i + 1]) >> shift);
    ///   }
    /// }
    /// ```
    pub(super) fn restore_bytes(
        &self,
        samples: &mut [i32],
    ) -> io::Result<()> {
        // What:
        //     `self.data[self.at / u8::BITS as usize..]` borrows the packet bytes from the byte holding bit `at`.
        //     `.get(..=samples.len())` asks for `samples.len() + 1` bytes,
        //     returning `Some(slice)` when that many exist and `None` otherwise.
        //     Decoding the following residuals guarantees the extra lookahead byte.
        //     The `let Some(...) = ... else` returns an error on a short packet.
        // Why:
        //     Every sample reads a two-byte window,
        //     so the slice must hold one byte more than there are samples.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = this.data.subarray(Math.floor(this.at / 8));
        // if (bytes.length < samples.length + 1) throw invalid("Truncated ALAC low bytes");
        // ```
        let Some(bytes) = self.data[self.at / u8::BITS as usize..].get(..=samples.len()) else {
            return Err(invalid("Truncated ALAC low bytes"));
        };
        // What:
        //     `u8::BITS - (self.at % u8::BITS as usize) as u32` is how many right shifts move the first low byte down.
        //     `%` is the remainder,
        //     `as u32` widens the shift amount for `>>`,
        //     and the subtraction yields 8 when the cursor is byte-aligned.
        // Why:
        //     The first low byte starts partway into a byte;
        //     shifting the two-byte window right by this count places it at the top.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const shift = 8 - (this.at % 8);
        // ```
        let shift = u8::BITS - (self.at % u8::BITS as usize) as u32;
        // What:
        //     `samples.iter_mut().zip(bytes.array_windows::<2>())` walks each sample together with
        //     each overlapping pair of adjacent bytes.
        //     `iter_mut` borrows the samples mutably,
        //     `array_windows::<2>()` yields `&[u8; 2]` windows,
        //     and the pattern `(sample, &pair)` binds a mutable reference and copies each pair's two bytes by value.
        // Why:
        //     Each low byte sits at the same bit offset in the byte after its neighbour,
        //     so reading both bytes and shifting places it without bit-by-bit work.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < samples.length; i++) { const pair = [bytes[i], bytes[i + 1]]; ... }
        // ```
        for (sample, &pair) in samples.iter_mut().zip(bytes.array_windows::<2>()) {
            // What:
            //     `u16::from_be_bytes(pair) >> shift` reads the two bytes as a big-endian 16-bit number
            //     and shifts it down so the low byte sits in its low eight bits.
            //     `as u8` truncates the shifted value to one byte.
            // Why:
            //     The pair is read big-endian so the earlier byte becomes the high half,
            //     and the shift selects the low byte that starts mid-byte.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const byte = ((pair[0] << 8) | pair[1]) >> shift;
            // ```
            let byte = (u16::from_be_bytes(pair) >> shift) as u8;
            // What:
            //     `(*sample << u8::BITS) | i32::from(byte)` shifts the decoded high part left eight bits
            //     and ORs the low byte into its low eight bits.
            //     `*sample` dereferences the mutable borrow to write through it,
            //     `u8::BITS` is 8,
            //     `|` is bitwise OR,
            //     and `i32::from(byte)` widens the byte without changing its bits.
            // Why:
            //     The decoder first restored the high bits as a number,
            //     and the stored low byte completes the full sample value.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // samples[i] = (samples[i] << 8) | byte;
            // ```
            *sample = (*sample << u8::BITS) | i32::from(byte);
        }
        // Every sample got its low byte.
        return Ok(());
    }

    /// What:
    ///     `window` returns up to 64 upcoming bits left-aligned in a 64-bit register.
    ///     The next bit of the packet is at the register's most significant bit,
    ///     so a prefix count of ones or a wide field can be read at once.
    /// Why:
    ///     Even the longest escape needs only nine prefix bits and thirty-two payload bits,
    ///     so one 64-bit load holds every field this file reads.
    ///     A load near the packet end pads missing bytes with zeros in a local array,
    ///     and `skip` still rejects any field that would consume those padding bits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// window(): bigint {
    ///   const bytes = this.data.subarray(Math.floor(this.at / 8), Math.floor(this.at / 8) + 8);
    ///   return readBigUint64BE(bytes) << BigInt(this.at % 8);
    /// }
    /// ```
    #[inline(always)]
    fn window(&self) -> u64 {
        // Borrow the packet bytes from the byte holding the current bit.
        let bytes = &self.data[self.at / u8::BITS as usize..];
        // What:
        //     `if let Some(chunk) = bytes.first_chunk() { u64::from_be_bytes(*chunk) } else { ... }`
        //     reads eight full bytes when they exist.
        //     `first_chunk()` returns `Some(&[u8; 8])` when at least eight bytes remain,
        //     `*chunk` copies the array out of the borrow,
        //     and `u64::from_be_bytes` reads it big-endian.
        //     In the `else` arm,
        //     `[0; size_of::<u64>()]` makes an eight-byte zeroed array,
        //     `padded[..bytes.len()].copy_from_slice(bytes)` copies the remaining bytes into its front,
        //     and the same big-endian read pads the tail with zeros.
        // Why:
        //     Reading fewer than eight bytes near the packet end must not panic,
        //     and zero padding keeps the real bits in their correct high positions.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const word = bytes.length >= 8 ? readBigUint64BE(bytes) : readBigUint64BE(padRight(bytes, 8));
        // ```
        let word = if let Some(chunk) = bytes.first_chunk() {
            u64::from_be_bytes(*chunk)
        } else {
            let mut padded = [0; size_of::<u64>()];
            padded[..bytes.len()].copy_from_slice(bytes);
            u64::from_be_bytes(padded)
        };
        // What:
        //     `word << (self.at % u8::BITS as usize)` shifts the loaded word left
        //     so that bit `at` of the packet lands in the register's top bit.
        //     `%` gives the bit's offset inside its byte as the shift count.
        // Why:
        //     Every field reader below reads from the top of this register.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return word << BigInt(this.at % 8);
        // ```
        return word << (self.at % u8::BITS as usize);
    }

    /// What:
    ///     `take(&mut self, width: u32) -> io::Result<u32>` reads an unsigned `width`-bit field.
    ///     `u32` is the result type;
    ///     its siblings `u16` and `u64` are narrower or wider,
    ///     and `u32` matches every field width this decoder reads,
    ///     from 1 to 32 bits.
    /// Why:
    ///     All callers request one through thirty-two bits from a validated header,
    ///     so one shift-and-mask path serves them all.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// take(width: number): number {
    ///   const value = Number(this.window() >> (64n - BigInt(width)));
    ///   this.skip(width);
    ///   return value;
    /// }
    /// ```
    #[inline(always)]
    pub(super) fn take(
        &mut self,
        width: u32,
    ) -> io::Result<u32> {
        // What:
        //     `self.window() >> (u64::BITS - width)` moves the field down to the low bits of the register.
        //     `u64::BITS` is 64,
        //     and `>>` is a logical shift because the value is unsigned.
        // Why:
        //     `window` has the field at its top,
        //     so shifting right by the rest of the word right-aligns it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = this.window() >> BigInt(64 - width);
        // ```
        let value = self.window() >> (u64::BITS - width);
        // Check the field lies inside the packet and advance the cursor past it.
        // `?` returns early with the error when the skip fails.
        self.skip(width as usize)?;
        // What:
        //     `value as u32` truncates the top-aligned right shift to the result's 32-bit width.
        // Why:
        //     The field is at most 32 bits and already right-aligned,
        //     so the low 32 bits are exactly the field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Number(value);
        // ```
        return Ok(value as u32);
    }

    /// What:
    ///     `signed(&mut self, width: u32) -> io::Result<i32>` reads a signed field
    ///     and sign-extends it to 32 bits.
    ///     `i32` is the signed 32-bit sample type.
    /// Why:
    ///     ALAC escapes store signed PCM samples directly,
    ///     and the sign extension turns the field's own sign bit into the full 32-bit value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// signed(width: number): number {
    ///   const shift = 32 - width;
    ///   return (this.take(width) << shift) >> shift;
    /// }
    /// ```
    pub(super) fn signed(
        &mut self,
        width: u32,
    ) -> io::Result<i32> {
        // How many bits sit above the field in a 32-bit word.
        let shift = u32::BITS - width;
        // What:
        //     `((self.take(width)? << shift) as i32) >> shift` shifts the field to the top of a 32-bit word,
        //     casts the unsigned result to signed `i32`,
        //     then arithmetic-shifts right by the same count.
        //     `?` hands a truncation error back to the caller,
        //     `as i32` reinterprets the bits,
        //     and `>>` on a signed value copies the sign bit into the vacated top bits.
        // Why:
        //     Shifting left then arithmetically right is the standard way to copy a field's own sign bit
        //     through all the higher bits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return (this.take(width) << shift) >> shift;
        // ```
        return Ok(((self.take(width)? << shift) as i32) >> shift);
    }

    /// What:
    ///     `scalar(&mut self, k: u32, literal: u32) -> io::Result<u32>` decodes one unsigned ALAC Rice value.
    ///     `k` is the Rice parameter and `literal` the bit width of an escape's literal value.
    /// Why:
    ///     ALAC packs residual magnitudes as a unary prefix of ones,
    ///     a `k`-bit suffix and an escape for rare long values.
    ///     A prefix of nine ones switches to a literal of `literal` bits.
    ///     Otherwise the quotient uses a divisor of `2 ** k - 1`,
    ///     and a zero suffix occupies just `k - 1` bits,
    ///     so the following field keeps the bit that was looked ahead at.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scalar(k: number, literal: number): number {
    ///   const window = this.window();
    ///   const prefix = countLeadingOnes(window);
    ///   if (prefix >= 9) { this.skip(9 + literal); return Number((window << 9n) >> BigInt(64 - literal)); }
    ///   const suffix = Number((window << BigInt(prefix + 1)) >> BigInt(64 - k));
    ///   this.skip(prefix + k + (suffix > 1 ? 1 : 0));
    ///   return (prefix << k) - prefix + Math.max(0, suffix - 1);
    /// }
    /// ```
    #[inline(always)]
    fn scalar(
        &mut self,
        k: u32,
        literal: u32,
    ) -> io::Result<u32> {
        /// What:
        ///     `ESCAPE` is the prefix length of ones (9) that marks a literal instead of a Rice quotient.
        ///     `u32` matches the other bit counts in this method.
        /// Why:
        ///     Naming the threshold keeps the shift and skip arithmetic readable.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const ESCAPE = 9;
        /// ```
        const ESCAPE: u32 = 9;
        // Load the upcoming bits once; both tests below read from it.
        let window = self.window();
        // What:
        //     `window.leading_ones()` counts how many one bits stand at the top of the 64-bit register.
        // Why:
        //     That run of ones is the unary quotient prefix, capped at the escape threshold.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const prefix = countLeadingOnes(window);
        // ```
        let prefix = window.leading_ones();
        // A prefix of at least nine ones selects the escape literal.
        if prefix >= ESCAPE {
            // Skip the nine prefix bits and the literal's payload.
            self.skip((ESCAPE + literal) as usize)?;
            // What:
            //     `((window << ESCAPE) >> (u64::BITS - literal)) as u32` extracts the literal field.
            //     The first shift drops the nine prefix bits,
            //     the second moves the literal down to the low bits,
            //     and `as u32` narrows the result.
            // Why:
            //     The literal follows the prefix directly in the stream.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return Number((window << 9n) >> BigInt(64 - literal));
            // ```
            return Ok(((window << ESCAPE) >> (u64::BITS - literal)) as u32);
        }
        // What:
        //     `((window << (prefix + 1)) >> (u64::BITS - k)) as u32` reads the `k`-bit suffix
        //     that follows the prefix and its terminating zero bit.
        //     The first shift discards prefix and separator,
        //     and the second right-aligns the suffix.
        // Why:
        //     The suffix holds the division remainder of the Rice code.
        //     Width `k` is at most 23 for a 32-bit history and at most 10 for a run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const suffix = Number((window << BigInt(prefix + 1)) >> BigInt(64 - k));
        // ```
        let suffix = ((window << (prefix + 1)) >> (u64::BITS - k)) as u32;
        // What:
        //     `prefix + k + u32::from(suffix > 1)` is how many bits this code consumed.
        //     `suffix > 1` yields a bool,
        //     and `u32::from(bool)` converts true to 1 and false to 0.
        // Why:
        //     A suffix of zero or one needs only `k - 1` bits,
        //     because those two values share the shortest code;
        //     any larger suffix uses the full `k` bits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const consumed = prefix + k + (suffix > 1 ? 1 : 0);
        // ```
        let consumed = prefix + k + u32::from(suffix > 1);
        // Advance past the consumed bits, returning early if they pass the packet end.
        self.skip(consumed as usize)?;
        // What:
        //     `(prefix << k) - prefix + suffix.saturating_sub(1)` rebuilds the value.
        //     `<<` multiplies the prefix by `2 ** k`,
        //     subtracting `prefix` turns that into `prefix * (2 ** k - 1)`,
        //     `saturating_sub(1)` maps zero to zero and any other suffix down by one,
        //     and `+` adds the remainder.
        // Why:
        //     ALAC's quotient uses the odd divisor `2 ** k - 1` and folds the zero/one suffix pair together.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return (prefix << k) - prefix + Math.max(0, suffix - 1);
        // ```
        return Ok((prefix << k) - prefix + suffix.saturating_sub(1));
    }

    /// What:
    ///     `residuals` decodes one channel's prediction errors into `samples`
    ///     and reports whether any of them is nonzero.
    ///     `config` supplies the stream's Rice constants,
    ///     `multiplier` scales the adaptive history,
    ///     `width` is the Rice parameter cap,
    ///     and `samples: &mut [i32]` is the channel's mutable output slice.
    /// Why:
    ///     Rice decoding adapts its history to the error sizes in the stream.
    ///     A zero run is a short code for many zero errors,
    ///     and an entirely silent difference channel needs no predictor pass,
    ///     which the returned boolean tells the caller.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// residuals(config: Config, multiplier: number, width: number, samples: Int32Array): boolean {
    ///   // decode each sample and zero runs, updating the adaptive history
    ///   return nonzero !== 0;
    /// }
    /// ```
    pub(super) fn residuals(
        &mut self,
        config: &Config,
        multiplier: u32,
        width: u32,
        samples: &mut [i32],
    ) -> io::Result<bool> {
        /// What:
        ///     `FRACTION` is the nine-bit fractional precision of ALAC's Rice history.
        /// Why:
        ///     FFmpeg `rice_decompress` and Apple's `aglib.h` both use a history fraction of nine bits.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const FRACTION = 9;
        /// ```
        const FRACTION: u32 = 9;
        /// What:
        ///     `ZERO_THRESHOLD` is the history value below which a zero run may follow,
        ///     which is one quarter of the history scale (`1 << (9 - 2)` = 128).
        /// Why:
        ///     The encoder emits a zero run only after quiet history drops below this threshold.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const ZERO_THRESHOLD = 1 << (FRACTION - 2);
        /// ```
        const ZERO_THRESHOLD: u32 = 1 << (FRACTION - 2);
        /// What:
        ///     `MAX_MEAN` is the largest history value,
        ///     65535 (`u16::MAX`),
        ///     after which history saturates.
        /// Why:
        ///     History arithmetic is 32-bit and must not wrap into a small value that would look quiet.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const MAX_MEAN = 65535;
        /// ```
        const MAX_MEAN: u32 = u16::MAX as u32;
        // Start the adaptive history from the cookie's initial value.
        let mut history = config.initial_history;
        // What:
        //     `bias` is added to the next decoded value after a maximal zero run,
        //     becoming 1 so that a following run of zero zeros is distinguishable.
        // Why:
        //     The stream repeats a full-size zero run only when another run follows it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let bias = 0;
        // ```
        let mut bias = 0;
        // What:
        //     `remaining` starts as the whole output slice and shrinks as samples are filled.
        //     `samples` is the incoming `&mut [i32]`; assigning it moves the borrow into `remaining`.
        // Why:
        //     Each loop step splits the first unfilled sample from the rest,
        //     so a zero run can fill a sub-slice in one call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let remaining = samples;
        // ```
        let mut remaining = samples;
        // `nonzero` ORs every decoded error so that any nonzero bit is remembered at the end.
        let mut nonzero = 0;
        // What:
        //     `while let Some((sample, tail)) = remaining.split_first_mut()` loops until the slice is empty.
        //     `split_first_mut()` returns `Some((first, rest))` with mutable references to the first element and the rest,
        //     and `None` only when nothing remains.
        // Why:
        //     The loop fills one sample at a time and can keep the borrow of the rest for the next step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (remaining.length > 0) { const sample = remaining[0]; const tail = remaining.subarray(1); ... }
        // ```
        while let Some((sample, tail)) = remaining.split_first_mut() {
            // What:
            //     `((history >> FRACTION) + 3).ilog2().min(config.rice_limit)` computes the Rice parameter.
            //     `>> FRACTION` divides the fixed-point history by 512,
            //     `+ 3` keeps the argument at least three so the width is at least one,
            //     `.ilog2()` returns the floor of the base-two logarithm,
            //     and `.min(...)` caps it at the cookie's limit.
            // Why:
            //     The adaptive parameter grows with the recent average error size,
            //     and the limit prevents a crafted history from demanding an overlarge shift.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const k = Math.min(Math.floor(Math.log2((history >> 9) + 3)), config.riceLimit);
            // ```
            let k = ((history >> FRACTION) + 3).ilog2().min(config.rice_limit);
            // What:
            //     `self.scalar(k, width)?.wrapping_add(bias)` decodes the unsigned value and adds the pending bias.
            //     `?` returns early on a truncated code,
            //     and `wrapping_add` wraps modulo 2^32 instead of panicking.
            // Why:
            //     The decoded value is a folded sign-and-magnitude error code,
            //     and a maximal zero run leaves a bias for the value that follows.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const value = (this.scalar(k, width) + bias) >>> 0;
            // ```
            let value = self.scalar(k, width)?.wrapping_add(bias);
            // Remember whether any decoded value is nonzero.
            nonzero |= value;
            // What:
            //     `*sample = ((value >> 1) as i32) ^ -((value & 1) as i32)` unfolds the signed error.
            //     `value >> 1` is the magnitude,
            //     `value & 1` is the sign bit,
            //     `-((value & 1) as i32)` is 0 or -1,
            //     and XOR with -1 flips all bits (the two's-complement negation).
            // Why:
            //     Odd codes stand for negative errors,
            //     and XOR with 0 or all-ones turns the magnitude into signed two's complement in one step.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // sample[0] = (value >> 1) ^ -(value & 1);
            // ```
            *sample = ((value >> 1) as i32) ^ -((value & 1) as i32);
            // The bias applies to one value only.
            bias = 0;
            // Keep the rest of the slice for the next iteration.
            remaining = tail;
            // A huge decoded value saturates the history instead of overflowing it.
            if value > MAX_MEAN {
                history = MAX_MEAN;
            } else {
                // What:
                //     `let decay = history.wrapping_mul(multiplier) >> FRACTION;` computes how much of the history to forget.
                //     The history is multiplied by the stream's multiplier in 32-bit wrapping arithmetic,
                //     then shifted down by the fixed fraction.
                // Why:
                //     The adaptive history decays toward zero while each error adds its weighted value.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const decay = Math.imul(history, multiplier) >>> 9;
                // ```
                let decay = history.wrapping_mul(multiplier) >> FRACTION;
                // What:
                //     `history.wrapping_add(value * multiplier).wrapping_sub(decay)` is the new history:
                //     the old value plus the new error's weighted contribution minus the decay.
                //     Both operations wrap modulo 2^32 so a wide host behaves like the 32-bit original.
                // Why:
                //     History arithmetic is unsigned 32-bit even on wider hosts.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // history = (history + value * multiplier - decay) >>> 0;
                // ```
                history = history.wrapping_add(value * multiplier).wrapping_sub(decay);
            }
            // A low history followed by more samples may be followed by a run of zero errors.
            if history < ZERO_THRESHOLD && !remaining.is_empty() {
                // What:
                //     `history.leading_zeros() - 24 + ((history + 16) >> 6)` computes the zero run's Rice width.
                //     `leading_zeros()` counts zero bits at the top of the 32-bit history,
                //     the constants come from Apple's `lead(0) == 32` convention,
                //     `>> 6` divides the adjusted history by 64,
                //     and the sum narrows the width as history grows toward the threshold.
                // Why:
                //     The encoder chooses the run width from the same history,
                //     so the decoder must compute an identical width from its copy.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const runWidth = Math.clz32(history) - 24 + ((history + 16) >> 6);
                // ```
                let run_width = history.leading_zeros() - 24 + ((history + 16) >> 6);
                // What:
                //     `self.scalar(run_width.min(config.rice_limit), u16::BITS)?` decodes the number of zero samples.
                //     The width is capped by the cookie's limit,
                //     and the literal escape width is 16 bits (the width of a `u16`).
                //     `?` returns a truncation error to the caller.
                // Why:
                //     A run's length uses the same Rice codec as a value,
                //     with a 16-bit literal escape.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const zeros = this.scalar(Math.min(runWidth, config.riceLimit), 16);
                // ```
                let zeros = self.scalar(run_width.min(config.rice_limit), u16::BITS)?;
                // What:
                //     `remaining.split_at_mut_checked(zeros as usize)` splits the slice at the run length,
                //     returning `Some((run, rest))` when the run fits and `None` when it passes the end.
                //     `run` is the borrowed zero range and `rest` the samples after it.
                //     The `let Some(...) = ... else` returns an invalid-data error when the run is too long.
                // Why:
                //     A corrupt run length must not fill past the channel's sample slice.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (zeros > remaining.length) throw invalid("ALAC zero run exceeds the channel frame count");
                // const run = remaining.subarray(0, zeros), rest = remaining.subarray(zeros);
                // ```
                let Some((run, rest)) = remaining.split_at_mut_checked(zeros as usize) else {
                    return Err(invalid("ALAC zero run exceeds the channel frame count"));
                };
                // Fill every sample of the run with zero (the prediction error is zero).
                run.fill(0);
                // Continue after the zero run.
                remaining = rest;
                // What:
                //     `bias = u32::from(zeros < MAX_MEAN)` sets the next value's bias to 1
                //     when the run was not the maximal 65,535-length run.
                //     `zeros < MAX_MEAN` is a bool converted to 0 or 1.
                // Why:
                //     A maximal run can be followed by another run,
                //     including one of length zero,
                //     so only a shorter run leaves a bias that tells them apart.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // bias = zeros < 65535 ? 1 : 0;
                // ```
                bias = u32::from(zeros < MAX_MEAN);
                // A zero run resets the adaptive history.
                history = 0;
            }
        }
        // What:
        //     `Ok(nonzero != 0)` wraps the answer as a success result.
        // Why:
        //     The predictor can skip its whole pass when every error was zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return nonzero !== 0;
        // ```
        return Ok(nonzero != 0);
    }
}
