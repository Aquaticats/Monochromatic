//! What:
//!     A cursor that hands out bits from an MP3 main-data buffer one field at a time,
//!     most-significant-bit first.
//!     It keeps an absolute bit position so a caller can read fields across byte boundaries,
//!     remember a position,
//!     and resume there for the next granule.
//! Why:
//!     Layer III packs scalefactors and Huffman code words into one tight bitstream that is
//!     shared across frames through the bit reservoir,
//!     so the decoder assembles the bytes first and then reads them by bit position.
//!     Reading from one reassembled buffer keeps frame boundaries out of the bit reader's job.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class BitReader {
//!   constructor(private data: Uint8Array, private pos = 0) {}
//!   bitPos(): number { return this.pos; }
//!   seekBits(bit: number): void { this.pos = bit; }
//!   read(n: number): number { /* read n bits MSB first */ }
//!   peek(n: number): number { /* look without consuming, zero past end */ }
//!   skip(n: number): void { this.pos += n; }
//! }
//! ```

/// What:
///     `first_eight_bytes` takes a borrowed slice of bytes and returns its first eight bytes
///     as a fixed array reference when eight are present.
///     `&[u8]` is a borrowed view of bytes with a length (its sibling `Vec<u8>` owns a growable
///     buffer);
///     the returned `Option<&[u8; 8]>` is Rust's may-be-missing value,
///     with `None` for a slice shorter than eight bytes,
///     and the fixed `[u8; 8]` array proves the load size to the compiler.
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
    // What: `bytes.first_chunk()` asks the slice for its first fixed-size array of eight
    // bytes, returning `Some(array)` when eight exist and `None` when fewer do.
    // `return` hands that option out as this helper's result.
    // Why: The caller's fast path needs the fixed size that `first_chunk` returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return bytes.length >= 8 ? bytes.subarray(0, 8) : undefined;
    // ```
    return bytes.first_chunk();
}

/// What:
///     `pub struct BitReader<'a>` is a borrowing cursor over a byte slice:
///     `data` is the borrowed `[u8]` (sibling of owned `Vec<u8>`;
///     borrowed because the caller's
///     reassembled main-data buffer outlives the reader and no copy is wanted),
///     and `pos` is the current absolute bit position from the start of `data`.
///     `<'a>` is a lifetime parameter,
///     the compiler's proof that the borrowed slice lives at least
///     as long as this reader;
///     `pub(super)` makes the two fields visible to the parent `bitio` module and its test sidecar,
///     while callers outside still use the methods.
/// Why:
///     Huffman and scalefactor parsing jump around a granule's bit budget,
///     and one cursor keeps the position in one place without copying the buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class BitReader {
///   constructor(public data: Uint8Array, public pos: number) {}
/// }
/// ```
pub struct BitReader<'a> {
    /// What:
    ///     `data: &'a [u8]` is the borrowed byte slice the reader walks.
    ///     Its siblings are an owned `Vec<u8>` and a fixed `[u8; N]`;
    ///     a slice borrows any length without copying or owning the bytes.
    /// Why:
    ///     The main-data buffer belongs to the reservoir stage and must not be duplicated for
    ///     every granule's reader.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// data: Uint8Array
    /// ```
    pub(super) data: &'a [u8],
    /// What:
    ///     `pos: usize` is the absolute bit position from the start of `data`.
    ///     `usize` is the platform's array-index integer (its siblings `u32` and `u64` would need
    ///     casts before indexing byte offsets,
    ///     and `isize` is signed).
    /// Why:
    ///     Every read converts this bit index to a byte index and bit offset,
    ///     so it uses the same unsigned integer type as slice indexing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pos: number
    /// ```
    pub(super) pos: usize,
}

