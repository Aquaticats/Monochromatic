/// Most-significant-bit-first reader.
/// Tracks a bit position so the Huffman and
/// scalefactor stages can be byte-misaligned freely.
pub struct BitReader<'a> {
    pub(super) data: &'a [u8],
    /// Absolute bit position from the start of `data`.
    pub(super) pos: usize,
}

/// What:
///     `first_eight_bytes` takes a borrowed slice of bytes and returns its first eight bytes
///     as a fixed array reference when eight are present.
///     `Option<&[u8; 8]>` is Rust's may-be-missing value,
///     with `None` for a slice shorter than eight bytes,
///     and its sibling `&[u8]` could hold any length but would not prove the load size to the compiler.
/// Why:
///     The fast path of `window` needs exactly eight bytes for one big-endian 64-bit load,
///     and naming this check lets the caller pass the function path instead of a closure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstEightBytes(bytes: Uint8Array): Uint8Array | undefined {
///   return bytes.length >= 8 ? bytes.subarray(0, 8) : undefined;
/// }
/// ```
#[inline]
fn first_eight_bytes(bytes: &[u8]) -> Option<&[u8; 8]> {
    return bytes.first_chunk();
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
        let word = if let Some(w) = self.data.get(at..).and_then(first_eight_bytes) {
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
