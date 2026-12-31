//! Read duration hints for fragmented MP4 without scanning future media.
//! An sidx can describe a single segment in a larger file.
//! Its duration
//! is useful only when it describes the whole track.

use crate::mp4::{
    boxes::{
        child,
        field,
        word,
    },
    invalid,
};
use crate::mp4_clock::Clock;
use std::io;

/// Read the duration field shared by mdhd and mehd,
/// including the unknown sentinel.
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
/// Sum complete sidx rows for the selected track only.
/// Why:
/// A DASH stream can contain a separate sidx for each fragment.
/// A single prefix of the index must never determine a seek or truncate audio.
/// In TypeScript,
/// `return referencedEnd === fileSize ? sum(times) : undefined`.
fn from_index(
    bytes: &[u8],
    at: u64,
    limit: u64,
    clock: &Clock,
) -> io::Result<Option<u64>> {
    let (offset, start) = match word(bytes, 0)? {
        0 => (u64::from(word(bytes, 16)?), 24),
        0x0100_0000 => (u64::from_be_bytes(field(bytes, 20)?), 32),
        _ => return Ok(None),
    };
    let Some(mut end) = at.checked_add(offset) else {
        return Err(invalid("MP4 index offset overflow"));
    };
    let count = u16::from_be_bytes(field(bytes, start - size_of::<u16>())?);
    let rows = &bytes[start..];
    let width = size_of::<[u32; 3]>();
    if rows.len() != count as usize * width {
        return Err(invalid("MP4 segment index length mismatch"));
    }
    let mut ticks = 0_u64;
    for row in rows.chunks_exact(width) {
        let size = word(row, 0)?;
        if size >> 31 != 0 {
            return Ok(None);
        }
        let Some(next) = end.checked_add(u64::from(size)) else {
            return Err(invalid("MP4 segment index range overflow"));
        };
        end = next;
        ticks += u64::from(word(row, 4)?);
    }
    if end != limit {
        return Ok(None);
    }
    return clock.advertised(ticks, word(bytes, 8)?);
}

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
        if word(bytes, 4)? == track
            && let Some(frames) = from_index(bytes, *end, limit, clock)?
        {
            return Ok(Some(frames));
        }
    }
    if let Some(mehd) = child(extensions, b"mehd")?
        && let Some(frames) = clock.advertised(duration(mehd, 4, 4)?, movie_rate)?
    {
        return Ok(Some(frames));
    }
    let ticks = duration(media, 16, 24)?;
    return clock.advertised(ticks, crate::mp4::rate(media)?);
}
