// SPDX-License-Identifier: LGPL-3.0-or-later
//! MPEG audio packets extracted by MP4 and Matroska.
//! Unlike raw files the container supplies timestamps,
//! encoder delay and
//! padding.
//! Decode every coded frame,
//! including those omitted by a seek.
//! The packet boundary checks share the Layer III parser with mp3_frames.

/// What:
/// validate compressed frame size and side-information offsets before decoding.
/// Why:
/// the decoder accepts the bit reservoir separately from the side information.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parse, sideStart, mainStart } from "./mp3_frames";
/// ```
use super::frames;
#[path = "mp3_packet_history.rs"]
mod restart;
use rusty_mp3::{
    Mp3Decode,
    header::FrameHeader,
    layer12::{
        Layer,
        Layer12Decode,
        Layer12Header,
    },
};
use std::io::{
    self,
    ErrorKind,
};

/// An invalid container packet must not be mistaken for end of playback.
fn invalid(reason: &'static str) -> io::Error {
    return io::Error::new(ErrorKind::InvalidData, reason);
}

/// The coding layer must remain stable,
/// even for variable-rate audio.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// Layer I and II share the subband decoder but have different synthesis timelines.
    Subband(Layer),
    /// Layer III can refer to compressed data from earlier packets.
    Layer3,
}

/// The full frame header is retained until decode.
enum Coding {
    Subband(Layer12Header),
    Layer3(FrameHeader),
}

/// What:
/// compressed bytes and their checked audio layout.
/// Why:
/// codecs can put multiple self-contained MPEG frames into one container packet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Frame = { data: Uint8Array, channels: number, rate: number, samples: number };
/// ```
struct Frame<'a> {
    data: &'a [u8],
    coding: Coding,
    rate: u32,
    channels: u16,
    samples: u64,
}

impl<'a> Frame<'a> {
    /// Split one complete frame,
    /// including any checksum word.
    fn take(bytes: &mut &'a [u8]) -> io::Result<Self> {
        let (mut frame, size) = Self::header(bytes)?;
        let (data, remainder) = bytes
            .split_at_checked(size)
            .ok_or_else(|| return invalid("truncated MPEG audio frame"))?;
        *bytes = remainder;
        frame.data = data;
        return Ok(frame);
    }

    /// Read just the header to validate a single-frame packet during a seek.
    fn header(bytes: &'a [u8]) -> io::Result<(Self, usize)> {
        let &prefix = bytes
            .first_chunk::<4>()
            .ok_or_else(|| return invalid("incomplete MPEG packet header"))?;
        let (coding, rate, channels, samples, size) = if let Some(header) = frames::parse(prefix) {
            let length = header.frame_size();
            let clock = header.sample_rate;
            let width = header.channel_mode.channels() as u16;
            let count = header.version.samples_per_frame() as u64;
            (Coding::Layer3(header), clock, width, count, length)
        } else {
            let header = Layer12Header::parse(prefix)
                .map_err(|error| return io::Error::new(ErrorKind::InvalidData, error))?;
            let length = header
                .frame_size()
                .ok_or_else(|| return invalid("free-format MPEG packet has no frame length"))?;
            let clock = header.sample_rate;
            let width = header.channels() as u16;
            let count = header.samples_per_frame() as u64;
            (Coding::Subband(header), clock, width, count, length)
        };
        return Ok((
            Self {
                data: bytes,
                coding,
                rate,
                channels,
                samples,
            },
            size,
        ));
    }

    /// A common identifier for verifying all frames in an access unit.
    fn kind(&self) -> Kind {
        return match &self.coding {
            Coding::Layer3(_) => Kind::Layer3,
            Coding::Subband(header) => Kind::Subband(header.layer),
        };
    }
}

/// Keep the large transforms off the stack and allocate only the selected one.
enum History {
    Layer3(Box<Mp3Decode>),
    Subband(Box<Layer12Decode>),
}

/// Decode already demultiplexed MPEG audio packets on a single sample clock.
pub struct PacketDecoder {
    rate: u32,
    channels: u16,
    kind: Option<Kind>,
    history: Option<History>,
    restart: restart::Restart,
}

impl PacketDecoder {
    /// Configure from the container's sample clock and channel layout.
    ///
    /// # Errors
    ///
    /// Rejects a missing clock or a layout beyond MPEG mono or stereo.
    pub fn new(
        rate: u32,
        channels: u16,
    ) -> io::Result<Self> {
        if rate == 0 || !matches!(channels, 1 | 2) {
            return Err(invalid("invalid MPEG audio output layout"));
        }
        return Ok(Self {
            rate,
            channels,
            kind: None,
            restart: restart::Restart::default(),
            history: None,
        });
    }

