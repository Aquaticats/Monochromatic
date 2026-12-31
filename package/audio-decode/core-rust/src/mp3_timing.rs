// SPDX-License-Identifier: LGPL-3.0-or-later
//! Locate MP3 audio after ID3v2 tags and recover gapless timing from Xing,
//! Info and VBRI.
//! Ported on 2026-12-31 from FFmpeg n9.1 `libavformat/id3v2.c` and `libavformat/mp3dec.c`,
//! copyright (c) 2003 Fabrice Bellard.
//! The reader skips metadata payloads,
//! validates the optional LAME tag checksum,
//! and works in sample frames instead of converting through a shared container clock.

/// What:
/// a validated Layer III header describes the size of the side information.
/// Why:
/// the position of the Xing signature depends on the MPEG version and channel mode.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FrameHeader } from "rusty_mp3/header";
/// ```
use rusty_mp3::header::FrameHeader;
/// What:
/// standard readers provide exact reads and absolute positions.
/// Why:
/// cover art can be skipped without allocating the declared ID3 tag size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from "node:fs/promises";
/// ```
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// The signature,
/// version and flags occupy six bytes followed by four synchsafe size bytes.
const ID3_HEADER: usize = 10;
/// FFmpeg's mp3_parse_info_tag adds the MPEG synthesis delay and one sample of alignment.
/// The LAME encoder's delay field excludes this decoder delay,
/// and its padding includes it.
const SYNTHESIS_DELAY: u64 = 528 + 1;
/// A Layer III frame starts with a four-byte MPEG header.
pub(super) const HEADER: usize = 4;

/// What:
/// seek past any ID3v2 headers and return the first four bytes at the resulting position.
/// Why:
/// the caller checks for a Layer III header there.
/// An ID3 prefix can also belong to FLAC.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (prefix.startsWith("ID3")) offset += 10 + tagLength + footerLength;
/// return [offset, readBytes(offset, 4)];
/// ```
pub(super) fn first_header<R: Read + Seek>(
    input: &mut R,
    mut offset: u64,
) -> io::Result<(u64, [u8; HEADER])> {
    let mut prefix = [0; HEADER];
    loop {
        // A partial read may split the marker itself. Return storage errors unchanged.
        input.read_exact(&mut prefix)?;
        if !prefix.starts_with(b"ID3") {
            return Ok((offset, prefix));
        }
        // FFmpeg ff_id3v2_match rejects version 0xff and size bytes with the top bit set.
        let mut rest = [0; ID3_HEADER - HEADER];
        input.read_exact(&mut rest)?;
        if prefix[3] == u8::MAX || rest[0] == u8::MAX {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "invalid ID3v2 version",
            ));
        }
        // A synchsafe length has seven useful bits in every byte.
        let mut length = 0_u64;
        for &byte in &rest[2..] {
            if byte & 0x80 != 0 {
                return Err(io::Error::new(ErrorKind::InvalidData, "invalid ID3v2 size"));
            }
            length = (length << 7) | u64::from(byte);
        }
        // The optional ID3v2.4 footer is as long as its header and excluded from the tag size.
        let overhead = if rest[1] & 0x10 == 0 {
            ID3_HEADER
        } else {
            ID3_HEADER * 2
        };
        offset = offset
            .checked_add(length + overhead as u64)
            .ok_or_else(|| {
                return io::Error::new(ErrorKind::InvalidData, "ID3v2 offset overflow");
            })?;
        input.seek(SeekFrom::Start(offset))?;
    }
}

/// What:
/// sample positions are per channel,
/// measured from the first audio frame after the tag.
/// Why:
/// using the same units for duration,
/// seeks and packet clipping avoids double-trimming.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Timing = { delay: bigint, end?: bigint };
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Timing {
    /// Encoder priming and decoder filter delay,
    /// to discard at the beginning.
    pub delay: u64,
    /// One past the last audible frame,
    /// including the initial delay.
    /// None means unknown.
    pub end: Option<u64>,
}

/// Read a network-order integer at the specified byte offset without unaligned loads.
fn field(
    bytes: &[u8],
    offset: usize,
) -> Option<u32> {
    let raw = bytes.get(offset..)?.first_chunk::<4>()?;
    return Some(u32::from_be_bytes(*raw));
}

