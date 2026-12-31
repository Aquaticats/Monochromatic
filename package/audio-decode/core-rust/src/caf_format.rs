// SPDX-License-Identifier: LGPL-3.0-or-later
//! The Core Audio Format description specifies a byte order,
//! a packet size
//! and a fixed number of sample frames.
//! Compressed packets also need a cookie.
//! Ported from FFmpeg n9.1 libavformat/cafdec.c read_desc_chunk and read_kuki_chunk,
//! copyright 2007 Justin Ruggles and 2009 Peter Ross.

/// What:
/// retain the existing sample converters and packet decoders across containers.
/// Why:
/// a CAF packet must sound the same as the identical PCM,
/// ALAC or AAC in another file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { aac, alac, pcm, wave } from "audio-decode";
/// ```
use super::{
    Details,
    invalid,
};
use crate::{
    aac,
    alac,
    mp4,
    pcm,
    wave,
};
use std::io;

/// The same fixed-width records as in Apple's AudioStreamBasicDescription,
/// excluding its unused final reserved word.
pub(super) struct Format {
    pub rate: u32,
    pub channels: u16,
    pub frames: u32,
    pub bytes: u32,
    pub tag: [u8; 4],
    flags: u32,
    bits: u32,
}

/// Exactly one representation is active for a recording.
pub(super) enum Decoder {
    Pcm {
        little: bool,
        float: bool,
        bits: u32,
    },
    Ima,
    Alac(Box<alac::Decoder>),
    Aac(Box<aac::Decoder>),
}

/// The CAF descriptor words are big-endian even for little-endian sample data.
fn word(
    data: &[u8],
    index: usize,
) -> u32 {
    return u32::from_be_bytes(
        data[index..index + 4]
            .try_into()
            .expect("fixed description field"),
    );
}

impl Format {
    /// Validate channel count and integer sample clock before using them as divisors.
    pub fn read(data: &[u8; 32]) -> io::Result<Self> {
        let rate = f64::from_be_bytes(*data.first_chunk().expect("sample rate"));
        let channels = u16::try_from(word(data, 24))
            .map_err(|_| return invalid("CAF channel count overflow"))?;
        if rate <= 0.0 || rate != f64::from(rate as u32) || channels == 0 {
            return Err(invalid("invalid CAF audio clock or channel count"));
        }
        let format = Self {
            rate: rate as u32,
            channels,
            tag: data[8..12].try_into().expect("codec tag"),
            flags: word(data, 12),
            bytes: word(data, 16),
            frames: word(data, 20),
            bits: word(data, 28),
        };
        let width = u32::from(channels);
        let valid = match &format.tag {
            b"lpcm" => {
                format.frames == 1
                    && format.flags & !3 == 0
                    && (if format.flags & 1 == 0 {
                        matches!(format.bits, 16 | 24 | 32)
                    } else {
                        matches!(format.bits, 32 | 64)
                    })
                    && format.bytes == width * (format.bits / 8)
                    && u64::from(format.bytes) * u64::from(pcm::PACKET_FRAMES)
                        <= crate::mp4_playback::PACKET_LIMIT as u64
            }
            b"ima4" => channels <= 2 && format.frames == 64 && format.bytes == 34 * width,
            b"alac" | b"aac " => format.frames != 0 && format.bytes == 0,
            _ => false,
        };
        if !valid {
            return Err(invalid("unsupported CAF packet layout"));
        }
        return Ok(format);
    }

    /// The previous player groups uncompressed sample frames into identical PCM packets.
    pub fn block(&self) -> u32 {
        return if self.frames == 1 {
            pcm::PACKET_FRAMES
        } else {
            self.frames
        };
    }

