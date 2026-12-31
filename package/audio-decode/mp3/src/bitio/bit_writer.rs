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
