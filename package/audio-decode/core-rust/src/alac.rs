// SPDX-License-Identifier: LGPL-3.0-or-later
//! Apple Lossless Audio Codec (ALAC) packet decoding.
//! Rust adaptation on 2026-12-31 of FFmpeg n9.1 libavcodec/alac.c,
//! alac_data.c,
//! alac_data.h and alacdsp.c.
//! Copyright (c) 2005 David Hammerton.
//! Original licence LGPL-2.1-or-later.
//! The player supplies the stream configuration and one compressed packet at a time.
//! No decoder history crosses a packet boundary,
//! including after a seek.

#[path = "alac_bits.rs"]
mod bits;
#[path = "alac_cookie.rs"]
mod cookie;
#[path = "alac_prediction.rs"]
mod prediction;

use bits::Bits;
use cookie::Config;
use prediction::Predictor;
use std::io;

/// Distinguish malformed ALAC data from a drive error.
fn invalid(message: &'static str) -> io::Error {
    return io::Error::new(io::ErrorKind::InvalidData, message);
}

// ALAC syntax element tags from FFmpeg alac_data.h and Apple's ALACAudioTypes.h.
const MONO: u32 = 0;
const PAIR: u32 = 1;
const LOW_FREQUENCY: u32 = 3;
const DATA: u32 = 4;
const FILL: u32 = 6;
const END: u32 = 7;

/// What:
/// Stream parameters and scratch space for at most two decoded channels.
/// Why:
/// An ALAC element is either one channel or a pair.
/// Write its samples
/// straight into the interleaved result and reuse the planes for later elements.
/// In TypeScript,
/// `class Decoder { config; first: Int32Array; second: Int32Array }`.
pub struct Decoder {
    config: Config,
    first: Vec<i32>,
    second: Vec<i32>,
}

impl Decoder {
    /// Initialize from Apple's magic cookie,
    /// without allocating sample buffers yet.
    ///
    /// # Errors
    /// Reports inconsistent configuration fields or unsupported sizes and versions.
    pub fn open(cookie: &[u8]) -> io::Result<Self> {
        return Ok(Self {
            config: Config::parse(cookie)?,
            first: Vec::new(),
            second: Vec::new(),
        });
    }

    /// Output frames per second.
    pub fn rate(&self) -> u32 {
        return self.config.rate;
    }

    /// Number of samples per interleaved frame.
    pub fn channels(&self) -> u16 {
        return self.config.layout.len() as u16;
    }

    /// What:
    /// Decode one complete,
    /// independent ALAC packet to interleaved float samples.
    /// Why:
    /// The final element can declare fewer frames than the cookie maximum.
    /// All channels must report exactly the same length before any samples leave the decoder.
    ///
    /// # Errors
    /// Rejects truncated audio,
    /// unsupported syntax elements and conflicting channel counts.
    ///
    /// In TypeScript,
    /// `const samples = decoder.decode(packet)`.
    pub fn decode(
        &mut self,
        bytes: &[u8],
    ) -> io::Result<Vec<f32>> {
        let mut bits = Bits::new(bytes)?;
        let mut output = Vec::new();
        let mut coded = 0;
        loop {
            let tag = bits.take(3)?;
            match tag {
                MONO | PAIR | LOW_FREQUENCY => {
                    let width = if tag == PAIR { 2 } else { 1 };
                    let destinations = self
                        .config
                        .layout
                        .get(coded..coded + width)
                        .ok_or_else(|| return invalid("ALAC packet has too many channels"))?;
                    self.element(&mut bits, destinations, &mut output)?;
                    coded += width;
                }
                DATA | FILL => skip_metadata(&mut bits, tag)?,
                END => {
                    if coded != self.config.layout.len() {
                        return Err(invalid("ALAC packet ended before all channels arrived"));
                    }
                    return Ok(output);
                }
                _ => {
                    return Err(io::Error::new(
                        io::ErrorKind::Unsupported,
                        "Unsupported ALAC syntax element",
                    ));
                }
            }
        }
    }

    /// What:
    ///     Read the first audio element length without expanding any sample data.
    /// Why:
    ///     A Matroska packet can be shorter than the packet size in the cookie.
    ///     Seeking and duration probes need the actual count before decoding.
    ///     Full decoding verifies that all remaining channels agree with this count.
    ///
    /// # Errors
    /// Returns malformed headers,
    /// missing audio and unsupported syntax elements.
    ///
    /// In TypeScript,
    /// `return firstAudioElement(packet).frames;`
    pub fn packet_frames(
        &self,
        bytes: &[u8],
    ) -> io::Result<u32> {
        let mut bits = Bits::new(bytes)?;
        loop {
            let tag = bits.take(3)?;
            match tag {
                MONO | PAIR | LOW_FREQUENCY => {
                    let (_, frames) = self.audio_header(&mut bits)?;
                    return Ok(frames as u32);
                }
                DATA | FILL => skip_metadata(&mut bits, tag)?,
                END => return Err(invalid("ALAC packet contains no audio")),
                _ => {
                    return Err(io::Error::new(
                        io::ErrorKind::Unsupported,
                        "Unsupported ALAC syntax element",
                    ));
                }
            }
        }
    }

    /// Regular ALAC packets use the cookie size except for a final partial packet.
    pub(crate) fn max_packet_frames(&self) -> u32 {
        return self.config.frames as u32;
    }

    /// Validate the audio flags and length identically in probes and full decoding.
    fn audio_header(
        &self,
        bits: &mut Bits<'_>,
    ) -> io::Result<(u32, usize)> {
        // Four instance bits, twelve reserved zero bits, then four flags.
        let header = bits.take(20)?;
        if header & 0xfff0 != 0 {
            return Err(invalid("Reserved ALAC header bits are set"));
        }
        let frames = if header & 8 != 0 {
            bits.take(32)? as usize
        } else {
            self.config.frames
        };
        if frames == 0 || frames > self.config.frames {
            return Err(invalid(
                "ALAC frame count exceeds its configuration or is zero",
            ));
        }
        return Ok((header, frames));
    }

