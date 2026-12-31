// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Buffered native FLAC frames.
//!     `Window` holds compressed bytes around a cursor and an absolute byte offset,
//!     so a frame can be decoded even when a drive read stops mid-frame.
//! Why:
//!     Native FLAC playback and seeking read from a source that may return short chunks or be
//!     interrupted between updates,
//!     and physical frame boundaries must come from subframe lengths and CRCs
//!     rather than assumptions about read sizes.
//!     Ported on 2026-12-31 from the partial reads in FFmpeg n9.1 `libavformat/flacdec.c`,
//!     copyright (c) 2001 Fabrice Bellard.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Window {
//!   available(): Uint8Array;
//!   consume(count: number): void;
//!   async fill(source: ReadSeek, wanted: number): Promise<void>;
//! }
//! ```

/// What:
///     `super` names the parent `flac` module.
///     From it this file imports `FrameHeader`,
///     the checked header record;
///     `decode_prefix`,
///     which decodes one physical frame and reports its byte length;
///     and from `metadata`,
///     `Boundary`,
///     a known frame offset and sample number,
///     `MAX_ENCODED`,
///     the largest representable frame size,
///     `MAX_HEADER`,
///     the longest valid frame header,
///     and `Metadata`,
///     the checked stream metadata.
///     `bits::invalid` builds the invalid-data error used for malformed frames.
/// Why:
///     Buffered playback uses the same checked subframes as callers with already demuxed packets,
///     so reading from a drive adds byte buffering without changing accepted sample values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { decodePrefix, type FrameHeader } from './flac.ts';
/// import { invalid } from './flac_bits.ts';
/// import { type Boundary, MAX_ENCODED, MAX_HEADER, type Metadata } from './flac_metadata.ts';
/// ```
use super::{
    FrameHeader,
    bits::invalid,
    decode_prefix,
    metadata::{
        Boundary,
        MAX_ENCODED,
        MAX_HEADER,
        Metadata,
    },
};
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result` and `io::Error`,
///     `ErrorKind` names the broad error category behind an `io::Error`,
///     `Read` and `Seek` are the source traits,
///     and `SeekFrom` names an absolute cursor target.
/// Why:
///     The window borrows the input while filling a buffer or moving to another file offset,
///     and the player controls the lifetime of the underlying source.
///     In TS a generic source would expose `read()` and `seek()` methods.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a source interface with async read() and seek(); a thrown Error carries a `kind`.
/// ```
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// What:
///     `Window` is a buffer for compressed FLAC bytes with a read cursor and an absolute position.
///     `bytes` is reused storage sized from the first block rather than file length;
///     `first` and `end` bound the filled slice inside it;
///     `offset` is the absolute byte address of `bytes[first]`;
///     `eof` records that a read returned zero bytes,
///     allowing a final short block;
///     and `hint` is the typical compressed frame size for the next refill.
///     `Vec<u8>` is a growable owned byte list;
///     its siblings `&[u8]` borrow bytes and `[u8; N]` fixes the length,
///     and growth matters because a frame's compressed size may be unknown at open.
/// Why:
///     A drive read can stop anywhere inside a frame,
///     so the window preserves partial reads and keeps bytes fetched just beyond a frame boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Window = { bytes: Uint8Array; first: number; end: number; offset: bigint; eof: boolean; hint: number };
/// ```
pub(super) struct Window {
    /// Reused storage,
    /// sized from the first block rather than file length.
    bytes: Vec<u8>,
    /// Index of the next byte for the decoder.
    first: usize,
    /// Index just after the last byte the source supplied.
    end: usize,
    /// Absolute address of `bytes[first]` even when the source has read ahead.
    pub offset: u64,
    /// A zero-length read allows a final short block.
    eof: bool,
    /// Typical compressed frame size for the next read.
    hint: usize,
}

/// What:
///     `is_sync_byte` reports whether a borrowed byte is `0xff`,
///     the first byte of a FLAC frame sync code.
/// Why:
///     A seek search skips bytes until this predicate finds the first possible header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isSyncByte = (byte: number): boolean => byte === 0xff;
/// ```
fn is_sync_byte(byte: &u8) -> bool {
    return *byte == 0xff;
}

