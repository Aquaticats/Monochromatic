//! Bound reads by their enclosing ISO box.
//! Skip media bytes by absolute offset.
//! ISO/IEC 14496-12 section 4.2 permits 32-bit,
//! extended and open-ended boxes.

use super::{
    invalid,
    unsupported,
};
use std::io::{
    self,
    Read,
    Seek,
    SeekFrom,
};
use std::ops::Range;

pub(super) fn field<const N: usize>(
    bytes: &[u8],
    at: usize,
) -> io::Result<[u8; N]> {
    return bytes
        .get(at..)
        .and_then(|rest| return rest.first_chunk())
        .copied()
        .ok_or_else(|| return invalid("short MP4 field"));
}

pub(super) fn word(
    bytes: &[u8],
    at: usize,
) -> io::Result<u32> {
    return Ok(u32::from_be_bytes(field(bytes, at)?));
}

const HEADER: usize = size_of::<[u32; 2]>();

/// A missing child is distinct from one with a truncated header or body.
pub(super) fn next<'a>(bytes: &mut &'a [u8]) -> io::Result<Option<([u8; 4], &'a [u8])>> {
    if bytes.is_empty() {
        return Ok(None);
    }
    let kind = field(bytes, size_of::<u32>())?;
    let (header, size) = match word(bytes, 0)? {
        0 => (HEADER, bytes.len()),
        1 => (
            HEADER + size_of::<u64>(),
            usize::try_from(u64::from_be_bytes(field(bytes, HEADER)?))
                .map_err(|_| return invalid("extended MP4 size overflow"))?,
        ),
        n => (HEADER, n as usize),
    };
    let body = bytes
        .get(header..size)
        .ok_or_else(|| return invalid("MP4 box exceeds its parent"))?;
    *bytes = &bytes[size..];
    return Ok(Some((kind, body)));
}

/// Require the requested table to have just one definition.
pub(super) fn child<'a>(
    mut bytes: &'a [u8],
    id: &[u8; 4],
) -> io::Result<Option<&'a [u8]>> {
    let mut found = None;
    while let Some((kind, body)) = next(&mut bytes)? {
        if &kind == id && found.replace(body).is_some() {
            return Err(invalid("repeated MP4 table"));
        }
    }
    return Ok(found);
}

pub(super) fn required<'a>(
    bytes: &'a [u8],
    id: &[u8; 4],
) -> io::Result<&'a [u8]> {
    return child(bytes, id)?.ok_or_else(|| return invalid("missing MP4 table"));
}

/// iTunes stores the name and data as siblings of a freeform metadata item.
pub(super) fn gapless(movie: &[u8]) -> io::Result<Option<&str>> {
    let Some(user) = child(movie, b"udta")? else {
        return Ok(None);
    };
    let Some(meta) = child(user, b"meta")? else {
        return Ok(None);
    };
    // The FullBox word precedes the children of a version-zero meta atom.
    let Some(children) = meta.strip_prefix(&[0; 4]) else {
        return Err(unsupported("unrecognized MP4 metadata header"));
    };
    let Some(mut tags) = child(children, b"ilst")? else {
        return Ok(None);
    };
    while let Some((kind, body)) = next(&mut tags)? {
        if &kind != b"----" {
            continue;
        }
        if let Some(name) = child(body, b"name")?
            && name.get(4..) == Some(b"iTunSMPB")
        {
            let data = required(body, b"data")?;
            // Type and locale precede the UTF-8 tag value.
            return Ok(data
                .get(8..)
                .and_then(|value| return std::str::from_utf8(value).ok()));
        }
    }
    return Ok(None);
}

/// What:
/// Inspect only the top-level headers and the movie metadata.
/// Why:
/// A large mdat can precede moov.
/// Seeking across it keeps the open cost
/// independent of the song's compressed length.
/// In TypeScript,
/// `for (const box of root) if (box.type === "moov") read(box)`.
pub(super) fn locate<R: Read + Seek>(
    input: &mut R,
    start: u64,
    allowance: usize,
    tail_available: bool,
) -> io::Result<(Vec<u8>, Range<u64>)> {
    // A held source can provide a head movie without making the tail available.
    // Declared sizes are still checked against the address space, and each
    // actual read must succeed before the reader advances.
    let limit = if tail_available {
        input.seek(SeekFrom::End(0))?
    } else {
        u64::MAX
    };
    let mut at = start;
    let mut movie = None;
    let mut media = None;
    while at < limit {
        input.seek(SeekFrom::Start(at))?;
        let mut header = [0; HEADER];
        input.read_exact(&mut header)?;
        let kind = field::<4>(&header, 4)?;
        if at == start && &kind != b"ftyp" {
            return Err(unsupported("MP4 file type must come first"));
        }
        let (length, size) = match word(&header, 0)? {
            0 => (HEADER, limit - at),
            1 => {
                let mut extended = [0; size_of::<u64>()];
                input.read_exact(&mut extended)?;
                (HEADER + extended.len(), u64::from_be_bytes(extended))
            }
            n => (HEADER, u64::from(n)),
        };
        if size < length as u64 || size > limit - at {
            return Err(invalid("MP4 root box outside the file"));
        }
        let body = at + length as u64;
        at += size;
        match &kind {
            b"moov" => {
                if movie.is_some() || at - body > allowance as u64 {
                    return Err(unsupported("multiple or oversized MP4 movie headers"));
                }
                let count = (at - body) as usize;
                let mut bytes = Vec::new();
                bytes.try_reserve_exact(count).map_err(io::Error::other)?;
                bytes.resize(count, 0);
                input.read_exact(&mut bytes)?;
                movie = Some(bytes);
            }
            b"mdat" => {
                if media.is_some() {
                    return Err(unsupported("multiple MP4 media boxes"));
                }
                media = Some(body..at);
            }
            b"moof" => return Err(unsupported("fragmented MP4 media")),
            _ => {}
        }
        if !tail_available && movie.is_some() && media.is_some() {
            break;
        }
    }
    let metadata = movie.ok_or_else(|| return invalid("missing MP4 movie"))?;
    let data = media.ok_or_else(|| return invalid("missing MP4 media"))?;
    return Ok((metadata, data));
}
