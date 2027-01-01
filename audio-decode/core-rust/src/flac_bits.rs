// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Reading FLAC fields in wire order,
//!     most significant bit first.
//!     `Bits` is a bounded bit cursor over a borrowed packet,
//!     and the Rice helpers decode signed residuals for the prediction stage.
//! Why:
//!     FLAC packs frame headers and subframes without byte alignment,
//!     and a corrupt packet must fail as truncated or out of range instead of reading past its end.
//!     Safe Rust replacement for FFmpeg n9.1's `GetBitContext` calls in
//!     `libavcodec/flacdec.c` (Copyright (c) 2003 Alex Beregszaszi),
//!     modified on 2026-12-31 for bounded,
//!     non-padded input.
//!     LGPL-3.0-or-later.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Bits {
//!   constructor(packet: Uint8Array);
//!   read(width: number): bigint;
//!   signed(width: number): bigint;
//!   zeros(limit: number): number;
//!   finish(): void;
//! }
//! ```

/// What:
///     `std::io` is Rust's standard input and output module,
///     and `io` is its module path for `io::Result` and `io::Error`.
/// Why:
///     Standard input errors cross the packet boundary without exposing a codec-specific error type,
///     so a truncated field and a drive error share one error channel.
///     In TS a function would throw an `Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in. Throw an Error to report invalid data.
/// ```
use std::io;

/// What:
///     `invalid` builds an `io::Error` whose kind is `InvalidData` from a fixed diagnostic reason.
///     The argument is `&'static str`,
///     a borrowed string literal that lives for the whole program;
///     its sibling `String` would own a newly allocated message.
/// Why:
///     A corrupt packet must not supply any text for its own diagnostic,
///     and every reason here is a fixed literal that needs no allocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function invalid(reason: string): IOError { return new IOError('InvalidData', reason); }
/// ```
pub(super) fn invalid(reason: &'static str) -> io::Error {
    // Keep data errors distinct from errors reaching the underlying drive.
    // What:
    //     `io::Error::new(io::ErrorKind::InvalidData, reason)` constructs a new error value
    //     carrying the `InvalidData` category and the borrowed reason.
    // Why:
    //     The shared probe treats invalid data as "try another format",
    //     while a drive or cancellation error propagates.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Object.assign(new Error(reason), { kind: 'InvalidData' });
    // ```
    return io::Error::new(io::ErrorKind::InvalidData, reason);
}

/// What:
///     `Bits<'packet>` is a reader that yields the next fields from a borrowed packet,
///     most significant bit first.
///     The `'packet` lifetime ties the reader to the borrowed bytes so it cannot outlive the packet.
///     `unread` is the slice of whole bytes not yet loaded into the register;
///     `pending` holds the partly consumed byte in its low `left` bits;
///     and `left` is how many valid bits remain there.
/// Why:
///     No copy,
///     no allocation,
///     and no access after the caller releases the packet,
///     which matters because the decoder runs on every compressed frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Bits = { unread: Uint8Array; pending: bigint; left: number };
/// ```
pub(super) struct Bits<'packet> {
    /// Whole bytes that have yet to enter the register.
    unread: &'packet [u8],
    /// The low `left` bits belong to the next read.
    /// A 33-bit side sample fits with room to spare.
    pending: u64,
    /// Fewer than eight bits remain at every field boundary.
    left: u8,
}

/// What:
///     `BYTE_BITS: usize` is the number of bits in one byte,
///     as a `usize` for slice and array lengths.
///     Its siblings `u8` and `u32` would need casts when used as an array size or loop bound.
/// Why:
///     The unary lookup table holds one entry per possible byte value and
///     the bit loops run exactly one byte's worth of steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BYTE_BITS = 8;
/// ```
const BYTE_BITS: usize = u8::BITS as usize;

/// What:
///     `UnaryCodes` is the precomputed decoding of one byte of unary codes for a Rice parameter of zero:
///     `values` holds the signed residuals in order,
///     `count` how many complete codes the byte contains,
///     and `consumed` how many bits those codes occupy.
/// Why:
///     Decoding a whole byte at compile time turns several unary runs into one array copy,
///     shortening the dependency chain on the bit cursor during quiet passages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnaryCodes = { values: bigint[]; count: number; consumed: number };
/// ```
struct UnaryCodes {
    /// Signed residuals for the complete unary codes in order.
    values: [i64; BYTE_BITS],
    /// Number of complete codes this byte holds,
    /// from zero to eight.
    count: u8,
    /// Number of bits those complete codes occupy.
    consumed: u8,
}

