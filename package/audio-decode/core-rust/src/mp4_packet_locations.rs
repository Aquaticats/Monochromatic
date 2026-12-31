//! What:
//!     ISO sample tables `stsz`,
//!     `stsc` and `stco` or `co64` map audio packet numbers to byte ranges in `mdat`.
//!     `stsz` gives each sample's byte size,
//!     `stsc` gives how many samples share each chunk
//!     and `stco`/`co64` give each chunk's file offset.
//!     Packet numbers here start at zero,
//!     while MP4 chunk numbers start at one.
//! Why:
//!     The MP4 reader returns compressed packets by number and must check every offset and count once,
//!     so a malformed table cannot point a decoder into metadata,
//!     another track or an earlier packet.
//!     ISO/IEC 14496-12 sections 8.7.3,
//!     8.7.4 and 8.7.5 define the sample size,
//!     chunk and offset tables.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Index {
//!   static build(table: Uint8Array, data: Range, count: number, allowance: number): Index;
//!   get(number: number): [bigint, number];
//! }
//! export function textSamples(table: Uint8Array, media: Range, limit: number, bytes: number): TextSample[];
//! ```

/// What:
///     `super` names the parent `mp4` module.
///     It supplies the bounded box helpers `child`,
///     `field`,
///     `required` and `word`,
///     plus `invalid` and `unsupported` error constructors.
/// Why:
///     Sample tables live inside the already-read `stbl` box body,
///     so their fields use the same big-endian readers and error kinds as every MP4 box.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { child, field, required, word, invalid, unsupported } from './mp4.ts';
/// ```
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
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result` and `io::Error`.
/// Why:
///     Every malformed sample table and failed reservation returns the same error type to the reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: the functions throw an Error.
/// ```
use std::io;
/// What:
///     `std::ops::Range` is Rust's half-open range `start..end`.
///     Its siblings `RangeInclusive` include the end and a plain pair has no length method.
/// Why:
///     One text sample's media-data byte range and the whole `mdat` body are half-open ranges.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ByteRange = { start: bigint; end: bigint };
/// ```
use std::ops::Range;

/// What:
///     `Sizes` stores how to find each packet's byte size:
///     either one fixed width for every packet or cumulative byte counts for variable sizes.
///     Cumulative byte counts give direct access even within a very long chunk,
///     and constant packet sizes never need an entry per packet.
///     Its siblings are a plain `Vec<u32>` of per-packet sizes,
///     which would need a summation walk,
///     and a map from packet to size,
///     which would use extra memory per entry.
/// Why:
///     The sample table can describe millions of equal packets;
///     a fixed width answers every query in constant time and a cumulative array lets one subtraction give a packet's end offset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Sizes = { kind: 'Fixed'; size: number } | { kind: 'Variable'; offsets: bigint[] };
/// ```
enum Sizes {
    /// Every packet has this byte width;
    /// the sibling variant holds per-packet offsets.
    Fixed(
        /// The single 32-bit packet byte width read from `stsz`.
        u32,
    ),
    /// Cumulative byte counts with one extra leading zero,
    /// indexed by packet number.
    Variable(
        /// Cumulative offsets;
        /// `Vec<u64>` owns one 64-bit total per packet boundary.
        Vec<u64>,
    ),
}

/// What:
///     `Chunk` is one MP4 chunk's first packet number and absolute file offset.
/// Why:
///     A chunk groups consecutive packets at one file offset,
///     and a grouped read must know where each chunk ends so it never crosses into video bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Chunk = { first: number; offset: bigint };
/// ```
struct Chunk {
    /// Zero-based number of the first packet in this chunk;
    /// `u32` matches MP4 sample and packet numbers.
    first: u32,
    /// Absolute byte offset of the chunk in the file;
    /// `u64` holds offsets above 4 GiB.
    offset: u64,
}

/// What:
///     `TextSample` is the text payload of one QuickTime chapter and its start in media ticks.
///     `tick` is the chapter start and `data` is its byte range in `mdat`.
/// Why:
///     File details reads chapter titles by locating these ranges without decoding audio,
///     and the caller then reads each range under its own size limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TextSample = { tick: bigint; data: ByteRange };
/// ```
pub struct TextSample {
    /// Start of this chapter in media ticks;
    /// `u64` matches sample timestamps and cumulative durations.
    pub tick: u64,
    /// Byte range of the chapter text in `mdat`;
    /// `Range<u64>` holds large file offsets.
    pub data: Range<u64>,
}

/// What:
///     `text_samples` locates chapter text samples without reading the audio payload.
///     `table` is an `stbl` body,
///     `media` is the body range of the containing `mdat`,
///     `limit` caps the number of chapter samples and `bytes` caps one packet's byte size.
///     `Vec<TextSample>` is an owned list because the caller keeps it after this call.
/// Why:
///     A QuickTime chapter track reference points to text stored in `mdat`;
///     using the same offset and range checks as playback and respecting the caller's tag limits
///     keeps a malformed chapter table from reading outside media data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textSamples(table: Uint8Array, media: ByteRange, limit: number, bytes: number): TextSample[] {
///   // count stsz samples, build Index, walk stts runs assigning ticks and sample ranges
/// }
/// ```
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
    // `Vec::new()` starts an empty chapter list that grows to the checked sample count.
    let mut samples = Vec::new();
    samples
        .try_reserve_exact(count as usize)
        .map_err(io::Error::other)?;
    let mut tick = 0;
    let mut number = 0;
    // Each stts run is eight bytes: a sample count and a per-sample tick delta.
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