/// What:
///     `impl<'a> BitReader<'a>` is the inherent implementation block for the borrowing reader;
///     the lifetime `'a` is repeated so methods can return references tied to the same buffer.
/// Why:
///     All bit operations operate on one cursor and share its position field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on the BitReader class
/// ```
impl<'a> BitReader<'a> {
    /// What:
    ///     `new(data: &'a [u8])` creates a reader over `data` starting at bit position zero.
    ///     `&'a [u8]` borrows the caller's bytes for lifetime `'a`;
    ///     `Self` is the return type `BitReader<'a>` (inferred from the argument lifetime).
    ///     `#[must_use]` warns if a caller drops the new reader without reading it.
    /// Why:
    ///     Every granule starts at the beginning of its own slice or at a known bit offset,
    ///     and a zeroed cursor is the common starting point.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constructor(data: Uint8Array) {
    ///   this.data = data;
    ///   this.pos = 0;
    /// }
    /// ```
    #[must_use]
    pub fn new(data: &'a [u8]) -> Self {
        // What:
        //     `return BitReader { data, pos: 0 }` constructs the struct value and returns it.
        //     The shorthand `data` copies the borrowed slice handle (not the bytes);
        //     `pos: 0` sets the bit cursor to zero.
        // Why:
        //     The reader starts before the first bit of the supplied buffer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new BitReader(data, 0);
        // ```
        return BitReader {
            data,
            pos: 0,
        };
    }

    /// What:
    ///     `bit_pos(&self)` returns the current absolute bit position.
    ///     `&self` borrows the reader read-only so the cursor is not changed;
    ///     `#[must_use]` warns when the position is discarded.
    /// Why:
    ///     The Huffman decoder stops at the granule's `part2_3_length` budget and needs to compare
    ///     the current cursor against it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bitPos(): number { return this.pos; }
    /// ```
    #[must_use]
    pub fn bit_pos(&self) -> usize {
        // What: `return self.pos;` reads the field through the immutable borrow and returns it.
        // Why: Callers use the position to enforce the per-granule bit budget.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.pos;
        // ```
        return self.pos;
    }

    /// What:
    ///     `seek_bits(&mut self, bit: usize)` moves the cursor to the absolute bit position `bit`.
    ///     `&mut self` is a mutable borrow,
    ///     proving this call owns changes to the cursor;
    ///     `bit: usize` is the target position in bits.
    /// Why:
    ///     Huffman decoding stops at the granule's `part2_3_length`,
    ///     and the next granule or channel resumes from that exact position.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seekBits(bit: number): void { this.pos = bit; }
    /// ```
    pub fn seek_bits(
        &mut self,
        bit: usize,
    ) {
        // What: `self.pos = bit;` assigns the new position through the mutable borrow.
        // Why: It lets the caller resume at a recorded granule boundary.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pos = bit;
        // ```
        self.pos = bit;
    }

    /// What:
    ///     `read(&mut self, n: u32)` reads the next `n` bits (0 through 32) most-significant-bit
    ///     first and returns them in the low bits of a `u32`.
    ///     `n: u32` is the width (its siblings `usize` and `u8` would need casts from field tables);
    ///     the returned `u32` holds up to 32 bits,
    ///     so its siblings `u16` and `u8` would not fit the
    ///     widest read and `u64` would be wider than needed.
    /// Why:
    ///     The bitstream fields have fixed widths from 1 to 24 bits,
    ///     and one read method consumes them without per-field loops.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// read(n: number): number {
    ///   const v = this.peek(n);
    ///   this.pos += n;
    ///   return v;
    /// }
    /// ```
    pub fn read(
        &mut self,
        n: u32,
    ) -> u32 {
        // What:
        //     `let v = self.peek(n);` looks at the next `n` bits without moving the cursor,
        //     and stores them in `v`.
        // Why:
        //     The value and the cursor movement are separate steps,
        //     so `peek` can also be used alone for Huffman lookup tables.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const v = this.peek(n);
        // ```
        let v = self.peek(n);
        // What:
        //     `self.pos += n as usize;` advances the bit cursor by `n`,
        //     converting `n` from `u32` to `usize` with an `as` cast.
        // Why:
        //     Consuming the field means the next read starts after these `n` bits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pos += n;
        // ```
        self.pos += n as usize;
        // What: `return v;` hands the peeked bits back as the read value.
        // Why: The caller needs the bits that were just consumed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return v;
        // ```
        return v;
    }

