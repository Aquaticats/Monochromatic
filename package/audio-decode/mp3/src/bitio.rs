// Monochromatic: use the writer only in decoder tests.
//! MSB-first bit I/O over the main-data byte stream.
//!
//! MP3 main data (scalefactors + Huffman symbols) is a tight bitstream read
//! most-significant-bit-first,
//! decoupled from frame boundaries by the bit
//! reservoir — so the reader operates over a reassembled buffer,
//! not a raw frame.

// Parses untrusted bytes: narrowing casts are lint-enforced here (see the crate
// lint policy in Cargo.toml) -- every one is masked, typed, or states its bound.
#![warn(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]

/// Most-significant-bit-first reader.
/// Tracks a bit position so the Huffman and
/// scalefactor stages can be byte-misaligned freely.
pub struct BitReader<'a> {
    data: &'a [u8],
    /// Absolute bit position from the start of `data`.
    pos: usize,
}

impl<'a> BitReader<'a> {
    #[must_use]
    pub fn new(data: &'a [u8]) -> Self {
        return BitReader {
            data,
            pos: 0,
        };
    }

    /// Current bit position (used to enforce `part2_3_length` boundaries).
    #[must_use]
    pub fn bit_pos(&self) -> usize {
        return self.pos;
    }

    /// Seek to an absolute bit position (Huffman decode stops at the granule's
    /// `part2_3_length`;
    /// the next granule resumes from there).
    pub fn seek_bits(
        &mut self,
        bit: usize,
    ) {
        self.pos = bit;
    }

    /// Read `n` bits (0..=32) MSB-first as an unsigned integer.
    pub fn read(
        &mut self,
        n: u32,
    ) -> u32 {
        let v = self.peek(n);
        self.pos += n as usize;
        return v;
    }

    /// [`read`](Self::read) a field of at most 8 bits as a `u8`.
    /// The bitstream's
    /// fields have fixed widths,
    /// so the narrowing is lossless;
    /// doing it here,
    /// under
    /// a mask,
    /// keeps every parser free of bare `as u8` casts on read values.
    pub fn read_u8(
        &mut self,
        n: u32,
    ) -> u8 {
        debug_assert!(n <= 8, "read_u8 of a {n}-bit field");
        return (self.read(n) & 0xFF) as u8;
    }

    /// [`read`](Self::read) a field of at most 16 bits as a `u16` (see [`read_u8`](Self::read_u8)).
    pub fn read_u16(
        &mut self,
        n: u32,
    ) -> u16 {
        debug_assert!(n <= 16, "read_u16 of a {n}-bit field");
        return (self.read(n) & 0xFFFF) as u16;
    }

    /// Look at the next `n` bits (0..=32) MSB-first without consuming them,
    /// zero-
    /// padding past the end of the buffer (matching [`read`](Self::read)).
    /// The Huffman LUT
    /// peeks `max_len` bits,
    /// then [`skip`](Self::skip)s the matched codeword.
    ///
    /// Reads those bits in O(1) by loading eight bytes big-endian and shifting,
    /// instead of looping once per bit.
    ///
    /// Eight bytes always suffice:
    /// the field starts at a bit offset of 0..=7 and
    /// `n <= 32`,
    /// so `7 + 32 = 39` bits are always inside the 64-bit window.
    /// Past
    /// the end of `data` the window zero-fills,
    /// matching the old loop's
    /// `unwrap_or(0)`.
    /// Byte-for-byte the same bits — `peek_matches_bitwise_reference`
    /// pins it against the original implementation.
    ///
    /// # Panics
    /// Never:
    /// the one `unwrap` converts a slice already proven 8 bytes long.
    #[must_use]
    pub fn peek(
        &self,
        n: u32,
    ) -> u32 {
        if n == 0 {
            return 0; // `>> 64` would overflow; the old loop returned 0 here.
        }
        let byte_idx = self.pos >> 3;
        #[allow(clippy::cast_possible_truncation)] // `pos & 7` is 0..=7
        let bit_off = (self.pos & 7) as u32;
        // Fast path: eight bytes are in bounds, one unaligned load. Spelled as
        // `get(i..i + 8)` + `try_into` on purpose: the `first_chunk` form measured
        // +4 instructions here and +33 in `huffman::decode` (which inlines this)
        // on 2026-10-04.
        let word = if let Some(w) = self.data.get(byte_idx..byte_idx + 8) {
            // Cannot fail: `get(byte_idx..byte_idx + 8)` returned exactly 8 bytes.
            u64::from_be_bytes(w.try_into().expect("slice is eight bytes"))
        } else {
            // Tail: zero-fill past the end, as the bitwise loop did. `byte_idx`
            // may be entirely past `data`, so clamp the start before slicing —
            // `data[byte_idx..byte_idx]` still panics when byte_idx > len.
            let start = byte_idx.min(self.data.len());
            let take = (self.data.len() - start).min(8);
            let mut buf = [0u8; 8];
            buf[..take].copy_from_slice(&self.data[start..start + take]);
            u64::from_be_bytes(buf)
        };
        // `>> (64 - n)` leaves at most `n <= 32` significant bits (the doc's
        // contract; `n == 0` returned above), so the narrowing is exact.
        #[allow(clippy::cast_possible_truncation)]
        let bits = ((word << bit_off) >> (64 - n)) as u32;
        return bits;
    }

