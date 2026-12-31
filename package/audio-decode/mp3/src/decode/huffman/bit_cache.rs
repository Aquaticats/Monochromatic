//! What:
//!     A 64-bit most-significant-first bit window over the frame's main-data bytes.
//!     `cache` holds the next `avail` unread bits left-aligned at the top of a `u64`;
//!     the bits below them are zero.
//!     `pos` is the absolute bit position of the next unread bit in `data`.
//!     Peeking shifts the cache right to read up to 32 top bits without moving the cursor;
//!     consuming shifts the cache left and advances `pos`.
//!     Bits past the end of `data` read as zero exactly as `BitReader::peek` reads them.
//!     For example with bytes `10 11` the cache starts `00010001 00010001...` and peeking 4 bits returns `0001`.
//! Why:
//!     The Huffman decode reads a codebook lookups then signs and linbits;
//!     a single loaded word with cheap shifts avoids a bounds-checked slice read for each field.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class BitCache {
//!   constructor(data: Uint8Array, pos: number);
//!   refill(): void;
//!   seek(pos: number): void;
//!   peek(n: number): number;
//!   consume(n: number): void;
//!   take(n: number): number;
//! }
//! ```

/// What:
///     `BitCache<'a>` borrows the main-data bytes for its lifetime `'a`.
///     `'a` is a lifetime label that says the borrowed slice must outlive this cache.
///     `data: &'a [u8]` borrows bytes read-only;
///     its sibling `Vec<u8>` would own and copy the frame data.
///     `pos: usize` is an absolute bit index into `data`;
///     its siblings `u32` and `u64` would also hold a bit position but slice indexing and arithmetic use pointer-sized numbers.
///     `cache: u64` holds 64 bits because one big-endian word is read at once;
///     its sibling `u32` would hold only half a word and need more reloads.
///     `avail: u32` counts how many top bits are valid;
///     its sibling `u8` would fit 64 but need widening for shifts.
/// Why:
///     One cache object threads through the pair and quad loops and carries the bit cursor between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type BitCache = { data: Uint8Array; pos: number; cache: bigint; avail: number };
/// ```
pub(super) struct BitCache<'a> {
    /// What:
    ///     `data` borrows the whole granule's main-data byte slice.
    /// Why:
    ///     The long-code fallback and refill read from the same bytes without copying them.
    pub(super) data: &'a [u8],
    /// What:
    ///     `pos` is the absolute bit position of the next unread bit.
    /// Why:
    ///     Refills compute their byte offset from it and the decoder compares it with the granule bit budget.
    pub(super) pos: usize,
    /// What:
    ///     `cache` holds the next bits left-aligned at the top of the word.
    /// Why:
    ///     A right shift by `64 - n` returns the next `n` bits as an integer.
    pub(super) cache: u64,
    /// What:
    ///     `avail` is how many top bits of `cache` are valid.
    /// Why:
    ///     The decoder refills before taking more bits than remain valid.
    pub(super) avail: u32,
}

/// What:
///     The `impl BitCache` block holds construction and refill and seek and the peek and consume and take operations.
/// Why:
///     All methods move or read the same 64-bit window and cursor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class BitCache {
///   constructor(data: Uint8Array, pos: number);
///   refill(): void;
///   seek(pos: number): void;
///   peek(n: number): number;
///   consume(n: number): void;
///   take(n: number): number;
/// }
/// ```
impl<'a> BitCache<'a> {
    /// What:
    ///     `BitCache::new(data, pos)` creates an empty cache at bit position `pos` and fills it once.
    ///     `data` is borrowed for lifetime `'a` and `pos` is widened to `usize`.
    /// Why:
    ///     Construction must leave the cache ready for a peek;
    ///     calling `c.refill()` after zeroing the fields does that in one place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newBitCache(data: Uint8Array, pos: number): BitCache {
    ///   const c = { data, pos, cache: 0n, avail: 0 };
    ///   refill(c);
    ///   return c;
    /// }
    /// ```
    pub(super) fn new(
        data: &'a [u8],
        pos: usize,
    ) -> Self {
        // What:
        //     `Self { data, pos, cache: 0, avail: 0 }` constructs a cache with an empty window;
        //     `let mut c` makes it mutable for the refill call below.
        // Why:
        //     The fields start empty because refill computes them from `pos`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let c = { data, pos, cache: 0n, avail: 0 };
        // ```
        let mut c = Self {
            data,
            pos,
            cache: 0,
            avail: 0,
        };
        // What:
        //     `c.refill();` loads the first window;
        //     `return c;` hands the ready cache to the caller.
        // Why:
        //     Every caller peeks first and expects at least 57 valid bits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // refill(c);
        // return c;
        // ```
        c.refill();
        return c;
    }

