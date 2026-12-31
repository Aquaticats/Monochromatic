/// A 64-bit MSB-first bit cache over `data`:
/// `cache` holds the next `avail`
/// bits left-aligned (the bits below them are zero).
/// Bits past the end of
/// `data` read as zero,
/// exactly as [`BitReader::peek`] does.
pub(super) struct BitCache<'a> {
    pub(super) data: &'a [u8],
    /// Absolute bit position of the next unread bit.
    pub(super) pos: usize,
    pub(super) cache: u64,
    pub(super) avail: u32,
}

impl<'a> BitCache<'a> {
    pub(super) fn new(
        data: &'a [u8],
        pos: usize,
    ) -> Self {
        let mut c = Self {
            data,
            pos,
            cache: 0,
            avail: 0,
        };
        c.refill();
        return c;
    }

    /// Reload the cache from `pos`;
    /// at least 57 bits are available afterwards.
    #[inline]
    pub(super) fn refill(&mut self) {
        let b = self.pos >> 3;
        let word = if let Some(w) = self.data.get(b..b + 8) {
            u64::from_be_bytes(w.try_into().unwrap_or([0; 8]))
        } else {
            let start = b.min(self.data.len());
            let take = (self.data.len() - start).min(8);
            let mut buf = [0u8; 8];
            buf[..take].copy_from_slice(&self.data[start..start + take]);
            u64::from_be_bytes(buf)
        };
        #[allow(clippy::cast_possible_truncation)] // `pos & 7` is 0..=7
        let off = (self.pos & 7) as u32;
        self.cache = word << off;
        self.avail = 64 - off;
    }

    pub(super) fn seek(
        &mut self,
        pos: usize,
    ) {
        self.pos = pos;
        self.refill();
    }

    /// The next `n` bits,
    /// for `1 <= n <= 32` and `n <= avail`.
    #[inline]
    pub(super) fn peek(
        &self,
        n: u32,
    ) -> u32 {
        #[allow(clippy::cast_possible_truncation)] // shifted down to <= 32 bits
        let v = (self.cache >> (64 - n)) as u32;
        return v;
    }

    #[inline]
    pub(super) fn consume(
        &mut self,
        n: u32,
    ) {
        self.cache <<= n;
        self.avail -= n;
        self.pos += n as usize;
    }

    #[inline]
    pub(super) fn take(
        &mut self,
        n: u32,
    ) -> u32 {
        let v = self.peek(n);
        self.consume(n);
        return v;
    }
}
