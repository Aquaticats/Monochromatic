//! The bit reservoir:
//! where a frame borrows main-data bytes saved from earlier frames.
//!
//! What:
//!     MP3 splits each frame into a header,
//!     side information and main data,
//!     and the main data is not aligned to frame boundaries.
//!     A frame's side information carries `main_data_begin`,
//!     a count of bytes that belong BEFORE this frame's own main data,
//!     taken from the tail of the main data of frames that came earlier.
//!     For example,
//!     if a frame says `main_data_begin = 120`,
//!     its Huffman bits start 120 bytes before its own main-data block,
//!     inside the previous frames' bytes.
//!     The format allows a reach-back of at most 511 bytes
//!     (`main_data_begin` is a 9-bit count in MPEG-1,
//!     an 8-bit count in MPEG-2/2.5),
//!     so one rolling buffer of at most 512 bytes keeps everything a later frame can ask for.
//! Why:
//!     The Huffman and scalefactor stages need one contiguous slice of bytes to read bits from.
//!     This buffer joins the saved tail and the new frame's bytes into one such slice
//!     without allocating a new vector for every frame.
//! Gotcha:
//!     The buffer keeps the last bytes of the PREVIOUS frame's ASSEMBLED stream,
//!     not merely the previous frame's own bytes.
//!     After a frame assembled `tail + own`,
//!     its own tail plus any borrowed tail still count for the next frame.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class Reservoir {
//!   buf: Uint8Array = new Uint8Array();
//!   assemble(mainDataBegin: number, frameMainData: Uint8Array): Uint8Array {
//!     const take = Math.min(Math.min(this.buf.length, 512), mainDataBegin);
//!     this.buf = concat(this.buf.slice(this.buf.length - take), frameMainData);
//!     return this.buf;
//!   }
//!   available(): number { return Math.min(this.buf.length, 512); }
//!   carry(frameMainData: Uint8Array): void { /* same, keeping carried tail */ }
//! }
//! ```

// Parses untrusted bytes: narrowing casts are lint-enforced here (see the crate
// lint policy in Cargo.toml) -- every one is masked, typed, or states its bound.
#![warn(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]

/// Rolling buffer of recent main-data bytes.
///
/// What:
///     `struct Reservoir` is the one buffer that holds the saved tail of earlier frames,
///     then the current frame's main data appended after it,
///     in the order the bit reader consumes them.
///     It owns one growable byte vector and has no fixed array inside,
///     because the appended part varies with the frame's bitrate and padding.
/// Why:
///     The decoder carries this value from frame to frame in [`super::frame_decoder::Mp3Decode`],
///     and the entropy stage calls [`Reservoir::assemble`] once per frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Reservoir {
///   buf: Uint8Array = new Uint8Array();
/// }
/// ```
#[derive(Default)]
pub struct Reservoir {
    /// The previous frame's ASSEMBLED main data,
    /// in full.
    ///
    /// What:
    ///     `buf: Vec<u8>` is an owned,
    ///     growable buffer of bytes.
    ///     Its sibling `&[u8]` is a borrowed view and `[u8; N]` is a fixed-size array;
    ///     the assembled length changes per frame,
    ///     so it must grow and shrink dynamically.
    /// Why:
    ///     Its last 512 bytes (or all of it,
    ///     if shorter) are the reservoir the next frame may reach back into.
    ///     The same buffer doubles as this frame's assembly space:
    ///     borrowed bytes slide to its front and the new frame's bytes append after them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// buf: Uint8Array = new Uint8Array();
    /// ```
    buf: Vec<u8>,
}

/// How far back a frame may reach (`main_data_begin` is at most 511).
///
/// What:
///     `const RESERVOIR_BYTES: usize` is the byte capacity of the saved tail,
///     512 bytes.
///     The sibling integer types are `u32` and `i32`;
///     `usize` is used because the value is compared and indexed with vector lengths,
///     which are `usize`.
/// Why:
///     One 9-bit `main_data_begin` can be at most 511,
///     so 512 bytes (the next round power of two) holds every byte a later frame can name.
///     Keeping the cap explicit lets `buf` hold extra bytes from the current frame between calls
///     while `available` still reports the legal reach-back window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RESERVOIR_BYTES = 512;
/// ```
const RESERVOIR_BYTES: usize = 512;

