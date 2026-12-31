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
/// What:
/// walk the CAF chunks in a sibling file and hand back the fields this file indexes.
/// Why:
/// the chunk walk and the packet addressing both grow past the repository's line limit in one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { scan } from './caf_chunks.ts';
/// ```
#[path = "caf_chunks.rs"]
mod chunks;
/// What:
/// use the bounded metadata and compressed packet sizes shared with MP4.
/// Why:
/// both transports feed the same AAC and ALAC decoders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { METADATA_LIMIT } from "./mp4_playback";
/// ```
use super::{
    Details,
    format::{
        Decoder,
        Format,
    },
    invalid,
};
use crate::mp4_playback::METADATA_LIMIT;
use chunks::{
    Sections,
    scan,
    size,
};
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};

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
