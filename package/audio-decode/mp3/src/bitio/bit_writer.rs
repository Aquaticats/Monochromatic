//! What:
//!     A test-only writer that builds an MP3 main-data bitstream one field at a time,
//!     most-significant-bit first.
//!     It keeps pending bits in a 64-bit accumulator and flushes them to a growing byte buffer.
//! Why:
//!     The decoder tests build small side-information and scalefactor bitstreams so they can
//!     test parsing and Huffman decoding against known bytes.
//!     The crate ships only the frame decoder,
//!     so the writer builds only under `#[cfg(test)]` and is absent from release binaries.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class BitWriter {
//!   private bytes: number[] = [];
//!   private nbits = 0;
//!   private cur = 0n;
//!   write(v: number, n: number): void { /* append n bits */ }
//!   bitLen(): number { return this.bytes.length * 8 + this.nbits; }
//!   finish(): Uint8Array { /* flush and return */ }
//! }
//! ```

/// What:
///     `pub struct BitWriter` is the test-only MSB-first writer.
///     `bytes: Vec<u8>` is an owned,
///     growable buffer of output bytes (its siblings `&[u8]` borrows a length of bytes and
///     `[u8; N]` has a fixed size;
///     a growable owned buffer is needed because tests append
///     fields until done).
///     `nbits: u32` counts the pending bits in `cur` (always fewer than 32 after each write);
///     its siblings `u8` would not hold a 32-bit count check and `usize` would need casts when
///     shifted.
///     `cur: u64` is the 64-bit accumulator holding pending bits in its low end;
///     its sibling `u32` would be too narrow because one write can add 32 bits to up to 31
///     pending bits before the flush,
///     and `u128` is wider than the four-byte flush needs.
///     `#[cfg(test)]` compiles the type only for tests;
///     `#[derive(Default)]` gives the empty writer (`Vec::new`,
///     zero count,
///     zero accumulator).
/// Why:
///     Tests need to write arbitrary bit fields and compare the decoder's reading against the
///     exact bytes,
///     while a shipped decoder never encodes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class BitWriter {
///   private bytes: number[] = [];
///   private nbits = 0;
///   private cur = 0n;
/// }
/// ```
#[cfg(test)]
#[derive(Default)]
pub struct BitWriter {
    /// What:
    ///     `bytes: Vec<u8>` is the owned output byte buffer.
    ///     Its siblings are the borrowed `&[u8]` and fixed `[u8; N]`;
    ///     `Vec` grows as fields are written and owns its bytes when returned.
    /// Why:
    ///     The writer returns the finished buffer to the test that built a bitstream.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bytes: number[]
    /// ```
    bytes: Vec<u8>,
    /// What:
    ///     `nbits: u32` is the number of pending bits in the low end of `cur`,
    ///     fewer than 32 between writes.
    ///     `u32` matches the width parameter `n` and allows one subtraction by 32;
    ///     its siblings `u8` could hold the count but would need widening for arithmetic and
    ///     `usize` would be wider than the 32-bit threshold.
    /// Why:
    ///     The writer knows how many bits are waiting so it can decide when four full bytes are ready.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nbits: number
    /// ```
    nbits: u32,
    /// What:
    ///     `cur: u64` is the accumulated pending bits in its low end.
    ///     `u64` holds up to 63 pending bits (31 old plus 32 new) before the flush;
    ///     its sibling `u32` would lose the upper bits and `u128` would be wider than needed.
    /// Why:
    ///     One accumulator lets `write` join a whole field with one shift and OR,
    ///     then flush four bytes at a time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cur: bigint
    /// ```
    cur: u64,
}

/// What:
///     `impl BitWriter` is the inherent implementation block that adds the constructor,
///     append and finish methods to the test-only writer;
///     `#[cfg(test)]` keeps it out of non-test builds too.
/// Why:
///     All methods operate on the same accumulator and buffer fields,
///     and no trait is involved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on the BitWriter class (tests only)
/// ```
#[cfg(test)]
impl BitWriter {
    /// What:
    ///     `new()` returns an empty writer with no reserved capacity.
    ///     `Self` is `BitWriter`;
    ///     `#[must_use]` warns when a newly built writer is dropped unused.
    /// Why:
    ///     Tests that write an unknown number of fields start from the default empty state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(): BitWriter { return new BitWriter(); }
    /// ```
    #[must_use]
    pub fn new() -> Self {
        // What:
        //     `return Self::default();` calls the derived default constructor,
        //     which builds an empty `Vec` (no allocation yet),
        //     zero pending bits and zero accumulator.
        // Why:
        //     The derived default is the exact empty state, so `new` reuses it instead of repeating
        //     the field values.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new BitWriter();
        // ```
        return Self::default();
    }

