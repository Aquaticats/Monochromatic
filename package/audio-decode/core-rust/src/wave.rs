// SPDX-License-Identifier: LGPL-3.0-or-later
//! Stream uncompressed audio from a seekable WAVE file.
//!
//! This Rust port follows FFmpeg n9.1 `wav_read_packet` in `libavformat/wavdec.c`
//! and `ff_pcm_read_seek` in `libavformat/pcm.c` (copyright 2001,
//! 2002 and 2003
//! Fabrice Bellard,
//! LGPL 2.1 or later).
//! It accepts a frame count from the caller,
//! reads only complete frames,
//! and seeks in frames without rounding via timestamps.
//!
//! `wave_format.rs` checks the sample encoding.
//! `wave_header.rs` locates the data.
//! `wave_pcm.rs` converts the samples.
//! `wave_tests.rs` exercises the public reader.

/// What:
///     Import the standard library's interfaces for byte input and positioning.
/// Why:
///     Both players supply their own source with their own cancellation and read-ahead policy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ErrorKind, type Read, type Seek } from "io";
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
///     The path attribute places this private module beside the reader's source file.
/// Why:
///     The format description is shared between the chunk parser and the PCM decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as format from "./wave_format";
/// ```
#[path = "wave_format.rs"]
mod format;
/// The RIFF walker leaves the source at the first audio frame.
#[path = "wave_header.rs"]
mod header;
/// Each supported sample encoding converts to interleaved f32 here.
#[path = "wave_pcm.rs"]
mod pcm;
/// Keep block sizes and source recovery consistent across both players.
#[path = "wave_playback.rs"]
mod playback;
/// Return either a playable stream or the original unconsumed input.
pub use playback::{
    WavePlayback,
    WaveProbe,
};

/// A seekable stream of interleaved PCM frames in the original channel order.
///
/// Supports a single data chunk in little-endian RIFF WAVE.
/// Integer samples can
/// be unsigned 8-bit or signed 16,
/// 24,
/// 32 or 64-bit.
/// IEEE float can be 32 or 64-bit.
/// Standard extensible subtypes support left-aligned integer precision.
/// Compressed audio,
/// RIFX,
/// RF64,
/// BW64 and Wave64 need a different reader.
///
/// What:
///     The generic parameter `R` is the concrete source owned by this reader.
/// Why:
///     A file,
///     a reader over held bytes and an in-memory test all use the same decode path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class WaveReader<R extends Read & Seek> { constructor(private source: R) {} }
/// ```
pub struct WaveReader<R> {
    /// Source of the header and all subsequent frames.
    source: R,
    /// Checked encoding and byte bounds used for reading and seeking.
    header: header::Header,
    /// Index of the next frame to return,
    /// counted from the start of the data.
    next: u64,
    /// A failed read or seek may have moved the source partway through a frame.
    reposition: bool,
    /// Reusable input buffer.
    /// Its size depends on the requested block,
    /// never the file length.
    bytes: Vec<u8>,
}

/// What:
///     These methods are available when the source supports reading and seeking.
/// Why:
///     Seeking skips metadata without allocating buffers for it and allows exact frame access.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface WaveReader<R extends Read & Seek> { readFrames(maxFrames: number): Float32Array }
/// ```
impl<R: Read + Seek> WaveReader<R> {
    /// Open a WAVE file at the current byte position.
    /// Use [`Self::try_open`] when another decoder will need the source on failure.
    pub fn open(reader: R) -> io::Result<Self> {
        // The error carries the source alongside the diagnostic. Keep only the diagnostic here.
        return Self::try_open(reader).map_err(|(_, error)| {
            return error;
        });
    }

    /// Open at the current position,
    /// returning the source with any error.
    /// On failure the source is restored to its original position.
    /// If obtaining
    /// or restoring that position fails,
    /// the source's seek error takes precedence.
    /// Unsupported containers and encodings report [`ErrorKind::Unsupported`].
    pub fn try_open(mut reader: R) -> Result<Self, (R, Error)> {
        // What: Match both outcomes explicitly so the owner gets the source back on error.
        // Why:  The player can then probe a different format on the same open file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const origin = reader.position();
        // try { return readHeader(reader, origin); }
        // catch (error) { reader.seek(origin); return [reader, error]; }
        // ```
        let origin = match reader.stream_position() {
            Ok(at) => at,
            Err(error) => return Err((reader, error)),
        };
        let header = match header::read_header(&mut reader, origin, true) {
            Ok(parsed) => parsed,
            Err(error) => {
                if let Err(rewind) = reader.seek(SeekFrom::Start(origin)) {
                    return Err((reader, rewind));
                }
                return Err((reader, error));
            }
        };
        return Ok(Self::from_header(reader, header));
    }

