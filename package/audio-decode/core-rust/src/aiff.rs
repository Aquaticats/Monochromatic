// SPDX-License-Identifier: LGPL-3.0-or-later
//! Stream AIFF and AIFF-C from the player's existing file handle.
//! Based on FFmpeg n9.1 libavformat/aiffdec.c aiff_read_packet,
//! copyright 2006 Patrick Guimond (LGPL 2.1 or later).
//! The IFF walker in aiff_header.rs stops once sound and format are known.
//! The sample rules in aiff_format.rs share PCM conversion with WAVE.

/// Use the same decoder selection and access policy as the other containers.
use crate::playback::{
    Access,
    Opened,
    Track,
};
use std::io::{
    self,
    Error,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// Sample-point interpretation,
/// compression identifiers and extended sample rates.
#[path = "aiff_format.rs"]
mod format;
/// Locate a bounded,
/// contiguous audio span inside FORM.
#[path = "aiff_header.rs"]
mod header;

/// What:
///     A primed,
///     seekable AIFF stream with a reusable input block.
/// Why:
///     A held file needs no end-of-file read to determine its duration.
///     Every sample frame is independent,
///     including A-law and mu-law.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Playback<R> = { source: R, next: number, first?: Float32Array, bytes: Uint8Array };
/// ```
pub struct Playback<R> {
    /// Only this handle is used from probing through EOF.
    source: R,
    /// Includes the absolute start,
    /// exact frame count and checked storage width.
    header: header::Header,
    /// One complete input packet,
    /// reused across seeks.
    bytes: Vec<u8>,
    /// Frames in a full packet.
    block: u32,
    /// First audible packet,
    /// delivered once unless superseded by a seek.
    first: Option<Vec<f32>>,
    /// The next frame to read from the handle.
    next: u32,
    /// A partial read or failed seek may have moved the device cursor.
    reposition: bool,
}

/// Playback operations on the same source for held and complete inputs.
impl<R: Read + Seek> Playback<R> {
    /// Initialize the stream only after parsing and decoding the first block.
    /// An unsupported file remains available for another reader.
    pub(crate) fn probe(
        mut input: R,
        start: u64,
        access: Access,
    ) -> io::Result<Opened<R>> {
        let header = match header::read(&mut input, start, access == Access::Complete) {
            Ok(header) => header,
            Err(error) => return Self::recover(input, start, error),
        };
        // Match the previous player's packetization (Symphonia bf59f2e,
        // symphonia-format-riff/src/common.rs MAX_FRAMES_PER_PACKET).
        // As in WAVE, use at most one u16 block of encoded bytes, unless a single
        // multichannel frame already exceeds that size.
        const PACKET_FRAMES: u32 = 1152;
        let width = header.format.frame_bytes;
        let limit = (u32::from(u16::MAX) / width).max(1);
        let block = PACKET_FRAMES.min(limit).min(header.format.frames);
        let mut stream = Self {
            source: input,
            header,
            bytes: vec![0; (block * width) as usize],
            block,
            first: None,
            next: 0,
            reposition: false,
        };
        match stream.next_chunk() {
            Ok(first) => stream.first = Some(first),
            Err(error) => return Self::recover(stream.source, start, error),
        }
        return Ok(Opened::Ready(Box::new(Track::Aiff(stream))));
    }

    /// Return the original bytes on rejection and propagate cancellation and device errors.
    fn recover(
        mut input: R,
        start: u64,
        error: Error,
    ) -> io::Result<Opened<R>> {
        if !matches!(
            error.kind(),
            ErrorKind::InvalidData | ErrorKind::Unsupported | ErrorKind::UnexpectedEof
        ) {
            return Err(error);
        }
        input.seek(SeekFrom::Start(start))?;
        return Ok(Opened::Other(input));
    }

    /// Whole frames per second,
    /// rounded from the extended header value.
    pub fn rate(&self) -> u32 {
        return self.header.format.rate;
    }

    /// Samples per frame,
    /// preserved in file order.
    pub fn channels(&self) -> u16 {
        return self.header.format.channels;
    }

    /// Duration of valid audio,
    /// excluding SSND alignment bytes.
    pub fn duration_secs(&self) -> f64 {
        return f64::from(self.header.format.frames) / f64::from(self.rate());
    }

    /// Upper bound for the player's held-file read-ahead window.
    pub fn largest_packet_bytes(&self) -> u64 {
        return self.bytes.len() as u64;
    }

    /// Jump to the start of a validated frame,
    /// committing only after a successful seek.
    fn jump(
        &mut self,
        frame: u32,
    ) -> io::Result<()> {
        let offset = u64::from(frame) * u64::from(self.header.format.frame_bytes);
        self.reposition = true;
        self.source
            .seek(SeekFrom::Start(self.header.start + offset))?;
        self.next = frame;
        self.reposition = false;
        return Ok(());
    }

    /// Return exactly the requested position,
    /// rounded to the nearest frame and clamped at EOF.
    pub fn seek_seconds(
        &mut self,
        seconds: f64,
    ) -> io::Result<()> {
        if !seconds.is_finite() {
            return Err(Error::new(ErrorKind::InvalidInput, "non-finite AIFF seek"));
        }
        let frame = (seconds * f64::from(self.rate())).round() as u32;
        self.jump(frame.min(self.header.format.frames))?;
        self.first = None;
        return Ok(());
    }

    /// An empty vector marks clean EOF.
    /// A partial block never advances the logical position.
    pub fn next_chunk(&mut self) -> io::Result<Vec<f32>> {
        if let Some(first) = self.first.take() {
            return Ok(first);
        }
        let count = self.block.min(self.header.format.frames - self.next);
        if count == 0 {
            return Ok(Vec::new());
        }
        if self.reposition {
            self.jump(self.next)?;
        }
        self.reposition = true;
        let used = (count * self.header.format.frame_bytes) as usize;
        let buffer = &mut self.bytes[..used];
        self.source.read_exact(buffer)?;
        let decoded = self.header.format.decode(buffer)?;
        self.next += count;
        self.reposition = false;
        return Ok(decoded);
    }
}

/// Exercise real playback and recovery with independently built AIFF and AIFF-C chunks.
#[cfg(test)]
#[path = "aiff_tests.rs"]
mod tests;
