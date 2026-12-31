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
            return Err(invalid("FLAC packet ends inside a field"));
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
        // The caller removed the footer before constructing this reader.
        if !self.unread.is_empty() || self.read(self.left)? != 0 {
            return Err(invalid("FLAC frame has trailing data or nonzero padding"));
        }
        return Ok(());
    }
}