/// What:
///     The `impl UnaryCodes` block builds one table entry from a byte at compile time.
/// Why:
///     The unary lookup table is a constant array of 256 entries,
///     and one small constructor keeps the bit arithmetic out of the hot loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on UnaryCodes.
/// ```
impl UnaryCodes {
    /// What:
    ///     `from_byte` decodes every complete `zeros then one` code in `byte`,
    ///     starting at the highest bit.
    ///     It returns the entry and stops when no set bit remains.
    /// Why:
    ///     At compile time this fills the unary table
    ///     and at run time the table lookup replaces decoding each quiet residual by hand.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function fromByte(byte: number): UnaryCodes {
    ///   const entry = { values: new BigInt64Array(8), count: 0, consumed: 0 };
    ///   while (byte !== 0) {
    ///     const zeros = countLeadingZerosByte(byte);
    ///     entry.values[entry.count++] = (zeros >> 1) ^ -(zeros & 1);
    ///     entry.consumed += zeros + 1;
    ///     byte = ((byte << (zeros + 1)) & 0xff);
    ///   }
    ///   return entry;
    /// }
    /// ```
    const fn from_byte(mut byte: u8) -> Self {
        // What:
        //     `mut byte: u8` is a mutable local copy of the input byte,
        //     and `Self { ... }` builds the entry with zeroed values.
        // Why:
        //     Shifting the byte left drops each decoded code,
        //     while the input parameter itself never needs to be mutable outside.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let entry: UnaryCodes = { values: new Array(8).fill(0n), count: 0, consumed: 0 };
        // ```
        let mut entry = Self {
            values: [0; BYTE_BITS],
            count: 0,
            consumed: 0,
        };
        // Stop when no one bit remains to terminate another unary code.
        while byte != 0 {
            // Count leading zero bits before the next one.
            let zeros = byte.leading_zeros();
            // What:
            //     `zeros >> 1` is the unsigned decoded magnitude half,
            //     and `-((zeros & 1) as i64)` is zero for even zeros and `-1` for odd.
            //     `^` exclusive-ors them, which is FLAC's signed mapping of a quotient.
            // Why:
            //     Signed residuals alternate positive and negative order,
            //     so odd quotients become negative and even ones positive.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // entry.values[entry.count] = BigInt(zeros >> 1) ^ -(BigInt(zeros & 1));
            // ```
            entry.values[entry.count as usize] = (zeros >> 1) as i64 ^ -((zeros & 1) as i64);
            entry.count += 1;
            // Each code consumes its leading zeros plus the terminating one.
            entry.consumed += (zeros + 1) as u8;
            // Drop the consumed bits so the next leading zero count starts after them.
            // The cast through `u16` keeps the shift count valid before narrowing back to `u8`.
            byte = ((byte as u16) << (zeros + 1)) as u8;
        }
        // Return the finished table entry.
        return entry;
    }
}

/// What:
///     `UNARY` is the compile-time table of all 256 possible byte prefixes decoded by `UnaryCodes`.
///     `static` gives it one address for the whole program,
///     and the block after `=` evaluates the array once at compile time.
/// Why:
///     The narrow-residual fast path reads a byte and copies its complete codes directly,
///     so the table must exist before playback starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNARY = Array.from({ length: 256 }, (_, byte) => UnaryCodes.fromByte(byte));
/// ```
static UNARY: [UnaryCodes; 1 << BYTE_BITS] = {
    // What:
    //     `[const { UnaryCodes::from_byte(0) }; 1 << BYTE_BITS]` fills a fixed 256-entry array
    //     by evaluating the const expression for each slot.
    //     `1 << BYTE_BITS` is 256, derived from the table size rather than written as a magic number.
    // Why:
    //     Every slot is then overwritten by the loop below,
    //     and the const initializer satisfies the type without a runtime allocation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const entries = new Array(256);
    // ```
    let mut entries = [const { UnaryCodes::from_byte(0) }; 1 << BYTE_BITS];
    let mut index = 0;
    while index < entries.len() {
        entries[index] = UnaryCodes::from_byte(index as u8);
        index += 1;
    }
    // The tail expression hands the completed table to the static.
    entries
};