    /// The bits from here on,
    /// 57 of them or more,
    /// at the top of a word:
    /// zeros past the
    /// end,
    /// as [`peek`](Self::peek) has them.
    #[inline]
    pub(crate) fn window(&self) -> u64 {
        let at = self.pos >> 3;
        let word = if let Some(w) = self.data.get(at..).and_then(|d| return d.first_chunk()) {
            u64::from_be_bytes(*w)
        } else {
            let mut buf = [0u8; 8];
            for (b, &d) in buf.iter_mut().zip(self.data.iter().skip(at)) {
                *b = d;
            }
            u64::from_be_bytes(buf)
        };
        return word << (self.pos & 7);
    }

    /// Advance the bit cursor by `n` bits (after a [`peek`](Self::peek)).
    pub fn skip(
        &mut self,
        n: u32,
    ) {
        self.pos += n as usize;
    }

    /// Read a single bit as a bool.
    pub fn read_bool(&mut self) -> bool {
        return self.read(1) != 0;
    }
}

/// MSB-first writer — the encoder's main-data side.
/// Accumulates bits and flushes
/// to bytes;
/// the bitstream formatter pairs it with reservoir bookkeeping.
#[cfg(test)]
#[derive(Default)]
pub struct BitWriter {
    bytes: Vec<u8>,
    /// Bits pending in the low end of `cur`,
    /// fewer than 32.
    nbits: u32,
    cur: u64,
}

#[cfg(test)]
impl BitWriter {
    #[must_use]
    pub fn new() -> Self {
        return Self::default();
    }

    /// A writer whose byte buffer is reserved for `bytes` up front.
    ///
    /// `write` appends a byte at a time,
    /// so a writer started empty reallocs its
    /// way up -- about ten times per frame for the main-data buffer,
    /// and the
    /// realloc traffic is invisible to a copy census because it happens inside
    /// `Vec`.
    /// Every caller here knows its exact output size from the header.
    #[must_use]
    pub fn with_capacity(bytes: usize) -> Self {
        return Self {
            bytes: Vec::with_capacity(bytes),
            nbits: 0,
            cur: 0,
        };
    }

    /// Append the low `n` bits of `v` (`n <= 32`),
    /// MSB-first.
    ///
    /// The whole field joins the pending bits in one 64-bit accumulator,
    /// which
    /// hands them on four bytes at a time:
    /// one test a field,
    /// and a store of fixed
    /// size when it is time for one.
    // The four bytes are the low 32 bits of a shift.
    #[allow(clippy::cast_possible_truncation)]
    #[inline]
    pub fn write(
        &mut self,
        v: u32,
        n: u32,
    ) {
        debug_assert!(n <= 32, "write takes at most 32 bits");
        self.cur = (self.cur << n) | (u64::from(v) & ((1u64 << n) - 1));
        self.nbits += n;
        if self.nbits >= 32 {
            self.nbits -= 32;
            let full = (self.cur >> self.nbits) as u32;
            self.bytes.extend_from_slice(&full.to_be_bytes());
        }
    }

