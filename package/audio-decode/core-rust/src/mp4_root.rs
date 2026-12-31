//! What:
//!     Scan top-level MP4 root boxes by their declared extents.
//!     An MP4 file starts with an `ftyp` box and then can hold `moov` movie metadata,
//!     `mdat` media bytes,
//!     `sidx` segment indexes and,
//!     for fragmented files,
//!     `moof` fragments.
//! Why:
//!     A held reader knows which byte it wants next without a speculative seek to EOF or a buffered read,
//!     and skipping an `mdat` by its declared size keeps opening independent of the song's compressed length.
//!     ISO/IEC 14496-12 section 4.2 defines the box header and extents this module validates.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Header = { kind: string; body: { start: bigint; end: bigint } };
//! export function header(input: ReadSeek, at: bigint, limit: bigint): Header | undefined;
//! export function nextBox(input: ReadSeek, at: bigint, limit: { value: bigint }): Header | undefined;
//! export function locate(input: ReadSeek, start: bigint, allowance: number, tailAvailable: boolean): Movie;
//! ```

/// What:
///     `super` names the parent `mp4` module.
///     It supplies the bounded box helpers `field` (fixed-width bytes) and `word` (a big-endian 32-bit word),
///     plus `invalid` and `unsupported` error constructors.
/// Why:
///     Root box headers use the same field widths and error categories as every nested box.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { field, word } from './mp4_boxes.ts';
/// import { invalid, unsupported } from './mp4.ts';
/// ```
use super::{
    boxes::{
        field,
        word,
    },
    invalid,
    unsupported,
};
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` supplies `io::Result` and `io::Error`,
///     while `Read` and `Seek` are the caller's byte source traits and
///     `SeekFrom` names an absolute or relative cursor position.
/// Why:
///     Root scanning seeks directly across large boxes and must handle a held source that returns WouldBlock or Interrupted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { open, FileHandle } from 'node:fs/promises';
/// // seek is fileHandle.seek(offset); read is fileHandle.read(buffer);
/// ```
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};
/// What:
///     `std::ops::Range` is Rust's half-open byte range `start..end`.
///     Its siblings `RangeInclusive` include the end and a plain pair has no length method.
/// Why:
///     A box body and an `mdat` range are described by a start and one-past-the-end byte offset.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ByteRange = { start: bigint; end: bigint };
/// ```
use std::ops::Range;

/// What:
///     `metadata` is the sibling module that reads the movie's sample tables while skipping artwork and padding.
/// Why:
///     The root scanner can hand a large `moov` body to the filtered walker instead of retaining it whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as metadata from './mp4_metadata.ts';
/// ```
#[path = "mp4_metadata.rs"]
mod metadata;

/// What:
///     `HEADER` is the eight-byte width of an ordinary ISO box header:
///     a 32-bit size and a four-byte type.
///     `usize` matches byte offsets and slice lengths;
///     its siblings `u32` and `u64` would need casts at index arithmetic.
/// Why:
///     Every root box body starts this many bytes after its start,
///     and `append` reserves this header width.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HEADER = 8;
/// ```
const HEADER: usize = size_of::<[u32; 2]>();

/// What:
///     `Header` describes one ISO box found at a root offset:
///     `kind` is its four-byte type and `body` is its absolute byte range excluding the header.
/// Why:
///     Callers validate spans and skip payloads from the declared range without reading media bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Header = { kind: string; body: { start: bigint; end: bigint } };
/// ```
pub struct Header {
    /// Four-byte box type such as `moov`,
    /// `mdat` or `ftyp`;
    /// `[u8; 4]` holds inline bytes without allocating.
    pub kind: [u8; 4],
    /// Absolute byte range of the box body,
    /// excluding its header.
    /// `Range<u64>` uses 64-bit file offsets;
    /// `Range<usize>` varies by platform and cannot hold large files on 32-bit.
    pub body: Range<u64>,
}

