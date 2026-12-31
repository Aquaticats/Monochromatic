// SPDX-License-Identifier: LGPL-3.0-or-later
//! Stateful native FLAC playback over an existing source handle.
//! Ported on 2026-12-31 from FFmpeg n9.1 `libavformat/flacdec.c`,
//! copyright (c) 2001 Fabrice Bellard.
//! Checked frame numbers supply sample positions for both indexed and unindexed seeks.

/// What:
/// combine checked native file headers and the reusable compressed-byte window.
/// Why:
/// both players follow the same route from a probed file to sample-exact playback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type Metadata, type Boundary, read } from "./flac_metadata";
/// import { Window } from "./flac_window";
/// ```
use super::{
    bits::invalid,
    metadata::{
        self,
        Boundary,
        Metadata,
    },
    window::Window,
};
/// What:
/// the generic input can be a file,
/// held reader or another seekable source.
/// Why:
/// failed probes must return the original handle with its original position.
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
/// either a verified FLAC recording or the input to try with another reader.
/// Why:
/// a signature alone cannot establish that the first audio block is playable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FlacProbe<R> = { ready: FlacPlayback<R> } | { other: R };
/// ```
pub enum FlacProbe<R> {
    /// The first block has already passed both checksums.
    Ready(FlacPlayback<R>),
    /// No playback claim was made.
    /// The caller still owns the original bytes.
    Other(R),
}

/// One playback cursor and at most one decoded block of samples.
pub struct FlacPlayback<R> {
    /// The same source passed to the probe.
    input: R,
    /// Track timing and optional seek-table location.
    info: Metadata,
    /// Unconsumed input and the current absolute compressed position.
    window: Window,
    /// First sample of the following physical block.
    next: u64,
    /// First audible sample after a seek.
    wanted: u64,
    /// Verified audio retained by the opening probe.
    first: Option<Vec<f32>>,
    /// Whether the declared count or a valid physical EOF has been reached.
    ended: bool,
}

/// Find a playable native stream without consuming a nonseekable input.
impl<R: Read + Seek> FlacProbe<R> {
    /// Check the native marker,
    /// metadata and first complete block without probing file length.
    ///
    /// # Errors
    ///
    /// Storage and seek errors propagate.
    /// Invalid or unsupported bytes rewind for fallback.
    pub fn open(
        mut input: R,
        seekable: bool,
    ) -> io::Result<Self> {
        if !seekable {
            return Ok(Self::Other(input));
        }
        // An embedded stream can start at a nonzero position.
        let origin = input.stream_position()?;
        match prepare(&mut input, origin) {
            Ok((info, window, first, next)) => {
                return Ok(Self::Ready(FlacPlayback {
                    input,
                    info,
                    window,
                    first: Some(first),
                    next,
                    wanted: 0,
                    ended: false,
                }));
            }
            Err(error)
                if matches!(
                    error.kind(),
                    ErrorKind::Unsupported | ErrorKind::InvalidData | ErrorKind::UnexpectedEof
                ) =>
            {
                input.seek(SeekFrom::Start(origin))?;
                return Ok(Self::Other(input));
            }
            Err(error) => return Err(error),
        }
    }
}

/// Borrow the input for the entire probe so any unsupported format remains recoverable.
fn prepare<R: Read + Seek>(
    input: &mut R,
    origin: u64,
) -> io::Result<(Metadata, Window, Vec<f32>, u64)> {
    let info = metadata::read(input, origin)?;
    let mut window = Window::new(info);
    let Some((header, first)) = window.frame(input, info, 0)? else {
        return Err(invalid("FLAC stream has no complete first frame"));
    };
    return Ok((info, window, first, u64::from(header.samples)));
}

/// Playback and sample-accurate seeks independent of a container decoder.
impl<R: Read + Seek> FlacPlayback<R> {
    /// Samples per second for each original channel.
    pub fn rate(&self) -> u32 {
        return self.info.stream.sample_rate;
    }

    /// Original number of interleaved samples per audio frame.
    pub fn channels(&self) -> u16 {
        return self.info.stream.channels;
    }

    /// What:
    /// Recover a missing duration once the source is completely available.
    /// Why:
    /// Reading the end while the file is held can stall first sound.
    /// Known totals and forward-only streams never need this operation.
    /// In TypeScript,
    /// `if (file.complete) duration ??= lastFrameEnd()`.
    pub fn recover_duration(&mut self) -> io::Result<()> {
        if self.info.stream.total == 0
            && let Some(frames) = self
                .info
                .stream
                .frames_in_file(&mut self.input, self.info.first)?
            && frames >= self.next
        {
            self.info.stream.total = frames;
        }
        return Ok(());
    }

