// SPDX-License-Identifier: LGPL-3.0-or-later
//! Interpret Matroska audio CodecPrivate records and packet lengths.
//! Follow the Matroska codec mappings for A_FLAC,
//! A_AAC,
//! A_VORBIS and A_OPUS.
//! FLAC metadata offset follows FFmpeg n9.1 libavformat/matroskadec.c
//! matroska_parse_flac,
//! copyright 2003 to 2008 The FFmpeg Project,
//! LGPL 2.1 or later.

/// Malformed private data is distinct from a valid codec requiring another reader.
use super::elements::{
    invalid,
    unsupported,
};
/// All supported formats share an existing in-process decoder.
use crate::{
    aac,
    flac,
    ogg::{
        OpusHeader,
        Packet,
    },
    opus,
    vorbis,
};
/// ID bytes and packet bounds come from the same Opus parser used by Ogg.
use oxideav_opus::{
    MAX_AUDIO_PACKET_BYTES_PER_STREAM,
    OPUS_HEAD_MIN_LEN,
};
use std::io;

/// What:
///     A track owns exactly one decoder configuration.
///     Stateful decoders stay on the heap.
/// Why:
///     A Matroska file can interleave tracks in any order.
///     No packet from a secondary track
///     may enter the first track's synthesis overlap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Codec = OpusHeader | FlacStreamInfo | AacDecoder | VorbisDecoder;
/// ```
pub(super) enum Codec {
    /// The existing Opus playback path constructs the decoder from this header.
    Opus(OpusHeader),
    /// Matroska PCM stores a whole number of sample frames in each lace.
    Pcm(super::pcm::Pcm),
    /// Apple Lossless packets carry an explicit final packet length.
    Alac(Box<crate::alac::Decoder>),
    /// MPEG layers can use several frames per Matroska packet.
    Mpeg(Box<crate::mp3::PacketDecoder>, u32),
    /// FLAC frames include their own block length and either a block or sample number.
    Flac(flac::StreamInfo),
    /// AAC access units have a constant number of output frames at the declared rate.
    Aac(Box<aac::Decoder>),
    /// Vorbis output depends on the current and preceding transform windows.
    Vorbis(Box<vorbis::Decoder>),
}

/// Xiph length coding emits a byte of 255 for every complete group of 255 bytes.
fn length(bytes: &mut &[u8]) -> io::Result<usize> {
    let mut total = 0;
    while let Some((&value, rest)) = bytes.split_first() {
        *bytes = rest;
        total += usize::from(value);
        if total > rest.len() {
            return Err(invalid("Vorbis private header runs past CodecPrivate"));
        }
        if value != u8::MAX {
            return Ok(total);
        }
    }
    return Err(invalid("Unterminated Vorbis private header length"));
}

/// A_VORBIS stores the identification,
/// comment and setup packets in Xiph order.
fn open_vorbis(bytes: &[u8]) -> io::Result<vorbis::Decoder> {
    // As with block lacing, the count byte stores one less than the number of packets.
    let [2, payload @ ..] = bytes else {
        return Err(invalid("Expected three Vorbis headers in CodecPrivate"));
    };
    let mut body = payload;
    let identification = length(&mut body)?;
    let comment = length(&mut body)?;
    let Some((first, following)) = body.split_at_checked(identification) else {
        return Err(invalid("Truncated Vorbis identification packet"));
    };
    let Some((second, setup)) = following.split_at_checked(comment) else {
        return Err(invalid("Truncated Vorbis comment packet"));
    };
    return vorbis::Decoder::new(first, second, setup);
}

/// A_FLAC contains the signature and at least the mandatory STREAMINFO metadata block.
fn open_flac(bytes: &[u8]) -> io::Result<flac::StreamInfo> {
    // RFC 9639 sections 7 and 8.2 give the signature, block type and 34-byte size.
    let Some((signature, blocks)) = bytes.split_at_checked(b"fLaC".len()) else {
        return Err(invalid("Missing Matroska FLAC signature"));
    };
    let [kind, 0, 0, 34, metadata @ ..] = blocks else {
        return Err(invalid("Expected FLAC STREAMINFO in CodecPrivate"));
    };
    if signature != b"fLaC" || kind & 0x7f != 0 {
        return Err(invalid("Matroska FLAC does not start with STREAMINFO"));
    }
    let Some(info) = metadata.get(..34) else {
        return Err(invalid("Truncated Matroska FLAC STREAMINFO"));
    };
    return flac::StreamInfo::read(info);
}

