//! What:
//!     Read duration hints for a fragmented MP4 without scanning future media.
//!     A `sidx` segment index,
//!     an `mehd` movie extends header and an `mdhd` media header each can declare a duration in different time bases.
//! Why:
//!     A fragmented song may open before all fragments arrive,
//!     and a display estimate must come from a declaration that covers the whole track.
//!     An `sidx` can describe only one segment in a larger file;
//!     its duration is useful only when it reaches the file end.
//!     ISO/IEC 14496-12 defines the segment index,
//!     movie extends and media header boxes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function hint(clock: Clock, track: number, indices: Array<[bigint, Uint8Array]>, limit: bigint, extensions: Uint8Array, movieRate: number, media: Uint8Array): bigint | undefined;
//! ```

/// What:
///     `crate::mp4` supplies the bounded box helpers `child`,
///     `field` and `word`
///     and the `invalid` malformed-input error constructor.
/// Why:
///     Duration hints live inside the already-read `moov` and `sidx` boxes,
///     so parsing them reuses the same field readers and error kind as the rest of the MP4 reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { child, field, word } from './mp4_boxes.ts';
/// import { invalid } from './mp4.ts';
/// ```
use crate::mp4::{
    boxes::{
        child,
        field,
        word,
    },
    invalid,
};
/// What:
///     `crate::mp4_clock::Clock` is the track's presentation clock.
/// Why:
///     A declared tick count must be converted through the clock's media rate and edit range,
///     not treated as a raw output frame count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Clock } from './mp4_clock.ts';
/// ```
use crate::mp4_clock::Clock;
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path for `io::Result` and `io::Error`.
/// Why:
///     A malformed duration field returns the same error type the fragment reader propagates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: the function throws an Error.
/// ```
use std::io;

/// What:
///     `duration` reads the duration field shared by `mdhd` and `mehd`,
///     including the all-ones unknown sentinel which it returns as 0.
///     `bytes` borrows the FullBox payload,
///     `short` is the offset of a version-zero 32-bit duration
///     and `wide` the offset of a version-one 64-bit duration.
///     It returns `u64` because a version-one duration is 64-bit;
///     its siblings `u32` would truncate and `usize` varies by platform.
/// Why:
///     Both headers put version and flags first and creation/modification times before the duration,
///     so one reader checks both versions and the unknown sentinel in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function duration(bytes: Uint8Array, short: number, wide: number): bigint {
///   const version = bytes[0];
///   if (version === 0) { const v = readU32(bytes, short); return v === 0xffffffff ? 0n : BigInt(v); }
///   if (version === 1) { const v = readU64(bytes, wide); return v === 0xffffffffffffffffn ? 0n : v; }
///   throw invalid('unknown MP4 duration version');
/// }
/// ```
fn duration(
    bytes: &[u8],
    short: usize,
    wide: usize,
) -> io::Result<u64> {
    return match bytes.first() {
        Some(0) => {
            let value = word(bytes, short)?;
            Ok(if value == u32::MAX {
                0
            } else {
                u64::from(value)
            })
        }
        Some(1) => {
            let value = u64::from_be_bytes(field(bytes, wide)?);
            Ok(if value == u64::MAX { 0 } else { value })
        }
        _ => Err(invalid("unknown MP4 duration version")),
    };
}

