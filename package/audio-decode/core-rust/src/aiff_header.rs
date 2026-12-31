// SPDX-License-Identifier: LGPL-3.0-or-later
//! Walk AIFF FORM children and locate the valid frame range.
//! Based on FFmpeg n9.1 libavformat/aiffdec.c aiff_read_header,
//! copyright 2006 Patrick Guimond (LGPL 2.1 or later).
//! Apple AIFF-C section 3 recommends recognizing the required chunks directly.
//! A version chunk is only needed to diagnose missing fields.

use super::format::{
    Format,
    invalid,
};
/// Never read or allocate a skipped chunk's payload.
use std::io::{
    self,
    Error,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// Every IFF chunk header contains a four-byte identifier and a big-endian byte count.
const HEADER_BYTES: u64 = 2 * size_of::<u32>() as u64;

/// A validated format and absolute offset of the first frame.
pub(super) struct Header {
    pub(super) format: Format,
    pub(super) start: u64,
}

/// What:
///     Determine the byte span of a chunk before asking for any data.
/// Why:
///     The size excludes both the header itself and the pad byte after odd payloads.
///     A FORM at a nonzero offset must not wrap around the source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const next = start + 8n + length + length % 2n;
/// ```
fn chunk(source: &mut impl Read) -> io::Result<([u8; 4], u64)> {
    let mut bytes = [0; HEADER_BYTES as usize];
    source.read_exact(&mut bytes)?;
    let id = [bytes[0], bytes[1], bytes[2], bytes[3]];
    let length = u32::from_be_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
    return Ok((id, u64::from(length)));
}

/// Scan through COMM and SSND only.
/// A held source need not supply any trailing metadata.
pub(super) fn read(
    source: &mut (impl Read + Seek),
    origin: u64,
    complete: bool,
) -> io::Result<Header> {
    let (id, size) = chunk(source)?;
    if &id != b"FORM" || size < 4 {
        return Err(invalid("missing AIFF FORM"));
    }
    let limit = origin
        .checked_add(HEADER_BYTES + size)
        .ok_or_else(|| return invalid("AIFF FORM offset overflow"))?;
    let mut kind = [0; 4];
    source.read_exact(&mut kind)?;
    let compressed = match &kind {
        b"AIFF" => false,
        b"AIFC" => true,
        _ => return Err(Error::new(ErrorKind::Unsupported, "unsupported IFF form")),
    };
    let mut at = origin + HEADER_BYTES + kind.len() as u64;
    let mut common = None;
    let mut sound = None;
    while limit - at >= HEADER_BYTES {
        let (tag, length) = chunk(source)?;
        at += HEADER_BYTES;
        let padded = length + (length & 1);
        if padded > limit - at {
            return Err(invalid("AIFF chunk extends past FORM"));
        }
        let next = at + padded;
        match &tag {
            b"COMM" => {
                let mut fields = [0; 18];
                let mut codec = *b"NONE";
                let required = fields.len() + if compressed { codec.len() } else { 0 };
                if length < required as u64 || common.is_some() {
                    return Err(invalid("short or repeated AIFF COMM"));
                }
                source.read_exact(&mut fields)?;
                if compressed {
                    source.read_exact(&mut codec)?;
                }
                at += required as u64;
                common = Some(Format::parse(&fields, codec)?);
            }
            b"SSND" => {
                if sound.is_some() || length < HEADER_BYTES {
                    return Err(invalid("short or repeated AIFF SSND"));
                }
                if common.is_none() && !complete {
                    return Err(Error::new(
                        ErrorKind::Unsupported,
                        "AIFF sound precedes its format on a held source",
                    ));
                }
                // Offset and blockSize are both u32. Alignment can leave unused bytes at
                // both ends of SSND. Only the declared sample frames contain audio.
                let mut fields = [0; HEADER_BYTES as usize];
                source.read_exact(&mut fields)?;
                at += HEADER_BYTES;
                let offset = u64::from(u32::from_be_bytes([
                    fields[0], fields[1], fields[2], fields[3],
                ]));
                let payload = length - HEADER_BYTES;
                if offset > payload {
                    return Err(invalid("AIFF audio offset exceeds SSND"));
                }
                sound = Some((at + offset, payload - offset));
            }
            _ => {}
        }
        if let Some((start, available)) = sound
            && let Some(format) = common.take()
        {
            let bytes = u64::from(format.frame_bytes) * u64::from(format.frames);
            if bytes == 0 || bytes > available {
                return Err(invalid("AIFF sample count is empty or exceeds SSND"));
            }
            if at != start {
                source.seek(SeekFrom::Start(start))?;
            }
            return Ok(Header {
                format,
                start,
            });
        }
        if at != next {
            source.seek(SeekFrom::Start(next))?;
        }
        at = next;
    }
    return Err(invalid("AIFF requires both COMM and SSND"));
}
