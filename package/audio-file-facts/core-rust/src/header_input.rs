//! What:
//!     A buffered view over a file handle that keeps short header reads and backward steps inside one window.
//!     File details owns the handle for one query.
//!     The file can be revisited,
//!     but its offsets and length belong only to that query.
//! Why:
//!     The format readers make many small seeks over the same first few hundred bytes.
//!     Each one reaching the drive or an Android content descriptor is expensive,
//!     so this reader keeps one 512-byte window and remembers its logical position itself.
//!     The buffer also lets a relative seek reuse bytes already fetched,
//!     which keeps the number of backing requests inside the measured budget in the README.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class HeaderInput<R extends ReadSeek> {
//!   constructor(source: R);
//!   read(bytes: Uint8Array): number;
//!   seek(request: SeekFrom): bigint;
//! }
//! ```

/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path used as `io::Result` and `io::ErrorKind`.
///     `BufReader<R>` wraps a readable source and keeps a fixed-size byte window in memory.
///     `Read` is the trait for `read`,
///     and `Seek` plus `SeekFrom` are the trait and request enum for moving the cursor.
///     `BufReader`'s siblings are an unbuffered reader and a `Vec<u8>` loaded whole;
///     `BufReader` is chosen because the file is not held in memory and the window is bounded.
/// Why:
///     The reader must present the same `Read + Seek` interface to every container parser,
///     while its own position tracking avoids asking the drive where it is.
///     The buffer's small capacity keeps one metadata query small even for a long movie.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs'; // wrapped as a buffered ReadSeek
/// ```
use std::io::{
    self,
    BufReader,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     `HEADER_BYTES: usize` is the capacity of the header window in bytes.
///     `usize` is the machine's unsigned memory-sized integer.
///     Its siblings `u32` and `u64` are fixed-width,
///     and `usize` is the type `BufReader::with_capacity` takes.
/// Why:
///     The previous MP3 reader fetched 1,196 bytes from each player fixture.
///     Two 512-byte reads fit the 160-byte ID3v1 and APE footer probe inside one window,
///     and a larger request can still bypass the buffer.
///     The file access regression test in `file_access_tests.rs` holds the resulting request counts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HEADER_BYTES = 512;
/// ```
const HEADER_BYTES: usize = 512;

/// What:
///     `HeaderInput<R>` is a buffered source over `R` that knows its logical position and optional length.
///     `R` is a generic type parameter bounded by `Read + Seek`,
///     so the same wrapper works for a file,
///     a memory cursor or a test proxy.
///     `BufReader<R>` owns the wrapped source and its byte window.
///     `position: u64` is the logical byte offset the next read starts at.
///     `length: Option<u64>` is the file length once an end-relative seek has learned it;
///     `Option<T>` is Rust's way to write `T | undefined`.
///     `Some` holds a length and `None` means the length is unknown.
/// Why:
///     Container readers call `stream_position` often and some seek backwards by a few bytes.
///     Tracking the position here answers those calls without a system call,
///     and the buffered reader keeps nearby bytes from being fetched again.
///     The optional length is filled only when an end-relative seek needs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class HeaderInput<R extends ReadSeek> {
///   private input: BufferedFile<R>;
///   private position: bigint;
///   private length?: bigint;
/// }
/// ```
pub(super) struct HeaderInput<R> {
    /// What:
    ///     `input: BufReader<R>` owns the wrapped source and its reusable byte window.
    ///     `BufReader` is the buffered wrapper type explained on the import block.
    /// Why:
    ///     Keeping the buffer alive between calls is what lets a relative seek stay in memory
    ///     instead of reaching the backing handle again.
    input: BufReader<R>,
    /// What:
    ///     `position: u64` is the logical offset of the next byte to read.
    ///     `u64` is an unsigned 64-bit integer.
    ///     Its siblings `usize` and `u32` are platform-sized or too narrow for large files,
    ///     while seek offsets use 64 bits on every supported platform.
    /// Why:
    ///     `stream_position` returns this value directly,
    ///     so no drive metadata query is needed to know where the parser is.
    position: u64,
    /// What:
    ///     `length: Option<u64>` is the source length when a seek from the end has revealed it.
    /// Why:
    ///     A relative seek computed from the end needs the length,
    ///     and an ordinary `BufReader` seek discards its window,
    ///     so remembering the length avoids an extra metadata call on every later end-relative seek.
    length: Option<u64>,
}

/// What:
///     The `impl<R: Read + Seek> HeaderInput<R>` block holds construction of a buffered header reader.
///     Its `R: Read + Seek` bound says the wrapped source can read and seek.
/// Why:
///     Only a seekable source can be rewound to the file start,
///     and every container parser needs that starting position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods grouped on HeaderInput.
/// ```
impl<R: Read + Seek> HeaderInput<R> {
    /// What:
    ///     `open` rewinds the supplied handle and wraps it in a 512-byte buffer at position zero.
    ///     It takes ownership of `mut source`,
    ///     so the caller lends or moves a handle that this reader then owns.
    ///     It returns `io::Result<Self>`:
    ///     `Ok` carries the new reader and `Err` carries a rewind failure.
    /// Why:
    ///     The app may hand over a previously used handle,
    ///     and every signature check assumes byte zero is the start of the file.
    ///     Rewinding here makes the reader independent of the caller's current position.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static open(source: R): HeaderInput<R> {
    ///   source.rewind();
    ///   return new HeaderInput(source, 0, undefined);
    /// }
    /// ```
    pub(super) fn open(mut source: R) -> io::Result<Self> {
        // `rewind` moves the backing handle back to byte zero and returns a failure if the source cannot seek.
        source.rewind()?;
        // Build the reader with a fixed 512-byte window, logical position zero and unknown length.
        return Ok(Self {
            input: BufReader::with_capacity(HEADER_BYTES, source),
            position: 0,
            length: None,
        });
    }
}

/// What:
///     The `impl<R: Read> Read for HeaderInput<R>` block makes the buffered reader usable wherever a reader is expected.
/// Why:
///     Container parsers take `impl Read + Seek`,
///     and this trait implementation forwards reads while updating the logical position.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // HeaderInput implements the Read interface.
/// ```
impl<R: Read> Read for HeaderInput<R> {
    /// What:
    ///     `read` fills `bytes` from the buffered source and advances the logical position by the bytes returned.
    ///     `bytes: &mut [u8]` is a mutable borrowed slice the caller lends for this call,
    ///     and the returned `usize` is the byte count actually written.
    ///     `io::Result` carries that count or a read error.
    /// Why:
    ///     The logical position must match what the caller sees,
    ///     and counting only the bytes actually returned keeps a short read from skipping ahead.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// read(bytes: Uint8Array): number {
    ///   const count = this.input.read(bytes);
    ///   this.position = checkedAdd(this.position, BigInt(count));
    ///   return count;
    /// }
    /// ```
    fn read(
        &mut self,
        bytes: &mut [u8],
    ) -> io::Result<usize> {
        // Read through the buffer and receive the count actually placed in the caller's slice.
        let count = self.input.read(bytes)?;
        // Widen the usize count to u64 and add it, turning an impossible overflow into an invalid-data error.
        self.position = self
            .position
            .checked_add(count as u64)
            .ok_or(io::ErrorKind::InvalidData)?;
        // The caller's read loop needs this byte count to advance its own slice.
        return Ok(count);
    }
}

/// What:
///     The `impl<R: Read + Seek> Seek for HeaderInput<R>` block lets container parsers move the cursor.
/// Why:
///     Signature probing and chunk walking seek backwards and forwards by exact byte offsets,
///     and the wrapper should answer them without discarding useful buffered bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // HeaderInput implements the Seek interface.
/// ```
impl<R: Read + Seek> Seek for HeaderInput<R> {
    /// What:
    ///     `seek` moves the logical position according to `request`.
    ///     `SeekFrom::Start` is an absolute offset from byte zero.
    ///     `SeekFrom::Current` adds a signed delta to the current position.
    ///     `SeekFrom::End` adds a signed delta to the file length,
    ///     which is learned from the backing seek when not yet known.
    ///     A relative step that fits in `i64` is done through `seek_relative`,
    ///     which keeps nearby bytes in the buffer.
    ///     The returned `u64` is the new logical position.
    /// Why:
    ///     An ordinary `BufReader` seek discards even the bytes the signature probe just read.
    ///     Its relative operation retains nearby bytes,
    ///     and this wrapper's logical position avoids an extra stream-position call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seek(request: SeekFrom): bigint {
    ///   const target = resolveTarget(request, this.position, this.length);
    ///   if (target !== undefined) {
    ///     if (target === this.position) return target;
    ///     const delta = target - this.position;
    ///     if (fitsInt64(delta)) { this.input.seekRelative(Number(delta)); this.position = target; return target; }
    ///   }
    ///   const position = this.input.seek(request);
    ///   if (request.kind === 'end') this.length = position - request.delta;
    ///   this.position = position;
    ///   return position;
    /// }
    /// ```
    fn seek(
        &mut self,
        request: SeekFrom,
    ) -> io::Result<u64> {
        // Resolve the requested absolute target when the current position and known length can answer it.
        let target = match request {
            // An absolute start is the target itself.
            SeekFrom::Start(pos) => Some(pos),
            // A current-relative seek adds a signed delta and returns None on underflow or overflow.
            SeekFrom::Current(delta) => self.position.checked_add_signed(delta),
            // An end-relative seek needs the unknown-until-read file length.
            SeekFrom::End(delta) => match self.length {
                // A known length shifts by the signed delta and keeps None on overflow.
                Some(len) => len.checked_add_signed(delta),
                // Until the length is known, the backing seek below must discover it.
                None => None,
            },
        };
        // When a target is computable, a step inside the buffer can often avoid a full seek.
        if let Some(position) = target {
            // Seeking to where we already are is a no-op with no backing call.
            if position == self.position {
                return Ok(position);
            }
            // Measure the step in 128 bits before narrowing to the signed 64-bit type relative seeks accept.
            let distance = i128::from(position) - i128::from(self.position);
            // `try_from` succeeds only when the distance fits i64.
            if let Ok(delta) = i64::try_from(distance) {
                // A relative seek keeps buffered bytes that overlap the destination.
                self.input.seek_relative(delta)?;
                // Record the logical position the caller asked for.
                self.position = position;
                return Ok(position);
            }
        }
        // An end-relative request or an out-of-range step goes through the backing reader's full seek.
        let position = self.input.seek(request)?;
        // An end-relative seek reveals the length; recover it by subtracting the signed delta.
        if let SeekFrom::End(delta) = request {
            self.length = u64::try_from(i128::from(position) - i128::from(delta)).ok();
        }
        // `stream_position` and later relative seeks read this field,
        // so the fallback seek must update it before returning.
        self.position = position;
        return Ok(position);
    }
}

/// What:
///     The `tests` module declares the sidecar unit tests for this file.
/// Why:
///     The tests sit in `header_input_tests.rs` so the shipped module stays focused on the buffered seek logic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './header_input_tests.rs';
/// ```
#[cfg(test)]
#[path = "header_input_tests.rs"]
mod tests;
