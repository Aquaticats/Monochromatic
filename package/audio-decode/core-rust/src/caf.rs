// SPDX-License-Identifier: LGPL-3.0-or-later
//! Read Core Audio Format (CAF) by signature,
//! independent of the filename.
//! Adapted from FFmpeg n9.1 libavformat/cafdec.c read_packet and read_seek,
//! copyright 2007 Justin Ruggles and 2009 Peter Ross.
//! The reader handles fixed-width PCM and QuickTime IMA blocks,
//! and AAC or
//! Apple Lossless packets whose lengths are stored separately.

#[path = "caf_format.rs"]
mod format;
#[path = "caf_header.rs"]
mod header;

/// What:
/// use the same unclaimed-input contract as WAVE and AIFF.
/// Why:
/// a file from a held source can already be cached when the format is identified.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Access, Opened, Track } from "./playback";
/// ```
use crate::playback::{
    Access,
    Opened,
    Track,
};
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// The audio format at the start of one CAF recording.
#[derive(Clone, Copy, Debug)]
pub struct Details {
    /// A human-readable codec name.
    pub codec: &'static str,
    /// Audio frames per second.
    pub rate: u32,
    /// Interleaved channels before mixing.
    pub channels: u16,
    /// Audible duration after excluding priming and remainder frames.
    pub duration_secs: f64,
    /// Stored precision when defined by the recording.
    pub bits_per_sample: Option<u32>,
    /// Whether that precision represents a floating-point sample.
    pub is_float: bool,
}

/// A malformed packet or description is distinct from a failing drive.
fn invalid(reason: &'static str) -> io::Error {
    return io::Error::new(ErrorKind::InvalidData, reason);
}

fn declined(error: &io::Error) -> bool {
    return matches!(
        error.kind(),
        ErrorKind::InvalidData | ErrorKind::Unsupported | ErrorKind::UnexpectedEof
    );
}

/// Read the fixed packet counts without decoding or parsing the seek index.
/// FLAC may require the first frame header.
/// Leave the source at the original position.
///
/// # Errors
///
/// Returns failures from accessing or restoring the file.
pub fn details(input: &mut (impl Read + Seek)) -> io::Result<Option<Details>> {
    let start = input.stream_position()?;
    let result = header::inspect(input, start);
    input.seek(SeekFrom::Start(start))?;
    return match result {
        Ok(parsed) => Ok(Some(parsed)),
        Err(error) if declined(&error) => Ok(None),
        Err(error) => Err(error),
    };
}

/// The logical position advances only after a full packet has been read.
pub struct Playback<R> {
    input: R,
    header: header::Header,
    next: u64,
    wanted: u64,
    retry: bool,
    data: Vec<u8>,
    first: Option<Vec<f32>>,
}

impl<R: Read + Seek> Playback<R> {
    /// Verify one audible block and retain the caller's original handle.
    pub(crate) fn probe(
        mut input: R,
        start: u64,
        access: Access,
    ) -> io::Result<Opened<R>> {
        let prepared = header::read(&mut input, start, access == Access::Complete);
        let reason = match prepared {
            Ok(header) => {
                let mut player = Box::new(Self {
                    input,
                    wanted: header.priming,
                    header,
                    next: 0,
                    retry: false,
                    data: Vec::new(),
                    first: None,
                });
                match player.next_chunk() {
                    Ok(samples) if !samples.is_empty() => {
                        player.first = Some(samples);
                        return Ok(Opened::Ready(Box::new(Track::Caf(player))));
                    }
                    Err(error) if !declined(&error) => return Err(error),
                    _ => {}
                }
                input = player.input;
                None
            }
            Err(error) => Some(error),
        };
        if let Some(error) = reason
            && !declined(&error)
        {
            return Err(error);
        }
        input.seek(SeekFrom::Start(start))?;
        return Ok(Opened::Other(input));
    }

    /// Original clock of the selected decoder.
    pub fn rate(&self) -> u32 {
        return self.header.details.rate;
    }
    /// Samples per interleaved frame.
    pub fn channels(&self) -> u16 {
        return self.header.details.channels;
    }
    /// Duration on the presentation clock.
    pub fn duration_secs(&self) -> f64 {
        return self.header.details.duration_secs;
    }
    /// Maximum bytes requested in one packet on a slow source.
    pub fn largest_packet_bytes(&self) -> u64 {
        return self.header.largest;
    }

    /// Decode one complete block and discard only inaudible frames.
    ///
    /// # Errors
    ///
    /// Returns invalid packet data,
    /// unsupported configurations or interrupted reads.
    pub fn next_chunk(&mut self) -> io::Result<Vec<f32>> {
        if let Some(first) = self.first.take() {
            return Ok(first);
        }
        while self.next < self.header.total {
            let start = self.next;
            let (offset, length, frames) = self.header.packet(start)?;
            if self.retry {
                self.input.seek(SeekFrom::Start(offset))?;
            }
            self.retry = true;
            self.data.resize(length, 0);
            self.input.read_exact(&mut self.data)?;
            let channels = self.channels();
            let mut samples = self.header.decoder.decode(&self.data, channels)?;
            let valid = frames.min(self.header.total - start);
            let width = usize::from(channels);
            if samples.len() / width < valid as usize
                || (matches!(self.header.decoder, format::Decoder::Flac { .. })
                    && samples.len() / width != frames as usize)
            {
                return Err(invalid("short CAF audio packet"));
            }
            self.next += valid;
            self.retry = false;
            let trim = self.wanted.saturating_sub(start);
            if trim >= valid {
                continue;
            }
            samples.truncate(valid as usize * width);
            if trim != 0 {
                samples.drain(..trim as usize * width);
            }
            return Ok(samples);
        }
        return Ok(Vec::new());
    }

    /// Seek to an arbitrary output sample using checked packet positions.
    ///
    /// # Errors
    ///
    /// Returns invalid times and underlying seek failures.
    pub fn seek_seconds(
        &mut self,
        seconds: f64,
    ) -> io::Result<()> {
        if !seconds.is_finite() {
            return Err(io::Error::new(
                ErrorKind::InvalidInput,
                "non-finite CAF seek",
            ));
        }
        let frame = (seconds * f64::from(self.rate())).round() as u64;
        let wanted = frame
            .saturating_add(self.header.priming)
            .min(self.header.total);
        let mut start = wanted;
        if wanted < self.header.total {
            start = self.header.anchor(start);
            if let format::Decoder::Aac(decoder) = &self.header.decoder {
                start = start.saturating_sub(decoder.seek_history_frames());
            }
            let (offset, _, _) = self.header.packet(start)?;
            self.retry = true;
            self.input.seek(SeekFrom::Start(offset))?;
        }
        if let format::Decoder::Aac(decoder) = &mut self.header.decoder {
            decoder.reset();
        }
        self.first = None;
        self.wanted = wanted;
        self.next = start;
        self.retry = false;
        return Ok(());
    }
}

#[cfg(test)]
#[path = "caf_tests.rs"]
mod tests;
