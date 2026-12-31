// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Stream AIFF and AIFF-C audio directly from the player's existing file handle.
//!     AIFF is Apple's uncompressed audio container:
//!     a FORM chunk holds a COMM description and a SSND sample block.
//! Why:
//!     Both players open `.aiff`,
//!     `.aif` and `.aifc` files through the shared probe.
//!     The port follows FFmpeg n9.1 `libavformat/aiffdec.c` `aiff_read_packet`,
//!     copyright 2006 Patrick Guimond (LGPL 2.1 or later).
//!     The IFF walker in `aiff_header.rs` stops once sound and format are known,
//!     and the sample rules in `aiff_format.rs` share PCM conversion with WAVE.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Playback<R> {
//!   static probe(input: R, start: number, access: Access): Opened<R>;
//!   rate(): number;
//!   channels(): number;
//!   nextChunk(): Float32Array;
//!   seekSeconds(seconds: number): void;
//! }
//! ```

/// What:
///     The `playback` module defines `Access`,
///     `Opened` and `Track`,
///     which the shared probe uses to choose a reader:
///     `Access` says how much of the file may be read,
///     `Opened` carries either a ready track or the untouched source,
///     and `Track` is the enum of every playable container.
/// Why:
///     AIFF uses the same decoder selection and source-ownership policy as the other containers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Access, Opened, Track } from './playback.ts';
/// ```
use crate::playback::{
    Access,
    Opened,
    Track,
};
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result`,
///     `Error` is the shared error type,
///     `ErrorKind` names the broad category behind an error,
///     and `Read` and `Seek` are the traits a byte source implements.
/// Why:
///     The playback methods work on any seekable source,
///     and a failed probe distinguishes bad data from a device error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an Error with a kind, and a source with read() and seek().
/// ```
use std::io::{
    self,
    Error,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     The `format` module interprets COMM fields,
///     compression tags and the 80-bit sample rate,
///     and lives in `aiff_format.rs`.
/// Why:
///     A file's samples can only be converted after the COMM chunk selects a layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as format from './aiff_format.ts';
/// ```
#[path = "aiff_format.rs"]
mod format;
/// What:
///     `Description` is the public name for the parsed COMM format record.
///     `pub use` re-exports an item from a private module so callers can name it.
/// Why:
///     File details reports the same COMM fields that playback decodes with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type Description = Format;
/// ```
pub use format::Format as Description;
/// What:
///     The `header` module walks the IFF chunks and finds a bounded audio span,
///     living in `aiff_header.rs`.
/// Why:
///     Chunk walking is separate from sample conversion so each file stays small.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as header from './aiff_header.ts';
/// ```
#[path = "aiff_header.rs"]
mod header;

/// What:
///     `Playback<R>` is a primed,
///     seekable AIFF stream with a reusable input block.
///     `R` is the concrete source type the caller supplied.
/// Why:
///     A held file needs no end-of-file read to determine its duration.
///     Every sample frame is independent,
///     including A-law and mu-law frames,
///     so aiming at any frame reproduces the same samples.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Playback<R> = { source: R; next: number; first?: Float32Array; bytes: Uint8Array };
/// ```
pub struct Playback<R> {
    /// What:
    ///     `source: R` is the caller's handle,
    ///     owned by this stream from probing through end of file.
    /// Why:
    ///     Every read and seek uses this one handle,
    ///     so the player's read-ahead and cancellation policy stays in force.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// source: R;
    /// ```
    source: R,
    /// What:
    ///     `header` is the parsed IFF header:
    ///     the absolute start of the samples,
    ///     the exact frame count and the checked storage width.
    /// Why:
    ///     Every read computes its byte offset and length from these validated numbers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// header: header.Header;
    /// ```
    header: header::Header,
    /// What:
    ///     `bytes: Vec<u8>` is one complete input packet's buffer,
    ///     a growable owned list of bytes (its siblings `&[u8]` and `[u8; N]` borrow or fix the length),
    ///     reused across seeks.
    /// Why:
    ///     Allocating the packet buffer once keeps playback allocation-free after probing.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bytes: Uint8Array;
    /// ```
    bytes: Vec<u8>,
    /// What:
    ///     `block: u32` is the number of audio frames in a full packet.
    ///     `u32` matches the frame count type in COMM (its siblings `u16` and `u64` are narrower or wider).
    /// Why:
    ///     Each read asks for at most one block and the probe uses the same size.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// block: number;
    /// ```
    block: u32,
    /// What:
    ///     `first: Option<Vec<f32>>` is the first audible packet,
    ///     delivered once unless superseded by a seek.
    ///     `Option<T>` is Rust's `T | undefined` (its sibling `Result` carries an error),
    ///     and `None` means no prefetched packet is waiting.
    /// Why:
    ///     The probe decoded the first packet already,
    ///     so playback hands it out instead of decoding it twice.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// first?: Float32Array;
    /// ```
    first: Option<Vec<f32>>,
    /// What:
    ///     `next: u32` is the index of the next frame to read from the handle.
    ///     `u32` matches the COMM frame count.
    /// Why:
    ///     The logical position advances only after a full packet has been read,
    ///     so a failed read can retry at the same frame.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// next: number;
    /// ```
    next: u32,
    /// What:
    ///     `reposition: bool` records that a partial read or a failed seek may have moved the device cursor.
    /// Why:
    ///     The next read must seek back to `next` before trusting the cursor again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reposition: boolean;
    /// ```
    reposition: bool,
}

/// What:
///     The `impl Playback<R>` block holds the playback operations shared by held and complete inputs.
///     `R: Read + Seek` bounds the source type to something readable and seekable.
/// Why:
///     Both players and the shared probe call these methods on a concrete source type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Playback<R extends Read & Seek>
/// ```
impl<R: Read + Seek> Playback<R> {
    /// What:
    ///     `probe` opens an AIFF stream only after parsing its header and decoding the first block.
    ///     `mut input: R` owns the source,
    ///     `start: u64` is its starting byte offset,
    ///     and `access: Access` says how much of the file may be read.
    /// Why:
    ///     An unsupported file remains available for another reader,
    ///     and a device error still reaches the caller.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static probe(input: R, start: number, access: Access): Opened<R> {
    ///   // parse header, size the block, decode first chunk, else recover
    /// }
    /// ```
    pub(crate) fn probe(
        mut input: R,
        start: u64,
        access: Access,
    ) -> io::Result<Opened<R>> {
        // What:
        //     `match header::read(&mut input, start, access == Access::Complete) { ... }` parses the header.
        //     `&mut input` lends the source for reading,
        //     `start` is the origin offset,
        //     and `access == Access::Complete` is true only for a complete file.
        //     An error returns early through `Self::recover`.
        // Why:
        //     Reading the header can fail for bad data or for the device,
        //     and recovery decides which of those hands the source back.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let header;
        // try { header = header.read(input, start, access === Access.Complete); }
        // catch (error) { return Playback.recover(input, start, error); }
        // ```
        let header = match header::read(&mut input, start, access == Access::Complete) {
            Ok(header) => header,
            Err(error) => return Self::recover(input, start, error),
        };
        // What:
        //     `let width = header.format.frame_bytes;` reads the stored bytes per frame.
        //     `let limit = (u32::from(u16::MAX) / width).max(1);` bounds a block to what the previous player's
        //     sixteen-bit byte count allowed,
        //     at least one frame even when one multichannel frame is wider.
        //     `u16::MAX` is 65535,
        //     `u32::from` widens it,
        //     and `.max(1)` keeps a floor of one.
        // Why:
        //     As in WAVE,
        //     the old player used at most one `u16` block of encoded bytes unless a single frame already exceeds that size.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const width = header.format.frameBytes;
        // const limit = Math.max(1, Math.floor(65535 / width));
        // ```
        let width = header.format.frame_bytes;
        let limit = (u32::from(u16::MAX) / width).max(1);
        // What:
        //     `let block = crate::pcm::PACKET_FRAMES.min(limit).min(header.format.frames);`
        //     picks the smallest of the shared packet size,
        //     the byte limit and the file's frame count.
        //     `.min(...)` chains return the smallest value seen.
        // Why:
        //     A short file gets one block,
        //     and a wide frame keeps its buffer within the byte limit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const block = Math.min(PACKET_FRAMES, limit, header.format.frames);
        // ```
        let block = crate::pcm::PACKET_FRAMES
            .min(limit)
            .min(header.format.frames);
        // What:
        //     `let mut stream = Self { ... };` builds the stream with its packet buffer sized once.
        //     `vec![0; (block * width) as usize]` allocates the zero-filled packet buffer,
        //     `first` starts empty and `next` at frame zero.
        // Why:
        //     One allocation covers every later packet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stream = { source: input, header, bytes: new Uint8Array(block * width), block, first: undefined, next: 0, reposition: false };
        // ```
        let mut stream = Self {
            source: input,
            header,
            bytes: vec![0; (block * width) as usize],
            block,
            first: None,
            next: 0,
            reposition: false,
        };
        // What:
        //     `match stream.next_chunk() { Ok(first) => stream.first = Some(first), Err(error) => return Self::recover(...) }`
        //     decodes the first block and stores it.
        //     A decode failure returns the source through `recover`;
        //     `stream.source` moves the handle out of the stream.
        // Why:
        //     The probe claims the file only after one block has decoded successfully.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { stream.first = stream.nextChunk(); }
        // catch (error) { return Playback.recover(stream.source, start, error); }
        // ```
        match stream.next_chunk() {
            Ok(first) => stream.first = Some(first),
            Err(error) => return Self::recover(stream.source, start, error),
        }
        // What:
        //     `Ok(Opened::Ready(Box::new(Track::Aiff(stream))))` wraps the playable stream as a ready track.
        //     `Box::new(...)` puts the track on the heap (its siblings `Rc` and `Arc` add shared ownership);
        //     the box keeps the `Opened` enum small by storing the large track behind one pointer.
        // Why:
        //     The shared probe's result holds either a ready track or the untouched source.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { kind: 'ready', track: { kind: 'aiff', stream } };
        // ```
        return Ok(Opened::Ready(Box::new(Track::Aiff(stream))));
    }

    /// What:
    ///     `recover` returns the original source after a refused probe
    ///     and propagates cancellation and device errors.
    ///     `input: R` is the source to give back,
    ///     `start: u64` its original offset,
    ///     and `error: Error` the failure that stopped the probe.
    /// Why:
    ///     A bad AIFF layout is another reader's chance,
    ///     while a drive error must reach the player instead of looking like an unsupported file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static recover(input: R, start: number, error: Error): Opened<R> {
    ///   if (!isBadData(error)) throw error;
    ///   input.seek(start);
    ///   return { kind: 'other', input };
    /// }
    /// ```
    fn recover(
        mut input: R,
        start: u64,
        error: Error,
    ) -> io::Result<Opened<R>> {
        // What:
        //     `if !matches!(error.kind(), ErrorKind::InvalidData | ErrorKind::Unsupported | ErrorKind::UnexpectedEof) { return Err(error); }`
        //     rethrows every error that is not a bad-file category.
        //     `matches!` tests the kind against three alternatives,
        //     and `!` negates the test so device errors and cancellation propagate.
        // Why:
        //     A failed read or cancellation is not a reason to try another decoder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!['InvalidData', 'Unsupported', 'UnexpectedEof'].includes(error.kind)) throw error;
        // ```
        if !matches!(
            error.kind(),
            ErrorKind::InvalidData | ErrorKind::Unsupported | ErrorKind::UnexpectedEof
        ) {
            return Err(error);
        }
        // Rewind the handle to the exact offset the probe started at.
        input.seek(SeekFrom::Start(start))?;
        // Hand the rewound source back as the not-claimed variant.
        return Ok(Opened::Other(input));
    }

    /// What:
    ///     `rate` returns the sample rate in whole frames per second,
    ///     rounded from the extended 80-bit value in COMM.
    /// Why:
    ///     The player schedules and seeks by this rate,
    ///     and WAVE's integer rate is used the same way.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rate(): number { return this.header.format.rate; }
    /// ```
    pub fn rate(&self) -> u32 {
        return self.header.format.rate;
    }

    /// What:
    ///     `channels` returns the number of interleaved samples per frame,
    ///     preserved in file order.
    /// Why:
    ///     The player needs the channel count to mix and display the stream.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels(): number { return this.header.format.channels; }
    /// ```
    pub fn channels(&self) -> u16 {
        return self.header.format.channels;
    }

    /// What:
    ///     `duration_secs` returns the audible duration of valid audio,
    ///     excluding the SSND alignment bytes.
    /// Why:
    ///     The player displays the length and uses it for seek bounds.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// durationSecs(): number { return this.header.format.durationSecs(); }
    /// ```
    pub fn duration_secs(&self) -> f64 {
        return self.header.format.duration_secs();
    }

    /// What:
    ///     `largest_packet_bytes` returns the byte size of one full playback packet,
    ///     the upper bound for the player's held-file read-ahead window.
    /// Why:
    ///     A held file must be able to wait for one whole packet before decoding it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// largestPacketBytes(): number { return this.bytes.length; }
    /// ```
    pub fn largest_packet_bytes(&self) -> u64 {
        return self.bytes.len() as u64;
    }

    /// What:
    ///     `jump` moves the source to the start of a validated frame,
    ///     committing the logical position only after a successful seek.
    /// Why:
    ///     A failed seek must leave `next` and `reposition` so the next call retries the old position.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// jump(frame: number): void {
    ///   const offset = frame * this.header.format.frameBytes;
    ///   this.reposition = true;
    ///   this.source.seek(this.header.start + offset);
    ///   this.next = frame;
    ///   this.reposition = false;
    /// }
    /// ```
    fn jump(
        &mut self,
        frame: u32,
    ) -> io::Result<()> {
        // What:
        //     `let offset = u64::from(frame) * u64::from(self.header.format.frame_bytes);`
        //     multiplies the frame number by the stored bytes per frame to get the byte offset.
        //     Both values are widened to `u64` so the product cannot overflow a 32-bit word.
        // Why:
        //     Every frame has the same stored width,
        //     so one multiplication finds its bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const offset = frame * this.header.format.frameBytes;
        // ```
        let offset = u64::from(frame) * u64::from(self.header.format.frame_bytes);
        // Mark the cursor untrusted before the fallible seek.
        self.reposition = true;
        // Move the source to the absolute byte of this frame.
        self.source
            .seek(SeekFrom::Start(self.header.start + offset))?;
        // The seek succeeded, so record the new frame and trust the cursor again.
        self.next = frame;
        self.reposition = false;
        return Ok(());
    }

    /// What:
    ///     `seek_seconds` moves playback to the requested position,
    ///     rounded to the nearest frame and clamped at the end of audio.
    ///     `seconds: f64` is the requested time in seconds.
    /// Why:
    ///     The player calls it with a time from the progress bar or a rewind,
    ///     and AIFF can only start at a whole frame.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// seekSeconds(seconds: number): void {
    ///   if (!Number.isFinite(seconds)) throw invalidInput("non-finite AIFF seek");
    ///   const frame = Math.round(seconds * this.rate());
    ///   this.jump(Math.min(frame, this.header.format.frames));
    ///   this.first = undefined;
    /// }
    /// ```
    pub fn seek_seconds(
        &mut self,
        seconds: f64,
    ) -> io::Result<()> {
        // A NaN or infinite time has no frame to land on, so reject it.
        if !seconds.is_finite() {
            // Build the invalid-input error with the fixed message.
            return Err(Error::new(ErrorKind::InvalidInput, "non-finite AIFF seek"));
        }
        // What:
        //     `(seconds * f64::from(self.rate())).round() as u32` converts seconds to a frame number.
        //     `f64::from(...)` widens the 32-bit rate to double precision,
        //     `.round()` rounds to nearest,
        //     and `as u32` saturates negative values to 0 and huge values to `u32::MAX`.
        // Why:
        //     Frames are integers, and the player's place-of seeks round the same way.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const frame = Math.round(seconds * this.rate());
        // ```
        let frame = (seconds * f64::from(self.rate())).round() as u32;
        // What:
        //     `frame.min(self.header.format.frames)` clamps the target to the file's frame count.
        // Why:
        //     Seeking past the end must land at end of audio,
        //     never past the SSND data.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const target = Math.min(frame, this.header.format.frames);
        // ```
        self.jump(frame.min(self.header.format.frames))?;
        // Drop any prefetched first packet so the next read starts from the new position.
        self.first = None;
        return Ok(());
    }

    /// What:
    ///     `next_chunk` returns the next block of interleaved samples.
    ///     An empty vector marks clean end of audio,
    ///     and a partial block never advances the logical position.
    /// Why:
    ///     The player calls it in a loop until the empty vector,
    ///     and a failed read must retry the same frame.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// nextChunk(): Float32Array {
    ///   if (this.first !== undefined) { const first = this.first; this.first = undefined; return first; }
    ///   const count = Math.min(this.block, this.header.format.frames - this.next);
    ///   if (count === 0) return new Float32Array(0);
    ///   if (this.reposition) this.jump(this.next);
    ///   this.reposition = true;
    ///   this.source.readExactly(this.bytes.subarray(0, count * this.header.format.frameBytes));
    ///   const decoded = this.header.format.decode(this.bytes.subarray(0, count * this.header.format.frameBytes));
    ///   this.next += count;
    ///   this.reposition = false;
    ///   return decoded;
    /// }
    /// ```
    pub fn next_chunk(&mut self) -> io::Result<Vec<f32>> {
        // What:
        //     `if let Some(first) = self.first.take() { return Ok(first); }` delivers the prefetched packet once.
        //     `.take()` moves the value out and leaves `None`.
        // Why:
        //     The probe already decoded this block,
        //     and the next call reads new samples.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.first !== undefined) { const first = this.first; this.first = undefined; return first; }
        // ```
        if let Some(first) = self.first.take() {
            return Ok(first);
        }
        // What:
        //     `let count = self.block.min(self.header.format.frames - self.next);`
        //     is the smaller of one full block and the frames left in the file.
        //     The subtraction cannot go below zero because `next` never passes the frame count.
        // Why:
        //     The last packet may be shorter than a full block.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const count = Math.min(this.block, this.header.format.frames - this.next);
        // ```
        let count = self.block.min(self.header.format.frames - self.next);
        // What:
        //     `if count == 0 { return Ok(Vec::new()); }` returns an empty list at end of audio.
        //     `Vec::new()` makes an empty growable list.
        // Why:
        //     The player recognises clean end of audio by the empty chunk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (count === 0) return new Float32Array(0);
        // ```
        if count == 0 {
            return Ok(Vec::new());
        }
        // A previous failed read or seek may have left the cursor elsewhere; move it back to `next`.
        if self.reposition {
            self.jump(self.next)?;
        }
        // Mark the cursor untrusted while the fallible read runs.
        self.reposition = true;
        // What:
        //     `let used = (count * self.header.format.frame_bytes) as usize;` is how many bytes this block occupies.
        //     `as usize` narrows the product for slice indexing.
        // Why:
        //     The buffer slice holds only the bytes of this packet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const used = count * this.header.format.frameBytes;
        // ```
        let used = (count * self.header.format.frame_bytes) as usize;
        // What:
        //     `let buffer = &mut self.bytes[..used];` borrows the first `used` bytes mutably.
        //     `&mut` is a mutable borrow, and `[..used]` selects a prefix of the buffer.
        // Why:
        //     `read_exact` fills exactly the bytes of the requested frames.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const buffer = this.bytes.subarray(0, used);
        // ```
        let buffer = &mut self.bytes[..used];
        // Read exactly the packet's bytes; a short read or device error returns early with `reposition` still true.
        self.source.read_exact(buffer)?;
        // Decode the whole frames into interleaved floats.
        let decoded = self.header.format.decode(buffer)?;
        // The read and decode succeeded, so advance the frame position and trust the cursor again.
        self.next += count;
        self.reposition = false;
        return Ok(decoded);
    }
}

/// What:
///     The `tests` module holds the AIFF playback tests in a sidecar file.
/// Why:
///     The tests exercise real playback and recovery with independently built AIFF and AIFF-C chunks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import './aiff_tests.ts';
/// ```
#[cfg(test)]
#[path = "aiff_tests.rs"]
mod tests;