    /// Bits written so far.
    #[must_use]
    pub fn bit_len(&self) -> usize {
        return self.bytes.len() * 8 + self.nbits as usize;
    }

    /// Flush the pending bits,
    /// the last byte zero-padded,
    /// and return the buffer.
    #[must_use]
    // Each byte pushed is the low 8 bits of a shift.
    #[allow(clippy::cast_possible_truncation)]
    pub fn finish(mut self) -> Vec<u8> {
        while self.nbits >= 8 {
            self.nbits -= 8;
            self.bytes.push((self.cur >> self.nbits) as u8);
        }
        if self.nbits > 0 {
            self.bytes.push((self.cur << (8 - self.nbits)) as u8);
        }
        return self.bytes;
    }
}

#[cfg(test)]
mod peek_tests {
    use super::*;

    /// The bit-at-a-time `write`,
    /// kept as the oracle for the accumulator version:
    /// any sequence of fields of 0 to 32 bits must give the same bytes,
    /// the same
    /// bit length at every step,
    /// and the same final padding.
    #[test]
    fn write_matches_bit_loop() {
        fn write_bitwise(
            bytes: &mut Vec<u8>,
            cur: &mut u8,
            nbits: &mut u8,
            v: u32,
            n: u32,
        ) {
            for i in (0..n).rev() {
                *cur = (*cur << 1) | ((v >> i) & 1) as u8;
                *nbits += 1;
                if *nbits == 8 {
                    bytes.push(*cur);
                    *cur = 0;
                    *nbits = 0;
                }
            }
        }
        let mut st = 0xDEAD_BEEFu32;
        let mut rng = || {
            st = st.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            return st;
        };
        for _ in 0..200 {
            let mut w = BitWriter::new();
            let (mut bytes, mut cur, mut nbits) = (Vec::new(), 0u8, 0u8);
            for _ in 0..rng() % 300 {
                let n = rng() % 33;
                let v = rng(); // bits above `n` must be ignored
                w.write(v, n);
                write_bitwise(&mut bytes, &mut cur, &mut nbits, v, n);
                assert_eq!(w.bit_len(), bytes.len() * 8 + nbits as usize);
            }
            if nbits > 0 {
                bytes.push(cur << (8 - nbits));
            }
            assert_eq!(w.finish(), bytes);
        }
    }

    /// The original bit-at-a-time implementation,
    /// kept forever as the oracle the
    /// word-load `peek` is gated against (codec-optimize:
    /// the slow version stays
    /// in the tree as the correctness reference).
    fn peek_bitwise(
        data: &[u8],
        pos: usize,
        n: u32,
    ) -> u32 {
        let mut v = 0u32;
        for p in pos..pos + n as usize {
            let byte = data.get(p >> 3).copied().unwrap_or(0);
            let bit = (byte >> (7 - (p & 7))) & 1;
            v = (v << 1) | u32::from(bit);
        }
        return v;
    }

    /// Every bit offset x every width,
    /// including n=0,
    /// widths up to 32,
    /// and
    /// positions that run off the end of the buffer (where both must zero-fill).
    #[test]
    fn peek_matches_bitwise_reference() {
        let mut s = 0x2545_F491u32;
        let data: Vec<u8> = (0..64)
            .map(|_| {
                s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                return (s >> 24) as u8;
            })
            .collect();
        // Walk past the end so the zero-fill tail path is covered too.
        for pos in 0..(data.len() * 8 + 40) {
            for n in 0..=32u32 {
                let r = BitReader {
                    data: &data,
                    pos,
                };
                assert_eq!(
                    r.peek(n),
                    peek_bitwise(&data, pos, n),
                    "mismatch at pos={pos} n={n}"
                );
            }
        }
    }

    /// An empty buffer must not panic and must read as all-zero.
    #[test]
    fn peek_on_empty_buffer_is_zero() {
        let r = BitReader {
            data: &[],
            pos: 0,
        };
        for n in 0..=32u32 {
            assert_eq!(r.peek(n), 0);
        }
    }
}
