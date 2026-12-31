// SPDX-License-Identifier: LGPL-3.0-or-later
//! Identify packet boundaries for AAC in the Audio Data Transport Stream (ADTS)
//! and MPEG layers I and II.
//! Rust adaptation of FFmpeg n9.1 libavformat/aacdec.c
//! (copyright 2008 Michael Niedermayer and 2009 Robert Swain) and
//! libavcodec/adts_header.c (copyright 2003 Fabrice Bellard and Michael Niedermayer,
//! 2009 Alex Converse).
//! The imported decoders supply the bit field parsers.

/// What:
/// retain the codec header until its complete payload has arrived.
/// Why:
/// a repeated MPEG header can change bitrate or padding on any packet.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseAdts, parseLayer12Header } from "audio-codecs";
/// ```
use rusty_aac_decoder::{
    adts_raw_blocks,
    config,
    is_adts,
    parse_adts,
};
use rusty_mp3::layer12::{
    Layer,
    Layer12Header,
};

use super::{
    Codec,
    Details,
};
/// What:
/// share tag skipping with Layer III,
/// and the AAC output clock with MP4.
/// Why:
/// a raw recording can start with a metadata tag even when it has no file extension.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { firstAfterId3 } from "./mp3";
/// ```
use crate::{
    aac,
    mp3,
};
use std::io::{
    self,
    BufReader,
    Read,
    Seek,
};

/// Layer I/II headers end after the sync word and two descriptor bytes.
const MPEG_PREFIX: usize = 4;
/// ADTS adds the length,
/// buffer fullness and block count before any optional checksum.
const ADTS_PREFIX: usize = 7;
/// ADTS frame_length is thirteen bits including the header and any CRC.
/// The MPEG audio bitrate tables never exceed this limit.
pub(super) const MAX_BYTES: usize = (1 << 13) - 1;

/// What:
/// the compressed packet's header,
/// bounded length,
/// and decoding parameters.
/// Why:
/// MPEG decoders take the complete packet,
/// while the AAC decoder takes only its payload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Packet = { prefix: Uint8Array, bytes: number, encoding: Adts | Layer12 };
/// ```
pub(super) struct Header {
    /// Bytes consumed while inspecting the packet.
    prefix: [u8; ADTS_PREFIX],
    /// Bytes from the sync word to the next frame.
    pub bytes: usize,
    /// Decoder parameters parsed once,
    /// before reading the body.
    pub encoding: Encoding,
}

/// What:
/// only ADTS has separate raw AAC configuration and a transport header.
/// Why:
/// passing the header to the raw decoder can misinterpret it as audio data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Encoding = { asc: Uint8Array, skip: number } | MpegHeader;
/// ```
pub(super) enum Encoding {
    /// Two-byte AudioSpecificConfig and payload offset for one raw access unit.
    Adts {
        asc: [u8; 2],
        skip: usize,
        rate: u32,
        channels: u16,
    },
    /// One MPEG sound frame with its own bitrate and optional slot padding.
    Layer(Layer12Header),
}

impl Header {
    /// Read the fixed part only.
    /// A caller may reopen an unrecognized payload elsewhere.
    pub fn read<R: Read + Seek>(
        input: &mut R,
        offset: u64,
    ) -> io::Result<Option<(u64, Self)>> {
        let (start, first) = mp3::first_after_id3(input, offset)?;
        let mut prefix = [0; ADTS_PREFIX];
        prefix[..MPEG_PREFIX].copy_from_slice(&first);
        if is_adts(&first) {
            input.read_exact(&mut prefix[MPEG_PREFIX..])?;
        }
        return Ok(Self::parse(&prefix).map(|header| return (start, header)));
    }

    /// Validate the size before allocating packet storage or indexing past a checksum.
    fn parse(prefix: &[u8]) -> Option<Self> {
        let &first = prefix.first_chunk::<MPEG_PREFIX>()?;
        if is_adts(&first) {
            let &fixed = prefix.first_chunk::<ADTS_PREFIX>()?;
            let parsed = parse_adts(&fixed).ok()?;
            // The previous transport reader handles one AAC block per header.
            // An escape layout requires a program configuration element and cannot
            // be represented by this two-byte AudioSpecificConfig.
            if parsed.object_type != config::aot::AAC_LC
                || adts_raw_blocks(&fixed) != 0
                || parsed.channels == 0
                || parsed.frame_length <= parsed.header_len
            {
                return None;
            }
            let channels = config::channels_for_config(parsed.channels as u8) as u16;
            let frequency = u16::from((fixed[2] >> 2) & 15);
            let asc =
                ((u16::from(parsed.object_type) << 11) | (frequency << 7) | (parsed.channels << 3))
                    .to_be_bytes();
            return Some(Self {
                prefix: fixed,
                bytes: parsed.frame_length,
                encoding: Encoding::Adts {
                    asc,
                    skip: parsed.header_len,
                    rate: parsed.sample_rate,
                    channels,
                },
            });
        }
        // A free-format frame has no size in the header. Leave those inputs unclaimed.
        let parsed = Layer12Header::parse(first).ok()?;
        let bytes = parsed.frame_size()?;
        if !(MPEG_PREFIX + 1..=MAX_BYTES).contains(&bytes) {
            return None;
        }
        let mut fixed = [0; ADTS_PREFIX];
        fixed[..MPEG_PREFIX].copy_from_slice(&first);
        return Some(Self {
            prefix: fixed,
            bytes,
            encoding: Encoding::Layer(parsed),
        });
    }