/// What:
///     `from_index` sums complete `sidx` rows for the selected track and returns the advertised duration.
///     `bytes` is the `sidx` payload,
///     `at` its byte offset,
///     `limit` the whole file end and `clock` the track clock.
///     It returns `Ok(None)` when the index does not cover the whole file or uses an unknown version.
/// Why:
///     A DASH stream can contain a separate `sidx` for each fragment,
///     and a single prefix of the index must never determine a seek or truncate audio.
///     Row sizes are checked against the file end and the sum of durations is converted only then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fromIndex(bytes: Uint8Array, at: bigint, limit: bigint, clock: Clock): bigint | undefined {
///   // read version, reference size offset and timescale; sum rows; require end === limit
///   return end === limit ? clock.advertised(totalTicks, timescale) : undefined;
/// }
/// ```
fn from_index(
    bytes: &[u8],
    at: u64,
    limit: u64,
    clock: &Clock,
) -> io::Result<Option<u64>> {
    // Version 0 uses a 32-bit first-offset and 24-byte header; version 1 widens the offset and header.
    let (offset, start) = match word(bytes, 0)? {
        0 => (u64::from(word(bytes, 16)?), 24),
        0x0100_0000 => (u64::from_be_bytes(field(bytes, 20)?), 32),
        _ => return Ok(None),
    };
    let Some(mut end) = at.checked_add(offset) else {
        return Err(invalid("MP4 index offset overflow"));
    };
    // The reference count is a 16-bit field just before the row array.
    let count = u16::from_be_bytes(field(bytes, start - size_of::<u16>())?);
    let rows = &bytes[start..];
    // Each reference row is a 31-bit size, a 32-bit duration and a 32-bit flags word.
    let width = size_of::<[u32; 3]>();
    if rows.len() != count as usize * width {
        return Err(invalid("MP4 segment index length mismatch"));
    }
    let mut ticks = 0_u64;
    for row in rows.chunks_exact(width) {
        let size = word(row, 0)?;
        // A set top bit marks a hierarchical reference rather than media bytes this hint can count.
        if size >> 31 != 0 {
            return Ok(None);
        }
        let Some(next) = end.checked_add(u64::from(size)) else {
            return Err(invalid("MP4 segment index range overflow"));
        };
        end = next;
        // Row duration is word 1; word 2 holds flags this duration sum does not need.
        ticks += u64::from(word(row, 4)?);
    }
    if end != limit {
        return Ok(None);
    }
    // `word(bytes, 8)` is the sidx timescale; advertised converts it to output frames.
    return clock.advertised(ticks, word(bytes, 8)?);
}

/// What:
///     `hint` returns the first trustworthy duration estimate for a fragmented track.
///     `indices` holds each `sidx` byte offset and payload,
///     `limit` is the file end,
///     `extensions` is the `mvex` body,
///     `movie_rate` is the movie time scale,
///     and `media` is the `mdhd` body of the selected track.
/// Why:
///     Fragmented files can declare duration in a segment index,
///     a movie extends header or the media header;
///     trying them in that order prefers a whole-file index over a coarser movie estimate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hint(clock, track, indices, limit, extensions, movieRate, media): bigint | undefined {
///   for (const [end, bytes] of indices) if (trackId(bytes) === track) { const v = fromIndex(...); if (v !== undefined) return v; }
///   const mehd = child(extensions, 'mehd'); if (mehd !== undefined) { const v = clock.advertised(...); if (v !== undefined) return v; }
///   return clock.advertised(mdhdDuration(media), mdhdRate(media));
/// }
/// ```
pub(super) fn hint(
    clock: &Clock,
    track: u32,
    indices: &[(u64, Vec<u8>)],
    limit: u64,
    extensions: &[u8],
    movie_rate: u32,
    media: &[u8],
) -> io::Result<Option<u64>> {
    for (end, bytes) in indices {
        // A sidx names one track id in its word at offset 4.
        if word(bytes, 4)? == track
            && let Some(frames) = from_index(bytes, *end, limit, clock)?
        {
            return Ok(Some(frames));
        }
    }
    // The movie extends header declares its duration in movie ticks.
    if let Some(mehd) = child(extensions, b"mehd")?
        && let Some(frames) = clock.advertised(duration(mehd, 4, 4)?, movie_rate)?
    {
        return Ok(Some(frames));
    }
    // The media header declares its duration in media ticks.
    let ticks = duration(media, 16, 24)?;
    return clock.advertised(ticks, crate::mp4::rate(media)?);
}
