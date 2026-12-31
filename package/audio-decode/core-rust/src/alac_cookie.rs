// SPDX-License-Identifier: LGPL-3.0-or-later
//! Read the Apple Lossless magic cookie,
//! the stream's big-endian configuration.
//! Rust port of FFmpeg n9.1 libavcodec/alac.c alac_set_info and alac_decode_init.
//! Copyright (c) 2005 David Hammerton.
//! Original licence LGPL-2.1-or-later.
//! Apple's ALACMagicCookieDescription.txt defines channel tags and legacy atom wrappers.

use super::invalid;
use std::io;

/// Apple's mandatory ALACSpecificConfig and optional ALACChannelLayoutInfo are each 24 bytes.
const CONFIG_BYTES: usize = 24;
/// A QuickTime full atom carries a 32-bit size,
/// type and version with flags.
const PREFIX_BYTES: usize = 3 * size_of::<u32>();
/// Keep the previous player's largest accepted channel block (AlacDecoder::try_new).
/// Apple's default is 4,096,
/// as measured on tone.alac.m4a and seek.alac.m4a.
/// The old limit of sixteen such blocks prevents a four-byte count from consuming all memory.
const MAX_FRAMES: u32 = 16 * 4_096;

/// What:
/// Each Apple channel layout tag and the interleaved destination of every coded channel.
/// Why:
/// ALAC puts center first in surround streams and the low-frequency channel last.
/// The player places front left and right before center and bass.
/// For 6.1 and 7.1,
/// rear center or the extra front pair precede the side channels,
/// as on the old path.
/// See ALACMagicCookieDescription.txt,
/// Channel Layout Tags,
/// and FFmpeg n9.1 alac_data.c.
/// In TypeScript,
/// `const destination = layouts[count - 1].order[codedChannel]`.
const LAYOUTS: [(u16, &[usize]); 8] = [
    (100, &[0]),
    (101, &[0, 1]),
    (113, &[2, 0, 1]),
    (116, &[2, 0, 1, 3]),
    (120, &[2, 0, 1, 3, 4]),
    (124, &[2, 0, 1, 4, 5, 3]),
    (142, &[2, 0, 1, 5, 6, 4, 3]),
    (127, &[2, 4, 5, 0, 1, 6, 7, 3]),
];

/// Only values used by the decoder.
/// Bit rates and average packet sizes
/// in a cookie are hints and never drive allocations.
pub(super) struct Config {
    pub(super) frames: usize,
    pub(super) depth: u32,
    pub(super) history_multiplier: u32,
    pub(super) initial_history: u32,
    pub(super) rice_limit: u32,
    pub(super) layout: &'static [usize],
    pub(super) rate: u32,
}

/// Accept a raw cookie from the MP4 reader,
/// an alac full atom from a codec
/// adapter or the older frma plus alac wrapping defined by Apple.
fn unwrap_cookie(cookie: &[u8]) -> io::Result<&[u8]> {
    let bytes = if let Some(wrapped) = cookie.strip_prefix(b"\0\0\0\x0cfrmaalac") {
        // Apple's legacy "Compatibility" layout ends in an empty eight-byte atom.
        wrapped
            .strip_suffix(b"\0\0\0\x08\0\0\0\0")
            .unwrap_or(wrapped)
    } else {
        cookie
    };
    if bytes.get(4..8) == Some(b"alac") {
        let Some((prefix, body)) = bytes.split_at_checked(PREFIX_BYTES) else {
            return Err(invalid("Incomplete ALAC configuration atom"));
        };
        let size = u32::from_be_bytes(*prefix.first_chunk().expect("atom size")) as usize;
        if (size != bytes.len() && size != PREFIX_BYTES + CONFIG_BYTES) || prefix[8..] != [0; 4] {
            return Err(invalid("Invalid ALAC configuration atom"));
        }
        return Ok(body);
    }
    return Ok(bytes);
}

/// Validate the optional explicit channel description against the channel count.
fn check_layout(
    layout: &[u8],
    expected: u16,
    channels: u8,
) -> io::Result<()> {
    if layout.is_empty() {
        return Ok(());
    }
    if layout.len() != CONFIG_BYTES
        || !layout.starts_with(b"\0\0\0\x18chan\0\0\0\0")
        || layout[12..14] != expected.to_be_bytes()
        || layout[14..16] != u16::from(channels).to_be_bytes()
        || layout[16..] != [0; 8]
    {
        return Err(invalid(
            "ALAC channel layout disagrees with the configuration",
        ));
    }
    return Ok(());
}

impl Config {
    /// What:
    /// Read the fixed prefix before taking any slice by field offset.
    /// Why:
    /// All sample widths,
    /// channel destinations and output bounds are
    /// established before a packet is allowed to use them.
    /// In TypeScript,
    /// `const fields = new DataView(cookie.buffer)`.
    pub(super) fn parse(cookie: &[u8]) -> io::Result<Self> {
        let data = unwrap_cookie(cookie)?;
        let Some((config, extension)) = data.split_first_chunk::<CONFIG_BYTES>() else {
            return Err(invalid("Incomplete ALAC magic cookie"));
        };
        let frames = u32::from_be_bytes(*config.first_chunk().expect("frame length"));
        let rate = u32::from_be_bytes(*config.last_chunk().expect("sample rate"));
        let channels = config[9];
        if frames == 0 || rate == 0 || channels == 0 {
            return Err(invalid(
                "ALAC frame length, channel count and rate must be positive",
            ));
        }
        let Some(&(tag, layout)) = LAYOUTS.get(usize::from(channels - 1)) else {
            return Err(invalid("ALAC supports at most eight channels"));
        };
        check_layout(extension, tag, channels)?;
        if config[4] != 0 || !matches!(config[5], 16 | 20 | 24 | 32) || frames > MAX_FRAMES {
            return Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "Unsupported ALAC version, bit depth or frame length",
            ));
        }
        // Apple calls the history multiplier, initial value and Rice width pb, mb and kb.
        return Ok(Self {
            frames: frames as usize,
            depth: u32::from(config[5]),
            history_multiplier: u32::from(config[6]),
            initial_history: u32::from(config[7]),
            rice_limit: u32::from(config[8]),
            layout,
            rate,
        });
    }
}