/// What:
///     The `impl Window` block moves one window through the compressed audio data:
///     constructing it,
///     seeking it,
///     exposing and consuming available bytes,
///     refilling it,
///     decoding one checked block and searching for candidate headers.
/// Why:
///     Playback and seeking share the same buffered frame reader and only choose offsets differently.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods on the compressed-byte window.
/// ```
impl Window {
    /// What:
    ///     `new` sizes the initial read hint from STREAMINFO and starts the cursor at the first compressed frame.
    ///     It uses at most a verbatim block for the initial read,
    ///     even when the advertised maximum is huge.
    /// Why:
    ///     A long recording can declare a large maximum block,
    ///     and reading a moderate first window avoids allocating that maximum when the stream is short or stopped early.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static new(info: Metadata): Window {
    ///   const width = Math.ceil(info.stream.bitsPerSample / 8);
    ///   const raw = info.stream.maxBlock * info.stream.channels * width;
    ///   const hint = Math.max(info.largest === 0 ? Math.min(raw, 192 * info.stream.channels * width) : Math.min(info.largest, raw), MAX_HEADER);
    ///   return { bytes: new Uint8Array(0), first: 0, end: 0, offset: info.first, eof: false, hint };
    /// }
    /// ```
    pub fn new(info: Metadata) -> Self {
        // Whole bytes per sample, rounded up from the bit width.
        let width = usize::from(info.stream.bits_per_sample).div_ceil(8);
        // One uncompressed sample block across all channels, in bytes.
        let raw = usize::from(info.stream.max_block) * usize::from(info.stream.channels) * width;
        // Unknown frame sizes start with the smaller of a raw block
        // and the minimum legal fixed-block header's 192 samples at the native channel width.
        // What:
        //     `if info.largest == 0 { ... } else { ... }.max(MAX_HEADER)` computes a read size:
        //     a recorded largest frame is capped to one raw block,
        //     an unknown one starts at 192 samples per channel,
        //     and the result is never smaller than the longest header.
        //     `usize::from` widens the 16-bit block size and channel count for arithmetic.
        // Why:
        //     The first fill should be small enough to avoid reading a huge file speculatively,
        //     yet large enough to contain a complete header and a typical frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hint = Math.max(
        //   info.largest === 0
        //     ? Math.min(raw, 192 * info.stream.channels * width)
        //     : Math.min(info.largest, raw),
        //   MAX_HEADER,
        // );
        // ```
        let hint = if info.largest == 0 {
            raw.min(192 * usize::from(info.stream.channels) * width)
        } else {
            info.largest.min(raw)
        }
        .max(MAX_HEADER);
        // Construct the fresh window with zero-filled counters and the computed hint.
        return Self {
            bytes: Vec::new(),
            first: 0,
            end: 0,
            offset: info.first,
            eof: false,
            hint,
        };
    }

    /// What:
    ///     `hint` returns the typical compressed frame size used for ordinary refills.
    /// Why:
    ///     The seek binary search stops when the remaining byte gap is around one frame,
    ///     so it needs the same estimate the window uses for reads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hint(): number { return this.hint; }
    /// ```
    pub fn hint(&self) -> usize {
        return self.hint;
    }

    /// What:
    ///     `seek` moves the underlying source and resets the window to an empty state at `offset`.
    ///     The stale compressed data is discarded only after the seek succeeds.
    /// Why:
    ///     Playback must not lose the buffered bytes if a drive seek fails,
    ///     and a successful jump must not reuse data from the previous position.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async seek(source: Seek, offset: bigint): Promise<void> {
    ///   await source.seek(offset);
    ///   this.offset = offset;
    ///   this.first = 0;
    ///   this.end = 0;
    ///   this.eof = false;
    /// }
    /// ```
    pub fn seek<R: Seek>(
        &mut self,
        source: &mut R,
        offset: u64,
    ) -> io::Result<()> {
        source.seek(SeekFrom::Start(offset))?;
        self.offset = offset;
        self.first = 0;
        self.end = 0;
        self.eof = false;
        return Ok(());
    }