/// What:
///     `header` reads the next ISO box from `input` at byte offset `at` and validates its extent against `limit`.
///     It returns `Ok(None)` at a clean boundary and an error for a truncated or out-of-range header.
/// Why:
///     A short header is malformed,
///     while a held source can instead finish cleanly at a box boundary
///     or return `WouldBlock` during the header.
///     The body slice is calculated only after the size proves it lies inside `at..limit`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function header(input: ReadSeek, at: bigint, limit: bigint): Header | undefined {
///   if (at >= limit) return undefined;
///   const bytes = readAt(input, at, 8);
///   // parse 32-bit size or 64-bit extended size, validate against limit, return body range
/// }
/// ```
pub fn header<R: Read + Seek>(
    input: &mut R,
    at: u64,
    limit: u64,
) -> io::Result<Option<Header>> {
    if at >= limit {
        return Ok(None);
    }
    if limit - at < HEADER as u64 {
        return Err(invalid("short MP4 box header"));
    }
    input.seek(SeekFrom::Start(at))?;
    let mut bytes = [0; HEADER];
    let read = loop {
        match input.read(&mut bytes) {
            // A signal-interrupted read is retried without counting as a short file.
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            // An open-ended range at a clean EOF boundary has no next box.
            Ok(0) if limit == u64::MAX => return Ok(None),
            result => break result?,
        }
    };
    // Complete the header if the first read returned fewer than eight bytes.
    input.read_exact(&mut bytes[read..])?;
    let kind = field::<4>(&bytes, size_of::<u32>())?;
    let (length, size) = match word(&bytes, 0)? {
        // Size zero means this box runs to the given limit.
        0 => (HEADER, limit - at),
        1 => {
            let mut extended = [0; size_of::<u64>()];
            if limit - at < (HEADER + extended.len()) as u64 {
                return Err(invalid("short extended MP4 box header"));
            }
            input.read_exact(&mut extended)?;
            (HEADER + extended.len(), u64::from_be_bytes(extended))
        }
        // Any other size is the total box size in 32 bits.
        n => (HEADER, u64::from(n)),
    };
    // A size smaller than its own header or past the parent limit is corrupt.
    if size < length as u64 || size > limit - at {
        return Err(invalid("MP4 box outside the enclosing range"));
    }
    return Ok(Some(Header {
        kind,
        body: at + length as u64..at + size,
    }));
}

/// What:
///     `header` at a complete top-level box boundary:
///     `next_box` asks the shared tag reader
///     when the ordinary box parser rejects the remaining bytes as a trailing ID3 or APE tag.
///     `limit: &mut u64` is a mutable borrow of the caller's end offset;
///     it shrinks to `at` when trailing tags begin there.
/// Why:
///     Some muxers append tags after the last box,
///     and nested boxes and required media payloads retain their strict bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nextBox(input: ReadSeek, at: bigint, limit: { value: bigint }): Header | undefined {
///   try { return header(input, at, limit.value); }
///   catch (e) { if (e.kind === 'InvalidData' && limit.value !== MAX && trailingStart(input, at, limit.value) === at) { limit.value = at; return undefined; } throw e; }
/// }
/// ```
pub fn next_box<R: Read + Seek>(
    input: &mut R,
    at: u64,
    limit: &mut u64,
) -> io::Result<Option<Header>> {
    let result = header(input, at, *limit);
    if let Err(error) = &result
        && error.kind() == io::ErrorKind::InvalidData
        && *limit != u64::MAX
        && crate::prefix::trailing_start(input, at, *limit)? == at
    {
        *limit = at;
        return Ok(None);
    }
    return result;
}

/// What:
///     `append` reads `size` bytes from `input` into `bytes` only after checking the metadata allowance.
///     `bytes: &mut Vec<u8>` is a mutable borrow of the output byte list;
///     `Vec<u8>` is owned,
///     while its sibling `&[u8]` could not grow.
/// Why:
///     This works with an incompletely downloaded source and bounds both physical and retained size,
///     so a declared box size cannot make the reader allocate past its allowance.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function append(input: ReadSeek, bytes: number[], size: bigint, allowance: number): void {
///   if (size > BigInt(allowance - bytes.length)) throw unsupported('MP4 tables exceed the metadata allowance');
///   const start = bytes.length; bytes.length += Number(size);
///   input.readExact(bytes, start);
/// }
/// ```
pub(super) fn append<R: Read>(
    input: &mut R,
    bytes: &mut Vec<u8>,
    size: u64,
    allowance: usize,
) -> io::Result<()> {
    if size > allowance.saturating_sub(bytes.len()) as u64 {
        return Err(unsupported("MP4 tables exceed the metadata allowance"));
    }
    let count = size as usize;
    let start = bytes.len();
    // `try_reserve` reports allocation failure without aborting the process.
    bytes.try_reserve(count).map_err(io::Error::other)?;
    bytes.resize(start + count, 0);
    input.read_exact(&mut bytes[start..])?;
    return Ok(());
}