/// The operations on the rolling main-data buffer.
///
/// What:
///     This block holds `assemble`,
///     which joins the borrowed tail with the current frame's bytes,
///     `available`,
///     which reports how far back a frame may reach,
///     `carry`,
///     which appends the main data of a refused frame,
///     and `reset`,
///     which drops the buffer at a discontinuity.
/// Why:
///     All four read or change the same `buf` field,
///     so they live beside the one field definition that explains its layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on class Reservoir.
/// ```
impl Reservoir {
    /// Reassemble this frame's main data from the saved tail and the frame's own bytes.
    ///
    /// What:
    ///     `fn assemble(&mut self, main_data_begin: u16, frame_main_data: &[u8]) -> &[u8]`
    ///     keeps the last `min(available, main_data_begin)` bytes of the previous assembly,
    ///     appends `frame_main_data` after them,
    ///     and returns the whole buffer borrowed for reading.
    ///     Example:
    ///     if the buffer holds 400 bytes and `main_data_begin` is 120,
    ///     bytes 280 through 399 stay,
    ///     then the new frame's bytes follow.
    /// Why:
    ///     The Huffman and scalefactor readers need one slice that begins at the first byte this frame's
    ///     bit position 0 means.
    ///     Doing it in place avoids building a fresh vector and copying the same bytes twice per frame.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// assemble(mainDataBegin: number, frameMainData: Uint8Array): Uint8Array {
    ///   const available = Math.min(this.buf.length, 512);
    ///   const take = Math.min(available, mainDataBegin);
    ///   this.buf = concat(this.buf.slice(this.buf.length - take), frameMainData);
    ///   return this.buf;
    /// }
    /// ```
    pub fn assemble(
        &mut self,
        main_data_begin: u16,
        frame_main_data: &[u8],
    ) -> &[u8] {
        // What: `available` is how many bytes of the previous assembly are within reach, capped at 512.
        // Why: a frame may only name up to 511 earlier bytes, even when the assembly buffer is longer.
        let available = self.buf.len().min(RESERVOIR_BYTES);
        // What: `take` is the number of saved bytes this frame actually borrows.
        // Why: `main_data_begin` asks for a distance; when the buffer is shorter, take all it has.
        let take = available.min(main_data_begin as usize);
        // What: `drain(..len - take)` drops everything before the last `take` bytes, sliding that tail to the front.
        // Why: this is the in-place replacement for allocating a fresh assembled vector each frame.
        // Gotcha: the argument is a byte COUNT from the start; `self.buf.len() - take` is the count to remove.
        self.buf.drain(..self.buf.len() - take);
        // What: `extend_from_slice` copies the new frame's main-data bytes after the borrowed tail.
        // Why: the returned slice must hold borrowed tail first, then this frame's own bytes, in bit order.
        self.buf.extend_from_slice(frame_main_data);
        // What: return the whole buffer as a borrowed byte slice, without copying.
        // Why: the entropy stage reads bits directly from it until the next frame replaces it.
        return &self.buf;
    }

    /// How many bytes the next frame can reach back into (at most 512).
    ///
    /// What:
    ///     `fn available(&self) -> usize` returns the length of the usable tail,
    ///     capped at [`RESERVOIR_BYTES`].
    /// Why:
    ///     The entropy stage compares `main_data_begin` with this count to learn whether the stream
    ///     starts in bytes the decoder never saw.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// available(): number { return Math.min(this.buf.length, 512); }
    /// ```
    #[must_use]
    pub fn available(&self) -> usize {
        // What: return the smaller of the stored length and the 512-byte reach-back cap.
        // Why: bytes past 512 in `buf` belong to the current frame's own data and cannot be named by a later back-pointer.
        return self.buf.len().min(RESERVOIR_BYTES);
    }

    /// Take in the main data of a frame that is NOT decoded (its side information is invalid).
    ///
    /// What:
    ///     `fn carry(&mut self, frame_main_data: &[u8])` keeps the previous assembly's reachable tail
    ///     and appends this refused frame's main data to it.
    /// Why:
    ///     The frames after a refused frame still address the reservoir as if that frame had been part of the stream.
    ///     Dropping its bytes would shift every following `main_data_begin` by the refused frame's length.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// carry(frameMainData: Uint8Array): void {
    ///   const keep = this.available();
    ///   this.buf = concat(this.buf.slice(this.buf.length - keep), frameMainData);
    /// }
    /// ```
    pub fn carry(
        &mut self,
        frame_main_data: &[u8],
    ) {
        // What: `keep` is the reachable byte count from the previous assembly (at most 512).
        // Why: only that tail can matter to later frames; older bytes would just make the buffer grow.
        let keep = self.available();
        // What: drop every byte before the last `keep`, leaving the carried tail at the front.
        // Why: it mirrors `assemble` with a zero borrow distance, keeping the same buffer in place.
        self.buf.drain(..self.buf.len() - keep);
        // What: append this refused frame's main data after the kept tail.
        // Why: later frames may point into these bytes even though this frame itself produced no audio.
        self.buf.extend_from_slice(frame_main_data);
    }

    /// Drop carried-over state (seek / discontinuity).
    ///
    /// What:
    ///     `fn reset(&mut self)` empties the rolling buffer.
    /// Why:
    ///     A seek or a stream change starts a new reservoir,
    ///     so bytes from before the discontinuity must not satisfy a later back-pointer.
    ///     No caller in this repository calls it;
    ///     the shared player replaces the whole decoder with `Mp3Decode::new` on seek
    ///     (`package/audio-decode/core-rust/src/mp3.rs`).
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reset(): void { this.buf = new Uint8Array(); }
    /// ```
    pub fn reset(&mut self) {
        // What: remove all stored bytes from the buffer.
        // Why: nothing before a discontinuity may be borrowed after it.
        self.buf.clear();
    }
}