    /// What:
    ///     `refill(&mut self)` reloads the 64-bit window starting at `pos`.
    ///     It reads up to eight bytes at `pos / 8` in big-endian order,
    ///     pads missing tail bytes with zeros,
    ///     shifts out the bits before `pos` and sets `avail = 64 - (pos & 7)`.
    /// Why:
    ///     At least 57 bits are available afterwards;
    ///     one reload supports several lookups and field reads without touching the byte slice again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function refill(c: BitCache): void {
    ///   const b = Math.floor(c.pos / 8);
    ///   let word = 0n;
    ///   for (let k = 0; k < 8; k++) word = (word << 8n) | BigInt(c.data[b + k] ?? 0);
    ///   const off = c.pos & 7;
    ///   c.cache = (word << BigInt(off)) & ((1n << 64n) - 1n);
    ///   c.avail = 64 - off;
    /// }
    /// ```
    #[inline]
    pub(super) fn refill(&mut self) {
        // What:
        //     `b` is the byte index holding bit `pos`.
        //     `let word = if let Some(w) = self.data.get(b..b + 8) { ... } else { ... };`
        //     uses `if let` to test whether eight bytes remain;
        //     `get` returns an `Option<&[u8]>`.
        //     On a full slice `u64::from_be_bytes(w.try_into().unwrap_or([0; 8]))` turns eight big-endian bytes into a `u64`.
        //     On a short tail the `else` branch copies the remaining bytes into a zeroed buffer and converts that.
        // Why:
        //     The window must be left-aligned for top-bit peeks;
        //     big-endian byte order puts the first stream byte in the top eight bits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const b = c.pos >> 3;
        // const w = c.data.slice(b, b + 8);
        // let word = 0n;
        // for (const byte of w) word = (word << 8n) | BigInt(byte);
        // for (let k = w.length; k < 8; k++) word <<= 8n;
        // ```
        let b = self.pos >> 3;
        let word = if let Some(w) = self.data.get(b..b + 8) {
            u64::from_be_bytes(w.try_into().unwrap_or([0; 8]))
        } else {
            // What:
            //     `start` clamps the byte index to the slice length;
            //     `take` is how many tail bytes exist up to eight;
            //     `buf` is an eight-byte zeroed array whose first `take` bytes are copied from `data`;
            //     `u64::from_be_bytes(buf)` turns the padded buffer into the window word.
            // Why:
            //     Bits past the end of the frame read as zero rather than failing;
            //     the same rule lets the last codeword decode against padding.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const start = Math.min(b, c.data.length);
            // const take = Math.min(c.data.length - start, 8);
            // let word = 0n;
            // for (let k = 0; k < 8; k++) word = (word << 8n) | BigInt(k < take ? c.data[start + k] : 0);
            // ```
            let start = b.min(self.data.len());
            let take = (self.data.len() - start).min(8);
            let mut buf = [0u8; 8];
            buf[..take].copy_from_slice(&self.data[start..start + take]);
            u64::from_be_bytes(buf)
        };
        // What:
        //     `off = (self.pos & 7) as u32` is how many bits of the first byte were already consumed;
        //     `self.cache = word << off` shifts the first unread bit to the top;
        //     `self.avail = 64 - off` counts the remaining valid bits.
        //     The cast is exact because `pos & 7` is 0 through 7.
        // Why:
        //     Peeking from the top of the word then returns the next stream bits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const off = c.pos & 7;
        // c.cache = word << BigInt(off);
        // c.avail = 64 - off;
        // ```
        #[allow(clippy::cast_possible_truncation)]
        let off = (self.pos & 7) as u32;
        self.cache = word << off;
        self.avail = 64 - off;
    }

