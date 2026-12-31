//! What:
//!     Read the movie's sample tables without retaining artwork or padding.
//!     A `moov` box can hold an audio `trak`,
//!     a video `trak` with a huge sample index,
//!     `udta` metadata with cover art,
//!     and free space;
//!     this module keeps only the boxes playback and iTunes gapless reading need,
//!     rebuilding the box hierarchy so duplicate checks and `iTunSMPB` handling are identical for small and large headers.
//! Why:
//!     A two-hour looping movie header reached 12 MiB in the README measurement,
//!     while the retained playback tables have a fixed metadata allowance.
//!     ISO/IEC 14496-12 section 8.2.1 defines the container box layout this walk follows.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function readMovie(input: ReadSeek, body: { start: bigint; end: bigint }, allowance: number): Uint8Array;
//! ```

/// What:
///     `super` names the parent `mp4_root` module.
///     From it this file imports:
///     `HEADER` (the eight-byte ordinary box header width),
///     `append` (a bounded payload read into the output buffer) and
///     `header` (one validated ISO box header at an offset).
/// Why:
///     The metadata walker scans the same root box extents as the top-level reader
///     and writes a rebuilt box stream in the same layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HEADER, append, header } from './mp4_root.ts';
/// ```
use super::{
    HEADER,
    append,
    header,
};
/// What:
///     `crate::mp4` supplies `invalid` (a malformed box error) and
///     `unsupported` (a valid box that exceeds the metadata allowance or uses an unsupported size).
/// Why:
///     A short box is corrupt input,
///     while an oversized retained table is declined so playback can fall back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { invalid, unsupported } from './mp4.ts';
/// ```
use crate::mp4::{
    invalid,
    unsupported,
};
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result` and `io::Error`.
/// Why:
///     Header reads and metadata copies report read failures through the same error type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: the reader throws an Error.
/// ```
use std::io::{
    self,
    Read,
    Seek,
};
/// What:
///     `std::ops::Range` is the half-open byte range `start..end` of a box body or container.
///     Its siblings `RangeInclusive` include the end and a plain pair has no range methods.
/// Why:
///     Box bodies are described by a start and optional end,
///     and `end - start` gives their length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ByteRange = { start: bigint; end: bigint };
/// ```
use std::ops::Range;

/// What:
///     `ONE_READ` is the largest `moov` box the reader copies in one sequential read,
///     set to the next power of two above 1,232 bytes,
///     the largest fixture movie (`tone-short-2.5.mp4`).
/// Why:
///     Keep the single sequential read for small tables and inspect larger boxes to skip video indices,
///     cover images,
///     free space and unrelated metadata.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ONE_READ = 2048n;
/// ```
const ONE_READ: u64 = 1_232_u64.next_power_of_two();

/// What:
///     `read` returns the retained bytes of one `moov` box as a rebuilt box stream.
///     `input` is the seekable source,
///     `body` is the `moov` payload range and `allowance` is the maximum retained metadata bytes.
///     `Vec<u8>` is an owned growable byte list;
///     its sibling `&[u8]` cannot be returned from bytes the function reads now.
/// Why:
///     Small headers are cheaper to copy once,
///     while large headers must be filtered
///     before reading their payloads so cover art and video tables never occupy memory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function read(input: ReadSeek, body: ByteRange, allowance: number): Uint8Array {
///   const bytes = body.end - body.start;
///   if (bytes <= ONE_READ && bytes <= allowance) return readWhole(input, bytes);
///   const output = new Uint8Array(); select(input, output, 'moov', body, allowance); return output;
/// }
/// ```
pub(super) fn read<R: Read + Seek>(
    input: &mut R,
    body: Range<u64>,
    allowance: usize,
) -> io::Result<Vec<u8>> {
    // `Vec::new()` starts the output empty without allocating until append reserves space.
    let mut movie = Vec::new();
    let bytes = body.end - body.start;
    if bytes <= ONE_READ && bytes <= allowance as u64 {
        append(input, &mut movie, bytes, allowance)?;
    } else {
        select(input, &mut movie, b"moov", body, allowance)?;
    }
    return Ok(movie);
}

