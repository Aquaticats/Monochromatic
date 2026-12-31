// SPDX-License-Identifier: LGPL-3.0-or-later
//! Checked ID3v2 framing for loose MPEG files,
//! RIFF and AIFF chunks.
//! Adapted from FFmpeg n9.1 libavformat/id3v2.c,
//! copyright (c) 2003 Fabrice Bellard.
//! ID3v2.4 section 4.1 uses seven-bit integers for frame sizes.
//! The preceding v2.3 format uses ordinary big-endian lengths inside the tag.

#[path = "id3_fields.rs"]
mod fields;
use crate::{
    public_types::AudioFileFacts,
    reading::VISUAL_BYTES_LIMIT,
    wave_info::TAG_BYTES_LIMIT,
};
use std::{
    borrow::Cow,
    io::{
        self,
        Read,
        Seek,
        SeekFrom,
    },
};

/// ID3 reserves ten bytes for its fixed tag header and an optional v2.4 footer.
const HEADER: usize = 10;

/// A single tag may contain both the maximum permitted picture and a full block of text.
const MAX_BODY: usize = VISUAL_BYTES_LIMIT + TAG_BYTES_LIMIT;

fn size(
    bytes: &[u8],
    safe: bool,
) -> Option<usize> {
    let bits = if safe { 7 } else { 8 };
    let mut n = 0usize;
    for &b in bytes {
        if safe && b >= 128 {
            return None;
        }
        n = n.checked_mul(1 << bits)?.checked_add(usize::from(b))?;
    }
    return Some(n);
}

fn resynchronise(bytes: &[u8]) -> Cow<'_, [u8]> {
    if !bytes.windows(2).any(|pair| return pair == [0xff, 0]) {
        return Cow::Borrowed(bytes);
    }
    let mut output = Vec::with_capacity(bytes.len());
    let mut previous = 0;
    for &byte in bytes {
        if previous != 0xff || byte != 0 {
            output.push(byte);
        }
        previous = byte;
    }
    return Cow::Owned(output);
}

/// What:
/// Unwrap group IDs,
/// size prefixes,
/// compression and byte stuffing.
/// Why:
/// The bound applies to the expanded bytes as well as the declared field.
/// In TypeScript,
/// `return inflate(boundedBody, payloadLimit)`.
fn payload<'input>(
    version: u8,
    flags: u8,
    unsync: bool,
    data: &'input [u8],
    limit: usize,
    remaining: &mut usize,
) -> Option<Cow<'input, [u8]>> {
    let (compressed, skip) = match version {
        3 if flags & 0x40 == 0 => (
            flags & 0x80 != 0,
            4 * usize::from(flags & 0x80 != 0) + usize::from(flags & 0x20 != 0),
        ),
        4 if flags & 0x04 == 0 => (
            flags & 0x08 != 0,
            4 * usize::from(flags & 1 != 0) + usize::from(flags & 0x40 != 0),
        ),
        2 => (false, 0),
        _ => return None,
    };
    let body = data.get(skip..)?;
    if body.len() > limit {
        return None;
    }
    let original = if version == 4 && (unsync || flags & 2 != 0) {
        resynchronise(body)
    } else {
        Cow::Borrowed(body)
    };
    if !compressed {
        return Some(original);
    }
    // Spend the same allowance on successes, oversize frames and malformed
    // streams. A bad checksum after decompression has already cost the work.
    if *remaining == 0 {
        return None;
    }
    let available = limit.min(*remaining);
    let mut output = Vec::new();
    let result = flate2::read::ZlibDecoder::new(original.as_ref())
        .take(available as u64 + 1)
        .read_to_end(&mut output);
    *remaining = remaining.saturating_sub(output.len());
    result.ok()?;
    return (output.len() <= available).then_some(Cow::Owned(output));
}

/// A malformed size ends this tag.
/// Frame data never extends into a following packet.
fn frames(
    version: u8,
    mut bytes: &[u8],
    unsync: bool,
    remaining: &mut usize,
    mut emit: impl FnMut(&str, &[u8], &mut usize),
) {
    let (id_bytes, header) = if version == 2 { (3, 6) } else { (4, 10) };
    while let Some((head, body)) = bytes.split_at_checked(header) {
        let id = &head[..id_bytes];
        if !id
            .iter()
            .all(|b| return b.is_ascii_uppercase() || b.is_ascii_digit())
        {
            break;
        }
        let size_field = if version == 2 {
            &head[3..6]
        } else {
            &head[4..8]
        };
        let Some(length) = size(size_field, version == 4) else {
            break;
        };
        let Some((data, rest)) = body.split_at_checked(length) else {
            break;
        };
        bytes = rest;
        let key = std::str::from_utf8(id).expect("ASCII frame name");
        let flags = if version == 2 { 0 } else { head[9] };
        let limit = if matches!(key, "APIC" | "PIC") {
            MAX_BODY
        } else {
            TAG_BYTES_LIMIT
        };
        if !data.is_empty()
            && let Some(original) = payload(version, flags, unsync, data, limit, remaining)
        {
            emit(key, &original, remaining);
        }
    }
}

fn unpack(
    version: u8,
    flags: u8,
    data: &[u8],
    facts: &mut AudioFileFacts,
    remaining: &mut usize,
) {
    let unsync = flags & 0x80 != 0;
    let body = if version < 4 && unsync {
        resynchronise(data)
    } else {
        Cow::Borrowed(data)
    };
    let mut bytes = body.as_ref();
    if flags & 0x40 != 0 {
        if version == 2 {
            return;
        }
        let Some(length) = bytes.get(..4).and_then(|b| return size(b, version == 4)) else {
            return;
        };
        let offset = length + if version == 3 { 4 } else { 0 };
        let Some(rest) = bytes.get(offset..) else {
            return;
        };
        bytes = rest;
    }
    frames(version, bytes, unsync, remaining, |name, value, budget| {
        fields::collect(version, name, value, facts, budget);
    });
}

/// Read only complete tags.
/// Leave the first non-ID3 bytes for the format reader.
pub(crate) fn read(
    input: &mut (impl Read + Seek),
    facts: &mut AudioFileFacts,
) -> io::Result<()> {
    // Compressed frames across all revisions share the existing allowance
    // for one picture plus one text block, including nested chapter titles.
    let mut remaining = MAX_BODY;
    let mut header = [0; HEADER];
    loop {
        let start = input.stream_position()?;
        if let Err(err) = input.read_exact(&mut header) {
            if err.kind() != io::ErrorKind::UnexpectedEof {
                return Err(err);
            }
            input.seek(SeekFrom::Start(start))?;
            return Ok(());
        }
        if !header.starts_with(b"ID3") {
            input.seek(SeekFrom::Start(start))?;
            return Ok(());
        }
        let length = size(&header[6..], true).ok_or_else(|| {
            return io::Error::new(io::ErrorKind::InvalidData, "invalid ID3 tag length");
        })?;
        let v = header[3];
        let flags = header[5];
        if length <= MAX_BODY && (2..=4).contains(&v) {
            let mut body = vec![0; length];
            input.read_exact(&mut body)?;
            unpack(v, flags, &body, facts, &mut remaining);
        } else {
            input.seek(SeekFrom::Current(length as i64))?;
        }
        if v == 4 && flags & 0x10 != 0 {
            input.seek(SeekFrom::Current(HEADER as i64))?;
        }
    }
}