    /// What:
    ///     `read_u8(&mut self, n: u32)` reads a field of at most 8 bits and returns it as a `u8`.
    ///     `u8` is an 8-bit unsigned integer (its siblings `u16` and `u32` hold wider fields,
    ///     and `i8` is signed);
    ///     `debug_assert!(n <= 8, ...)` is a check compiled into debug builds only,
    ///     and the mask `& 0xFF` guarantees the narrowing cast `as u8` is lossless.
    /// Why:
    ///     The bitstream's small fields are stored in `u8`-sized struct fields,
    ///     and centralizing the mask and cast keeps parsers free of bare narrowing casts on
    ///     untrusted read values.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readU8(n: number): number {
    ///   console.assert(n <= 8);
    ///   return this.read(n) & 0xff;
    /// }
    /// ```
    pub fn read_u8(
        &mut self,
        n: u32,
    ) -> u8 {
        // What:
        //     `debug_assert!(n <= 8, "read_u8 of a {n}-bit field");` checks the caller's width
        //     contract in debug builds;
        //     the message uses `{n}` inline formatting.
        // Why:
        //     A width above eight would be a programmer error and the mask would hide it,
        //     so debug builds report the exact width while release builds skip the check.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.assert(n <= 8, `read_u8 of a ${n}-bit field`);
        // ```
        debug_assert!(n <= 8, "read_u8 of a {n}-bit field");
        // What:
        //     `return (self.read(n) & 0xFF) as u8;` reads `n` bits,
        //     masks to the low eight with `& 0xFF`,
        //     and narrows to `u8` with `as u8`.
        // Why:
        //     The mask proves the value fits before the narrowing cast reaches the struct field.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.read(n) & 0xff;
        // ```
        return (self.read(n) & 0xFF) as u8;
    }

    /// What:
    ///     `read_u16(&mut self, n: u32)` reads a field of at most 16 bits and returns it as a `u16`.
    ///     `u16` is a 16-bit unsigned integer (its siblings `u8` and `u32` hold narrower or wider
    ///     fields;
    ///     the mask `& 0xFFFF` and `as u16` make the narrowing lossless).
    /// Why:
    ///     Side-information fields such as the 12-bit `part2_3_length` need more than eight bits,
    ///     and the same masked conversion keeps parsers free of bare casts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readU16(n: number): number {
    ///   console.assert(n <= 16);
    ///   return this.read(n) & 0xffff;
    /// }
    /// ```
    pub fn read_u16(
        &mut self,
        n: u32,
    ) -> u16 {
        // What:
        //     `debug_assert!(n <= 16, "read_u16 of a {n}-bit field");` checks the width contract
        //     in debug builds, using the same inline formatting as `read_u8`.
        // Why:
        //     A width above sixteen would be a caller bug hidden by the mask.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.assert(n <= 16, `read_u16 of a ${n}-bit field`);
        // ```
        debug_assert!(n <= 16, "read_u16 of a {n}-bit field");
        // What:
        //     `return (self.read(n) & 0xFFFF) as u16;` reads the field,
        //     keeps the low sixteen bits with `& 0xFFFF`,
        //     and narrows to `u16` with `as u16`.
        // Why:
        //     The mask makes the cast safe for the 16-bit field types this crate has.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.read(n) & 0xffff;
        // ```
        return (self.read(n) & 0xFFFF) as u16;
    }