/// What:
///     `audio` checks whether a media (`mdia`) box belongs to the audio handler.
///     It walks its direct children for a `hdlr` box and compares the handler type bytes with `soun`.
/// Why:
///     Locate the handler before visiting the potentially much larger media index,
///     so a video track's `stbl` can be skipped while an audio track's `minf` is retained.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function audio(input: ReadSeek, range: ByteRange): boolean {
///   for (const box of children(range)) if (box.kind === 'hdlr') return readBytes(12)[8..12] === 'soun';
///   throw invalid('missing MP4 handler');
/// }
/// ```
fn audio<R: Read + Seek>(
    input: &mut R,
    range: Range<u64>,
) -> io::Result<bool> {
    let mut at = range.start;
    while let Some(item) = header(input, at, range.end)? {
        at = item.body.end;
        if &item.kind == b"hdlr" {
            // A handler box has version/flags (4), pre_defined (4), then the four-byte handler type.
            let mut fields = [0; size_of::<[u32; 3]>()];
            if item.body.end - item.body.start < fields.len() as u64 {
                return Err(invalid("short MP4 handler"));
            }
            input.read_exact(&mut fields)?;
            return Ok(&fields[8..] == b"soun");
        }
    }
    return Err(invalid("missing MP4 handler"));
}

/// What:
///     `select` rebuilds the retained child boxes under `parent`,
///     keeping known playback paths.
///     `input` is the source,
///     `output` accumulates the rebuilt bytes,
///     `parent` is the four-byte type of the box whose body is `body`,
///     and `allowance` bounds `output`.
/// Why:
///     Keep child boxes on the two fixed paths from `moov` to `mdia` and `ilst`.
///     A nested `covr` or `free` atom can dwarf the entire playback index,
///     so the whitelist bounds the call depth independently of the input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function select(input, output, parent, body, allowance): void {
///   // keep only moov/trak/mdia/moving-minf/stbl/stsd and moov/udta/meta/ilst/---- paths,
///   // rebuilding each kept box header with its new body size
/// }
/// ```
fn select<R: Read + Seek>(
    input: &mut R,
    output: &mut Vec<u8>,
    parent: &[u8; 4],
    body: Range<u64>,
    allowance: usize,
) -> io::Result<()> {
    let mut at = body.start;
    // Determine the media handler once per mdia box before descending into minf.
    let keep_media = parent == b"mdia" && audio(input, body.clone())?;
    if parent == b"meta" {
        // A meta FullBox starts with one four-byte version/flags word before its children.
        let full_box = size_of::<u32>() as u64;
        if body.end - at < full_box {
            return Err(invalid("short MP4 metadata box"));
        }
        append(input, output, full_box, allowance)?;
        at += full_box;
    }
    while let Some(item) = header(input, at, body.end)? {
        at = item.body.end;
        // `nested` says whether to descend into this box or copy its payload whole; unknown kinds skip.
        let nested = match (parent, &item.kind) {
            (b"moov", b"trak" | b"udta")
            | (b"trak", b"mdia")
            | (b"udta", b"meta")
            | (b"meta", b"ilst") => true,
            (b"moov", b"mvhd" | b"mvex")
            | (b"trak", b"tkhd" | b"edts")
            | (b"mdia", b"hdlr" | b"mdhd")
            | (b"ilst", b"----") => false,
            (b"mdia", b"minf") if keep_media => false,
            // Preserve video sample descriptions so a still cover keeps the full room.
            (b"mdia", b"minf") | (b"minf", b"stbl") => true,
            (b"stbl", b"stsd") => false,
            // Unrelated boxes are omitted from the rebuilt movie.
            _ => continue,
        };
        let at_size = output.len();
        if HEADER > allowance.saturating_sub(at_size) {
            return Err(unsupported("MP4 movie exceeds the metadata allowance"));
        }
        // Reserve room for the rebuilt box header and write a zero size word as a placeholder.
        output.try_reserve(HEADER).map_err(io::Error::other)?;
        output.extend_from_slice(&[0; 4]);
        output.extend_from_slice(&item.kind);
        if nested {
            select(input, output, &item.kind, item.body, allowance)?;
        } else {
            append(input, output, item.body.end - item.body.start, allowance)?;
        }
        // Fill the placeholder with the final body-plus-header size after children are written.
        let Ok(size) = u32::try_from(output.len() - at_size) else {
            return Err(unsupported("oversized MP4 playback table"));
        };
        output[at_size..at_size + 4].copy_from_slice(&size.to_be_bytes());
    }
    return Ok(());
}