    /// What:
    ///     `seek(&mut self, pos)` moves the cursor to absolute bit `pos` and refills the window there.
    /// Why:
    ///     The long-codeword fallback decodes with a slow reader and then asks this cache to resume at its new bit position.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function seek(c: BitCache, pos: number): void { c.pos = pos; refill(c); }
    /// ```
    pub(super) fn seek(
        &mut self,
        pos: usize,
    ) {
        // What:
        //     `self.pos = pos;` stores the new absolute bit position and `self.refill();` loads the window from it.
        // Why:
        //     After a seek every peek must see the new bits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // c.pos = pos; refill(c);
        // ```
        self.pos = pos;
        self.refill();
    }

    /// What:
    ///     `peek(&self, n)` returns the next `n` bits as a right-aligned `u32` without consuming them.
    ///     It requires `1 <= n <= 32` and `n <= avail`.
    /// Why:
    ///     Table lookups inspect the upcoming bits before deciding how many to skip.
    ///     For example with top bits `1101` a `peek(4)` returns `13`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function peek(c: BitCache, n: number): number {
    ///   return Number(c.cache >> (64n - BigInt(n)));
    /// }
    /// ```
    #[inline]
    pub(super) fn peek(
        &self,
        n: u32,
    ) -> u32 {
        // What:
        //     `self.cache >> (64 - n)` shifts the top `n` bits to the bottom of the 64-bit word;
        //     `as u32` narrows to a 32-bit result and the `v` variable holds it before return.
        //     The cast cannot lose a bit because `n <= 32`.
        // Why:
        //     Shifting once turns the left-aligned window into the integer the table index expects.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const v = Number(c.cache >> (64n - BigInt(n)));
        // return v;
        // ```
        #[allow(clippy::cast_possible_truncation)]
        let v = (self.cache >> (64 - n)) as u32;
        return v;
    }

    /// What:
    ///     `consume(&mut self, n)` advances past `n` already-peeked bits.
    ///     It shifts the cache left to drop those bits,
    ///     subtracts `n` from `avail`,
    ///     and adds `n` to `pos`.
    /// Why:
    ///     The decoder peeks a table index then consumes only the codeword's length.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function consume(c: BitCache, n: number): void {
    ///   c.cache = (c.cache << BigInt(n)) & ((1n << 64n) - 1n);
    ///   c.avail -= n;
    ///   c.pos += n;
    /// }
    /// ```
    #[inline]
    pub(super) fn consume(
        &mut self,
        n: u32,
    ) {
        // What:
        //     `self.cache <<= n` drops the top `n` bits and shifts the lower valid bits up;
        //     `self.avail -= n` records fewer valid bits;
        //     `self.pos += n as usize` widens the count for the absolute position.
        // Why:
        //     The next peek must start at the first unconsumed bit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // c.cache = (c.cache << BigInt(n)) & ((1n << 64n) - 1n);
        // c.avail -= n;
        // c.pos += n;
        // ```
        self.cache <<= n;
        self.avail -= n;
        self.pos += n as usize;
    }

    /// What:
    ///     `take(&mut self, n)` peeks `n` bits and consumes them in one call.
    /// Why:
    ///     Linbits and sign fields are read once with no need to inspect them before consuming.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function take(c: BitCache, n: number): number {
    ///   const v = peek(c, n);
    ///   consume(c, n);
    ///   return v;
    /// }
    /// ```
    #[inline]
    pub(super) fn take(
        &mut self,
        n: u32,
    ) -> u32 {
        // What:
        //     `v` stores the peeked bits;
        //     `self.consume(n)` advances the cursor;
        //     `return v;` hands the bits back.
        // Why:
        //     Most small fields are read exactly once in order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const v = peek(c, n);
        // consume(c, n);
        // return v;
        // ```
        let v = self.peek(n);
        self.consume(n);
        return v;
    }
}
