//! Read one local,
//! unencrypted AudioSampleEntry.
//! ISO/IEC 14496-1 descriptors
//! carry AAC configuration.
//! ALAC uses the Apple magic cookie and Opus uses dOps.

use super::{
    Pcm,
    boxes::{
        child,
        field,
        next,
        required,
        word,
    },
    invalid,
    unsupported,
};
use crate::{
    aac,
    flac,
};
use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Codec {
    Aac,
    HeAac,
    Alac,
    Opus,
    MpegAudio,
    Flac(flac::StreamInfo),
    Pcm(Pcm),
}

/// Configuration is AudioSpecificConfig,
/// an ALAC magic cookie,
/// a dOps payload
/// or FLAC STREAMINFO.
/// Layer III and PCM have no separate configuration.
pub struct Description {
    pub codec: Codec,
    pub rate: u32,
    pub channels: u16,
    pub config: Box<[u8]>,
    pub pre_skip: u16,
    pub gain_q8: i16,
}

/// A descriptor length has up to four base-128 digits,
/// high bit means more.
fn descriptor(
    bytes: &[u8],
    kind: u8,
) -> io::Result<&[u8]> {
    let Some((&tag, body)) = bytes.split_first() else {
        return Err(invalid("missing MP4 descriptor"));
    };
    if tag != kind {
        return Err(unsupported("unexpected MP4 descriptor tag"));
    }
    let mut size = 0_usize;
    for (i, &digit) in body.iter().take(size_of::<u32>()).enumerate() {
        size = (size << 7) | usize::from(digit & 0x7f);
        if digit & 0x80 == 0 {
            let Some(payload) = body[i + 1..].get(..size) else {
                return Err(invalid("short MP4 descriptor"));
            };
            return Ok(payload);
        }
    }
    return Err(invalid("unterminated MP4 descriptor length"));
}

/// The ES descriptor starts with an identifier and optional stream properties.
/// Only accept an audio decoder configuration with a local elementary stream.
fn aac_bytes(bytes: &[u8]) -> io::Result<Option<&[u8]>> {
    let Some(body) = bytes.strip_prefix(&[0; 4]) else {
        return Err(unsupported("unknown MP4 ES version"));
    };
    return aac_descriptor(body);
}

/// Parse an ES descriptor without the ISO FullBox word.
/// CAF uses the same
/// descriptor in an AAC cookie.
/// MPEG audio carries no AudioSpecificConfig.
pub(crate) fn aac_descriptor(body: &[u8]) -> io::Result<Option<&[u8]>> {
    let stream = descriptor(body, 0x03)?;
    let [_, _, flags, rest @ ..] = stream else {
        return Err(invalid("short MP4 stream descriptor"));
    };
    if flags & 0xe0 != 0 {
        return Err(unsupported(
            "MP4 stream depends on another stream or external file",
        ));
    }
    let decoder = descriptor(rest, 0x04)?;
    // Object type, stream type, three-byte buffer size and two four-byte bit rates.
    let Some((head, specific)) = decoder.split_first_chunk::<13>() else {
        return Err(invalid("short MP4 decoder descriptor"));
    };
    if head[1] >> 2 != 5 {
        return Err(unsupported("non-MPEG-4 audio descriptor"));
    }
    // The MP4 Registration Authority defines 0x69 and 0x6b for MPEG-2
    // and MPEG-1 audio. The packet header identifies the layer.
    return match head[0] {
        0x40 => Ok(Some(descriptor(specific, 0x05)?)),
        0x69 | 0x6b => Ok(None),
        _ => Err(unsupported("unsupported MP4 audio object type")),
    };
}

