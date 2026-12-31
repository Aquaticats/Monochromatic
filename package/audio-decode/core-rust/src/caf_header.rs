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
            if value == 0 {
                return Err(invalid("empty CAF packet"));
            }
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
    offsets: Vec<u64>,
}

impl Header {
    /// Translate an actual output position on the coded timeline into input bytes.
    pub fn packet(
        &self,
        frame: u64,
    ) -> io::Result<(u64, usize)> {
        let (offset, count) = if self.fixed != 0 {
            (
                frame / self.block * self.largest,
                self.fixed * (self.total - frame).min(self.block) / self.block,
            )
        } else {
            let index = usize::try_from(frame / self.block)
                .map_err(|_| return invalid("CAF packet number overflow"))?;
            let Some(pair) = self
                .offsets
                .get(index..)
                .and_then(|tail| return tail.first_chunk::<2>())
            else {
                return Err(invalid("CAF packet table ended before the audio"));
            };
            (pair[0], pair[1] - pair[0])
        };
        return Ok((self.start + offset, count as usize));
    }
}

/// Validate cumulative packet sizes against the declared audio range and
/// the valid-frame interval against the number of full coded packets.
fn variable(
    format: &Format,
    table: &[u8],
    length: u64,
) -> io::Result<(Vec<u64>, u64, u64, u64)> {
    let Some((fields, mut data)) = table.split_first_chunk::<24>() else {
        return Err(invalid("CAF requires a complete packet table"));
    };
    let count = u64::from_be_bytes(*fields.first_chunk().expect("packet count"));
    if count == 0
        || count > data.len() as u64
        || count >= (METADATA_LIMIT / size_of::<u64>()) as u64
    {
        return Err(invalid("invalid CAF packet count"));
    }
    let valid = u64::from_be_bytes(*fields[8..].first_chunk().expect("sample count"));
    let delay = u64::from(u32::from_be_bytes(
        *fields[16..].first_chunk().expect("priming"),
    ));
    let remainder = u64::from(u32::from_be_bytes(*fields.last_chunk().expect("padding")));
    let coded = count * u64::from(format.frames);
    let end = delay
        .checked_add(valid)
        .ok_or_else(|| return invalid("CAF sample count overflow"))?;
    if valid == 0
        || end > coded
        || remainder > coded - end
        || coded - end >= u64::from(format.frames)
    {
        return Err(invalid(
            "CAF packet durations disagree with the audio length",
        ));
    }
    let mut offsets = Vec::with_capacity(count as usize + 1);
    let mut offset = 0_u64;
    let mut largest = 0;
    for _ in 0..count {
        offsets.push(offset);
        let bytes = size(&mut data)?;
        offset += bytes;
        largest = largest.max(bytes);
    }
    if offset != length {
        return Err(invalid("CAF packet lengths disagree with the data chunk"));
    }
    offsets.push(offset);
    return Ok((offsets, delay, end, largest));
}

/// Name the fixed descriptor and locate the one audio range.
/// The caller can
/// open fixed-width held audio without a tail seek or an end-of-file probe.
pub(super) fn read<R: Read + Seek>(
    input: &mut R,
    origin: u64,
    complete: bool,
) -> io::Result<Header> {
    let mut marker = [0; 8];
    input.read_exact(&mut marker)?;
    if &marker[..6] != b"caff\x00\x01" || section(input)? != (*b"desc", 32) {
        return Err(invalid("missing CAF version or audio description"));
    }
    let mut description = [0; 32];
    input.read_exact(&mut description)?;
    let format = Format::read(&description)?;
    let mut cursor = origin
        .checked_add(52)
        .ok_or_else(|| return invalid("CAF description position overflow"))?;
    let mut cookie = None;
    let mut table = None;
    let mut audio = None;
    let (start, length) = loop {
        let (tag, raw_size) = section(input)?;
        let body = cursor
            .checked_add(12)
            .ok_or_else(|| return invalid("CAF chunk position overflow"))?;
        let len = if raw_size == -1 && tag == *b"data" && complete {
            let end = input.seek(SeekFrom::End(0))?;
            input.seek(SeekFrom::Start(body))?;
            end.checked_sub(body)
                .ok_or_else(|| return invalid("CAF audio beyond EOF"))?
        } else {
            u64::try_from(raw_size).map_err(|_| return invalid("negative CAF chunk size"))?
        };
        let end = body
            .checked_add(len)
            .ok_or_else(|| return invalid("CAF chunk end overflow"))?;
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
                cookie = Some(metadata(input, len)?);
            }
            b"pakt" if format.bytes == 0 => {
                if table.is_some() {
                    return Err(invalid("duplicate CAF packet table"));
                }
                table = Some(metadata(input, len)?);
            }
            _ => {}
        }
        if let Some(range) = audio
            && (format.bytes != 0 || (table.is_some() && cookie.is_some()))
        {
            break range;
        }
        input.seek(SeekFrom::Start(end))?;
        cursor = end;
    };
    let block = u64::from(format.block());
    let (fixed, offsets, priming, total, largest) = if format.bytes != 0 {
        let bytes = u64::from(format.bytes);
        if !length.is_multiple_of(bytes) {
            return Err(invalid("partial CAF sample block"));
        }
        let frames = u64::from(format.frames);
        let count = (length / bytes)
            .checked_mul(frames)
            .ok_or_else(|| return invalid("CAF duration overflow"))?;
        let amount = bytes * (block / frames);
        (amount, Vec::new(), 0, count, amount)
    } else {
        let (positions, delay, last, maximum) =
            variable(&format, table.as_deref().unwrap_or_default(), length)?;
        (0, positions, delay, last, maximum)
    };
    let (details, decoder) = format.open(cookie.as_deref().unwrap_or_default(), total - priming)?;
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
