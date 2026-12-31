//! Read one local,
//! unencrypted AudioSampleEntry.
//! ISO/IEC 14496-1 descriptors
//! carry AAC configuration.
//! ALAC uses the Apple magic cookie and Opus uses dOps.

use super::{
    boxes::{
        field,
        next,
        required,
        word,
    },
    invalid,
    unsupported,
};
use aac_decoder::{
    AudioSpecificConfig,
    Ps,
    Sbr,
};
use std::io;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Codec {
    Aac,
    HeAac,
    Alac,
    Opus,
}

/// Configuration bytes are AudioSpecificConfig,
/// the ALAC magic cookie,
/// or
/// the dOps payload in network byte order,
/// respectively.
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
            return body[i + 1..]
                .get(..size)
                .ok_or_else(|| return invalid("short MP4 descriptor"));
        }
    }
    return Err(invalid("unterminated MP4 descriptor length"));
}

/// The ES descriptor starts with an identifier and optional stream properties.
/// Only accept an audio decoder configuration with a local elementary stream.
fn aac_bytes(bytes: &[u8]) -> io::Result<&[u8]> {
    let body = bytes
        .strip_prefix(&[0; 4])
        .ok_or_else(|| return unsupported("unknown MP4 ES version"))?;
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
    if head[0] != 0x40 || head[1] >> 2 != 5 {
        return Err(unsupported("non-MPEG-4 audio descriptor"));
    }
    return descriptor(specific, 0x05);
}

impl Description {
    /// Identify the output configuration independently of the MP4 track clock.
    pub(super) fn parse(bytes: &[u8]) -> io::Result<Self> {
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
        if !entries.is_empty()
            || field::<2>(header, 6)? != 1_u16.to_be_bytes()
            || field::<2>(header, 8)? != [0; 2]
        {
            return Err(unsupported(
                "multiple or nonstandard MP4 audio descriptions",
            ));
        }
        let (codec, rate, channels, config, pre_skip, gain_q8) = match &kind {
            b"Opus" => {
                let data = required(children, b"dOps")?;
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
                let atom = required(children, b"alac")?;
                let cookie = atom
                    .strip_prefix(&[0; 4])
                    .ok_or_else(|| return unsupported("unknown ALAC version"))?;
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
                let data = aac_bytes(required(children, b"esds")?)?;
                let asc = AudioSpecificConfig::parse(data)
                    .map_err(|_| return unsupported("unsupported AAC configuration"))?;
                let (flavor, rate) = match asc.sbr() {
                    Sbr::Present {
                        sample_rate,
                    } => (Codec::HeAac, sample_rate),
                    _ => (Codec::Aac, asc.sample_rate()),
                };
                let count = if asc.ps() == Ps::Present {
                    2
                } else {
                    asc.channels()
                };
                let channels =
                    u16::try_from(count).map_err(|_| return invalid("too many AAC channels"))?;
                (flavor, rate, channels, data, 0, 0)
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
