// SPDX-License-Identifier: LGPL-3.0-or-later
//! Native FLAC playback metadata and seek points.
//! Ported on 2026-12-31 from FFmpeg n9.1 `libavformat/flacdec.c`,
//! copyright (c) 2001 Fabrice Bellard.
//! The player handles tags separately.
//! Skip their data and look up seek points on demand.

/// What:
/// share frame precision and sample counts with the existing packet decoder.
/// Why:
/// a stream and a packet must interpret the same header identically.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StreamInfo, bits } from "./flac";
/// ```
use super::{
    StreamInfo,
    bits::invalid,
};
/// What:
/// standard byte reads and absolute seeks borrow the open source.
/// Why:
/// a fallback can continue from the position that it had before the probe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { FileHandle } from "node:fs/promises";
/// ```
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};

/// RFC 9639 section 8.5.1 stores two eight-byte fields and a two-byte sample count.
const POINT_BYTES: u64 = 18;
/// FLAC metadata lengths and recorded frame sizes occupy three bytes.
pub(super) const MAX_ENCODED: usize = (1 << 24) - 1;
/// A full frame header includes four fixed bytes,
/// up to seven number bytes,
/// two block-length bytes,
/// two rate bytes,
/// and one checksum.
pub(super) const MAX_HEADER: usize = 4 + 7 + 2 + 2 + 1;

/// Byte and sample positions for a known frame boundary.
#[derive(Clone, Copy, Debug)]
pub(super) struct Boundary {
    /// Absolute byte offset in the original source.
    pub offset: u64,
    /// First interleaved sample frame at this boundary.
    pub sample: u64,
}

/// What:
/// the subset of native metadata needed to play or seek.
/// Why:
/// never load artwork or an entire seek index into playback memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Metadata = { stream: StreamInfo, first: bigint, largest: number, table?: [bigint, bigint] };
/// ```
#[derive(Clone, Copy)]
pub(super) struct Metadata {
    /// Checked fields from the mandatory first block.
    pub stream: StreamInfo,
    /// File offset after the last metadata block.
    pub first: u64,
    /// The maximum on-wire size in bytes or zero when unknown.
    pub largest: usize,
    /// Seek table offset and entry count without copying the entries.
    table: Option<(u64, u64)>,
}

/// Decode a three-byte unsigned big-endian field.
fn size(bytes: &[u8]) -> usize {
    // Callers pass exactly three bytes from the checked metadata fields.
    return u32::from_be_bytes([0, bytes[0], bytes[1], bytes[2]]) as usize;
}

/// The caller can be reading a slice of an existing file starting at any offset.
fn advance(
    offset: u64,
    length: u64,
) -> io::Result<u64> {
    // A bogus metadata length must never wrap around to the beginning.
    return offset
        .checked_add(length)
        .ok_or_else(|| return invalid("FLAC byte offset exceeds the source address space"));
}

/// Read the signature,
/// the mandatory STREAMINFO block and the remaining block headers.
pub(super) fn read<R: Read + Seek>(
    input: &mut R,
    origin: u64,
) -> io::Result<Metadata> {
    // Exact reads handle arbitrary partial reads, including the first four signature bytes.
    let mut word = [0; 4];
    input.read_exact(&mut word)?;
    if &word != b"fLaC" {
        return Err(invalid("input does not start with the FLAC marker"));
    }
    // RFC 9639 section 8.2 specifies a 34-byte STREAMINFO payload.
    let mut info = [0; 34];
    input.read_exact(&mut word)?;
    if word[0] & 0x7f != 0 || size(&word[1..]) != info.len() {
        return Err(invalid("FLAC must start with a STREAMINFO metadata block"));
    }
    input.read_exact(&mut info)?;
    let stream = StreamInfo::read(&info)?;
    // The last three bytes of the frame-size pair state the largest packet.
    let largest = size(&info[7..10]);
    let mut next = advance(origin, (2 * word.len() + info.len()) as u64)?;
    let mut table = None;
    // The high bit identifies the last block. Its remaining seven bits encode the type.
    while word[0] & 0x80 == 0 {
        input.read_exact(&mut word)?;
        let payload = advance(next, word.len() as u64)?;
        let length = size(&word[1..]) as u64;
        match word[0] & 0x7f {
            0 => return Err(invalid("FLAC has a second STREAMINFO block")),
            3 => {
                // RFC 9639 section 8.5 permits just one table and complete entries.
                if table.is_some() || !length.is_multiple_of(POINT_BYTES) {
                    return Err(invalid("FLAC seek table is duplicate or incomplete"));
                }
                table = Some((payload, length / POINT_BYTES));
            }
            127 => return Err(invalid("FLAC metadata type 127 is forbidden")),
            // Comments, images, padding, cue sheets and future blocks are length-delimited.
            _ => {}
        }
        next = advance(payload, length)?;
        if length != 0 {
            // Do not read a large picture into playback memory.
            input.seek(SeekFrom::Start(next))?;
        }
    }
    return Ok(Metadata {
        stream,
        first: next,
        largest,
        table,
    });
}

/// Locate a frame using the stream's optional sparse index.
impl Metadata {
    /// Find the last indexed frame that does not begin after the target.
    /// A malformed offset is only a failed hint.
    /// The reader validates the header before using it.
    pub fn seek_point<R: Read + Seek>(
        &self,
        input: &mut R,
        target: u64,
    ) -> io::Result<Option<Boundary>> {
        let Some((base, mut upper)) = self.table else {
            return Ok(None);
        };
        let mut lower = 0;
        let mut result = None;
        // Binary search the sorted point numbers. All-ones placeholders sort last.
        while lower < upper {
            let middle = lower + (upper - lower) / 2;
            // Every index is inside the metadata block whose end was already checked.
            input.seek(SeekFrom::Start(base + middle * POINT_BYTES))?;
            let mut point = [0; POINT_BYTES as usize];
            input.read_exact(&mut point)?;
            // The first 16 bytes are the two whole 64-bit words of a seek point.
            let fields = point.as_chunks::<8>().0;
            let sample = u64::from_be_bytes(fields[0]);
            if sample == u64::MAX || sample > target {
                upper = middle;
            } else {
                lower = middle + 1;
                let relative = u64::from_be_bytes(fields[1]);
                // FFmpeg's reset_index_position adds the metadata length to each relative offset.
                if let Some(offset) = self.first.checked_add(relative) {
                    result = Some(Boundary {
                        offset,
                        sample,
                    });
                }
            }
        }
        return Ok(result);
    }
}
