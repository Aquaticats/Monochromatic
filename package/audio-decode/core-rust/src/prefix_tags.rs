// SPDX-License-Identifier: LGPL-3.0-or-later
//! APEv2 header and footer lengths,
//! with an optional ID3v1 trailer.
//! Adapted from FFmpeg n9.1 libavformat/apetag.c,
//! copyright 2007 Benjamin Zores,
//! and the ID3v1 marker recognized by the player's file details reader.
//! This module checks packet boundaries only.
//! The facts reader interprets fields.

use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};

/// APEv2 section markers are always 32 bytes.
/// Their size excludes the optional header.
const RECORD: usize = 32;
const CONTAINS_HEADER: u32 = 1 << 31;
const LACKS_FOOTER: u32 = 1 << 30;
const IS_HEADER: u32 = 1 << 29;
/// FFmpeg's ff_ape_parse_tag bounds the field data to 16 MiB.
const MAX_BODY: u32 = 16 * 1024 * 1024;
/// ID3v1 has a fixed 128-byte layout beginning with TAG.
const ID3V1: usize = 128;
/// The APEv2 preamble occurs in both the optional header and mandatory footer.
pub(super) const APE: &[u8; 8] = b"APETAGEX";

/// A complete tag extent,
/// including any header,
/// for the file details reader.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ApeHeader {
    /// Total bytes to skip before the next signature.
    pub bytes: u64,
    /// Stored field count.
    pub items: u32,
    /// Bytes of field data between header and footer.
    pub payload_bytes: u32,
    /// A footer may occur either with or without an opening record.
    pub has_header: bool,
    /// Both records of a paired tag must agree on the read-only flag.
    read_only: bool,
}

/// What:
///     `little_endian_word` reads one four-byte little-endian field of a fixed APE record.
///     `fixed` borrows the 32-byte record,
///     and `from` is the field's byte offset.
/// Why:
///     Version,
///     size,
///     item count and flags are four adjacent little-endian words,
///     and one helper keeps the slice conversion out of each field read.
fn little_endian_word(
    fixed: &[u8; RECORD],
    from: usize,
) -> u32 {
    return u32::from_le_bytes(fixed[from..from + 4].try_into().expect("fixed APE field"));
}

/// The low bit is the optional read-only marker.
/// Other low bits are reserved.
fn record(
    bytes: &[u8],
    header: bool,
) -> Option<ApeHeader> {
    let fixed = bytes.first_chunk::<RECORD>()?;
    if !fixed.starts_with(APE) || fixed[24..] != [0; 8] {
        return None;
    }
    let version = little_endian_word(fixed, 8);
    let size = little_endian_word(fixed, 12);
    let items = little_endian_word(fixed, 16);
    let flags = little_endian_word(fixed, 20);
    let paired = flags & CONTAINS_HEADER != 0;
    if version != 2000
        || (flags & IS_HEADER != 0) != header
        || (header && !paired)
        || flags & LACKS_FOOTER != 0
        || flags & !(CONTAINS_HEADER | IS_HEADER | 1) != 0
    {
        return None;
    }
    let payload_bytes = size.checked_sub(RECORD as u32)?;
    // Each item starts with a length and flags, a key of at least two bytes and a NUL.
    if payload_bytes > MAX_BODY || items > payload_bytes / 11 || (items == 0 && payload_bytes != 0)
    {
        return None;
    }
    let extent = u64::from(size) + if paired { RECORD as u64 } else { 0 };
    return Some(ApeHeader {
        bytes: extent,
        items,
        payload_bytes,
        has_header: paired,
        read_only: flags & 1 != 0,
    });
}

/// Interpret an APEv2 header only.
/// A footer alone cannot introduce a stream.
pub fn ape_header(bytes: &[u8]) -> Option<ApeHeader> {
    return record(bytes, true);
}