/// CRC-16/ARC over the tag and the fields preceding its stored checksum.
/// The reflected form of the standard 0x8005 polynomial is 0xa001.
fn tag_checksum(prefix: &[u8]) -> u16 {
    let mut crc = 0_u16;
    for &byte in prefix {
        crc ^= u16::from(byte);
        for _ in 0..u8::BITS {
            let feedback = if crc & 1 != 0 { 0xa001 } else { 0 };
            crc = (crc >> 1) ^ feedback;
        }
    }
    return crc;
}

/// What:
/// take the two 12-bit LAME priming and padding fields from a recognized encoder.
/// Why:
/// an unknown vendor's ancillary bytes cannot safely determine where the music begins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const delay = packed >>> 12, padding = packed & 4095;
/// return [delay + decoderDelay, Math.max(0, padding - decoderDelay)];
/// ```
fn trims(
    data: &[u8],
    offset: usize,
    protected: bool,
) -> Option<(u64, u64)> {
    // The trim word ends after 24 bytes of the optional 36-byte extension.
    let extension = data.get(offset..)?;
    let vendor = extension.first_chunk::<4>()?;
    if !matches!(vendor, b"LAME" | b"Lavc" | b"Lavf") {
        return None;
    }
    if (protected || vendor == b"LAME")
        && let Some(bytes) = extension.get(34..36)
    {
        // A written zero asks the reader to ignore the tag CRC.
        let expected = u16::from_be_bytes([bytes[0], bytes[1]]);
        if expected != 0 && expected != tag_checksum(&data[..offset + 34]) {
            return None;
        }
    }
    // The three bytes start at extension offset 21. One preceding byte permits a u32 read.
    let value = field(extension, 20)? & 0x00ff_ffff;
    let delay = u64::from(value >> 12) + SYNTHESIS_DELAY;
    let padding = u64::from(value & 0xfff).saturating_sub(SYNTHESIS_DELAY);
    return Some((delay, padding));
}

/// Use the declared number of MPEG audio frames only when it is nonzero.
fn timing(
    header: &FrameHeader,
    packets: u32,
    delay: u64,
    padding: u64,
) -> Timing {
    // A u32 frame count times at most 1152 samples fits in u64.
    let frames = u64::from(packets) * header.version.samples_per_frame() as u64;
    let end = (packets != 0).then_some(frames.saturating_sub(padding));
    return Timing {
        delay,
        end,
    };
}

/// What:
/// recognize a metadata frame,
/// which occupies bytes but contributes no decoded samples.
/// Why:
/// a zeroed side-information area distinguishes a tag from incidental text in the payload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tag = data.slice(4 + sideInfoBytes);
/// if (tag.startsWith("Xing") || tag.startsWith("Info")) return parseTiming(tag);
/// ```
pub(super) fn metadata(
    data: &[u8],
    header: &FrameHeader,
) -> Option<Timing> {
    // The signature position excludes the CRC even on a protected frame.
    let side = HEADER + if header.crc_protected { 2 } else { 0 };
    let offset = HEADER + header.side_info_len();
    if data.get(side..offset)?.iter().any(|&byte| return byte != 0) {
        return None;
    }
    if matches!(data.get(offset..)?.first_chunk::<4>()?, b"Xing" | b"Info") {
        // The optional fields follow the flags in fixed order. The 100-byte TOC
        // provides approximate byte positions and cannot establish exact sample positions.
        let flags = field(data, offset + 4)?;
        let mut next = offset + 8;
        let packets = if flags & 1 != 0 {
            let count = field(data, next)?;
            next += 4;
            count
        } else {
            0
        };
        if flags & 2 != 0 {
            next += 4;
        }
        if flags & 4 != 0 {
            next += 100;
        }
        if flags & 8 != 0 {
            next += 4;
        }
        let (delay, padding) = trims(data, next, header.crc_protected).unwrap_or_default();
        return Some(timing(header, packets, delay, padding));
    }
    // Fraunhofer VBRI version one always starts 32 bytes after the MPEG header.
    const VBRI: usize = HEADER + 32;
    if data.get(VBRI..VBRI + 6)? == b"VBRI\x00\x01"
        && data.get(offset..VBRI)?.iter().all(|&byte| return byte == 0)
    {
        return Some(timing(header, field(data, VBRI + 14)?, 0, 0));
    }
    return None;
}