    /// Open the decoder with the validated descriptor and cookie exactly once.
    pub fn open(
        &self,
        cookie: &[u8],
        total: u64,
    ) -> io::Result<(Details, Decoder)> {
        let (codec, precision, decoder) = match &self.tag {
            b"lpcm" => (
                "PCM",
                Some(self.bits),
                Decoder::Pcm {
                    little: self.flags & 2 != 0,
                    float: self.flags & 1 != 0,
                    bits: self.bits,
                },
            ),
            b"ima4" => ("IMA ADPCM", Some(4), Decoder::Ima),
            b"alac" => {
                let alac = alac::Decoder::open(cookie)?;
                if alac.rate() != self.rate || alac.channels() != self.channels {
                    return Err(invalid("CAF ALAC cookie disagrees with the stream"));
                }
                // The legacy cookie adds a 12-byte frma atom and an alac full atom.
                let config = if cookie.get(4..8) == Some(b"frma") {
                    24
                } else if cookie.get(4..8) == Some(b"alac") {
                    12
                } else {
                    0
                };
                let depth = *cookie
                    .get(config + 5)
                    .ok_or_else(|| return invalid("missing CAF ALAC depth"))?;
                if word(cookie, config) != self.frames {
                    return Err(invalid("CAF ALAC frame length mismatch"));
                }
                (
                    "ALAC",
                    Some(u32::from(depth)),
                    Decoder::Alac(Box::new(alac)),
                )
            }
            b"aac " => {
                let config = mp4::aac_descriptor(cookie)?
                    .ok_or_else(|| return invalid("missing CAF AAC configuration"))?;
                let decoder = aac::Decoder::open(config)?;
                if decoder.rate() != self.rate
                    || decoder.channels() != self.channels
                    || decoder.packet_frames() != self.frames
                {
                    return Err(invalid("CAF AAC configuration disagrees with the stream"));
                }
                ("AAC", None, Decoder::Aac(Box::new(decoder)))
            }
            _ => return Err(invalid("unsupported CAF codec")),
        };
        return Ok((
            Details {
                codec,
                rate: self.rate,
                channels: self.channels,
                bits_per_sample: precision,
                is_float: self.tag == *b"lpcm" && self.flags & 1 != 0,
                duration_secs: total as f64 / f64::from(self.rate),
            },
            decoder,
        ));
    }
}

impl Decoder {
    /// Decode one complete compressed packet or a bounded set of PCM sample frames.
    pub fn decode(
        &mut self,
        data: &[u8],
        channels: u16,
    ) -> io::Result<Vec<f32>> {
        return match self {
            Self::Ima => wave::quicktime(data, channels),
            Self::Alac(decoder) => decoder.decode(data),
            Self::Aac(decoder) => decoder.decode(data, 0, 0),
            Self::Pcm {
                little,
                float,
                bits,
            } => match (*float, *bits, *little) {
                (false, 16, false) => Ok(pcm::signed16(data, -1, i16::from_be_bytes)),
                (false, 16, true) => Ok(pcm::signed16(data, -1, i16::from_le_bytes)),
                (false, 24, false) => Ok(pcm::integers(data, -1, |[a, b, c]| {
                    return i64::from(i32::from_be_bytes([a, b, c, 0]) >> 8);
                })),
                (false, 24, true) => Ok(pcm::integers(data, -1, |[a, b, c]| {
                    return i64::from(i32::from_le_bytes([0, a, b, c]) >> 8);
                })),
                (false, 32, false) => Ok(pcm::integers(data, -1, |b| {
                    return i64::from(i32::from_be_bytes(b));
                })),
                (false, 32, true) => Ok(pcm::integers(data, -1, |b| {
                    return i64::from(i32::from_le_bytes(b));
                })),
                (true, 32, false) => pcm::floats(data, f32::from_be_bytes),
                (true, 32, true) => pcm::floats(data, f32::from_le_bytes),
                (true, 64, false) => pcm::floats(data, |b| return f64::from_be_bytes(b) as f32),
                (true, 64, true) => pcm::floats(data, |b| return f64::from_le_bytes(b) as f32),
                _ => Err(invalid("invalid CAF sample representation")),
            },
        };
    }
}