    /// What:
    ///     `peek(&self, n: u32)` returns the next `n` bits (0 through 32) without consuming them,
    ///     reading most-significant-bit first and zero-filling past the end of `data`.
    ///     `&self` borrows the reader read-only;
    ///     `n: u32` is the width;
    ///     the returned `u32` holds up to 32 bits.
    ///     It loads eight bytes big-endian into a `u64` and shifts,
    ///     which is O(1) instead of looping once per bit.
    ///     Eight bytes always suffice because the field starts at a bit offset of 0 through 7 and
    ///     `n <= 32`,
    ///     so at most `7 + 32 = 39` bits are needed inside the 64-bit window.
    ///     Past the end of `data` the window is zero-filled,
    ///     matching the bitwise reference's `unwrap_or(0)`.
    ///     `peek_matches_bitwise_reference` checks the two implementations against each other.
    ///     `#[must_use]` warns when the peeked value is ignored.
    ///     The sibling of `u32` here is `u64`,
    ///     which the internal window uses;
    ///     the public value is narrowed back to `u32` after the shift.
    /// Why:
    ///     The Huffman lookup peeks a fixed maximum codeword length and then skips the matched
    ///     bits,
    ///     and this method is the hottest bit operation in the decoder.
    ///
    /// # Panics
    /// Never:
    /// the one `expect` converts a slice already proven eight bytes long by the `get` range.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// peek(n: number): number {
    ///   if (n === 0) return 0;
    ///   const byteIdx = this.pos >> 3;
    ///   const bitOff = this.pos & 7;
    ///   let word = 0n;
    ///   for (let i = 0; i < 8; i++) {
    ///     const b = byteIdx + i < this.data.length ? this.data[byteIdx + i] : 0;
    ///     word = (word << 8n) | BigInt(b);
    ///   }
    ///   return Number((word << BigInt(bitOff)) >> BigInt(64 - n)) & 0xffffffff;
    /// }
    /// ```
    #[must_use]
    pub fn peek(
        &self,
        n: u32,
    ) -> u32 {
        // What:
        //     `if n == 0 { return 0; }` handles a zero-bit field before any shift,
        //     because `(word << bit_off) >> (64 - 0)` would shift a `u64` by 64,
        //     which is undefined in Rust;
        //     the old bit-by-bit loop also returned zero for this width.
        // Why:
        //     Zero-width fields are legal in the bitstream,
        //     and returning early gives them the same zero answer without an invalid shift.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (n === 0) return 0;
        // ```
        if n == 0 {
            return 0; // `>> 64` would overflow; the old loop returned 0 here.
        }
        // What:
        //     `let byte_idx = self.pos >> 3;` divides the bit position by eight by shifting
        //     right three bits, giving the byte that contains the next bit.
        // Why:
        //     The eight-byte window starts at this byte,
        //     and the bit offset inside it is handled separately below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const byteIdx = this.pos >>> 3;
        // ```
        let byte_idx = self.pos >> 3;
        // What:
        //     `let bit_off = (self.pos & 7) as u32;` keeps the low three bits of the bit
        //     position (0 through 7) as the offset inside the first byte.
        //     `#[allow(clippy::cast_possible_truncation)]` documents that the mask already proves
        //     the value fits in `u32`, and `as u32` widens the masked `usize`.
        // Why:
        //     The loaded `u64` is shifted left by this offset so the next bit reaches its top.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bitOff = this.pos & 7;
        // ```
        #[allow(clippy::cast_possible_truncation)] // `pos & 7` is 0..=7
        let bit_off = (self.pos & 7) as u32;
        // What:
        //     `let word = if let Some(w) = self.data.get(byte_idx..byte_idx + 8) { ... } else { ... };`
        //     is an `if let` expression that borrows the eight-byte slice when it is in bounds,
        //     and otherwise builds a zero-padded tail array.
        //     `get(range)` returns an `Option<&[u8]>`: `Some` when the range fits,
        //     `None` past the end, so no bounds panic can occur;
        //     `u64::from_be_bytes(w.try_into().expect("slice is eight bytes"))` converts the
        //     eight-byte slice into a fixed array with `try_into` (a fallible conversion),
        //     unwraps the proven success with `expect`,
        //     and reads those eight bytes big-endian into a `u64`.
        // Why:
        //     One unaligned 64-bit load covers every field width and offset,
        //     and the `get` plus `try_into` spelling was measured faster than the newer
        //     `first_chunk` form in this function and its inlined Huffman caller on 2026-10-04.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const slice = this.data.subarray(byteIdx, byteIdx + 8);
        // const word = slice.length === 8 ? readBigEndianU64(slice) : readTail();
        // ```
        let word = if let Some(w) = self.data.get(byte_idx..byte_idx + 8) {
            // What:
            //     `u64::from_be_bytes(w.try_into().expect("slice is eight bytes"))` turns the
            //     eight borrowed bytes into an array and loads them big-endian as a `u64`.
            // Why:
            //     The bit shift needs one integer word, and big-endian matches the bitstream order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // read eight bytes into a BigInt, first byte most significant
            // ```
            u64::from_be_bytes(w.try_into().expect("slice is eight bytes"))
        } else {
            // What:
            //     `let start = byte_idx.min(self.data.len());` clamps the start to the end of
            //     the buffer because `byte_idx` may lie entirely past `data` and slicing at
            //     `data[byte_idx..byte_idx]` would still panic.
            //     `let take = (self.data.len() - start).min(8);` counts how many real bytes remain,
            //     at most eight;
            //     `let mut buf = [0u8; 8];` allocates a zeroed eight-byte stack buffer,
            //     and `buf[..take].copy_from_slice(&self.data[start..start + take]);` copies the
            //     available tail bytes into its front.
            //     `u64::from_be_bytes(buf)` then loads the zero-padded buffer.
            // Why:
            //     Reads near or past the end must return the same bits as the reference loop,
            //     which treated missing bytes as zero.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const buf = new Uint8Array(8);
            // buf.set(this.data.subarray(start, start + take));
            // return readBigEndianU64(buf);
            // ```
            let start = byte_idx.min(self.data.len());
            let take = (self.data.len() - start).min(8);
            let mut buf = [0u8; 8];
            buf[..take].copy_from_slice(&self.data[start..start + take]);
            u64::from_be_bytes(buf)
        };
        // What:
        //     `let bits = ((word << bit_off) >> (64 - n)) as u32;` shifts the 64-bit window left
        //     by the bit offset, then right by `64 - n` so the requested `n` bits land in the
        //     low bits, and narrows the result to `u32`.
        //     `<<` and `>>` are bit shifts;
        //     the `#[allow(clippy::cast_possible_truncation)]` records that the contract `n <= 32`
        //     means at most 32 significant bits remain, so the cast is exact.
        // Why:
        //     This is the single expression that extracts any width up to 32 from the loaded word.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bits = Number((word << BigInt(bitOff)) >> BigInt(64 - n)) & 0xffffffff;
        // ```
        // `>> (64 - n)` leaves at most `n <= 32` significant bits (the doc's
        // contract; `n == 0` returned above), so the narrowing is exact.
        #[allow(clippy::cast_possible_truncation)]
        let bits = ((word << bit_off) >> (64 - n)) as u32;
        // What: `return bits;` returns the extracted `u32`.
        // Why: The caller needs the bits without the cursor moving.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return bits;
        // ```
        return bits;
    }

