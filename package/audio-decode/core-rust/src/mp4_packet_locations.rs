//! ISO sample tables stsz,
//! stsc and stco or co64 map audio packet numbers
//! to bytes.
//! Packet numbers here start at zero.
//! MP4 chunk numbers start at one.

use super::{
    boxes::{
        child,
        field,
        required,
        word,
    },
    invalid,
    unsupported,
};
use std::io;
use std::ops::Range;

/// Cumulative byte counts give direct access even within a very long chunk.
/// Constant packet sizes never need an entry per packet.
enum Sizes {
    Fixed(u32),
    Variable(Vec<u64>),
}

struct Chunk {
    first: u32,
    offset: u64,
}

pub(super) struct Index {
    chunks: Vec<Chunk>,
    sizes: Sizes,
    pub(super) largest: usize,
}

fn rows(
    bytes: &[u8],
    width: usize,
) -> io::Result<&[u8]> {
    if word(bytes, 0)? != 0 {
        return Err(unsupported("unknown MP4 sample table version"));
    }
    let count = word(bytes, 4)? as usize;
    let data = &bytes[8..];
    if count == 0 || count.checked_mul(width) != Some(data.len()) {
        return Err(invalid("MP4 sample table length disagrees with its count"));
    }
    return Ok(data);
}

impl Sizes {
    fn read(
        bytes: &[u8],
        count: u32,
        allowance: usize,
    ) -> io::Result<(Self, usize)> {
        if word(bytes, 0)? != 0 || word(bytes, 8)? != count {
            return Err(invalid("MP4 packet sizes and timestamps disagree"));
        }
        let fixed = word(bytes, 4)?;
        let data = &bytes[12..];
        if fixed != 0 {
            if !data.is_empty() || fixed as usize > allowance {
                return Err(unsupported("unsupported MP4 fixed packet size"));
            }
            return Ok((Self::Fixed(fixed), fixed as usize));
        }
        let (lengths, tail) = data.as_chunks::<4>();
        if !tail.is_empty() || lengths.len() != count as usize {
            return Err(invalid("invalid MP4 packet size count"));
        }
        let mut offsets = Vec::new();
        offsets
            .try_reserve_exact(lengths.len() + 1)
            .map_err(io::Error::other)?;
        offsets.push(0);
        let mut largest = 0;
        let mut total = 0_u64;
        for &entry in lengths {
            let size = u32::from_be_bytes(entry);
            if size == 0 || size as usize > allowance {
                return Err(unsupported("empty or oversized MP4 packet"));
            }
            // Both the sample count and size are at most u32::MAX.
            total += u64::from(size);
            offsets.push(total);
            largest = largest.max(size as usize);
        }
        return Ok((Self::Variable(offsets), largest));
    }

    fn before(
        &self,
        packet: u32,
    ) -> u64 {
        return match self {
            Self::Fixed(width) => u64::from(*width) * u64::from(packet),
            Self::Variable(entries) => entries[packet as usize],
        };
    }
}

impl Index {
    /// What:
    /// Walk chunk offsets and their packet-count runs together.
    /// Why:
    /// A malformed switch point must never redirect a decoder into metadata,
    /// a different track,
    /// or a packet already returned.
    /// In TypeScript,
    /// `for (const chunk of chunks) checkRange(offset, bytesIn(chunk))`.
    pub(super) fn build(
        table: &[u8],
        data: Range<u64>,
        count: u32,
        allowance: usize,
    ) -> io::Result<Self> {
        let (sizes, largest) = Sizes::read(required(table, b"stsz")?, count, allowance)?;
        let (positions, width) = match (child(table, b"stco")?, child(table, b"co64")?) {
            (Some(offsets), None) => (offsets, size_of::<u32>()),
            (None, Some(offsets)) => (offsets, size_of::<u64>()),
            _ => return Err(invalid("MP4 needs one chunk offset table")),
        };
        let offsets = rows(positions, width)?;
        let mut runs = rows(required(table, b"stsc")?, size_of::<[u32; 3]>())?;
        if word(runs, 0)? != 1 {
            return Err(invalid(
                "MP4 first packet count does not start at chunk one",
            ));
        }
        let mut chunks = Vec::new();
        chunks
            .try_reserve_exact(offsets.len() / width)
            .map_err(io::Error::other)?;
        let mut first = 0_u32;
        let mut floor = data.start;
        let mut per_chunk = 0;
        for (index, bytes) in offsets.chunks_exact(width).enumerate() {
            let number = index as u32 + 1;
            if !runs.is_empty() && word(runs, 0)? == number {
                per_chunk = word(runs, 4)?;
                if word(runs, 8)? != 1 || per_chunk == 0 {
                    return Err(unsupported("MP4 chunk has no packets or changes format"));
                }
                runs = &runs[size_of::<[u32; 3]>()..];
            }
            let offset = if width == size_of::<u32>() {
                u64::from(word(bytes, 0)?)
            } else {
                u64::from_be_bytes(field(bytes, 0)?)
            };
            if per_chunk > count - first || offset < floor {
                return Err(invalid("MP4 overlapping chunk or excess packets"));
            }
            let after = first + per_chunk;
            let size = sizes.before(after) - sizes.before(first);
            if offset > data.end || size > data.end - offset {
                return Err(invalid("MP4 audio chunk outside media data"));
            }
            chunks.push(Chunk {
                first,
                offset,
            });
            floor = offset + size;
            first = after;
        }
        if first != count || !runs.is_empty() {
            return Err(invalid("MP4 chunk counts disagree with sample table"));
        }
        return Ok(Self {
            chunks,
            sizes,
            largest,
        });
    }

    /// All boundaries were checked together during construction.
    pub(super) fn get(
        &self,
        number: u32,
    ) -> (u64, usize) {
        let index = self
            .chunks
            .partition_point(|entry| return entry.first <= number);
        let chunk = &self.chunks[index - 1];
        let first = self.sizes.before(number);
        let end = self.sizes.before(number + 1);
        return (
            chunk.offset + (first - self.sizes.before(chunk.first)),
            (end - first) as usize,
        );
    }
}