/// Read only the declared records and verify that both ends describe the
/// same payload.
/// A footer can introduce a tag without a corresponding header.
fn checked(
    input: &mut (impl Read + Seek),
    position: u64,
    header: bool,
) -> io::Result<Option<ApeHeader>> {
    let mut fixed = [0; RECORD];
    let Some(at) = (if header {
        Some(position)
    } else {
        position.checked_sub(RECORD as u64)
    }) else {
        return Ok(None);
    };
    input.seek(SeekFrom::Start(at))?;
    input.read_exact(&mut fixed)?;
    let Some(layout) = record(&fixed, header) else {
        return Ok(None);
    };
    let other = if header {
        let Some(end) = position.checked_add(layout.bytes) else {
            return Ok(None);
        };
        end - RECORD as u64
    } else {
        let Some(start) = position.checked_sub(layout.bytes) else {
            return Ok(None);
        };
        if !layout.has_header {
            return Ok(Some(layout));
        }
        start
    };
    input.seek(SeekFrom::Start(other))?;
    input.read_exact(&mut fixed)?;
    if record(&fixed, !header) == Some(layout) {
        return Ok(Some(layout));
    }
    return Ok(None);
}

/// Validate a record while preserving an unrelated playback or metadata cursor.
fn read_at(
    input: &mut (impl Read + Seek),
    position: u64,
    header: bool,
) -> io::Result<Option<ApeHeader>> {
    let saved = input.stream_position()?;
    let result = checked(input, position, header);
    input.seek(SeekFrom::Start(saved))?;
    return match result {
        Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => Ok(None),
        other => other,
    };
}

/// Validate an APEv2 header and its matching footer at an absolute starting offset.
/// The stream position is restored before returning.
///
/// # Errors
///
/// Returns drive errors when seeking or reading a record.
pub fn read_ape_header(
    input: &mut (impl Read + Seek),
    start: u64,
) -> io::Result<Option<ApeHeader>> {
    return read_at(input, start, true);
}

/// Validate an APEv2 tag ending exactly at the given exclusive offset.
/// Verify the preceding header if advertised,
/// then restore the cursor.
///
/// # Errors
///
/// Returns drive errors when seeking or reading a record.
pub fn read_ape_footer(
    input: &mut (impl Read + Seek),
    end: u64,
) -> io::Result<Option<ApeHeader>> {
    return read_at(input, end, false);
}

/// Find both ends before accepting a leading tag.
/// Do not read the artwork into memory.
pub(super) fn after_header(
    input: &mut (impl Read + Seek),
    offset: u64,
) -> io::Result<Option<u64>> {
    // A successful header check finishes immediately after the footer.
    let Some(layout) = checked(input, offset, true)? else {
        return Ok(None);
    };
    return Ok(offset.checked_add(layout.bytes));
}

/// Inspect a possible trailing ID3v1 block and an immediately preceding APE footer
/// in one small read.
/// Only a paired tag needs an additional header read.
fn scan(
    input: &mut (impl Read + Seek),
    origin: u64,
    end: u64,
) -> io::Result<u64> {
    let mut tail = [0; ID3V1 + RECORD];
    let start = origin.max(end.saturating_sub(tail.len() as u64));
    if start >= end {
        return Ok(end);
    }
    let n = (end - start) as usize;
    input.seek(SeekFrom::Start(start))?;
    input.read_exact(&mut tail[..n])?;
    let mut data = &tail[..n];
    if let Some(last) = data.last_chunk::<ID3V1>()
        && last.starts_with(b"TAG")
    {
        data = &data[..n - ID3V1];
    }
    let before = start + data.len() as u64;
    let Some(last_record) = data.last_chunk::<RECORD>() else {
        return Ok(before);
    };
    let Some(footer) = record(last_record, false) else {
        return Ok(before);
    };
    let Some(at) = before.checked_sub(footer.bytes) else {
        return Ok(before);
    };
    if at < origin {
        return Ok(before);
    }
    if footer.has_header {
        input.seek(SeekFrom::Start(at))?;
        let mut header = [0; RECORD];
        input.read_exact(&mut header)?;
        if ape_header(&header) != Some(footer) {
            return Ok(before);
        }
    }
    return Ok(at);
}

/// Locate recognized trailers wholly inside an absolute byte range.
/// Return the supplied end when no complete recognized trailer exists.
/// The input cursor is unchanged on success or a recoverable read failure.
///
/// # Errors
///
/// Returns storage and seek errors from the backing source.
pub fn trailing_start(
    input: &mut (impl Read + Seek),
    origin: u64,
    end: u64,
) -> io::Result<u64> {
    if end.saturating_sub(origin) < RECORD as u64 {
        return Ok(end);
    }
    let saved = input.stream_position()?;
    let result = scan(input, origin, end);
    input.seek(SeekFrom::Start(saved))?;
    return result;
}