/// What:
///     The `impl<'packet> Bits<'packet>` block implements field reads,
///     unary and Rice residual decoding,
///     signed extraction and final zero-padding validation.
/// Why:
///     These operations move one reader forward through its packet,
///     so a partition is read once without rescanning long unary codes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Bits { constructor(readonly packet: Uint8Array) {} }
/// ```
impl<'packet> Bits<'packet> {
    /// What:
    ///     `new` starts a fresh bit reader over the borrowed `bytes`.
    ///     It has all whole bytes available and no partially read byte.
    /// Why:
    ///     No prefetch may cross a packet boundary,
    ///     so every packet obtains its own reader from the start of its bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(bytes: Uint8Array): Bits {
    ///   return { unread: bytes, pending: 0n, left: 0 };
    /// }
    /// ```
    pub(super) fn new(bytes: &'packet [u8]) -> Self {
        // No prefetch across a packet boundary.
        return Self {
            unread: bytes,
            pending: 0,
            left: 0,
        };
    }

    /// What:
    ///     `unread_bytes` counts whole bytes not yet loaded into the register,
    ///     which at a byte boundary is the packet suffix after the header or frame.
    /// Why:
    ///     The header parser calls this at byte boundaries to compute its own length,
    ///     and the frame decoder uses it to exclude the checksum footer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// unreadBytes(): number { return this.unread.length; }
    /// ```
    pub(super) fn unread_bytes(&self) -> usize {
        // `usize` is the machine's slice index type, matching the length return type.
        return self.unread.len();
    }

    /// What:
    ///     `rice_partition` reads a run of Rice-coded residuals into `out`.
    ///     `k` is the Rice parameter (the number of remainder bits),
    ///     and `out` is the destination slice to fill completely.
    ///     It specializes the reader for zero remainders and for 16-24 bit remainders.
    /// Why:
    ///     The leading zeros and the following remainder usually fit in one 64-bit load,
    ///     and choosing a specialization once per partition avoids branches per sample.
    ///
    /// # Errors
    ///
    /// Returns invalid-data or unexpected-end errors for a corrupt or truncated residual.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const folded = (readUnary() << k) | read(k);
    /// output[i] = (folded >> 1n) ^ -(folded & 1n);
    /// ```
    pub(super) fn rice_partition(
        &mut self,
        k: u8,
        out: &mut [i64],
    ) -> io::Result<()> {
        // Specialize once per partition.
        // Nonzero remainders keep the regular bit reader without paying for a table branch on every sample.
        if k == 0 {
            return self.rice_codes::<true, false>(0, out);
        }
        // At 16 to 24 remainder bits a pair always uses more than half a word
        // and normally fits in one refill.
        // A single code still handles long unary runs.
        if (16..=24).contains(&k) {
            return self.rice_codes::<false, true>(k, out);
        }
        return self.rice_codes::<false, false>(k, out);
    }

