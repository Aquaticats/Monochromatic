// SPDX-License-Identifier: LGPL-3.0-or-later
//! The WAVE playback route shared by both players.
//! Packet sizing follows FFmpeg n9.1 `ff_pcm_default_packet_size` in `libavformat/pcm.c`,
//! copyright 2003 Fabrice Bellard,
//! LGPL 2.1 or later.
//! A playback probe also verifies that the first packet actually decodes.

/// What:
///     Reading and seeking operate on the caller's existing byte source.
/// Why:
///     The other player decoders must be able to use the same handle after a failed probe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ErrorKind, type Read, type Seek } from "io";
/// ```
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// The playback probe uses the ordinary WAVE reader with footer inspection disabled.
use super::{
    WaveReader,
    format::Encoding,
    header,
};

/// What:
///     The result owns either a playable stream or the original input,
///     never both.
/// Why:
///     Neither app has to reopen a file or lose bytes on the fallback path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WaveProbe<R> = { ready: WavePlayback<R> } | { other: R };
/// ```
pub enum WaveProbe<R> {
    /// A complete first block of audio is ready.
    Ready(WavePlayback<R>),
    /// The source can be handed directly to the next decoder.
    Other(R),
}

/// A WAVE stream whose first block was verified before selecting this decoder.
pub struct WavePlayback<R> {
    /// The source and its current position.
    reader: WaveReader<R>,
    /// First block,
    /// consumed exactly once or dropped on seek.
    first: Option<Vec<f32>>,
    /// Whole frames requested from the reader at a time.
    block: usize,
}

/// Probe a source before deciding which player decoder will own it.
impl<R: Read + Seek> WaveProbe<R> {
    /// A nonseekable input passes through untouched.
    /// Unsupported formats and
    /// incomplete headers rewind before fallback.
    /// Drive errors propagate.
    pub fn open(
        mut input: R,
        seekable: bool,
    ) -> io::Result<Self> {
        if !seekable {
            return Ok(Self::Other(input));
        }
        let origin = input.stream_position()?;
        // What: Match input errors separately from layouts another decoder might understand.
        // Why:  A failed read or cancellation must reach the player instead of triggering a retry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!supported) { input.seek(origin); return { other: input }; }
        // ```
        let parsed = match header::read_header(&mut input, origin, false) {
            Ok(found) if found.frames > 0 => found,
            Err(error)
                if !matches!(
                    error.kind(),
                    ErrorKind::Unsupported | ErrorKind::InvalidData | ErrorKind::UnexpectedEof
                ) =>
            {
                return Err(error);
            }
            _ => {
                input.seek(SeekFrom::Start(origin))?;
                return Ok(Self::Other(input));
            }
        };
        let mut reader = WaveReader::from_header(input, parsed);
        // FFmpeg's PCM_DEMUX_TARGET_FPS targets ten packets per second, rounding
        // the frame count down to a power of two before applying the reader's byte bound.
        const PACKETS_PER_SECOND: u32 = 10;
        let frames = (reader.rate() / PACKETS_PER_SECOND).max(1);
        let block = match reader.header.format.encoding {
            // A compressed block is the smallest independently decodable input.
            Encoding::Adpcm(layout) => usize::from(layout.frames),
            Encoding::ALaw | Encoding::MuLaw => {
                (crate::pcm::PACKET_FRAMES as usize).min(reader.block_limit())
            }
            _ => (1_usize << frames.ilog2()).min(reader.block_limit()),
        };
        let first = Some(reader.read_frames(block)?);
        return Ok(Self::Ready(WavePlayback {
            reader,
            first,
            block,
        }));
    }
}

/// Playback in the original sample rate and channel order.
impl<R: Read + Seek> WavePlayback<R> {
    /// Access the checked header fields without changing the stream's position.
    pub fn reader(&self) -> &WaveReader<R> {
        return &self.reader;
    }

    /// Exact duration of the PCM data on the source clock.
    pub fn duration_secs(&self) -> f64 {
        return self.reader.frames() as f64 / f64::from(self.reader.rate());
    }

    /// Upper bound used by the desktop player to avoid blocking on a slow drive.
    pub fn largest_packet_bytes(&self) -> u64 {
        let format = &self.reader.header.format;
        return self.block as u64 * u64::from(format.frame_bytes) / format.frames_per_block();
    }

    /// Deliver the checked first packet once,
    /// then read fresh blocks until EOF.
    pub fn next_chunk(&mut self) -> io::Result<Vec<f32>> {
        if let Some(first) = self.first.take() {
            return Ok(first);
        }
        return self.reader.read_frames(self.block);
    }

    /// Seek to the nearest whole frame using the same rounding as the players' place_of.
    /// Floating point casts to u64 map negative values and NaN to the start.
    pub fn seek_seconds(
        &mut self,
        seconds: f64,
    ) -> io::Result<()> {
        let frame = (seconds * f64::from(self.reader.rate())).round() as u64;
        self.reader.seek_to_frame(frame)?;
        self.first = None;
        return Ok(());
    }
}