    /// What:
    ///     `window(&self)` returns the next bits at the top of a `u64`:
    ///     at least 57 of them,
    ///     zero-filled past the end of `data` the same way `peek` fills them.
    ///     `&self` borrows read-only;
    ///     `pub(crate)` makes it callable from the Layer I/II decoder in the same crate;
    ///     `#[inline]` asks the compiler to place it inside callers in the hot decode loop.
    ///     The `u64` return is the sibling of `u32`:
    ///     it holds 64 bits so a whole short field can
    ///     be shifted down once without reloading.
    /// Why:
    ///     Layer I and II read grouped fields whose widths are only known at run time,
    ///     and one 64-bit window serves several fields before the next load.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// window(): bigint {
    ///   const at = this.pos >>> 3;
    ///   const word = readEightBytesOrZero(this.data, at);
    ///   return word << BigInt(this.pos & 7);
    /// }
    /// ```
    #[inline]
    pub(crate) fn window(&self) -> u64 {
        // What:
        //     `let at = self.pos >> 3;` is the byte index of the bit at the top of the window.
        // Why:
        //     The window starts at the byte containing the current bit,
        //     then the left shift below moves the current bit to the top.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const at = this.pos >>> 3;
        // ```
        let at = self.pos >> 3;
        // What:
        //     `if let Some(w) = self.data.get(at..).and_then(first_eight_bytes)` asks for the
        //     slice from `at` to the end, then runs the named helper to get its first eight bytes.
        //     `Some(w)` binds the fixed array reference; otherwise the `else` branch zero-fills.
        //     `u64::from_be_bytes(*w)` dereferences the array reference (`*`) and reads its eight
        //     bytes big-endian.
        // Why:
        //     The common case loads one 64-bit word without a copy, and `first_eight_bytes` is
        //     passed by path so the closure lint stays clean.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const word = bytesAt(this.data, at) ?? zeroEightBytes();
        // ```
        let word = if let Some(w) = self.data.get(at..).and_then(first_eight_bytes) {
            // What: `u64::from_be_bytes(*w)` loads the eight bytes through a dereferenced borrow.
            // Why: The bit window needs one integer to shift.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return readBigEndianU64(w);
            // ```
            u64::from_be_bytes(*w)
        } else {
            // What:
            //     `let mut buf = [0u8; 8];` makes a zeroed eight-byte array,
            //     and `for (b, &d) in buf.iter_mut().zip(self.data.iter().skip(at)) { *b = d; }`
            //     walks the buffer's mutable slots together with the bytes after `at`:
            //     `iter_mut` yields mutable borrows, `iter().skip(at)` skips the first `at` bytes,
            //     `zip` pairs them, the pattern `&d` copies each byte, and `*b = d` writes through
            //     the mutable borrow.
            //     `u64::from_be_bytes(buf)` reads the filled buffer.
            // Why:
            //     When fewer than eight bytes remain,
            //     the missing tail stays zero and the available bytes sit at the front.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const buf = new Uint8Array(8);
            // for (let i = 0; i + at < this.data.length && i < 8; i++) buf[i] = this.data[at + i];
            // return readBigEndianU64(buf);
            // ```
            let mut buf = [0u8; 8];
            for (b, &d) in buf.iter_mut().zip(self.data.iter().skip(at)) {
                *b = d;
            }
            u64::from_be_bytes(buf)
        };
        // What:
        //     `return word << (self.pos & 7);` shifts the loaded word left by the bit offset in
        //     its first byte, putting the current bit at bit 63 and returning the shifted `u64`.
        // Why:
        //     Callers shift this window right by `64 - width` to extract the next field,
        //     so the current bit must sit at the top.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return word << BigInt(this.pos & 7);
        // ```
        return word << (self.pos & 7);
    }