    /// STREAMINFO duration or the last established frame boundary.
    /// Zero means the end is still unknown.
    pub fn duration_secs(&self) -> f64 {
        return self.info.stream.total as f64 / f64::from(self.rate());
    }

    /// Largest compressed packet declared by STREAMINFO,
    /// or zero when unknown.
    pub fn largest_packet_bytes(&self) -> u64 {
        return self.info.largest as u64;
    }

    /// Return one interleaved block.
    /// An empty vector always signals end of stream.
    ///
    /// # Errors
    ///
    /// Missing samples,
    /// corrupt frames and failed reads are errors even after a seek.
    pub fn next_chunk(&mut self) -> io::Result<Vec<f32>> {
        // The probe hands off the first frame once.
        if let Some(first) = self.first.take() {
            return Ok(first);
        }
        loop {
            if self.ended || (self.info.stream.total != 0 && self.next == self.info.stream.total) {
                return Ok(Vec::new());
            }
            let Some((header, mut samples)) =
                self.window.frame(&mut self.input, self.info, self.next)?
            else {
                // A pipe has no seekable tail. Its final validated packet is
                // sufficient to report the exact length after playback.
                self.info.stream.total = self.next;
                self.ended = true;
                return Ok(Vec::new());
            };
            let start = self.next;
            self.next += u64::from(header.samples);
            if self.next <= self.wanted {
                // A sparse index can land several complete blocks before the requested sound.
                continue;
            }
            let drop_frames = self.wanted.saturating_sub(start);
            if drop_frames > 0 {
                // The target is inside this one block, so this conversion is bounded.
                let skip = drop_frames as usize * usize::from(self.channels());
                samples.drain(..skip);
            }
            return Ok(samples);
        }
    }

    /// Locate the nearest preceding frame using a verified index entry or a byte search.
    /// This is the only path that may need the end of the source.
    fn anchor(
        &mut self,
        target: u64,
    ) -> io::Result<Boundary> {
        let first = Boundary {
            offset: self.info.first,
            sample: 0,
        };
        if target == 0
            || (self.info.stream.fixed_blocks && target < u64::from(self.info.stream.max_block))
        {
            return Ok(first);
        }
        let mut lower = first;
        let mut lower_verified = false;
        // A seek table entry is a hint. Check both its exact address and its sample number.
        if let Some(point) = self.info.seek_point(&mut self.input, target)?
            && point.offset < u64::MAX
            && let Some(found) =
                self.window
                    .find(&mut self.input, self.info, point.offset, point.offset + 1)?
            && found.sample == point.sample
        {
            // An indexed anchor is already near the target when it covers that sample.
            if found.sample == target {
                return Ok(found);
            }
            lower = found;
            lower_verified = true;
        }
        // Some readers can seek to known absolute positions but cannot report a length.
        let mut upper = match self.input.seek(SeekFrom::End(0)) {
            Ok(end) => end,
            Err(error) if error.kind() == ErrorKind::Unsupported => return Ok(lower),
            Err(error) => return Err(error),
        };
        // Keep a known preceding boundary. A trial can end inside a compressed frame.
        while upper.saturating_sub(lower.offset) > self.window.hint() as u64 {
            let trial = lower.offset + (upper - lower.offset) / 2;
            match self.window.find(&mut self.input, self.info, trial, upper)? {
                Some(found) if found.sample > lower.sample && found.sample <= target => {
                    lower = found;
                    lower_verified = true;
                    if lower.sample == target {
                        break;
                    }
                }
                // No suitable boundary in this half. Keep the prior lower bound.
                _ => upper = trial,
            }
        }
        // Only an unverified first-frame boundary needs one header check after the search.
        if !lower_verified
            && let Some(found) =
                self.window
                    .find(&mut self.input, self.info, lower.offset, lower.offset + 1)?
            && found.sample == lower.sample
        {
            lower = found;
        }
        return Ok(lower);
    }

    /// What:
    /// seek to the nearest whole audio frame,
    /// clamping to the available recording.
    /// Why:
    /// the same seconds-to-samples rule is used for the players' WAVE route.
    ///
    /// # Errors
    ///
    /// A drive error during positioning is returned to the caller.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const target = Math.max(0, Math.round(seconds * rate));
    /// ```
    pub fn seek_seconds(
        &mut self,
        seconds: f64,
    ) -> io::Result<()> {
        // Conversion saturates negative positions and NaN to zero.
        let wanted = (seconds * f64::from(self.rate())).round() as u64;
        let total = self.info.stream.total;
        if total != 0 && wanted >= total {
            self.first = None;
            self.ended = true;
            return Ok(());
        }
        let anchor = self.anchor(wanted)?;
        self.window.seek(&mut self.input, anchor.offset)?;
        self.first = None;
        self.ended = false;
        self.next = anchor.sample;
        self.wanted = wanted;
        return Ok(());
    }
}
