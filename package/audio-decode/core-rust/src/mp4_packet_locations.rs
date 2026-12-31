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

/// The text payload of one QuickTime chapter and its start in media ticks.
pub struct TextSample {
    pub tick: u64,
    pub data: Range<u64>,
}

/// What:
/// Locate chapter text samples without reading the audio payload.
/// Why:
/// A track reference points to text stored in mdat.
/// Use the same
/// offset and range checks as playback and respect the caller's tag limits.
/// The input is an stbl body and the body range of the containing mdat.
/// In TypeScript,
/// `for (const chapter of index) readRange(chapter.data)`.
pub fn text_samples(
    table: &[u8],
    media: Range<u64>,
    limit: usize,
    bytes: usize,
) -> io::Result<Vec<TextSample>> {
    let count = word(required(table, b"stsz")?, 8)?;
    if count as usize > limit {
        return Err(unsupported("too many MP4 chapter samples"));
    }
    let index = Index::build(table, media, count, bytes)?;
    let runs = rows(required(table, b"stts")?, size_of::<[u32; 2]>())?;
    let mut samples = Vec::new();
    samples
        .try_reserve_exact(count as usize)
        .map_err(io::Error::other)?;
    let mut tick = 0;
    let mut number = 0;
    for run in runs.as_chunks::<8>().0 {
        let length = word(run, 0)?;
        let delta = word(run, 4)?;
        if length > count - number {
            return Err(invalid("MP4 chapter run exceeds its size table"));
        }
        for _ in 0..length {
            let (start, size) = index.get(number);
            samples.push(TextSample {
                tick,
                data: start..start + size as u64,
            });
            tick += u64::from(delta);
            number += 1;
        }
    }
    if number != count {
        return Err(invalid("MP4 chapters missing timestamps"));
    }
    return Ok(samples);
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
    pub(super) fn fixed_bytes(&self) -> Option<usize> {
        return match &self.sizes {
            Sizes::Fixed(size) => Some(*size as usize),
            Sizes::Variable(_) => None,
        };
    }

    /// Verify one complete frame per PCM packet before grouping adjacent frames.
    pub(super) fn matches_width(
        &self,
        width: u32,
    ) -> bool {
        return match &self.sizes {
            Sizes::Fixed(fixed) => *fixed == width,
            Sizes::Variable(offsets) => {
                for pair in offsets.array_windows::<2>() {
                    if pair[1] - pair[0] != u64::from(width) {
                        return false;
                    }
                }
                true
            }
        };
    }

    /// Data from adjacent chunks can be separated by a video payload.
    /// Never cross the end of this chunk in a grouped read.
    pub(super) fn consecutive(
        &self,
        number: u32,
        total: u32,
        limit: u32,
    ) -> u32 {
        let next = chunks_starting_at_or_before(&self.chunks, number);
        let after = match self.chunks.get(next) {
            Some(chunk) => chunk.first,
            None => total,
        };
        return limit.min(after - number);
    }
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
        let index = chunks_starting_at_or_before(&self.chunks, number);
        let chunk = &self.chunks[index - 1];
        let first = self.sizes.before(number);
        let end = self.sizes.before(number + 1);
        return (
            chunk.offset + (first - self.sizes.before(chunk.first)),
            (end - first) as usize,
        );
    }
}

/// Count chunks whose first packet number is at or before `number`.
fn chunks_starting_at_or_before(
    chunks: &[Chunk],
    number: u32,
) -> usize {
    let mut low = 0;
    let mut high = chunks.len();
    while low < high {
        let middle = low + (high - low) / 2;
        if chunks[middle].first <= number {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    return low;
}