    /// What:
    ///     `available` returns the single contiguous slice filled by the source and not yet consumed.
    /// Why:
    ///     The header parser and frame decoder need a borrowed slice starting at the current cursor,
    ///     and exposing only the filled range hides stale tail bytes in the reuse buffer.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// available(): Uint8Array { return this.bytes.subarray(this.first, this.end); }
    /// ```
    pub fn available(&self) -> &[u8] {
        return &self.bytes[self.first..self.end];
    }

    /// What:
    ///     `consume` advances the cursor by `count` already checked bytes
    ///     and adds the same count to the absolute offset.
    ///     It returns an error if the offset would overflow `u64`.
    /// Why:
    ///     Decoding and header skipping both retire a prefix while retaining the unconsumed partial frame.
    ///
    /// # Errors
    ///
    /// Returns an invalid-data error when the absolute byte offset would overflow.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// consume(count: number): void {
    ///   this.offset += BigInt(count);
    ///   this.first += count;
    /// }
    /// ```
    pub fn consume(
        &mut self,
        count: usize,
    ) -> io::Result<()> {
        // Checked addition refuses an offset that cannot fit the file-position width.
        let Some(offset) = self.offset.checked_add(count as u64) else {
            return Err(invalid("FLAC frame byte offset overflow"));
        };
        self.offset = offset;
        self.first += count;
        return Ok(());
    }

    /// What:
    ///     `fill` reads from `source` until at least `wanted` bytes are present or the source ends.
    ///     It compacts leftover bytes to the front only when a read is actually needed,
    ///     and resizes the reusable buffer when the request grows.
    ///     A partial read is progress and is kept across any later drive error.
    /// Why:
    ///     A pipe or interrupted drive may return fewer bytes than requested,
    ///     and the window must not throw away bytes already delivered when the next read fails.
    ///
    /// # Errors
    ///
    /// A drive error other than an interrupted read is returned to the caller.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async fill(source: Read, wanted: number): Promise<void> {
    ///   if (this.eof || this.available().length >= wanted) return;
    ///   this.compact();
    ///   while (this.end < wanted) {
    ///     const count = await source.read(this.bytes, this.end, wanted);
    ///     if (count === 0) { this.eof = true; break; }
    ///     this.end += count;
    ///   }
    /// }
    /// ```
    pub fn fill<R: Read>(
        &mut self,
        source: &mut R,
        wanted: usize,
    ) -> io::Result<()> {
        if self.eof || self.available().len() >= wanted {
            // The request is already satisfied or the source has ended.
            return Ok(());
        }
        if self.first != 0 {
            // Move remaining bytes only at refill time.
            // `copy_within(range, 0)` shifts the live slice to the front inside the same buffer.
            self.bytes.copy_within(self.first..self.end, 0);
            self.end -= self.first;
            self.first = 0;
        }
        if self.bytes.len() < wanted {
            // Grow the reusable buffer to the requested length with zero-filled bytes.
            self.bytes.resize(wanted, 0);
        }
        while self.end < wanted {
            // A partial read is progress.
            // Retain it across any subsequent drive error.
            // What:
            //     `source.read(&mut self.bytes[self.end..wanted])` lends the unfilled tail of the buffer.
            //     `match` handles EOF, progress, an interrupted retry, and any real error.
            // Why:
            //     One read may stop mid-frame or be interrupted by a signal,
            //     and the loop keeps asking until the requested bytes exist or the source says EOF.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // while (this.end < wanted) {
            //   let count: number;
            //   try { count = await source.read(this.bytes.subarray(this.end, wanted)); }
            //   catch (error) { if (error.kind === 'Interrupted') continue; throw error; }
            //   if (count === 0) { this.eof = true; break; }
            //   this.end += count;
            // }
            // ```
            match source.read(&mut self.bytes[self.end..wanted]) {
                Ok(0) => {
                    self.eof = true;
                    break;
                }
                Ok(count) => self.end += count,
                Err(error) if error.kind() == ErrorKind::Interrupted => continue,
                Err(error) => return Err(error),
            }
        }
        return Ok(());
    }