    /// What:
    ///     `rice_codes` is the shared residual loop parameterized at compile time:
    ///     `UNARY_ONLY` enables the zero-remainder byte-table path,
    ///     and `PAIRS` enables decoding two complete codes from one word when both fit.
    ///     `k` is the remainder width and `out` is the slice to fill.
    /// Why:
    ///     The constants let the compiler drop the unused branches per specialization
    ///     while keeping one loop body and one set of bound checks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function riceCodes<const U: boolean, const P: boolean>(k: number, out: BigInt64Array): void;
    /// ```
    fn rice_codes<const UNARY_ONLY: bool, const PAIRS: bool>(
        &mut self,
        k: u8,
        out: &mut [i64],
    ) -> io::Result<()> {
        // A Rice2 remainder has at most 30 bits.
        let mask = (1_u32 << k) - 1;
        // `let mut output = out` reborrows the slice with a moving front;
        // `output[0]` is always the next destination slot.
        let mut output = out;
        while !output.is_empty() {
            // Put the previous byte's leftover bits at the high end of the window.
            // `wrapping_shl` masks the shift count, so the zero-left case is handled explicitly below.
            let mut window = self.pending.wrapping_shl(u64::BITS - u32::from(self.left));
            if self.left == 0 {
                window = 0;
            }
            let mut left = u32::from(self.left);
            let mut bytes = self.unread;
            // Accumulate values without repeatedly updating the caller's bit reader.
            while !output.is_empty() {
                // Refill in whole bytes.
                // Any repeated partial byte agrees with the next load.
                // What:
                //     `if left < u32::BITS` refills only when fewer than 32 bits are valid,
                //     so a 64-bit load always has room for at least 32 new bits.
                //     `bytes.first_chunk::<8>()` returns the next eight bytes when present.
                //     `u64::from_be_bytes(*word)` reads them big-endian;
                //     `>> left` puts them after the valid bits, and `|=` merges them in.
                //     `count = (64 - left) / 8` is the number of whole new bytes that became valid.
                // Why:
                //     A 64-bit register holds a whole unary code and remainder without per-bit refills.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (left < 32) {
                //   const word = bytes.length >= 8 ? readBigEndianU64(bytes) : undefined;
                //   if (word === undefined) break;
                //   window |= word >> BigInt(left);
                //   const count = Math.floor((64 - left) / 8);
                //   bytes = bytes.subarray(count);
                //   left += count * 8;
                // }
                // ```
                if left < u32::BITS {
                    let Some(word) = bytes.first_chunk::<8>() else {
                        break;
                    };
                    window |= u64::from_be_bytes(*word) >> left;
                    let count = (u64::BITS - left) / u8::BITS;
                    bytes = &bytes[count as usize..];
                    left += count * u8::BITS;
                }
                if PAIRS && output.len() >= 2 {
                    // Decode two adjacent codes from the same window when both fit.
                    // `leading_zeros` finds the unary quotient length, and the shifts cut the first code off.
                    let first = window.leading_zeros();
                    let first_bits = first + 1 + u32::from(k);
                    let after = window.wrapping_shl(first_bits);
                    let second = after.leading_zeros();
                    let used = first_bits + second + 1 + u32::from(k);
                    if used <= left && used < u64::BITS {
                        // Each quotient fits in five bits when both complete codes fit here.
                        // With at most 24 remainder bits neither folded value can reach the reserved all-ones residual.
                        // `window >> (64 - first_bits)` extracts the first remainder,
                        // and `& mask` keeps its low `k` bits.
                        let a = (first << k) | ((window >> (u64::BITS - first_bits)) as u32 & mask);
                        let b = (second << k) | ((window >> (u64::BITS - used)) as u32 & mask);
                        // Map both folded values to signed residuals with the alternating sign rule.
                        output[0] = i64::from(a >> 1) ^ -i64::from(a & 1);
                        output[1] = i64::from(b >> 1) ^ -i64::from(b & 1);
                        output = &mut output[2..];
                        left -= used;
                        window <<= used;
                        continue;
                    }
                }
                if UNARY_ONLY && output.len() >= BYTE_BITS {
                    // What:
                    //     The top byte of the window addresses the `UNARY` table.
                    //     `(window >> (64 - 8)) as u8` extracts that byte;
                    //     a nonzero prefix has at least one complete unary code.
                    //     The table entry's values are copied into up to eight output slots,
                    //     and the consumed bit count advances the window.
                    // Why:
                    //     Each set bit ends a zero-remainder residual,
                    //     so one lookup decodes several quiet residuals at once.
                    //     Positions past `entry.count` are overwritten by the next iteration,
                    //     and the last partial code stays in the window.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const prefix = Number((window >> 56n) & 0xffn);
                    // if (prefix !== 0) {
                    //   const entry = UNARY[prefix];
                    //   for (let i = 0; i < 8; i++) output[i] = entry.values[i];
                    //   output = output.subarray(entry.count);
                    //   left -= entry.consumed;
                    //   window <<= BigInt(entry.consumed);
                    //   continue;
                    // }
                    // ```
                    let prefix = (window >> (u64::BITS - u8::BITS)) as u8;
                    if prefix != 0 {
                        let entry = &UNARY[usize::from(prefix)];
                        // Any positions past count are overwritten by the next iteration.
                        // The last partial code stays in the window.
                        output[..BYTE_BITS].copy_from_slice(&entry.values);
                        output = &mut output[usize::from(entry.count)..];
                        left -= u32::from(entry.consumed);
                        window <<= entry.consumed;
                        continue;
                    }
                }
                // What:
                //     The scalar path reads one unary quotient and `k` remainder bits:
                //     `leading_zeros` is the quotient,
                //     `length` includes quotient zeros,
                //     one terminating bit and the remainder.
                //     It breaks to the fallback reader when the code does not fit in the window.
                // Why:
                //     Long unary runs and the last code near a packet boundary
                //     are rare and safer to decode directly from the caller's bit cursor.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const quotient = countLeadingZeros64(window);
                // const length = quotient + 1 + k;
                // if (length > left || length >= 64) break;
                // ```
                let quotient = window.leading_zeros();
                let length = quotient + 1 + u32::from(k);
                // Handle long runs and a whole-register shift with the scalar reader.
                if length > left || length >= u64::BITS {
                    break;
                }
                let tail = (window >> (u64::BITS - length)) as u32 & mask;
                if quotient > u32::MAX >> k {
                    // The quotient cannot fit the folded 32-bit residual.
                    return Err(invalid(
                        "FLAC Rice quotient exceeds the signed residual range",
                    ));
                }
                let folded = (quotient << k) | tail;
                if folded == u32::MAX {
                    // The all-ones folded value is reserved for a corrupt residual.
                    return Err(invalid("FLAC residual exceeds the signed range"));
                }
                // Signed errors are stored in alternating positive and negative order.
                output[0] = i64::from(folded >> 1) ^ -i64::from(folded & 1);
                output = &mut output[1..];
                left -= length;
                window <<= length;
            }
            // Return prefetched whole bytes to the packet and keep a partial byte.
            // What:
            //     `back = left / 8` counts whole bytes still in the window that were prefetched
            //     but not consumed by output values.
            //     `consumed` is how many bytes of `self.unread` left the reader.
            //     The remaining partial byte goes back into `self.pending` at the low end.
            // Why:
            //     The fast loop over-reads whole bytes into its local window;
            //     any bytes not consumed by this partition must stay for the next field or packet.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const back = Math.floor(left / 8);
            // const consumed = this.unread.length - bytes.length - back;
            // this.unread = this.unread.subarray(consumed);
            // this.left = left % 8;
            // this.pending = left === 0 ? 0n : window >> BigInt(64 - this.left);
            // ```
            let back = left / u8::BITS;
            let consumed = self.unread.len() - bytes.len() - back as usize;
            self.unread = &self.unread[consumed..];
            self.left = (left % u8::BITS) as u8;
            self.pending = window.wrapping_shr(u64::BITS - u32::from(self.left));
            if self.left == 0 {
                // No partial byte remains, so clear the register instead of keeping old window bits.
                self.pending = 0;
            }
            if !output.is_empty() {
                // Near a packet boundary or a long unary run, consume just the requested code.
                let quotient = self.zeros(u32::MAX >> k)?;
                let folded = (quotient << k) | self.read(k)? as u32;
                if folded == u32::MAX {
                    // The reserved all-ones residual is invalid here too.
                    return Err(invalid("FLAC residual exceeds the signed range"));
                }
                // Map the folded value to a signed residual.
                output[0] = i64::from(folded >> 1) ^ -i64::from(folded & 1);
                output = &mut output[1..];
            }
        }
        return Ok(());
    }

