//! Reading FLAC fields in wire order,
//! most significant bit first.
//!
//! Safe Rust replacement for FFmpeg n9.1's `GetBitContext` calls in
//! `libavcodec/flacdec.c` (Copyright (c) 2003 Alex Beregszaszi).
//! Modified on 2026-12-31 for bounded,
//! non-padded input.
//! LGPL-3.0-or-later.

/// Standard input errors cross the packet boundary without exposing a codec-specific error type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in. Throw an Error to report invalid data.
/// ```
use std::io;

/// What:
/// `&'static str` borrows a fixed diagnostic for the program's lifetime.
/// Why:
/// a corrupt packet must not supply any text for its own diagnostic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function invalid(reason: string): IOError { return new IOError("InvalidData", reason); }
/// ```
pub(super) fn invalid(reason: &'static str) -> io::Error {
    // Keep data errors distinct from errors reaching the underlying drive.
    return io::Error::new(io::ErrorKind::InvalidData, reason);
}

/// What:
/// `'packet` ties a reader to the lifetime of the borrowed input.
/// Why:
/// no copy,
/// no allocation,
/// and no access after the caller releases the packet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Bits = { unread: Uint8Array, pending: bigint, left: number };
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

/// One bit can terminate at most one code when the Rice parameter is zero.
const BYTE_BITS: usize = u8::BITS as usize;

/// What:
/// Decode all complete unary codes in a byte at compile time.
/// Why:
/// Each single set bit ends a signed residual.
/// Processing them together
/// shortens the dependency chain on the bit cursor for quiet passages.
/// In TypeScript,
/// `const entries = bytes.map(decodeCompleteUnaryCodes)`.
struct UnaryCodes {
    values: [i64; BYTE_BITS],
    count: u8,
    consumed: u8,
}

impl UnaryCodes {
    const fn from_byte(mut byte: u8) -> Self {
        let mut entry = Self {
            values: [0; BYTE_BITS],
            count: 0,
            consumed: 0,
        };
        while byte != 0 {
            let zeros = byte.leading_zeros();
            entry.values[entry.count as usize] = (zeros >> 1) as i64 ^ -((zeros & 1) as i64);
            entry.count += 1;
            entry.consumed += (zeros + 1) as u8;
            byte = ((byte as u16) << (zeros + 1)) as u8;
        }
        return entry;
    }
}

static UNARY: [UnaryCodes; 1 << BYTE_BITS] = {
    let mut entries = [const { UnaryCodes::from_byte(0) }; 1 << BYTE_BITS];
    let mut index = 0;
    while index < entries.len() {
        entries[index] = UnaryCodes::from_byte(index as u8);
        index += 1;
    }
    entries
};

/// What:
/// these operations move one reader forward through its packet.
/// Why:
/// a partition is read once,
/// without rescanning long unary codes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Bits { constructor(readonly packet: Uint8Array) {} }
/// ```
impl<'packet> Bits<'packet> {
    /// A fresh reader has all bytes available and no partially read byte.
    pub(super) fn new(bytes: &'packet [u8]) -> Self {
        // No prefetch across a packet boundary.
        return Self {
            unread: bytes,
            pending: 0,
            left: 0,
        };
    }

    /// Count whole bytes only.
    /// The header parser calls this at byte boundaries.
    pub(super) fn unread_bytes(&self) -> usize {
        // `usize` is the machine's slice index type.
        return self.unread.len();
    }