    /// What:
    ///     `frame` reads one checked FLAC block at absolute sample position `sample` from the buffered window.
    ///     A missing block at EOF is valid only for an uncounted stream;
    ///     an uncounted stream may end after an ID3v1 `TAG` block.
    ///     The returned pair is the header and its decoded interleaved samples,
    ///     or `None` for a clean uncounted EOF.
    /// Why:
    ///     Playback advances one physical frame at a time,
    ///     and validating header,
    ///     declared sample count and frame checksum here keeps corrupt or out-of-order frames from producing sound.
    ///
    /// # Errors
    ///
    /// Drive errors,
    /// missing blocks in a counted stream,
    /// timestamp gaps,
    /// frames beyond the declared total or maximum size,
    /// and corrupt frame data are returned as errors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async frame(source: Read, info: Metadata, sample: bigint): Promise<[FrameHeader, Float32Array] | undefined>;
    /// ```
    pub fn frame<R: Read>(
        &mut self,
        source: &mut R,
        info: Metadata,
        sample: u64,
    ) -> io::Result<Option<(FrameHeader, Vec<f32>)>> {
        if self.available().len() < (self.hint / 2).max(MAX_HEADER) {
            // Keep enough buffered bytes for a split header and an ordinary frame.
            self.fill(source, self.hint)?;
        }
        if self.available().is_empty() {
            if info.stream.total == 0 {
                // An uncounted stream has no declared end, so an empty buffer is a clean EOF.
                return Ok(None);
            }
            // A counted stream ending early is truncated data.
            return Err(io::Error::new(
                ErrorKind::UnexpectedEof,
                "FLAC ended before its declared sample count",
            ));
        }
        // Some native recordings have an ID3v1 tag after the last frame.
        if info.stream.total == 0 && self.available().starts_with(b"TAG") {
            /// What:
            ///     `TAG_BYTES: usize = 128` is the fixed length of an ID3v1 trailer;
            ///     `self.fill(source, TAG_BYTES + 1)` asks for one byte past a whole tag.
            ///     If exactly 128 bytes are buffered in total,
            ///     the buffer holds only that trailer and playback ends cleanly.
            /// Why:
            ///     An uncounted FLAC written by an encoder appends an ID3v1 tag after its final frame,
            ///     and asking for one extra byte distinguishes a clean trailer from a short read.
            ///     `usize` matches slice lengths;
            ///     `u32` would need casts here.
            ///
            /// In TS you'd write (pseudocode):
            /// ```ts
            /// if (info.stream.total === 0n && startsWith(this.available(), 'TAG')) {
            ///   await this.fill(source, 129);
            ///   if (this.available().length === 128) return undefined;
            /// }
            /// ```
            const TAG_BYTES: usize = 128;
            self.fill(source, TAG_BYTES + 1)?;
            if self.available().len() == TAG_BYTES {
                return Ok(None);
            }
        }
        // Validate the frame header against the stream layout before decoding.
        let header = info.stream.checked_header(self.available())?;
        // Convert fixed block number or variable sample number to the absolute sample position.
        let start = info.stream.position(header);
        if start != sample {
            // A frame that starts at another sample would make the playback clock jump or repeat.
            return Err(invalid("FLAC frame timestamp skips or repeats samples"));
        }
        // The next expected sample position after this block.
        let next = start + u64::from(header.samples);
        if info.stream.total != 0 && next > info.stream.total {
            // A block extending past STREAMINFO's total would play samples beyond the recording.
            return Err(invalid(
                "FLAC block extends beyond the declared sample count",
            ));
        }
        // If no maximum was recorded,
        // increase the window geometrically on incomplete fields.
        // A native playback window is limited to the 24-bit recorded frame-size range.
        let limit = if info.largest == 0 {
            MAX_ENCODED
        } else {
            info.largest
        };
        loop {
            // What:
            //     `match decode_prefix(...)` tries to decode one frame from the current slice.
            //     `Ok((samples, used))` gives decoded samples and consumed bytes.
            //     The guarded `Err(error) if ... UnexpectedEof ...` grows the window and retries;
            //     any other error propagates.
            // Why:
            //     A frame may not yet be fully present in the buffer,
            //     and only an unexpected-end error on a non-EOF source with room left means "read more".
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // while (true) {
            //   try {
            //     const [samples, used] = decodePrefix(this.available(), header);
            //     if (used > limit) throw invalid('frame exceeds maximum');
            //     this.consume(used);
            //     this.hint = Math.max(this.hint, used);
            //     return [header, samples];
            //   } catch (error) {
            //     if (error.kind !== 'UnexpectedEof' || this.eof || this.available().length >= limit) throw error;
            //     const wanted = Math.min(Math.max(this.available().length * 2, this.hint), limit);
            //     await this.fill(source, wanted);
            //   }
            // }
            // ```
            match decode_prefix(self.available(), header, 0, 0) {
                Ok((samples, used)) => {
                    if used > limit {
                        // The complete frame is larger than the declared maximum frame size.
                        return Err(invalid(
                            "FLAC frame exceeds the declared maximum frame size",
                        ));
                    }
                    self.consume(used)?;
                    // Raise the read hint once a real compressed frame size is known.
                    self.hint = self.hint.max(used);
                    return Ok(Some((header, samples)));
                }
                Err(error)
                    if error.kind() == ErrorKind::UnexpectedEof
                        && !self.eof
                        && self.available().len() < limit =>
                {
                    // Grow the window geometrically up to the frame-size limit and try again.
                    let wanted = (self.available().len() * 2).max(self.hint).min(limit);
                    self.fill(source, wanted)?;
                }
                Err(error) => return Err(error),
            }
        }
    }