    /// What:
    ///     `with_capacity(bytes: usize)` builds an empty writer whose byte buffer reserves space
    ///     for `bytes` output bytes in advance.
    ///     `bytes: usize` is the reserve count (its siblings `u32` and `u64` would need casts at
    ///     `Vec::with_capacity`,
    ///     which takes `usize`).
    ///     `#[must_use]` warns when the prepared writer is dropped unused.
    /// Why:
    ///     Writing byte by byte into an unreserved `Vec` reallocates about ten times per frame;
    ///     every caller knows its output size from the frame header,
    ///     so reserving once removes that reallocation traffic.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static withCapacity(bytes: number): BitWriter {
    ///   const w = new BitWriter();
    ///   w.bytes = new Array(bytes); // conceptually preallocated
    ///   return w;
    /// }
    /// ```
    #[must_use]
    pub fn with_capacity(bytes: usize) -> Self {
        // What:
        //     `return Self { bytes: Vec::with_capacity(bytes), nbits: 0, cur: 0 };` builds the
        //     writer with one allocated byte buffer that has room for `bytes` entries and no
        //     pending bits.
        //     `Vec::with_capacity` is the sibling of `Vec::new`: it allocates once up front
        //     instead of starting empty and growing.
        //     `Self` means `BitWriter`, and `return` hands the value out.
        // Why:
        //     Reserving the expected output size avoids the reallocation and copy traffic that
        //     a growing buffer would spend inside `Vec`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { bytes: preallocated(bytes), nbits: 0, cur: 0n };
        // ```
        return Self {
            bytes: Vec::with_capacity(bytes),
            nbits: 0,
            cur: 0,
        };
    }

    /// What:
    ///     `write(&mut self, v: u32, n: u32)` appends the low `n` bits of `v` (with `n <= 32`)
    ///     most-significant-bit first.
    ///     `&mut self` is the mutable writer borrow;
    ///     `v: u32` holds the field bits and `n: u32` their width.
    ///     `#[inline]` copies the short body into callers writing bitstreams.
    ///     `#[allow(clippy::cast_possible_truncation)]` documents that the flush cast keeps the
    ///     low 32 bits of a shift on purpose;
    ///     `debug_assert!(n <= 32, ...)` checks the width contract in debug builds.
    /// Why:
    ///     Bitstreams are a sequence of fixed-width fields,
    ///     and this one method appends any field while keeping the pending bits aligned.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// write(v: number, n: number): void {
    ///   console.assert(n <= 32);
    ///   this.cur = (this.cur << BigInt(n)) | (BigInt(v) & ((1n << BigInt(n)) - 1n));
    ///   this.nbits += n;
    ///   if (this.nbits >= 32) {
    ///     this.nbits -= 32;
    ///     const full = Number(this.cur >> BigInt(this.nbits)) >>> 0;
    ///     this.bytes.push(...toBigEndianBytes(full));
    ///   }
    /// }
    /// ```
    // The four bytes are the low 32 bits of a shift.
    #[allow(clippy::cast_possible_truncation)]
    #[inline]
    pub fn write(
        &mut self,
        v: u32,
        n: u32,
    ) {
        // What:
        //     `debug_assert!(n <= 32, "write takes at most 32 bits");` checks the width contract
        //     in debug builds; the sibling `assert!` would also check it in release builds.
        // Why:
        //     The shift and mask below assume a width of zero through 32,
        //     and a debug check catches a caller mistake during tests without costing release speed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.assert(n <= 32, "write takes at most 32 bits");
        // ```
        debug_assert!(n <= 32, "write takes at most 32 bits");
        // What:
        //     `self.cur = (self.cur << n) | (u64::from(v) & ((1u64 << n) - 1));` shifts the old
        //     pending bits up by `n`, widens `v` to `u64` with `u64::from`,
        //     masks `v` to its low `n` bits with `& ((1u64 << n) - 1)`,
        //     and joins the two with bitwise OR `|`.
        //     `1u64` is a `u64` literal one; `<<` and `-` build a mask of `n` one-bits.
        // Why:
        //     Bits above `n` in `v` are ignored by the contract,
        //     and shifting old pending bits up leaves room for the new field in the low bits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.cur = (this.cur << BigInt(n)) | (BigInt(v) & ((1n << BigInt(n)) - 1n));
        // ```
        self.cur = (self.cur << n) | (u64::from(v) & ((1u64 << n) - 1));
        // What:
        //     `self.nbits += n;` adds the new field's width to the pending count.
        // Why:
        //     The flush check below needs the total pending width.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.nbits += n;
        // ```
        self.nbits += n;
        // What:
        //     `if self.nbits >= 32 { ... }` checks whether a full four-byte group is ready.
        //     `self.nbits -= 32;` leaves the count of bits that remain pending;
        //     `let full = (self.cur >> self.nbits) as u32;` shifts off the remaining low bits and
        //     narrows the top 32 bits to `u32`;
        //     `self.bytes.extend_from_slice(&full.to_be_bytes());` converts `full` to a four-byte
        //     big-endian array with `to_be_bytes`,
        //     borrows it with `&`,
        //     and appends all four bytes to the buffer with `extend_from_slice`.
        // Why:
        //     Flushing every 32 pending bits keeps the accumulator below 64 bits,
        //     and emitting four bytes at a time is one fixed-size store instead of four pushes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.nbits >= 32) {
        //   this.nbits -= 32;
        //   const full = Number(this.cur >> BigInt(this.nbits)) >>> 0;
        //   this.bytes.push(...toBigEndianBytes(full));
        // }
        // ```
        if self.nbits >= 32 {
            self.nbits -= 32;
            let full = (self.cur >> self.nbits) as u32;
            self.bytes.extend_from_slice(&full.to_be_bytes());
        }
    }