    /// Opening from a checked header needs no sample allocation or decoding.
    fn from_header(
        reader: R,
        header: header::Header,
    ) -> Self {
        return Self {
            source: reader,
            header,
            next: 0,
            reposition: false,
            bytes: Vec::new(),
        };
    }

    /// Borrow the underlying source for freshness and cancellation checks.
    /// The caller must leave its cursor unchanged.
    pub fn get_ref(&self) -> &R {
        return &self.source;
    }

    /// Frames per second before any player resampling.
    pub fn rate(&self) -> u32 {
        return self.header.format.rate;
    }

    /// Number of interleaved samples per audio frame.
    pub fn channels(&self) -> u16 {
        return self.header.format.channels;
    }

    /// Significant bits per sample.
    /// In extensible PCM the mask clears unused low bits.
    pub fn bits_per_sample(&self) -> u32 {
        let format = &self.header.format;
        let stored = u32::from(format.frame_bytes / format.channels) * u8::BITS;
        return stored - format.mask.trailing_zeros();
    }

    /// True for IEEE floating point samples,
    /// including extensible float subtypes.
    pub fn is_float(&self) -> bool {
        return matches!(
            self.header.format.encoding,
            format::Encoding::Float32 | format::Encoding::Float64
        );
    }

    /// PCM data bits per second,
    /// including any padding within a stored sample.
    pub fn bit_rate_bps(&self) -> u64 {
        let bytes = u64::from(self.header.format.frame_bytes) * u64::from(self.rate());
        return bytes * u64::from(u8::BITS);
    }

    /// Total frames declared by the data chunk,
    /// including any already read.
    pub fn frames(&self) -> u64 {
        return self.header.frames;
    }

    /// Position the next read at an exact frame.
    /// Seeking past the end lands at EOF.
    pub fn seek_to_frame(
        &mut self,
        frame: u64,
    ) -> io::Result<()> {
        let target = frame.min(self.frames());
        // The checked end of the data bounds the multiplication and the absolute offset.
        let offset = self.header.start + target * u64::from(self.header.format.frame_bytes);
        // Set this before a fallible operation. A failed seek does not commit the new frame.
        self.reposition = true;
        self.source.seek(SeekFrom::Start(offset))?;
        self.next = target;
        self.reposition = false;
        return Ok(());
    }

    /// The WAVE nBlockAlign field is a u16.
    /// A buffer the size of the widest legal
    /// block fits at least one frame for every format,
    /// even on a hostile size request.
    fn block_limit(&self) -> usize {
        return usize::from(u16::MAX) / usize::from(self.header.format.frame_bytes);
    }

    /// Decode up to `max_frames` whole frames.
    /// An empty vector means end of audio.
    /// A zero limit is invalid.
    /// Large requests return a bounded block and may be repeated.
    /// The next call retries at the same frame after a short read or conversion error.
    pub fn read_frames(
        &mut self,
        max_frames: usize,
    ) -> io::Result<Vec<f32>> {
        if max_frames == 0 {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                "request at least one WAVE frame",
            ));
        }
        if self.next == self.frames() {
            return Ok(Vec::new());
        }
        if self.reposition {
            self.seek_to_frame(self.next)?;
        }
        let width = usize::from(self.header.format.frame_bytes);
        let limit = max_frames.min(self.block_limit());
        let count = (self.frames() - self.next).min(limit as u64);
        self.bytes.resize(count as usize * width, 0);
        // What: read_exact keeps consuming short reads. A premature end is an error.
        // Why:  A truncated frame must never count as clean EOF or shift the channel order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.reposition = true;
        // this.source.readExactly(this.bytes);
        // const samples = decode(this.bytes, this.header.format);
        // ```
        self.reposition = true;
        self.source.read_exact(&mut self.bytes)?;
        let samples = pcm::decode(&self.bytes, &self.header.format)?;
        // Only complete successful blocks advance the logical position.
        self.next += count;
        self.reposition = false;
        return Ok(samples);
    }
}

/// Compile the fixture and format tests only in the test binary.
#[cfg(test)]
#[path = "wave_tests.rs"]
mod tests;