    /// One element header identifies a mono channel or stereo pair,
    /// a partial packet,
    /// any separately stored bytes,
    /// and a raw PCM escape.
    fn element(
        &mut self,
        bits: &mut Bits<'_>,
        destinations: &[usize],
        output: &mut Vec<f32>,
    ) -> io::Result<()> {
        let (header, frames) = self.audio_header(bits)?;
        let channels = self.config.layout.len();
        // Cookie bounds guarantee that frames * channels fits even on 32-bit players.
        if output.is_empty() {
            output.resize(frames * channels, 0.0);
        } else if output.len() != frames * channels {
            return Err(invalid("ALAC elements disagree on the number of frames"));
        }

        let depth = self.config.depth;
        let low = ((header >> 1) & 3) * u8::BITS;
        if low >= depth || low > u16::BITS {
            return Err(invalid("Invalid ALAC low-byte count"));
        }
        if header & 1 != 0 {
            // An escaped pair uses the original sample width, including for 32-bit PCM.
            for row in output.chunks_exact_mut(channels) {
                for &channel in destinations {
                    row[channel] = float(bits.signed(depth)?, depth);
                }
            }
            return Ok(());
        }

        let paired = destinations.len() == 2;
        let width = depth - low + u32::from(paired);
        if width > i32::BITS || self.config.rice_limit == 0 {
            return Err(invalid("Invalid ALAC compressed sample or Rice width"));
        }
        let shift = bits.take(8)?;
        // Apple's ALACDecoder.cpp reads the mixing weight as signed int8_t.
        let weight = bits.signed(8)?;
        if (weight != 0 && shift >= i32::BITS) || (!paired && (weight != 0 || shift != 0)) {
            return Err(invalid("Invalid ALAC channel mixing parameters"));
        }
        let mut first = Predictor::read(bits, &self.config)?;
        let mut second = if paired {
            Some(Predictor::read(bits, &self.config)?)
        } else {
            None
        };
        // Low bytes are interleaved before both residual planes but reattached
        // after reversing the stereo matrix. Save a cursor and skip over them.
        let mut extra = *bits;
        bits.skip(frames * destinations.len() * low as usize)?;
        self.first.resize(frames, 0);
        first.decode(bits, &self.config, width, &mut self.first)?;
        if let Some(predictor) = &mut second {
            self.second.resize(frames, 0);
            predictor.decode(bits, &self.config, width, &mut self.second)?;
            if weight != 0 {
                // FFmpeg alacdsp.c decorrelate_stereo reconstructs the right
                // channel first and adds the signed difference to get the left.
                for (left, right) in self.first.iter_mut().zip(&mut self.second) {
                    let difference = *right;
                    *right = left.wrapping_sub(difference.wrapping_mul(weight) >> shift);
                    *left = right.wrapping_add(difference);
                }
            }
        }
        if low == u8::BITS && !paired {
            extra.restore_bytes(&mut self.first)?;
        } else if low != 0 {
            // The compressed high part is now in ordinary channel order.
            for index in 0..frames {
                self.first[index] = (self.first[index] << low) | extra.take(low)? as i32;
                if paired {
                    self.second[index] = (self.second[index] << low) | extra.take(low)? as i32;
                }
            }
        }
        self.write_samples(destinations, output);
        return Ok(());
    }

    /// Specialize the two most common layouts so contiguous conversion can vectorize.
    fn write_samples(
        &self,
        destinations: &[usize],
        output: &mut [f32],
    ) {
        let depth = self.config.depth;
        let channels = self.config.layout.len();
        match (channels, destinations) {
            (1, _) => {
                for (sample, &first) in output.iter_mut().zip(&self.first) {
                    *sample = float(first, depth);
                }
            }
            (2, [0, 1]) => {
                for ((row, &left), &right) in output
                    .as_chunks_mut::<2>()
                    .0
                    .iter_mut()
                    .zip(&self.first)
                    .zip(&self.second)
                {
                    row[0] = float(left, depth);
                    row[1] = float(right, depth);
                }
            }
            _ => {
                for (index, row) in output.chunks_exact_mut(channels).enumerate() {
                    row[destinations[0]] = float(self.first[index], depth);
                    if let Some(&second) = destinations.get(1) {
                        row[second] = float(self.second[index], depth);
                    }
                }
            }
        }
    }
}

/// Left-align to the signed 32-bit PCM convention before converting to float.
/// This also drops the stereo prediction bit from narrower samples.
#[inline]
fn float(
    sample: i32,
    depth: u32,
) -> f32 {
    return (sample << (i32::BITS - depth)) as f32 / (1u32 << (i32::BITS - 1)) as f32;
}

/// Apple's data-stream and fill elements carry no sound.
/// Each extension field adds to a saturated count in the element header.
fn skip_metadata(
    bits: &mut Bits<'_>,
    tag: u32,
) -> io::Result<()> {
    let bytes = if tag == DATA {
        bits.skip(4)?;
        let aligned = bits.take(1)? != 0;
        let count = bits.take(8)?;
        let length = if count == u32::from(u8::MAX) {
            count + bits.take(8)?
        } else {
            count
        };
        if aligned {
            bits.align()?;
        }
        length
    } else {
        let count = bits.take(4)?;
        if count == 15 {
            count - 1 + bits.take(8)?
        } else {
            count
        }
    };
    return bits.skip(bytes as usize * u8::BITS as usize);
}

#[cfg(test)]
#[path = "alac_tests.rs"]
mod tests;