    /// What:
    ///     `bit_len(&self)` returns the number of bits written so far,
    ///     counting full bytes in the buffer plus pending bits in `cur`.
    ///     `&self` borrows read-only;
    ///     `usize` is the length type returned by `Vec::len` and used for bit offsets;
    ///     `#[must_use]` warns when the count is discarded.
    /// Why:
    ///     Tests check that `bit_len` stays exact after every field while comparing the writer
    ///     against the bit-at-a-time reference.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bitLen(): number { return this.bytes.length * 8 + this.nbits; }
    /// ```
    #[must_use]
    pub fn bit_len(&self) -> usize {
        // What:
        //     `self.bytes.len() * 8 + self.nbits as usize` counts eight bits per full byte,
        //     widens the pending count from `u32` to `usize` with `as`,
        //     and returns the sum through the implicit tail expression.
        // Why:
        //     The writer always flushes complete bytes,
        //     so only the pending count needs adding to the byte length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.bytes.length * 8 + this.nbits;
        // ```
        return self.bytes.len() * 8 + self.nbits as usize;
    }

    /// What:
    ///     `finish(mut self)` flushes the remaining pending bits,
    ///     zero-pads the last byte if needed,
    ///     and returns the owned byte buffer.
    ///     `mut self` takes ownership of the writer and makes it mutable for the flush,
    ///     so callers cannot write more bits after finishing;
    ///     the returned `Vec<u8>` is the owned buffer.
    ///     `#[must_use]` warns when the finished buffer is discarded.
    ///     `#[allow(clippy::cast_possible_truncation)]` records that each pushed byte is the low
    ///     eight bits of a shift.
    /// Why:
    ///     A test takes the finished bytes and lets the decoder read them,
    ///     or compares them with bytes it has written down,
    ///     and consuming the writer prevents accidental writes after the final padding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// finish(): Uint8Array {
    ///   while (this.nbits >= 8) {
    ///     this.nbits -= 8;
    ///     this.bytes.push(Number(this.cur >> BigInt(this.nbits)) & 0xff);
    ///   }
    ///   if (this.nbits > 0) this.bytes.push(Number(this.cur << BigInt(8 - this.nbits)) & 0xff);
    ///   return this.bytes;
    /// }
    /// ```
    #[must_use]
    // Each byte pushed is the low 8 bits of a shift.
    #[allow(clippy::cast_possible_truncation)]
    pub fn finish(mut self) -> Vec<u8> {
        // What:
        //     `while self.nbits >= 8 { self.nbits -= 8; self.bytes.push((self.cur >> self.nbits) as u8); }`
        //     keeps emitting complete bytes from the top of the pending bits.
        //     `while` repeats until fewer than eight bits remain;
        //     `.push` appends one byte to the owned buffer,
        //     and `as u8` narrows the shifted value to its low eight bits.
        // Why:
        //     A field can leave up to seven bits pending,
        //     so any complete bytes still in the accumulator are emitted before the final partial byte.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (this.nbits >= 8) {
        //   this.nbits -= 8;
        //   this.bytes.push(Number(this.cur >> BigInt(this.nbits)) & 0xff);
        // }
        // ```
        while self.nbits >= 8 {
            self.nbits -= 8;
            self.bytes.push((self.cur >> self.nbits) as u8);
        }
        // What:
        //     `if self.nbits > 0 { self.bytes.push((self.cur << (8 - self.nbits)) as u8); }`
        //     handles a final partial byte by shifting its pending bits to the top of the byte,
        //     zero-padding the low bits,
        //     and pushing it.
        // Why:
        //     The bitstream must end on a byte boundary,
        //     and the decoder reads zero-filled padding after the last field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.nbits > 0) this.bytes.push(Number(this.cur << BigInt(8 - this.nbits)) & 0xff);
        // ```
        if self.nbits > 0 {
            self.bytes.push((self.cur << (8 - self.nbits)) as u8);
        }
        // What:
        //     `return self.bytes;` moves the owned buffer out of the consumed writer.
        // Why:
        //     The caller owns the finished bytes and the writer is gone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.bytes;
        // ```
        return self.bytes;
    }
}