/// Codec selection and timing derive from the same validated header.
impl Codec {
    /// A recognized name alone is insufficient to claim an unsupported profile.
    pub(super) fn open(
        id: &[u8],
        private: &[u8],
    ) -> io::Result<Self> {
        return match id {
            b"A_OPUS" if private.len() == OPUS_HEAD_MIN_LEN => {
                Ok(Self::Opus(OpusHeader::parse(private)?))
            }
            b"A_ALAC" => Ok(Self::Alac(Box::new(crate::alac::Decoder::open(private)?))),
            b"A_FLAC" => Ok(Self::Flac(open_flac(private)?)),
            b"A_VORBIS" => Ok(Self::Vorbis(Box::new(open_vorbis(private)?))),
            b"A_AAC" => {
                // A_AAC stores an AudioSpecificConfig, not an ADTS transport header.
                Ok(Self::Aac(Box::new(aac::Decoder::open(private)?)))
            }
            _ => Err(unsupported(
                "Unsupported Matroska audio codec or private data",
            )),
        };
    }

    /// The clock rate is the decoded output rate in frames per second.
    pub(super) fn rate(&self) -> u32 {
        return match self {
            Self::Opus(_) => opus::RATE,
            Self::Pcm(pcm) => pcm.rate,
            Self::Alac(decoder) => decoder.rate(),
            Self::Mpeg(decoder, _) => decoder.rate(),
            Self::Flac(info) => info.sample_rate,
            Self::Aac(decoder) => decoder.rate(),
            Self::Vorbis(decoder) => decoder.rate(),
        };
    }

    /// The number of interleaved samples in an output frame.
    pub(super) fn channels(&self) -> u16 {
        return match self {
            Self::Opus(header) => u16::from(header.channels),
            Self::Pcm(pcm) => pcm.channels,
            Self::Alac(decoder) => decoder.channels(),
            Self::Mpeg(decoder, _) => decoder.channels(),
            Self::Flac(info) => info.channels,
            Self::Aac(decoder) => decoder.channels(),
            Self::Vorbis(decoder) => decoder.channels() as u16,
        };
    }

    /// Sample spacing used to undo container tick rounding after a cluster jump.
    pub(super) fn quantum(&self) -> u32 {
        return match self {
            Self::Opus(_) => opus::RATE / 400,
            Self::Pcm(pcm) => pcm.step,
            Self::Vorbis(decoder) => decoder.frame_grid(),
            Self::Alac(decoder) => decoder.max_packet_frames(),
            Self::Mpeg(_, step) => *step,
            Self::Flac(info) if info.fixed_blocks => u32::from(info.max_block),
            Self::Aac(decoder) => decoder.packet_frames(),
            _ => 0,
        };
    }

    /// A FLAC frame can exceed the maximum Opus packet.
    /// Use its own format's
    /// three-byte STREAMINFO frame-size field as the upper bound for a single frame.
    pub(super) fn packet_limit(&self) -> usize {
        return match self {
            Self::Opus(_) => MAX_AUDIO_PACKET_BYTES_PER_STREAM,
            // A single stereo f64 packet from FFmpeg n9.1 resampling to 96 kHz
            // occupied 142,112 bytes. Use the already bounded payload budget for
            // a fully laced Matroska block. Seeking still reads only the header.
            Self::Pcm(_) => MAX_AUDIO_PACKET_BYTES_PER_STREAM * (u8::MAX as usize + 1),
            Self::Flac(_) => (1 << 24) - 1,
            _ => super::seeking::WINDOW as usize,
        };
    }

    /// Vorbis returns the window size here.
    /// Only the packet clock knows the previous window.
    pub(super) fn frames(
        &self,
        data: &[u8],
    ) -> io::Result<u32> {
        return match self {
            Self::Opus(_) => Packet::frames(data),
            Self::Pcm(pcm) => pcm.frames(data.len()),
            Self::Alac(decoder) => decoder.packet_frames(data),
            Self::Mpeg(decoder, _) => {
                let frames = decoder.frames(data)?;
                match u32::try_from(frames) {
                    Ok(count) => Ok(count),
                    Err(_) => Err(invalid("Matroska MPEG packet exceeds frame counter")),
                }
            }
            Self::Aac(..) if data.is_empty() => Err(invalid("Empty Matroska AAC access unit")),
            Self::Aac(decoder) => Ok(decoder.packet_frames()),
            Self::Vorbis(decoder) => decoder.block_size(data),
            Self::Flac(info) => Ok(flac::frame_header(data, info.bits_per_sample)?.samples),
        };
    }

    /// A packet keeps its original compressed bytes until the decoder consumes it.
    pub(super) fn packet(
        &self,
        data: Vec<u8>,
    ) -> io::Result<Packet> {
        let decoded_frames = self.frames(&data)?;
        return Ok(Packet {
            data,
            decoded_frames,
            start_frame: 0,
            trim_start: 0,
            trim_end: 0,
        });
    }
}