    /// What:
    /// read a run of Rice-coded residuals from a sliding 64-bit window.
    /// Why:
    /// the leading zeros and the following remainder usually fit in one load.
    /// A code longer than the window still goes through the bounded unary reader.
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
        // Specialize once per partition. Nonzero remainders keep the regular
        // bit reader without paying for a table branch on every sample.
        if k == 0 {
            return self.rice_codes::<true, false>(0, out);
        }
        // At 16 to 24 remainder bits a pair always uses more than half a word
        // and normally fits in one refill. A single code still handles long unary runs.
        if (16..=24).contains(&k) {
            return self.rice_codes::<false, true>(k, out);
        }
        return self.rice_codes::<false, false>(k, out);
    }

    fn rice_codes<const UNARY_ONLY: bool, const PAIRS: bool>(
        &mut self,
        k: u8,
        out: &mut [i64],
    ) -> io::Result<()> {
        // A Rice2 remainder has at most 30 bits.
        let mask = (1_u32 << k) - 1;
        let mut output = out;
        while !output.is_empty() {
            // Put the previous byte's leftover bits at the high end of the window.
            let mut window = self.pending.wrapping_shl(u64::BITS - u32::from(self.left));
            if self.left == 0 {
                window = 0;
            }
            let mut left = u32::from(self.left);
            let mut bytes = self.unread;
            // Accumulate values without repeatedly updating the caller's bit reader.
            while !output.is_empty() {
                // Refill in whole bytes. Any repeated partial byte agrees with the next load.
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
                    let first = window.leading_zeros();
                    let first_bits = first + 1 + u32::from(k);
                    let after = window.wrapping_shl(first_bits);
                    let second = after.leading_zeros();
                    let used = first_bits + second + 1 + u32::from(k);
                    if used <= left && used < u64::BITS {
                        // Each quotient fits in five bits when both complete codes
                        // fit here. With at most 24 remainder bits neither folded
                        // value can reach the reserved all-ones residual.
                        let a = (first << k) | ((window >> (u64::BITS - first_bits)) as u32 & mask);
                        let b = (second << k) | ((window >> (u64::BITS - used)) as u32 & mask);
                        output[0] = i64::from(a >> 1) ^ -i64::from(a & 1);
                        output[1] = i64::from(b >> 1) ^ -i64::from(b & 1);
                        output = &mut output[2..];
                        left -= used;
                        window <<= used;
                        continue;
                    }
                }
                if UNARY_ONLY && output.len() >= BYTE_BITS {
                    let prefix = (window >> (u64::BITS - u8::BITS)) as u8;
                    if prefix != 0 {
                        let entry = &UNARY[usize::from(prefix)];
                        // Any positions past count are overwritten by the next
                        // iteration. The last partial code stays in the window.
                        output[..BYTE_BITS].copy_from_slice(&entry.values);
                        output = &mut output[usize::from(entry.count)..];
                        left -= u32::from(entry.consumed);
                        window <<= entry.consumed;
                        continue;
                    }
                }
                let quotient = window.leading_zeros();
                let length = quotient + 1 + u32::from(k);
                // Handle long runs and a whole-register shift with the scalar reader.
                if length > left || length >= u64::BITS {
                    break;
                }
                let tail = (window >> (u64::BITS - length)) as u32 & mask;
                if quotient > u32::MAX >> k {
                    return Err(invalid(
                        "FLAC Rice quotient exceeds the signed residual range",
                    ));
                }
                let folded = (quotient << k) | tail;
                if folded == u32::MAX {
                    return Err(invalid("FLAC residual exceeds the signed range"));
                }
                // Signed errors are stored in alternating positive and negative order.
                output[0] = i64::from(folded >> 1) ^ -i64::from(folded & 1);
                output = &mut output[1..];
                left -= length;
                window <<= length;
            }
            // Return prefetched whole bytes to the packet and keep a partial byte.
            let back = left / u8::BITS;
            let consumed = self.unread.len() - bytes.len() - back as usize;
            self.unread = &self.unread[consumed..];
            self.left = (left % u8::BITS) as u8;
            self.pending = window.wrapping_shr(u64::BITS - u32::from(self.left));
            if !output.is_empty() {
                // Near a packet boundary or a long unary run, consume just the requested code.
                let quotient = self.zeros(u32::MAX >> k)?;
                let folded = (quotient << k) | self.read(k)? as u32;
                if folded == u32::MAX {
                    return Err(invalid("FLAC residual exceeds the signed range"));
                }
                output[0] = i64::from(folded >> 1) ^ -i64::from(folded & 1);
                output = &mut output[1..];
            }
        }
        return Ok(());
    }

    /// What:
    /// `split_first` lends the first byte and the rest of the slice,
    /// or `None` at the end.
    /// Why:
    /// the reader must report a truncated field even at the last bit.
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
    /// read at most 33 bits into a `u64`,
    /// including a possible zero-width escape.
    /// Why:
    /// 32-bit stereo stores differences wider than either original sample.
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

    /// Read a field no wider than a byte,
    /// such as a partition order.
    pub(super) fn small(
        &mut self,
        width: u8,
    ) -> io::Result<u8> {
        // A one-byte field cannot truncate in this conversion.
        debug_assert!(width <= u8::BITS as u8);
        return Ok(self.read(width)? as u8);
    }

    /// What:
    /// a verbatim subframe is signed PCM in wire order.
    /// Why:
    /// incompressible recordings can store whole channels as byte-aligned integers.
    /// A checked slice per channel lets the compiler convert several samples in parallel.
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

    /// Sign-extend the two's complement integer by moving its sign to the top then shifting back.
    pub(super) fn signed(
        &mut self,
        width: u8,
    ) -> io::Result<i64> {
        // Rice escape with a zero width encodes a whole run of zero errors.
        if width == 0 {
            return Ok(0);
        }
        // `i64` preserves the sign on a right shift.
        let move_by = i64::BITS - u32::from(width);
        return Ok(((self.read(width)? << move_by) as i64) >> move_by);
    }

    /// What:
    /// a unary field is a run of zero bits followed by one.
    /// Why:
    /// count whole runs in the register and reject a quotient that cannot be represented.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// while (!read(1)) if (++zeros > limit) throw invalid("unary overflow");
    /// ```
    pub(super) fn zeros(
        &mut self,
        limit: u32,
    ) -> io::Result<u32> {
        // At most one byte per loop iteration is examined.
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

    /// A complete frame may have zero fill bits only up to the next byte boundary.
    pub(super) fn finish(&mut self) -> io::Result<()> {
        // Remaining whole bytes can be the footer and another frame in a joined packet.
        if self.read(self.left)? != 0 {
            return Err(invalid("FLAC frame has nonzero padding"));
        }
        return Ok(());
    }
}
