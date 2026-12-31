// SPDX-License-Identifier: LGPL-3.0-or-later
//! Walk the chunks of a Core Audio Format file and collect the fields playback needs.
//! Adapted from FFmpeg n9.1 libavformat/cafdec.c,
//! copyright 2007 Justin Ruggles and 2009 Peter Ross.
//! The packet table may follow the audio chunk.

/// What:
/// use the same bounded metadata and compressed packet sizes as MP4.
/// Why:
/// both transports feed the same AAC and ALAC decoders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { METADATA_LIMIT, PACKET_LIMIT } from "./mp4_playback";
/// ```
use super::{
    Format,
    invalid,
};
use crate::mp4_playback::{
    METADATA_LIMIT,
    PACKET_LIMIT,
};
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};

/// Read a big-endian section length,
/// retaining -1 only for EOF-terminated audio.
fn section(input: &mut impl Read) -> io::Result<([u8; 4], i64)> {
    let mut header = [0; 12];
    input.read_exact(&mut header)?;
    return Ok((
        *header.first_chunk().expect("chunk tag"),
        i64::from_be_bytes(*header.last_chunk().expect("chunk size")),
    ));
}

/// Never trust a metadata length as an allocation request.
fn metadata(
    input: &mut impl Read,
    size: u64,
) -> io::Result<Vec<u8>> {
    if size > METADATA_LIMIT as u64 {
        return Err(invalid("CAF metadata exceeds the audio metadata allowance"));
    }
    let mut bytes = vec![0; size as usize];
    input.read_exact(&mut bytes)?;
    return Ok(bytes);
}

/// Each compressed size uses seven data bits per byte with a continuation bit.
pub(super) fn size(bytes: &mut &[u8]) -> io::Result<u64> {
    let mut value = 0_u64;
    loop {
        let Some((&next, rest)) = bytes.split_first() else {
            return Err(invalid("truncated CAF packet size"));
        };
        *bytes = rest;
        value = (value << 7) | u64::from(next & 127);
        if value > PACKET_LIMIT as u64 {
            return Err(invalid(
                "CAF audio packet exceeds the compressed packet allowance",
            ));
        }
        if next & 128 == 0 {
            return Ok(value);
        }
    }
}

/// The offsets and packet metadata gathered by one pass over CAF chunk headers.
pub(super) struct Sections {
    pub(super) format: Format,
    pub(super) cookie: Option<Vec<u8>>,
    pub(super) table: Option<Vec<u8>>,
    pub(super) start: u64,
    pub(super) length: u64,
    pub(super) valid: Option<u64>,
}

/// Read the descriptor and skip unrelated data.
/// File details uses just
/// the fixed count fields,
/// while playback needs all compressed lengths.
pub(super) fn scan<R: Read + Seek>(
    input: &mut R,
    origin: u64,
    complete: bool,
    summary: bool,
) -> io::Result<Sections> {
    let mut prefix = [0; 52];
    input.read_exact(&mut prefix)?;
    if &prefix[..6] != b"caff\x00\x01"
        || &prefix[8..12] != b"desc"
        || prefix[12..20] != 32_u64.to_be_bytes()
    {
        return Err(invalid("missing CAF version or audio description"));
    }
    let format = Format::read(prefix.last_chunk().expect("CAF descriptor"))?;
    let mut valid = None;
    let Some(mut cursor) = origin.checked_add(52) else {
        return Err(invalid("CAF description position overflow"));
    };
    let mut cookie = None;
    let mut table = None;
    let mut audio = None;
    let (start, length) = loop {
        let (tag, raw_size) = section(input)?;
        let Some(body) = cursor.checked_add(12) else {
            return Err(invalid("CAF chunk position overflow"));
        };
        let len = if raw_size == -1 && tag == *b"data" && complete {
            let end = input.seek(SeekFrom::End(0))?;
            input.seek(SeekFrom::Start(body))?;
            let Some(length) = end.checked_sub(body) else {
                return Err(invalid("CAF audio beyond EOF"));
            };
            length
        } else {
            match u64::try_from(raw_size) {
                Ok(length) => length,
                Err(_) => return Err(invalid("negative CAF chunk size")),
            }
        };
        let Some(end) = body.checked_add(len) else {
            return Err(invalid("CAF chunk end overflow"));
        };
        match &tag {
            b"desc" => return Err(invalid("duplicate CAF description")),
            b"data" => {
                if audio.is_some() || len <= 4 {
                    return Err(invalid("invalid CAF audio range"));
                }
                // The edit count occupies the first four bytes of the chunk.
                audio = Some((body + 4, len - 4));
            }
            b"kuki" if format.bytes == 0 => {
                if cookie.is_some() {
                    return Err(invalid("duplicate CAF magic cookie"));
                }
                cookie = Some(if summary && format.tag == *b"aac " {
                    // Rate, channels and presentation length are container fields.
                    Vec::new()
                } else {
                    // File details requires at most the FLAC or ALAC fixed header.
                    let size = if summary { len.min(50) } else { len };
                    metadata(input, size)?
                });
            }
            b"pakt" if format.bytes == 0 => {
                if table.is_some() {
                    return Err(invalid("duplicate CAF packet table"));
                }
                table = Some(if summary {
                    if len < 24 {
                        return Err(invalid("short CAF packet table"));
                    }
                    let mut counts = [0; 16];
                    input.read_exact(&mut counts)?;
                    let count = u64::from_be_bytes(*counts.first_chunk().expect("packet count"));
                    let frames =
                        u64::from_be_bytes(*counts.last_chunk().expect("valid frame count"));
                    if count == 0
                        || count > len - 24
                        || frames == 0
                        || (format.frames != 0 && frames.div_ceil(u64::from(format.frames)) > count)
                    {
                        return Err(invalid("invalid CAF table counts"));
                    }
                    valid = Some(frames);
                    Vec::new()
                } else {
                    metadata(input, len)?
                });
            }
            _ => {}
        }
        if let Some(range) = audio
            && (format.bytes != 0
                || (table.is_some() && (cookie.is_some() || format.tag == *b"flac")))
        {
            break range;
        }
        input.seek(SeekFrom::Start(end))?;
        cursor = end;
    };
    return Ok(Sections {
        format,
        cookie,
        table,
        start,
        length,
        valid,
    });
}
