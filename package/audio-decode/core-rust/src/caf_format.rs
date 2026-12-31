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
    ALaw,
    MuLaw,
    Flac {
        depth: u8,
        rate: u32,
    },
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
        let channels = match u16::try_from(word(data, 24)) {
            Ok(channels) => channels,
            Err(_) => return Err(invalid("CAF channel count overflow")),
        };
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
            b"alaw" | b"ulaw" => {
                format.frames == 1
                    && format.bytes == width
                    && matches!(format.bits, 0 | 8)
                    && u64::from(width) * u64::from(pcm::PACKET_FRAMES)
                        <= crate::mp4_playback::PACKET_LIMIT as u64
            }
            b"flac" => format.bytes == 0 && channels <= 8,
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

    /// A format-only read needs no audio decoder,
    /// transform history or packet sizes.
    pub fn details(
        &self,
        cookie: &[u8],
        first_frame: &[u8],
        total: u64,
    ) -> io::Result<Details> {
        let (codec, precision) = match &self.tag {
            b"lpcm" => ("PCM", Some(self.bits)),
            b"alaw" => ("A-law", Some(8)),
            b"ulaw" => ("µ-law", Some(8)),
            b"ima4" => ("IMA ADPCM", Some(4)),
            b"aac " => ("AAC", None),
            b"flac" => {
                // Apple's FLAC cookie starts with a version, dfLa, then a
                // STREAMINFO block. FFmpeg can also omit the cookie entirely
                // when the frame itself supplies an explicit bit depth.
                let fallback = if cookie.is_empty() {
                    0
                } else {
                    if cookie.len() < 50
                        || cookie[0] != 0
                        || &cookie[4..8] != b"dfLa"
                        || cookie[8] != 0
                        || word(cookie, 12) & 0x7fff_ffff != 34
                    {
                        return Err(invalid("invalid CAF FLAC configuration"));
                    }
                    let info = crate::flac::StreamInfo::read(&cookie[16..50])?;
                    if info.sample_rate != self.rate || info.channels != self.channels {
                        return Err(invalid("CAF FLAC STREAMINFO differs from its description"));
                    }
                    info.bits_per_sample
                };
                let header = crate::flac::frame_header(first_frame, fallback)?;
                if u16::from(header.channels) != self.channels
                    || !matches!(header.sample_rate, 0) && header.sample_rate != self.rate
                {
                    return Err(invalid("CAF FLAC frame has a different layout"));
                }
                ("FLAC", Some(u32::from(header.bits_per_sample)))
            }
            b"alac" => {
                // The legacy cookie adds a 12-byte frma atom and an alac full atom.
                let config = if cookie.get(4..8) == Some(b"frma") {
                    24
                } else if cookie.get(4..8) == Some(b"alac") {
                    12
                } else {
                    0
                };
                let Some(&depth) = cookie.get(config + 5) else {
                    return Err(invalid("missing CAF ALAC depth"));
                };
                if word(cookie, config) != self.frames {
                    return Err(invalid("CAF ALAC frame length mismatch"));
                }
                ("ALAC", Some(u32::from(depth)))
            }
            _ => return Err(invalid("unsupported CAF codec")),
        };
        return Ok(Details {
            codec,
            rate: self.rate,
            channels: self.channels,
            bits_per_sample: precision,
            is_float: self.tag == *b"lpcm" && self.flags & 1 != 0,
            duration_secs: total as f64 / f64::from(self.rate),
        });
    }

    /// Construct only the decoder selected for playback.
    pub fn open(
        &self,
        cookie: &[u8],
        details: &Details,
    ) -> io::Result<Decoder> {
        return match &self.tag {
            b"lpcm" => Ok(Decoder::Pcm {
                little: self.flags & 2 != 0,
                float: self.flags & 1 != 0,
                bits: self.bits,
            }),
            b"alaw" => Ok(Decoder::ALaw),
            b"ulaw" => Ok(Decoder::MuLaw),
            b"ima4" => Ok(Decoder::Ima),
            b"flac" => Ok(Decoder::Flac {
                depth: details.bits_per_sample.expect("checked FLAC depth") as u8,
                rate: self.rate,
            }),
            b"alac" => {
                let alac = alac::Decoder::open(cookie)?;
                if alac.rate() != self.rate || alac.channels() != self.channels {
                    return Err(invalid("CAF ALAC cookie disagrees with the stream"));
                }
                Ok(Decoder::Alac(Box::new(alac)))
            }
            b"aac " => {
                let Some(config) = mp4::aac_descriptor(cookie)? else {
                    return Err(invalid("missing CAF AAC configuration"));
                };
                let decoder = aac::Decoder::open(config)?;
                if decoder.rate() != self.rate
                    || decoder.channels() != self.channels
                    || decoder.packet_frames() != self.frames
                {
                    return Err(invalid("CAF AAC configuration disagrees with the stream"));
                }
                Ok(Decoder::Aac(Box::new(decoder)))
            }
            _ => Err(invalid("unsupported CAF codec")),
        };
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
            Self::ALaw => Ok(pcm::alaw(data)),
            Self::MuLaw => Ok(pcm::mulaw(data)),
            Self::Flac {
                depth,
                rate,
            } => {
                let header = crate::flac::frame_header(data, *depth)?;
                if u16::from(header.channels) != channels
                    || (header.sample_rate != 0 && header.sample_rate != *rate)
                {
                    return Err(invalid("CAF FLAC format changed between packets"));
                }
                crate::flac::decode_frame(data, *depth)
            }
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
                (false, 24, false) => Ok(pcm::integers(data, -1, signed24_big)),
                (false, 24, true) => Ok(pcm::integers(data, -1, signed24_little)),
                (false, 32, false) => Ok(pcm::integers(data, -1, signed32_big)),
                (false, 32, true) => Ok(pcm::integers(data, -1, signed32_little)),
                (true, 32, false) => pcm::floats(data, f32::from_be_bytes),
                (true, 32, true) => pcm::floats(data, f32::from_le_bytes),
                (true, 64, false) => pcm::floats(data, float64_big),
                (true, 64, true) => pcm::floats(data, float64_little),
                _ => Err(invalid("invalid CAF sample representation")),
            },
        };
    }
}

/// Read one three-byte big-endian integer,
/// sign-extended by its high byte.
fn signed24_big([a, b, c]: [u8; 3]) -> i64 {
    return i64::from(i32::from_be_bytes([a, b, c, 0]) >> 8);
}

/// Read one three-byte little-endian integer,
/// sign-extended by its high byte.
fn signed24_little([a, b, c]: [u8; 3]) -> i64 {
    return i64::from(i32::from_le_bytes([0, a, b, c]) >> 8);
}

/// Read one four-byte big-endian integer.
fn signed32_big(word: [u8; 4]) -> i64 {
    return i64::from(i32::from_be_bytes(word));
}

/// Read one four-byte little-endian integer.
fn signed32_little(word: [u8; 4]) -> i64 {
    return i64::from(i32::from_le_bytes(word));
}

/// Narrow one big-endian double-precision sample to the player's single precision.
fn float64_big(word: [u8; 8]) -> f32 {
    return f64::from_be_bytes(word) as f32;
}

/// Narrow one little-endian double-precision sample to the player's single precision.
fn float64_little(word: [u8; 8]) -> f32 {
    return f64::from_le_bytes(word) as f32;
}
