// SPDX-License-Identifier: LGPL-3.0-or-later
//! Buffered native FLAC frames.
//! Ported on 2026-12-31 from the partial reads in FFmpeg
//! n9.1 `libavformat/flacdec.c`,
//! copyright (c) 2001 Fabrice Bellard.
//! Physical boundaries come from subframe lengths and CRCs,
//! even when a read ends mid-frame.

/// What:
/// use the same checked subframes as callers with already demuxed packets.
/// Why:
/// reading from a drive adds byte buffering,
/// without changing accepted sample values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { bits, decodePrefix, type StreamInfo, type FrameHeader } from "./flac";
/// import { type Metadata, type Boundary } from "./flac_metadata";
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
/// borrow the input while filling a window or moving to another file offset.
/// Why:
/// the player controls the lifetime of the underlying source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from "node:fs/promises";
/// ```
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// What:
/// a buffer for compressed bytes with a cursor and absolute position.
/// Why:
/// preserve partial reads and keep data fetched just beyond a frame boundary.
/// Using a `Vec` permits growth for frames whose compressed size was unknown at open.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Window = { bytes: Uint8Array, first: number, end: number, offset: bigint, eof: boolean };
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
fn is_sync_byte(byte: &u8) -> bool {
    return *byte == 0xff;
}

/// Move a single window through the compressed audio data.
impl Window {
    /// Use at most a verbatim block for the initial read,
    /// even when the advertised maximum is huge.
    pub fn new(info: Metadata) -> Self {
        let width = usize::from(info.stream.bits_per_sample).div_ceil(8);
        let raw = usize::from(info.stream.max_block) * usize::from(info.stream.channels) * width;
        // Unknown frame sizes start with the smaller of a raw block and the minimum
        // legal fixed-block header's 192 samples at the native channel width.
        let hint = if info.largest == 0 {
            raw.min(192 * usize::from(info.stream.channels) * width)
        } else {
            info.largest.min(raw)
        }
        .max(MAX_HEADER);
        return Self {
            bytes: Vec::new(),
            first: 0,
            end: 0,
            offset: info.first,
            eof: false,
            hint,
        };
    }

    /// The number of source bytes needed for one ordinary refill.
    pub fn hint(&self) -> usize {
        return self.hint;
    }

    /// Discard stale compressed data only after the seek succeeds.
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

    /// The only slice that has been filled by the source and not yet consumed.
    pub fn available(&self) -> &[u8] {
        return &self.bytes[self.first..self.end];
    }

    /// Consume an already checked prefix while retaining the unconsumed partial frame.
    pub fn consume(
        &mut self,
        count: usize,
    ) -> io::Result<()> {
        let Some(offset) = self.offset.checked_add(count as u64) else {
            return Err(invalid("FLAC frame byte offset overflow"));
        };
        self.offset = offset;
        self.first += count;
        return Ok(());
    }

    /// Read until at least the requested number of bytes is present,
    /// or the source ends.
    pub fn fill<R: Read>(
        &mut self,
        source: &mut R,
        wanted: usize,
    ) -> io::Result<()> {
        if self.eof || self.available().len() >= wanted {
            return Ok(());
        }
        if self.first != 0 {
            // Move remaining bytes only at refill time.
            self.bytes.copy_within(self.first..self.end, 0);
            self.end -= self.first;
            self.first = 0;
        }
        if self.bytes.len() < wanted {
            self.bytes.resize(wanted, 0);
        }
        while self.end < wanted {
            // A partial read is progress. Retain it across any subsequent drive error.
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

    /// Read one checked block.
    /// A missing block is valid only for an uncounted stream.
    pub fn frame<R: Read>(
        &mut self,
        source: &mut R,
        info: Metadata,
        sample: u64,
    ) -> io::Result<Option<(FrameHeader, Vec<f32>)>> {
        if self.available().len() < (self.hint / 2).max(MAX_HEADER) {
            self.fill(source, self.hint)?;
        }
        if self.available().is_empty() {
            if info.stream.total == 0 {
                return Ok(None);
            }
            return Err(io::Error::new(
                ErrorKind::UnexpectedEof,
                "FLAC ended before its declared sample count",
            ));
        }
        // Some native recordings have an ID3v1 tag after the last frame.
        if info.stream.total == 0 && self.available().starts_with(b"TAG") {
            const TAG_BYTES: usize = 128;
            self.fill(source, TAG_BYTES + 1)?;
            if self.available().len() == TAG_BYTES {
                return Ok(None);
            }
        }
        let header = info.stream.checked_header(self.available())?;
        let start = info.stream.position(header);
        if start != sample {
            return Err(invalid("FLAC frame timestamp skips or repeats samples"));
        }
        let next = start + u64::from(header.samples);
        if info.stream.total != 0 && next > info.stream.total {
            return Err(invalid(
                "FLAC block extends beyond the declared sample count",
            ));
        }
        // If no maximum was recorded, increase the window geometrically on incomplete fields.
        // A native playback window is limited to the 24-bit recorded frame-size range.
        let limit = if info.largest == 0 {
            MAX_ENCODED
        } else {
            info.largest
        };
        loop {
            match decode_prefix(self.available(), header, 0, 0) {
                Ok((samples, used)) => {
                    if used > limit {
                        return Err(invalid(
                            "FLAC frame exceeds the declared maximum frame size",
                        ));
                    }
                    self.consume(used)?;
                    self.hint = self.hint.max(used);
                    return Ok(Some((header, samples)));
                }
                Err(error)
                    if error.kind() == ErrorKind::UnexpectedEof
                        && !self.eof
                        && self.available().len() < limit =>
                {
                    let wanted = (self.available().len() * 2).max(self.hint).min(limit);
                    self.fill(source, wanted)?;
                }
                Err(error) => return Err(error),
            }
        }
    }

    /// Find a candidate header after a byte seek.
    /// Decode and CRC checks still apply when playing it.
    pub fn find<R: Read + Seek>(
        &mut self,
        source: &mut R,
        info: Metadata,
        start: u64,
        end: u64,
    ) -> io::Result<Option<Boundary>> {
        self.seek(source, start)?;
        while self.offset < end {
            // Seek probes can stop on any byte. Retain enough bytes to recognize a split header.
            if self.available().len() < MAX_HEADER {
                self.fill(source, self.hint.max(MAX_HEADER * 2))?;
            }
            let data = self.available();
            let Some(skip) = data.iter().position(is_sync_byte) else {
                if data.is_empty() {
                    break;
                }
                self.consume(data.len())?;
                continue;
            };
            if skip != 0 {
                self.consume(skip)?;
                continue;
            }
            if let Ok(header) = info.stream.checked_header(data) {
                let sample = info.stream.position(header);
                if info.stream.total == 0 || sample < info.stream.total {
                    return Ok(Some(Boundary {
                        offset: self.offset,
                        sample,
                    }));
                }
            }
            // The next candidate can start one byte after a false sync.
            self.consume(1)?;
        }
        return Ok(None);
    }
}