    /// What:
    ///     `skip(&mut self, n: u32)` advances the bit cursor by `n` bits without reading them,
    ///     usually after a `peek` matched a Huffman code word.
    ///     `&mut self` is the mutable cursor borrow and `n: u32` is the consumed width.
    /// Why:
    ///     The Huffman table peeks a fixed-width window,
    ///     matches a code word,
    ///     and then skips only the code word's actual length.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// skip(n: number): void { this.pos += n; }
    /// ```
    pub fn skip(
        &mut self,
        n: u32,
    ) {
        // What: `self.pos += n as usize;` widens `n` to `usize` with `as` and adds it to the cursor.
        // Why: Advancing past the matched bits leaves the next code word at the cursor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pos += n;
        // ```
        self.pos += n as usize;
    }

    /// What:
    ///     `read_bool(&mut self)` reads one bit and returns true when it is one and false when zero.
    ///     Its siblings `read_u8` and `read_u16` read wider fields;
    ///     this method turns the one-bit case into a boolean the header and side-information fields
    ///     can store directly.
    /// Why:
    ///     Many side-information fields are single flags,
    ///     and reading them as `bool` avoids comparing a number at every use.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readBool(): boolean { return this.read(1) !== 0; }
    /// ```
    pub fn read_bool(&mut self) -> bool {
        // What:
        //     `return self.read(1) != 0;` reads one bit with `read`,
        //     compares it with zero using `!=`,
        //     and returns the comparison as a `bool`.
        // Why:
        //     The bitstream stores flags as one bit, and Rust booleans have no numeric value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.read(1) !== 0;
        // ```
        return self.read(1) != 0;
    }
}