/// What:
///     `Index` is the validated packet-to-byte-range index of one audio or chapter track.
///     `chunks` holds per-chunk first packet and offset,
///     `sizes` the per-packet sizes and `largest` the largest single packet length in bytes.
/// Why:
///     Playback builds one index per track at open time and uses it to read packets and group adjacent ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class Index {
///   chunks: Chunk[]; sizes: Sizes; largest: number;
/// }
/// ```
pub(super) struct Index {
    /// Chunk records in increasing packet order;
    /// `Vec<Chunk>` owns a runtime-length list.
    chunks: Vec<Chunk>,
    /// Packet size lookup,
    /// either fixed width or cumulative offsets.
    sizes: Sizes,
    /// Largest packet byte length,
    /// exposed to size the playback packet buffer.
    pub(super) largest: usize,
}

/// What:
///     `rows` validates one FullBox sample-table body and returns its fixed-width row bytes.
///     `width` is the byte width of one row and the returned `&[u8]` borrows the rows only.
/// Why:
///     A version other than zero changes the row layout,
///     and a declared count that disagrees with the payload must fail before any row is read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rows(bytes: Uint8Array, width: number): Uint8Array {
///   if (readU32(bytes, 0) !== 0) throw unsupported('unknown MP4 sample table version');
///   const count = readU32(bytes, 4);
///   const data = bytes.subarray(8);
///   if (count === 0 || count * width !== data.length) throw invalid('MP4 sample table length disagrees with its count');
///   return data;
/// }
/// ```
fn rows(
    bytes: &[u8],
    width: usize,
) -> io::Result<&[u8]> {
    if word(bytes, 0)? != 0 {
        return Err(unsupported("unknown MP4 sample table version"));
    }
    let count = word(bytes, 4)? as usize;
    let data = &bytes[8..];
    // `checked_mul` rejects a count whose row product overflows `usize`.
    if count == 0 || count.checked_mul(width) != Some(data.len()) {
        return Err(invalid("MP4 sample table length disagrees with its count"));
    }
    return Ok(data);
}

/// What:
///     The `impl Sizes` block reads an `stsz` payload and answers how many bytes precede a packet.
///     `Sizes` is the enum of the two size-table layouts above.
/// Why:
///     The packet number and total byte count come from these same helpers,
///     so keeping them on `Sizes` lets the index validate chunks with one lookup each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Sizes
/// ```
impl Sizes {
    /// What:
    ///     `read` parses an `stsz` body into fixed or variable sizes and returns the layout and largest packet.
    ///     `bytes` is the box body,
    ///     `count` the expected sample count and `allowance` the largest accepted packet.
    /// Why:
    ///     A fixed size word means every packet has the same width,
    ///     while a zero fixed size means a per-packet table must have exactly `count` entries;
    ///     rejecting oversized or zero packets stops invalid offsets before they reach playback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static read(bytes: Uint8Array, count: number, allowance: number): [Sizes, number] {
    ///   // validate version and count, branch on fixedSize; build cumulative offsets for variable sizes
    /// }
    /// ```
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
        // `as_chunks::<4>()` splits the table into 4-byte entries and reports any remainder.
        let (lengths, tail) = data.as_chunks::<4>();
        if !tail.is_empty() || lengths.len() != count as usize {
            return Err(invalid("invalid MP4 packet size count"));
        }
        // `Vec::new()` starts the cumulative offsets; one extra leading zero is pushed next.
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

    /// What:
    ///     `before` returns the total byte size of packets `0..packet`.
    /// Why:
    ///     Subtracting two `before` values gives one packet's offset inside its chunk or,
    ///     for grouped reads,
    ///     the byte span of a whole chunk's packets.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// before(packet: number): bigint {
    ///   return this.kind === 'Fixed' ? BigInt(this.size) * BigInt(packet) : this.offsets[packet];
    /// }
    /// ```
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

/// What:
///     The `impl Index` block answers sample-layout and byte-range queries for playback.
/// Why:
///     Playback groups adjacent fixed-size packets and reads one packet range at a time,
///     so these queries live on the validated index.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Index
/// ```
impl Index {
    /// What:
    ///     `fixed_bytes` returns the fixed packet width when every packet has one width,
    ///     or `None`.
    /// Why:
    ///     Playback can read several packets with one fixed-stride copy when the width is constant,
    ///     and must fall back to per-packet offsets otherwise.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// fixedBytes(): number | undefined { return this.sizes.kind === 'Fixed' ? this.sizes.size : undefined; }
    /// ```
    pub(super) fn fixed_bytes(&self) -> Option<usize> {
        return match &self.sizes {
            Sizes::Fixed(size) => Some(*size as usize),
            Sizes::Variable(_) => None,
        };
    }