    /// What:
    ///     `find` seeks to `start` and scans up to `end` for the first candidate FLAC frame header.
    ///     It returns a `Boundary` with the absolute offset of a valid header and its sample position,
    ///     without decoding the frame body.
    ///     Decode and CRC checks still apply when playing it.
    /// Why:
    ///     A seek without an index binary-searches compressed bytes,
    ///     and any byte may start a false sync;
    ///     the header check filters candidates before playback verifies the whole frame.
    ///
    /// # Errors
    ///
    /// Drive and seek errors propagate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async find(source: ReadSeek, info: Metadata, start: bigint, end: bigint): Promise<Boundary | undefined>;
    /// ```
    pub fn find<R: Read + Seek>(
        &mut self,
        source: &mut R,
        info: Metadata,
        start: u64,
        end: u64,
    ) -> io::Result<Option<Boundary>> {
        self.seek(source, start)?;
        while self.offset < end {
            // Seek probes can stop on any byte.
            // Retain enough bytes to recognize a split header.
            if self.available().len() < MAX_HEADER {
                self.fill(source, self.hint.max(MAX_HEADER * 2))?;
            }
            let data = self.available();
            // What:
            //     `data.iter().position(is_sync_byte)` finds the first `0xff` byte,
            //     returning `None` when no sync byte is in the window.
            //     The `let Some(skip) = ... else { ... }` early-exits the loop on empty data
            //     or skips the whole scanned window and retries when no candidate is present.
            // Why:
            //     Only a `0xff` byte can begin a FLAC sync code,
            //     so jumping over non-matching bytes avoids a candidate check at every byte.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const skip = data.findIndex(isSyncByte);
            // if (skip === -1) {
            //   if (data.length === 0) break;
            //   this.consume(data.length);
            //   continue;
            // }
            // ```
            let Some(skip) = data.iter().position(is_sync_byte) else {
                if data.is_empty() {
                    // The source ended before the requested range end.
                    break;
                }
                // No sync byte in this window; consume it and read the next one.
                self.consume(data.len())?;
                continue;
            };
            if skip != 0 {
                // Jump to the candidate sync byte.
                self.consume(skip)?;
                continue;
            }
            if let Ok(header) = info.stream.checked_header(data) {
                let sample = info.stream.position(header);
                if info.stream.total == 0 || sample < info.stream.total {
                    // A validated header inside the stream and before the declared total is a seek anchor.
                    return Ok(Some(Boundary {
                        offset: self.offset,
                        sample,
                    }));
                }
            }
            // The next candidate can start one byte after a false sync.
            self.consume(1)?;
        }
        // No valid header appeared between `start` and `end`.
        return Ok(None);
    }
}
