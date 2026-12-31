//! Decide whether a held MP4 has moving video and how much time its header declares.
//! ISO/IEC 14496-12 defines MovieHeaderBox,
//! HandlerBox and SampleDescriptionBox.
//! Skip encoded media,
//! cover art and packet tables by their declared extents.

use super::{
    header,
    invalid,
};
use std::{
    io::{
        self,
        Read,
        Seek,
    },
    ops::Range,
};

/// Locate one direct child without reading any sibling bodies.
fn find<R: Read + Seek>(
    input: &mut R,
    parent: Range<u64>,
    kind: &[u8; 4],
) -> io::Result<Option<Range<u64>>> {
    let mut at = parent.start;
    while let Some(child) = header(input, at, parent.end)? {
        if &child.kind == kind {
            return Ok(Some(child.body));
        }
        at = child.body.end;
    }
    return Ok(None);
}

/// A short field must not be completed with bytes from another box.
fn prefix<const N: usize>(
    input: &mut impl Read,
    body: &Range<u64>,
) -> io::Result<[u8; N]> {
    if body.end - body.start < N as u64 {
        return Err(invalid("short MP4 picture probe field"));
    }
    let mut bytes = [0; N];
    input.read_exact(&mut bytes)?;
    return Ok(bytes);
}

/// A video handler without a recognized still format keeps the moving-picture policy.
/// Any moving entry matters when a track has several sample descriptions.
pub(super) fn moving<R: Read + Seek>(
    input: &mut R,
    media: Range<u64>,
) -> io::Result<bool> {
    let mut span = media;
    for kind in [b"minf", b"stbl", b"stsd"] {
        let Some(child) = find(input, span, kind)? else {
            return Ok(true);
        };
        span = child;
    }
    // Skip the version, flags and entry count before the sample entry boxes.
    let fields = prefix::<8>(input, &span)?;
    let count = u32::from_be_bytes([fields[4], fields[5], fields[6], fields[7]]);
    let mut at = span.start + fields.len() as u64;
    for _ in 0..count {
        let Some(entry) = header(input, at, span.end)? else {
            return Ok(true);
        };
        // Preserve the still-image codec exclusions of the previous player.
        if !matches!(
            &entry.kind,
            b"png " | b"jpeg" | b"jpe " | b"mjpg" | b"mjpa" | b"mjpb" | b"webp" | b"gif "
        ) {
            return Ok(true);
        }
        at = entry.body.end;
    }
    return Ok(count == 0);
}

/// Read the movie clock.
/// Version one uses 64-bit creation,
/// modification and duration fields.
fn duration<R: Read + Seek>(
    input: &mut R,
    span: Range<u64>,
) -> io::Result<Option<f64>> {
    let version = prefix::<1>(input, &span)?[0];
    let (offset, width) = match version {
        0 => (12, 4),
        1 => (20, 8),
        _ => return Ok(None),
    };
    if span.end - span.start < offset + 4 + width {
        return Err(invalid("short MP4 movie duration"));
    }
    input.seek(io::SeekFrom::Start(span.start + offset))?;
    let rate = u32::from_be_bytes(prefix(input, &span)?);
    let ticks = if width == 4 {
        let value = u32::from_be_bytes(prefix(input, &span)?);
        if value == u32::MAX {
            return Ok(None);
        }
        u64::from(value)
    } else {
        u64::from_be_bytes(prefix(input, &span)?)
    };
    if rate == 0 || ticks == 0 || ticks == u64::MAX {
        return Ok(None);
    }
    return Ok(Some(ticks as f64 / f64::from(rate)));
}

/// Probe a source starting at byte zero,
/// without an end seek or a decoder.
/// Only a file containing both audio and moving video can require a reduced read-ahead window.
pub fn moving_picture_duration(input: &mut (impl Read + Seek)) -> io::Result<Option<f64>> {
    let Some(movie) = find(input, 0..u64::MAX, b"moov")? else {
        return Ok(None);
    };
    let mut seconds = None;
    let mut audio = false;
    let mut video = false;
    let mut at = movie.start;
    while let Some(item) = header(input, at, movie.end)? {
        at = item.body.end;
        match &item.kind {
            b"mvhd" => seconds = duration(input, item.body)?,
            b"trak" => {
                let Some(media) = find(input, item.body, b"mdia")? else {
                    continue;
                };
                let Some(handler) = find(input, media.clone(), b"hdlr")? else {
                    continue;
                };
                let fields = prefix::<12>(input, &handler)?;
                match &fields[8..] {
                    b"soun" => audio = true,
                    b"vide" if !video => video = moving(input, media)?,
                    _ => {}
                }
            }
            _ => {}
        }
        if audio && video && seconds.is_some() {
            return Ok(seconds);
        }
    }
    return Ok(None);
}
