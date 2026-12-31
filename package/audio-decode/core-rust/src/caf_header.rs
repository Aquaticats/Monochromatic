// SPDX-License-Identifier: LGPL-3.0-or-later
//! Core Audio Format chunk and packet addressing.
//! Adapted from FFmpeg n9.1 libavformat/cafdec.c,
//! copyright 2007 Justin
//! Ruggles and 2009 Peter Ross.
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
    Details,
    format::{
        Decoder,
        Format,
    },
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
fn size(bytes: &mut &[u8]) -> io::Result<u64> {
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

/// Packet positions are relative to the start of the audio after the edit count.
pub(super) struct Header {
    pub details: Details,
    pub decoder: Decoder,
    pub start: u64,
    pub block: u64,
    pub priming: u64,
    pub total: u64,
    pub largest: u64,
    fixed: u64,
    offsets: Vec<(u64, u64)>,
}

impl Header {
    /// O(1) for fixed frame counts.
    /// Variable-frame FLAC uses its ordered sample index.
    fn index(
        &self,
        frame: u64,
    ) -> usize {
        if self.block != 0 {
            return (frame / self.block) as usize;
        }
        let mut low = 0;
        let mut high = self.offsets.len();
        while low < high {
            let middle = low + (high - low) / 2;
            if self.offsets[middle].1 <= frame {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        return low.saturating_sub(1);
    }

    /// First frame of the packet that includes the target.
    pub fn anchor(
        &self,
        frame: u64,
    ) -> u64 {
        if self.block != 0 {
            return frame - frame % self.block;
        }
        return self.offsets[self.index(frame)].1;
    }

    /// Absolute byte address,
    /// encoded size and physical frame count.
    pub fn packet(
        &self,
        frame: u64,
    ) -> io::Result<(u64, usize, u64)> {
        if self.fixed != 0 {
            let offset = frame / self.block * self.largest;
            let frames = (self.total - frame).min(self.block);
            let bytes = self.fixed * frames / self.block;
            return Ok((self.start + offset, bytes as usize, frames));
        }
        let Some(tail) = self.offsets.get(self.index(frame)..) else {
            return Err(invalid("CAF packet table ended before the audio"));
        };
        let Some(&[(at, first), (end, last)]) = tail.first_chunk::<2>() else {
            return Err(invalid("CAF packet table ended before the audio"));
        };
        return Ok((self.start + at, (end - at) as usize, last - first));
    }
}

/// Validate cumulative packet sizes against the declared audio range and
/// the valid-frame interval against the number of full coded packets.
fn variable(
    format: &Format,
    table: &[u8],
    length: u64,
) -> io::Result<(Vec<(u64, u64)>, u64, u64, u64)> {
    let Some((fields, mut data)) = table.split_first_chunk::<24>() else {
        return Err(invalid("CAF requires a complete packet table"));
    };
    let count = u64::from_be_bytes(*fields.first_chunk().expect("packet count"));
    if count == 0
        || count > data.len() as u64
        || count >= (METADATA_LIMIT / size_of::<(u64, u64)>()) as u64
    {
        return Err(invalid("invalid CAF packet count"));
    }
    let valid = u64::from_be_bytes(*fields[8..].first_chunk().expect("sample count"));
    let delay = u64::from(u32::from_be_bytes(
        *fields[16..].first_chunk().expect("priming"),
    ));
    let remainder = u64::from(u32::from_be_bytes(*fields.last_chunk().expect("padding")));
    let mut offsets = Vec::with_capacity(count as usize + 1);
    let mut offset = 0;
    let mut coded = 0;
    let mut largest = 0;
    let mut last = 0;
    for index in 0..count {
        let bytes = size(&mut data)?;
        let frames = if format.frames == 0 {
            size(&mut data)?
        } else {
            u64::from(format.frames)
        };
        // FFmpeg n9.1 appends an empty terminal record to FLAC packet tables.
        // A zero pair anywhere else would duplicate a seek address.
        if format.tag == *b"flac" && bytes == 0 && frames == 0 && index + 1 == count {
            break;
        }
        if bytes == 0 || frames == 0 || (format.tag == *b"flac" && frames > u64::from(u16::MAX)) {
            return Err(invalid("invalid CAF packet dimensions"));
        }
        offsets.push((offset, coded));
        offset += bytes;
        coded += frames;
        largest = largest.max(bytes);
        last = frames;
    }
    if offset != length {
        return Err(invalid("CAF packet lengths disagree with the data chunk"));
    }
    let Some(end) = delay.checked_add(valid) else {
        return Err(invalid("CAF sample count overflow"));
    };
    if valid == 0 || end > coded || remainder > coded - end || coded - end >= last {
        return Err(invalid(
            "CAF packet durations disagree with the audio length",
        ));
    }
    offsets.push((offset, coded));
    return Ok((offsets, delay, end, largest));
}

/// The offsets and packet metadata gathered by one pass over CAF chunk headers.
struct Sections {
    format: Format,
    cookie: Option<Vec<u8>>,
    table: Option<Vec<u8>>,
    start: u64,
    length: u64,
    valid: Option<u64>,
}

/// Read the descriptor and skip unrelated data.
/// File details uses just
/// the fixed count fields,
/// while playback needs all compressed lengths.
fn scan<R: Read + Seek>(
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

/// Validate a fixed sample layout and derive duration without a per-packet index.
fn fixed_frames(
    format: &Format,
    length: u64,
) -> io::Result<u64> {
    let bytes = u64::from(format.bytes);
    if !length.is_multiple_of(bytes) {
        return Err(invalid("partial CAF sample block"));
    }
    return match (length / bytes).checked_mul(u64::from(format.frames)) {
        Some(frames) => Ok(frames),
        None => Err(invalid("CAF duration overflow")),
    };
}

/// File details can still report a valid description when a later seek
/// index is truncated.
/// Only playback needs to construct and validate it.
pub(super) fn inspect(
    input: &mut (impl Read + Seek),
    origin: u64,
) -> io::Result<Details> {
    let sections = scan(input, origin, true, true)?;
    let frames = match sections.valid {
        Some(count) => count,
        None => fixed_frames(&sections.format, sections.length)?,
    };
    let mut prefix = [0; 16];
    if sections.format.tag == *b"flac" {
        input.seek(SeekFrom::Start(sections.start))?;
        let bytes = sections.length.min(prefix.len() as u64) as usize;
        input.read_exact(&mut prefix[..bytes])?;
    }
    return sections.format.details(
        sections.cookie.as_deref().unwrap_or_default(),
        &prefix,
        frames,
    );
}

/// Playback validates complete packet offsets and creates the active decoder.
pub(super) fn read<R: Read + Seek>(
    input: &mut R,
    origin: u64,
    complete: bool,
) -> io::Result<Header> {
    let Sections {
        format,
        cookie,
        table,
        start,
        length,
        ..
    } = scan(input, origin, complete, false)?;
    let block = u64::from(format.block());
    let (fixed, offsets, priming, total, largest) = if format.bytes != 0 {
        let bytes = u64::from(format.bytes);
        let frames = u64::from(format.frames);
        let count = fixed_frames(&format, length)?;
        let amount = bytes * (block / frames);
        (amount, Vec::new(), 0, count, amount)
    } else {
        let (positions, delay, last, maximum) =
            variable(&format, table.as_deref().unwrap_or_default(), length)?;
        (0, positions, delay, last, maximum)
    };
    // Without a cookie, FLAC precision lives only in the frame header.
    // Its maximum header occupies sixteen bytes, including its eight-bit CRC.
    let mut first = [0; 16];
    let prefix = if format.tag == *b"flac" {
        input.seek(SeekFrom::Start(start))?;
        let bytes = (offsets[1].0 as usize).min(first.len());
        input.read_exact(&mut first[..bytes])?;
        &first[..bytes]
    } else {
        &[][..]
    };
    let details = format.details(
        cookie.as_deref().unwrap_or_default(),
        prefix,
        total - priming,
    )?;
    let decoder = format.open(cookie.as_deref().unwrap_or_default(), &details)?;
    input.seek(SeekFrom::Start(start))?;
    return Ok(Header {
        details,
        decoder,
        start,
        block,
        priming,
        total,
        largest,
        fixed,
        offsets,
    });
}