/// What:
///     `Movie` holds the retained movie tables and the file coordinates needed for later fragment reads.
///     `metadata` is the rebuilt `moov` bytes,
///     `data` is the optional `mdat` range,
///     `origin` is the root start offset in the caller's source,
///     `at` is the next unread byte,
///     `limit` is the known file end,
///     and `indices` holds each `sidx` offset and payload.
/// Why:
///     Fragment playback starts where this scan stopped and needs the movie tables and media range together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Movie = {
///   metadata: Uint8Array; data?: ByteRange; origin: bigint; at: bigint;
///   limit: bigint; indices: Array<[bigint, Uint8Array]>;
/// };
/// ```
pub(super) struct Movie {
    /// Rebuilt movie box bytes retained for track and timing parsing.
    pub(super) metadata: Vec<u8>,
    /// Optional absolute `mdat` body range;
    /// `None` means no media box was seen.
    pub(super) data: Option<Range<u64>>,
    /// Root start offset in the caller's source,
    /// subtracted from stored offsets later.
    pub(super) origin: u64,
    /// Byte position where the scan stopped,
    /// the first fragment header or the file end.
    pub(super) at: u64,
    /// End offset of the scan,
    /// either the real file end or `u64::MAX` for a held source.
    pub(super) limit: u64,
    /// Each `sidx` box's absolute end offset and retained payload,
    /// used for duration hints.
    pub(super) indices: Vec<(u64, Vec<u8>)>,
}

/// What:
///     `locate` inspects only top-level headers and the movie metadata,
///     returning the found `Movie`.
///     `start` is the first box offset,
///     `allowance` bounds retained metadata and `tail_available` says whether the source can seek to its end now.
/// Why:
///     A large `mdat` can precede `moov`,
///     and seeking across it keeps open cost independent of the song's compressed length.
///     A held source without a known end stops once it has seen both movie and media boxes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function locate(input: ReadSeek, start: bigint, allowance: number, tailAvailable: boolean): Movie {
///   let limit = tailAvailable ? input.size() : MAX;
///   // walk root boxes: require ftyp first, keep moov/mdat, collect sidx when tail known, stop at moof
/// }
/// ```
pub(super) fn locate<R: Read + Seek>(
    input: &mut R,
    start: u64,
    allowance: usize,
    tail_available: bool,
) -> io::Result<Movie> {
    let mut limit = if tail_available {
        input.seek(SeekFrom::End(0))?
    } else {
        u64::MAX
    };
    let mut at = start;
    let mut movie = None;
    let mut media = None;
    let mut indices = Vec::new();
    let mut available = allowance;
    while let Some(item) = next_box(input, at, &mut limit)? {
        if at == start && &item.kind != b"ftyp" {
            return Err(unsupported("MP4 file type must come first"));
        }
        if &item.kind == b"moof" {
            // Stream the first fragment on demand, starting at the header.
            break;
        }
        at = item.body.end;
        match &item.kind {
            b"moov" => {
                if movie.is_some() {
                    return Err(unsupported("multiple MP4 movie headers"));
                }
                movie = Some(metadata::read(input, item.body, allowance)?);
            }
            b"mdat" => {
                if media.is_some() {
                    return Err(unsupported("multiple MP4 media boxes"));
                }
                media = Some(item.body);
            }
            b"sidx" if tail_available => {
                // `Vec::new()` starts an empty index payload for this segment index box.
                let mut index = Vec::new();
                append(input, &mut index, at - item.body.start, available)?;
                available -= index.len();
                if index.is_empty() {
                    return Err(invalid("empty MP4 segment index"));
                }
                indices.try_reserve(1).map_err(io::Error::other)?;
                indices.push((at, index));
            }
            // Other root boxes are skipped by their declared size.
            _ => {}
        }
        if !tail_available && movie.is_some() && media.is_some() {
            break;
        }
    }
    let Some(metadata) = movie else {
        return Err(invalid("missing MP4 movie"));
    };
    return Ok(Movie {
        metadata,
        data: media,
        origin: start,
        at,
        limit,
        indices,
    });
}

/// What:
///     `trailer_tests` is the test module for files with trailing tags after the last MP4 box.
/// Why:
///     The fallback from a malformed root box to the shared tag reader is tested in a sidecar file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // tests in mp4_trailer_tests.rs
/// ```
#[cfg(test)]
#[path = "mp4_trailer_tests.rs"]
mod trailer_tests;