    /// Vary packet length and joint stereo mode without changing the output shape.
    pub fn compatible(
        &self,
        other: &Self,
    ) -> bool {
        return match (&self.encoding, &other.encoding) {
            (
                Encoding::Adts {
                    asc: a,
                    ..
                },
                Encoding::Adts {
                    asc: b,
                    ..
                },
            ) => a == b,
            (Encoding::Layer(a), Encoding::Layer(b)) => {
                a.same_stream(b) && a.channels() == b.channels()
            }
            _ => false,
        };
    }

    /// One packet's output size,
    /// counted per channel.
    pub fn samples(&self) -> u64 {
        return match &self.encoding {
            Encoding::Adts {
                ..
            } => aac::CORE_FRAMES as u64,
            Encoding::Layer(header) => header.samples_per_frame() as u64,
        };
    }

    /// The checksum itself is read as part of the remaining data.
    fn prefix_len(&self) -> usize {
        return if matches!(self.encoding, Encoding::Adts { .. }) {
            ADTS_PREFIX
        } else {
            MPEG_PREFIX
        };
    }

    /// Reuse the encoded block allocation regardless of bitrate changes.
    pub fn finish(
        &self,
        input: &mut impl Read,
        data: &mut Vec<u8>,
    ) -> io::Result<()> {
        let filled = self.prefix_len();
        data.resize(self.bytes, 0);
        data[..filled].copy_from_slice(&self.prefix[..filled]);
        return input.read_exact(&mut data[filled..]);
    }

    /// The first ADTS header has already passed the decoder's full parser.
    /// Compare the repeated fields in one word to count buffered packets
    /// without building another AudioSpecificConfig for each one.
    fn next_length(
        &self,
        prefix: &[u8],
    ) -> Option<usize> {
        if matches!(self.encoding, Encoding::Adts { .. }) {
            let header = prefix.first_chunk::<ADTS_PREFIX>()?;
            // Match the sync word, layer, profile, rate and channel configuration.
            // Ignore MPEG version, CRC presence, the private bit and copyright flags.
            const STREAM_FIELDS: u32 = u32::from_be_bytes([0xff, 0xf6, 0xfd, 0xc0]);
            let first = u32::from_be_bytes(*self.prefix.first_chunk().expect("leading ADTS word"));
            let next = u32::from_be_bytes(*header.first_chunk().expect("repeated ADTS word"));
            if (first ^ next) & STREAM_FIELDS != 0 || adts_raw_blocks(header) != 0 {
                return None;
            }
            // The thirteen-bit frame length begins at the last two bits of byte 3.
            let word = u32::from_be_bytes([0, header[3], header[4], header[5]]);
            let bytes = (word as usize >> 5) & MAX_BYTES;
            let crc = if header[1] & 1 == 0 {
                size_of::<u16>()
            } else {
                0
            };
            return (bytes > ADTS_PREFIX + crc).then_some(bytes);
        }
        let next = Self::parse(prefix)?;
        return self.compatible(&next).then_some(next.bytes);
    }

    /// Use only headers already buffered by the initial read.
    /// This is exact for
    /// the buffered file and an estimate,
    /// never a decode boundary,
    /// for longer files.
    pub fn details<R>(
        &self,
        input: &BufReader<R>,
        length: Option<u64>,
        mut remember: impl FnMut(u64),
    ) -> Details {
        let (codec, rate, channels) = match &self.encoding {
            Encoding::Adts {
                rate,
                channels,
                ..
            } => (Codec::Adts, *rate, *channels),
            Encoding::Layer(header) => {
                let layer = if header.layer == Layer::I {
                    Codec::Layer1
                } else {
                    Codec::Layer2
                };
                (layer, header.sample_rate, header.channels() as u16)
            }
        };
        let mut packets = 1_u64;
        let mut covered = self.bytes;
        let mut available = length.unwrap_or_default();
        while let Some(prefix) = input.buffer().get(covered - self.prefix_len()..) {
            if prefix.is_empty() {
                break;
            }
            if prefix.starts_with(b"TAG") || prefix.starts_with(b"APETAGEX") {
                available = covered as u64;
                break;
            }
            let Some(next) = self.next_length(prefix) else {
                break;
            };
            if next > prefix.len() {
                break;
            }
            remember(covered as u64);
            covered += next;
            packets += 1;
        }
        // A raw access unit cannot contribute a fraction of a packet.
        // This estimate never truncates playback. EOF supplies the exact count.
        let estimated_packets = (available as f64 / covered as f64 * packets as f64).round();
        let duration_secs = estimated_packets * self.samples() as f64 / f64::from(rate);
        return Details {
            codec,
            channels,
            rate,
            duration_secs,
        };
    }
}

/// Verify the buffered length scan against the full playback parser.
/// Change each bit alone,
/// then exercise every legal 13-bit length field
/// with and without the optional two-byte checksum,
/// including short frames.
#[test]
fn buffered_lengths_match_the_playback_parser() {
    let data = include_bytes!("../../../music-player/desktop-app/fixture/seek.aac");
    let first = Header::parse(data).expect("ADTS");
    let check = |bytes: &[u8]| {
        let expected = Header::parse(bytes)
            .filter(|other| return first.compatible(other))
            .map(|other| return other.bytes);
        assert_eq!(first.next_length(bytes), expected, "{bytes:?}");
    };
    for size in 0..ADTS_PREFIX {
        check(&first.prefix[..size]);
    }
    for index in 0..ADTS_PREFIX {
        for bit in 0..u8::BITS {
            let mut header = first.prefix;
            header[index] ^= 1 << bit;
            check(&header);
        }
    }
    for absent in [0, 1] {
        for bytes in 0..=MAX_BYTES {
            let mut header = first.prefix;
            header[1] = (header[1] & !1) | absent;
            header[3] = (header[3] & !3) | (bytes >> 11) as u8;
            header[4] = (bytes >> 3) as u8;
            header[5] = (header[5] & 31) | (bytes << 5) as u8;
            check(&header);
        }
    }
}