    /// What:
    ///     `matches_width` verifies that every packet is exactly `width` bytes,
    ///     as one interleaved PCM frame is.
    /// Why:
    ///     QuickTime PCM layouts this reader decodes require one complete PCM frame per ISO sample,
    ///     and grouping adjacent frames is safe only when every packet matches that byte width.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// matchesWidth(width: number): boolean {
    ///   return this.sizes.kind === 'Fixed' ? this.sizes.size === width : everyAdjacentDiffEquals(this.sizes.offsets, width);
    /// }
    /// ```
    pub(super) fn matches_width(
        &self,
        width: u32,
    ) -> bool {
        return match &self.sizes {
            Sizes::Fixed(fixed) => *fixed == width,
            Sizes::Variable(offsets) => {
                // `array_windows::<2>()` visits each adjacent pair of cumulative offsets.
                for pair in offsets.array_windows::<2>() {
                    if pair[1] - pair[0] != u64::from(width) {
                        return false;
                    }
                }
                true
            }
        };
    }

    /// What:
    ///     `consecutive` returns how many packets starting at `number` lie in the same chunk,
    ///     capped by `limit` and the track's total packet `total`.
    /// Why:
    ///     Data from adjacent chunks can be separated by a video payload,
    ///     so a grouped read must never cross the end of this chunk.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// consecutive(number: number, total: number, limit: number): number {
    ///   const next = chunksStartingAtOrBefore(this.chunks, number);
    ///   const after = next < this.chunks.length ? this.chunks[next].first : total;
    ///   return Math.min(limit, after - number);
    /// }
    /// ```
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
    ///     `build` walks chunk offsets and their packet-count runs together to build a validated `Index`.
    ///     `table` is the `stbl` body,
    ///     `data` the `mdat` body range,
    ///     `count` the expected packet count
    ///     and `allowance` the largest accepted packet.
    /// Why:
    ///     A malformed switch point must never redirect a decoder into metadata,
    ///     a different track
    ///     or a packet already returned;
    ///     checking every chunk offset and byte span together enforces that once.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static build(table: Uint8Array, data: ByteRange, count: number, allowance: number): Index {
    ///   // read stsz, stco or co64, stsc; walk chunks in order checking packet counts and mdat bounds
    /// }
    /// ```
    pub(super) fn build(
        table: &[u8],
        data: Range<u64>,
        count: u32,
        allowance: usize,
    ) -> io::Result<Self> {
        let (sizes, largest) = Sizes::read(required(table, b"stsz")?, count, allowance)?;
        // Exactly one of stco (32-bit offsets) or co64 (64-bit offsets) supplies chunk positions.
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
        // `Vec::new()` starts the validated chunk list, reserved to the chunk-offset count.
        let mut chunks = Vec::new();
        chunks
            .try_reserve_exact(offsets.len() / width)
            .map_err(io::Error::other)?;
        let mut first = 0_u32;
        let mut floor = data.start;
        let mut per_chunk = 0;
        for (index, bytes) in offsets.chunks_exact(width).enumerate() {
            // Chunk numbers are one-based in stsc while packet numbers here are zero-based.
            let number = index as u32 + 1;
            if !runs.is_empty() && word(runs, 0)? == number {
                per_chunk = word(runs, 4)?;
                if word(runs, 8)? != 1 || per_chunk == 0 {
                    return Err(unsupported("MP4 chunk has no packets or changes format"));
                }
                // Advance the stsc cursor past one three-word entry.
                runs = &runs[size_of::<[u32; 3]>()..];
            }
            let offset = if width == size_of::<u32>() {
                u64::from(word(bytes, 0)?)
            } else {
                u64::from_be_bytes(field(bytes, 0)?)
            };
            // A chunk cannot claim more packets than remain, nor start before the previous chunk ended.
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

    /// What:
    ///     `get` returns the absolute byte offset and byte length of packet `number`.
    /// Why:
    ///     Every boundary was checked together during construction,
    ///     so this lookup needs no further error and can answer directly from the chunk and size tables.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// get(number: number): [bigint, number] {
    ///   const chunk = this.chunks[chunksStartingAtOrBefore(this.chunks, number) - 1];
    ///   const first = this.sizes.before(number); const end = this.sizes.before(number + 1);
    ///   return [chunk.offset + (first - this.sizes.before(chunk.first)), Number(end - first)];
    /// }
    /// ```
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

/// What:
///     `chunks_starting_at_or_before` returns how many chunks have a first packet number at or before `number`.
///     It uses a manual binary search over the sorted chunk list.
///     `usize` is the count/index type;
///     its siblings `u32` and `u64` would need casts for slice indexing.
/// Why:
///     Both `consecutive` and `get` need the same predecessor search,
///     and a named helper states that boundary once for both callers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function chunksStartingAtOrBefore(chunks: Chunk[], number: number): number {
///   let low = 0; let high = chunks.length;
///   while (low < high) { const mid = Math.floor((low + high) / 2); if (chunks[mid].first <= number) low = mid + 1; else high = mid; }
///   return low;
/// }
/// ```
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