    /// Infer the clock when a container omits or approximates the layout.
    ///
    /// # Errors
    ///
    /// The packet must start with a complete MPEG frame.
    pub fn from_packet(mut packet: &[u8]) -> io::Result<Self> {
        let frame = Frame::take(&mut packet)?;
        return Ok(Self {
            rate: frame.rate,
            channels: frame.channels,
            kind: Some(frame.kind()),
            restart: restart::Restart::from_frame(&frame),
            history: None,
        });
    }

    /// Original sample clock before any device resampling.
    pub fn rate(&self) -> u32 {
        return self.rate;
    }
    /// Interleaved output width.
    pub fn channels(&self) -> u16 {
        return self.channels;
    }

    /// Validate audio shape before the next frame mutates decoder state.
    fn check(
        &self,
        frame: &Frame<'_>,
        kind: Option<Kind>,
    ) -> io::Result<()> {
        if frame.rate != self.rate
            || frame.channels != self.channels
            || kind.is_some_and(|value| return value != frame.kind())
        {
            return Err(invalid("MPEG packet layout changed within a track"));
        }
        return Ok(());
    }

    /// Sample frames in a packet before container trims.
    /// No history is advanced.
    ///
    /// # Errors
    ///
    /// Returns incomplete packets and layout changes as invalid input.
    pub fn frames(
        &self,
        mut packet: &[u8],
    ) -> io::Result<u64> {
        let mut count = 0_u64;
        let mut kind = self.kind;
        loop {
            let frame = Frame::take(&mut packet)?;
            self.check(&frame, kind)?;
            kind = Some(frame.kind());
            count = count
                .checked_add(frame.samples)
                .ok_or_else(|| return invalid("MPEG sample count overflow"))?;
            if packet.is_empty() {
                return Ok(count);
            }
        }
    }

    /// Decode one frame.
    /// A Layer III frame lacking reservoir history still
    /// deposits its bytes for subsequent frames,
    /// including during a seek.
    fn one(
        &mut self,
        frame: &Frame<'_>,
    ) -> io::Result<Vec<f32>> {
        self.check(frame, self.kind)?;
        self.kind = Some(frame.kind());
        if self.restart.synthesis == 0 {
            self.restart = restart::Restart::from_frame(frame);
        }
        let history = self.history.get_or_insert_with(|| {
            return match frame.coding {
                Coding::Layer3(_) => History::Layer3(Box::default()),
                Coding::Subband(_) => History::Subband(Box::default()),
            };
        });
        let decoded = match (history, &frame.coding) {
            (History::Layer3(decoder), Coding::Layer3(header)) => {
                let start = frames::main_start(header);
                let side = &frame.data[frames::side_start(header)..start];
                self.restart
                    .reservoir
                    .decode(decoder, header, side, &frame.data[start..])
            }
            (History::Subband(decoder), Coding::Subband(header)) => {
                decoder.try_decode_frame(header, frame.data)
            }
            _ => return Err(invalid("incompatible MPEG packet history")),
        };
        return decoded.map_err(|error| return io::Error::new(ErrorKind::InvalidData, error));
    }

    /// Apply trims in sample frames per channel across all frames in one packet.
    /// A fully trimmed packet contributes synthesis and reservoir history.
    ///
    /// # Errors
    ///
    /// Returns invalid headers,
    /// layout changes and decoder failures.
    pub fn decode(
        &mut self,
        mut packet: &[u8],
        trim_start: u64,
        trim_end: u64,
    ) -> io::Result<Vec<f32>> {
        let first = Frame::take(&mut packet)?;
        let mut output = self.one(&first)?;
        while !packet.is_empty() {
            let next = Frame::take(&mut packet)?;
            output.extend(self.one(&next)?);
        }
        let width = usize::from(self.channels);
        let count = output.len() / width;
        let after = count.saturating_sub(usize::try_from(trim_end).unwrap_or(usize::MAX));
        let before = after.min(usize::try_from(trim_start).unwrap_or(usize::MAX));
        output.truncate(after * width);
        if before != 0 {
            output.drain(..before * width);
        }
        return Ok(output);
    }

    /// Drop the reservoir and synthesis state after repositioning the container.
    pub fn reset(&mut self) {
        self.history = None;
        self.restart.reservoir = super::seek::Reservoir::default();
    }
}
