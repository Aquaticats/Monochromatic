//! Bound reads by their enclosing ISO box.
//! Skip media bytes by absolute offset.
//! ISO/IEC 14496-12 section 4.2 permits 32-bit,
//! extended and open-ended boxes.

use super::{
    invalid,
    unsupported,
};
use std::io;

/// A fixed-width field in an already bounded box,
/// or InvalidData if truncated.
pub fn field<const N: usize>(
    bytes: &[u8],
    at: usize,
) -> io::Result<[u8; N]> {
    let Some(rest) = bytes.get(at..) else {
        return Err(invalid("short MP4 field"));
    };
    let Some(value) = rest.first_chunk::<N>() else {
        return Err(invalid("short MP4 field"));
    };
    return Ok(*value);
}

/// A big-endian word from a bounded MP4 box.
pub fn word(
    bytes: &[u8],
    at: usize,
) -> io::Result<u32> {
    return Ok(u32::from_be_bytes(field(bytes, at)?));
}

const HEADER: usize = size_of::<[u32; 2]>();

/// A missing child is distinct from one with a truncated header or body.
pub fn next<'a>(bytes: &mut &'a [u8]) -> io::Result<Option<([u8; 4], &'a [u8])>> {
    if bytes.is_empty() {
        return Ok(None);
    }
    let kind = field(bytes, size_of::<u32>())?;
    let (header, size) = match word(bytes, 0)? {
        0 => (HEADER, bytes.len()),
        1 => {
            let extended = u64::from_be_bytes(field(bytes, HEADER)?);
            let Ok(size) = usize::try_from(extended) else {
                return Err(invalid("extended MP4 size overflow"));
            };
            (HEADER + size_of::<u64>(), size)
        }
        n => (HEADER, n as usize),
    };
    let Some(body) = bytes.get(header..size) else {
        return Err(invalid("MP4 box exceeds its parent"));
    };
    *bytes = &bytes[size..];
    return Ok(Some((kind, body)));
}

/// Require the requested table to have just one definition.
pub fn child<'a>(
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
    let Some(found) = child(bytes, id)? else {
        return Err(invalid("missing MP4 table"));
    };
    return Ok(found);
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
            let Some(value) = data.get(8..) else {
                return Ok(None);
            };
            return Ok(std::str::from_utf8(value).ok());
        }
    }
    return Ok(None);
}