    /// What:
    ///     `refill` moves one whole byte from `unread` into the low end of `pending`
    ///     and adds eight valid bits.
    ///     `split_first` lends the first byte and the rest of the slice,
    ///     or `None` at the end.
    /// Why:
    ///     The reader must report a truncated field even at the last bit,
    ///     and a new byte always joins below the leftover bits.
    ///
    /// # Errors
    ///
    /// Returns an unexpected-end error when no byte remains to load.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (!unread.length) throw invalid("incomplete frame");
    /// pending = (pending << 8n) | BigInt(unread[0]);
    /// unread = unread.subarray(1);
    /// ```
    fn refill(&mut self) -> io::Result<()> {
        // `let ... else` returns an error if there is no byte to borrow.
        let Some((&byte, rest)) = self.unread.split_first() else {
            // `Err` returns a failure and `Ok` returns a value.
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "FLAC packet ends inside a field",
            ));
        };
        self.unread = rest;
        // Widen the unsigned byte before joining it to earlier leftover bits.
        self.pending = (self.pending << u8::BITS) | u64::from(byte);
        self.left += u8::BITS as u8;
        // The register now has another byte.
        return Ok(());
    }

    /// What:
    ///     `read` reads `width` bits into a `u64`,
    ///     up to 33 bits including a possible zero-width escape.
    /// Why:
    ///     32-bit stereo stores differences wider than either original sample,
    ///     so the bit reader must handle a 33-bit signed value without extra fields.
    ///
    /// # Errors
    ///
    /// Returns an error when the packet ends before enough bits are present.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// while (left < width) refill();
    /// left -= width;
    /// return (pending >> BigInt(left)) & ((1n << BigInt(width)) - 1n);
    /// ```
    pub(super) fn read(
        &mut self,
        width: u8,
    ) -> io::Result<u64> {
        // Internal callers only pass format-validated widths.
        debug_assert!(width <= 33);
        while self.left < width {
            // `?` propagates an incomplete input rather than inventing padding.
            self.refill()?;
        }
        self.left -= width;
        // Ignore both the consumed high bits and the low bits for the following field.
        return Ok((self.pending >> self.left) & ((1_u64 << width) - 1));
    }

    /// What:
    ///     `small` reads a field no wider than a byte,
    ///     such as a partition order,
    ///     and narrows the result to `u8`.
    /// Why:
    ///     Many FLAC header fields are four to eight bits wide,
    ///     and a narrow return type states that the value always fits one byte.
    ///
    /// # Errors
    ///
    /// Propagates a truncated-field error from `read`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// small(width: number): number { return Number(this.read(width)); }
    /// ```
    pub(super) fn small(
        &mut self,
        width: u8,
    ) -> io::Result<u8> {
        // A one-byte field cannot truncate in this conversion.
        debug_assert!(width <= u8::BITS as u8);
        return Ok(self.read(width)? as u8);
    }

    /// What:
    ///     `verbatim` reads `out.len()` signed samples of `width` bits each,
    ///     either through the bit reader when not byte-aligned or in a batch when aligned.
    ///     A verbatim subframe is signed PCM in wire order.
    /// Why:
    ///     Incompressible recordings can store whole channels as byte-aligned integers,
    ///     and a checked slice per channel lets the compiler convert several samples in parallel.
    ///
    /// # Errors
    ///
    /// Returns an unexpected-end error for a short verbatim block,
    /// or an invalid-data error for a byte-aligned width outside 8,
    /// 16,
    /// 24 or 32 bits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for (let i = 0; i < out.length; i++) out[i] = data.getInt16(2 * i, false);
    /// ```
    pub(super) fn verbatim(
        &mut self,
        out: &mut [i64],
        width: u8,
    ) -> io::Result<()> {
        if self.left != 0 || !width.is_multiple_of(8) {
            // A non-byte field, including a stereo side channel, still uses the bit reader.
            for sample in out {
                *sample = self.signed(width)?;
            }
            return Ok(());
        }
        // A block has at most 65535 samples and each aligned sample at most four bytes.
        let bytes = out.len() * usize::from(width / 8);
        let Some((encoded, rest)) = self.unread.split_at_checked(bytes) else {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "incomplete FLAC verbatim samples",
            ));
        };
        self.unread = rest;
        // Convert the checked byte slice by width:
        // 8-bit signed bytes,
        // 16-bit big-endian words,
        // 24-bit big-endian three-byte groups sign-extended to 32 bits,
        // or 32-bit big-endian words.
        // The patterns in `zip` pair each output slot with its source bytes.
        match width {
            8 => {
                for (sample, &byte) in out.iter_mut().zip(encoded) {
                    *sample = i64::from(byte as i8);
                }
            }
            16 => {
                for (sample, &word) in out.iter_mut().zip(encoded.as_chunks::<2>().0) {
                    *sample = i64::from(i16::from_be_bytes(word));
                }
            }
            24 => {
                for (sample, &[a, b, c]) in out.iter_mut().zip(encoded.as_chunks::<3>().0) {
                    // Move the sign bit to the top of an i32 and shift it back arithmetically.
                    *sample = i64::from(i32::from_be_bytes([a, b, c, 0]) >> 8);
                }
            }
            32 => {
                for (sample, &word) in out.iter_mut().zip(encoded.as_chunks::<4>().0) {
                    *sample = i64::from(i32::from_be_bytes(word));
                }
            }
            _ => return Err(invalid("invalid byte-aligned FLAC precision")),
        }
        return Ok(());
    }

    /// What:
    ///     `signed` sign-extends a two's complement integer of `width` bits to `i64`
    ///     by moving its sign bit to the top and shifting back arithmetically.
    ///     A width of zero is a run of zero errors and returns zero.
    /// Why:
    ///     FLAC subframes store signed residuals and warm-up samples at widths up to 32 bits
    ///     (33 for a side channel),
    ///     and the prediction stage works in `i64`.
    ///
    /// # Errors
    ///
    /// Propagates a truncated-field error from `read`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function signed(width: number): bigint {
    ///   if (width === 0) return 0n;
    ///   const moveBy = 64n - BigInt(width);
    ///   return (BigInt.asIntN(64, BigInt.asUintN(64, read(width)) << moveBy)) >> moveBy;
    /// }
    /// ```
    pub(super) fn signed(
        &mut self,
        width: u8,
    ) -> io::Result<i64> {
        // Rice escape with a zero width encodes a whole run of zero errors.
        if width == 0 {
            return Ok(0);
        }
        // `i64` preserves the sign on a right shift.
        // `i64::BITS - width` is how far the sign bit moves to the top of a 64-bit value.
        let move_by = i64::BITS - u32::from(width);
        // Reading the low `width` bits, shifting them to the top, then arithmetic-shifting
        // back copies the sign bit through every higher bit.
        return Ok(((self.read(width)? << move_by) as i64) >> move_by);
    }

    /// What:
    ///     `zeros` reads a unary field:
    ///     a run of zero bits followed by one,
    ///     and returns the number of zeros.
    ///     It rejects a run longer than `limit` zeros.
    /// Why:
    ///     Rice quotients are unary coded,
    ///     and a corrupt packet must not loop or overflow on an endless run,
    ///     so the limit caps the count that can be represented.
    ///
    /// # Errors
    ///
    /// Returns an invalid-data error when the run exceeds `limit`
    /// or an unexpected-end error when the packet ends before the terminating one.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// while (!read(1)) if (++zeros > limit) throw invalid("unary overflow");
    /// ```
    pub(super) fn zeros(
        &mut self,
        limit: u32,
    ) -> io::Result<u32> {
        // What:
        //     `count: u32` counts zeros seen so far,
        //     and `loop` repeats until a one terminates the unary run.
        //     `self.pending << (64 - self.left)` aligns valid bits at the top so `leading_zeros`
        //     counts zeros before the first one, capped by the valid bit count.
        // Why:
        //     Counting whole zero bits at once avoids one iteration per zero
        //     and uses the same 64-bit register as the hot residual loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let count = 0;
        // while (true) {
        //   if (this.left === 0) await this.refill();
        //   const skip = Math.min(countLeadingZeros64(this.pending << (64 - this.left)), this.left);
        //   if (skip > limit - count) throw invalid('unary field exceeds its allowed range');
        //   count += skip;
        //   this.left -= skip;
        //   if (this.left !== 0) { this.left--; return count; }
        // }
        // ```
        let mut count = 0_u32;
        loop {
            if self.left == 0 {
                // A missing terminator is truncated data.
                self.refill()?;
            }
            // Move the unread bits to the high end and count leading zeros.
            let skip = (self.pending << (u64::BITS - u32::from(self.left)))
                .leading_zeros()
                .min(u32::from(self.left));
            if skip > limit - count {
                // The quotient would exceed the caller's allowed range.
                return Err(invalid("FLAC unary field exceeds its allowed range"));
            }
            count += skip;
            // The counter never exceeds the number of unread bits in the last byte.
            self.left -= skip as u8;
            if self.left != 0 {
                // Consume the one terminating the run.
                self.left -= 1;
                return Ok(count);
            }
        }
    }

    /// What:
    ///     `finish` checks that the remaining padding bits in the final partial byte are zero.
    ///     A complete frame may have zero fill bits only up to the next byte boundary.
    /// Why:
    ///     Any remaining whole bytes can be the footer and another frame in a joined packet,
    ///     so only the bits of the current byte are checked as padding.
    ///
    /// # Errors
    ///
    /// Returns an invalid-data error when a padding bit is one,
    /// or an unexpected-end error if reading the remaining bits fails.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (read(left) !== 0n) throw invalid("FLAC frame has nonzero padding");
    /// ```
    pub(super) fn finish(&mut self) -> io::Result<()> {
        // Remaining whole bytes can be the footer and another frame in a joined packet.
        if self.read(self.left)? != 0 {
            // The frame's final byte must be zero-padded up to the boundary.
            return Err(invalid("FLAC frame has nonzero padding"));
        }
        return Ok(());
    }
}