impl Description {
    /// Identify the output configuration independently of the MP4 track clock.
    /// Parse the body of an audio stsd box without reading compressed packets.
    /// File details and playback share HE-AAC output layout and Opus clock handling.
    pub fn parse(bytes: &[u8]) -> io::Result<Self> {
        if word(bytes, 0)? != 0 || word(bytes, 4)? != 1 {
            return Err(unsupported("MP4 requires one audio description"));
        }
        let mut entries = &bytes[8..];
        let Some((kind, entry)) = next(&mut entries)? else {
            return Err(invalid("missing MP4 audio entry"));
        };
        // SampleEntry is eight bytes. The version-zero sound description adds twenty.
        let Some((header, children)) = entry.split_first_chunk::<28>() else {
            return Err(invalid("truncated MP4 sound description"));
        };
        if !entries.is_empty() || field::<2>(header, 6)? != 1_u16.to_be_bytes() {
            return Err(unsupported(
                "multiple or nonstandard MP4 audio descriptions",
            ));
        }
        let (extension, properties) = match u16::from_be_bytes(field(header, 8)?) {
            0 => (&[][..], children),
            1 => {
                let Some(pair) = children.split_at_checked(size_of::<[u32; 4]>()) else {
                    return Err(invalid("short QuickTime sound extension"));
                };
                pair
            }
            _ => return Err(unsupported("unsupported QuickTime sound description")),
        };
        // QuickTime embeds codec-specific atoms inside wave. Version-zero
        // MP4 normally places the same atoms directly below the sample entry.
        let atoms = child(properties, b"wave")?.unwrap_or(properties);
        let declared_channels = u16::from_be_bytes(field(header, 16)?);
        let declared_rate = word(header, 24)? >> 16;
        let (codec, rate, channels, config, pre_skip, gain_q8) = match &kind {
            b"Opus" => {
                let data = required(atoms, b"dOps")?;
                // Version zero and channel mapping family zero need eleven bytes.
                if data.len() != 11 || data[0] != 0 || data[10] != 0 || !matches!(data[1], 1 | 2) {
                    return Err(unsupported("unsupported MP4 Opus mapping"));
                }
                let delay = u16::from_be_bytes(field(data, 2)?);
                let gain = i16::from_be_bytes(field(data, 8)?);
                (
                    Codec::Opus,
                    crate::opus::RATE,
                    u16::from(data[1]),
                    data,
                    delay,
                    gain,
                )
            }
            b"alac" => {
                let atom = required(atoms, b"alac")?;
                let Some(cookie) = atom.strip_prefix(&[0; 4]) else {
                    return Err(unsupported("unknown ALAC version"));
                };
                // ALACSpecificConfig, optionally followed by ALACChannelLayout.
                if !matches!(cookie.len(), 24 | 48) {
                    return Err(invalid("invalid ALAC config size"));
                }
                (
                    Codec::Alac,
                    word(cookie, 20)?,
                    u16::from(cookie[9]),
                    cookie,
                    0,
                    0,
                )
            }
            b"mp4a" => {
                if let Some(data) = aac_bytes(required(atoms, b"esds")?)? {
                    let layout = aac::Layout::parse(data)?;
                    let flavor = if layout.sbr { Codec::HeAac } else { Codec::Aac };
                    (flavor, layout.rate, layout.channels, data, 0, 0)
                } else {
                    (
                        Codec::MpegAudio,
                        declared_rate,
                        declared_channels,
                        &[][..],
                        0,
                        0,
                    )
                }
            }
            b".mp3" => (
                Codec::MpegAudio,
                declared_rate,
                declared_channels,
                &[][..],
                0,
                0,
            ),
            b"fLaC" => {
                // FLAC in ISO BMFF puts STREAMINFO first in dfLa. Its 24-bit
                // length excludes the block header. Remaining blocks are optional.
                let atom = required(atoms, b"dfLa")?;
                let block = word(atom, 4)?;
                if word(atom, 0)? != 0 || block & 0x7fff_ffff != 34 {
                    return Err(invalid("invalid FLAC configuration in MP4"));
                }
                let Some(metadata) = atom[8..].get(..34) else {
                    return Err(invalid("short MP4 STREAMINFO"));
                };
                let info = flac::StreamInfo::read(metadata)?;
                (
                    Codec::Flac(info),
                    info.sample_rate,
                    info.channels,
                    metadata,
                    0,
                    0,
                )
            }
            b"twos" | b"sowt" | b"in24" | b"fl32" => {
                let bits = u16::from_be_bytes(field(header, 18)?);
                let layout = Pcm::parse(&kind, bits, declared_channels, extension, atoms)?;
                (
                    Codec::Pcm(layout),
                    declared_rate,
                    declared_channels,
                    &[][..],
                    0,
                    0,
                )
            }
            _ => return Err(unsupported("unsupported MP4 audio codec")),
        };
        if rate == 0 || channels == 0 {
            return Err(invalid("invalid MP4 output layout"));
        }
        return Ok(Self {
            codec,
            rate,
            channels,
            config: config.into(),
            pre_skip,
            gain_q8,
        });
    }
}
