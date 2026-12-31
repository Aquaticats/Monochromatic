//! Read the movie's sample tables without retaining artwork or padding.
//! Rebuild the same box hierarchy so duplicate checks and iTunSMPB handling
//! are identical for both small and large headers.

use super::{
    HEADER,
    append,
    header,
};
use crate::mp4::{
    invalid,
    unsupported,
};
use std::io::{
    self,
    Read,
    Seek,
};
use std::ops::Range;

/// The largest fixture movie is 1,232 bytes (tone-short-2.5.mp4).
/// Keep the single sequential read for small tables and inspect larger boxes
/// to skip video indices,
/// cover images,
/// free space and unrelated metadata.
const ONE_READ: u64 = 1_232_u64.next_power_of_two();

pub(super) fn read<R: Read + Seek>(
    input: &mut R,
    body: Range<u64>,
    allowance: usize,
) -> io::Result<Vec<u8>> {
    let mut movie = Vec::new();
    let bytes = body.end - body.start;
    if bytes <= ONE_READ && bytes <= allowance as u64 {
        append(input, &mut movie, bytes, allowance)?;
    } else {
        select(input, &mut movie, b"moov", body, allowance)?;
    }
    return Ok(movie);
}

/// Locate the handler before visiting the potentially much larger media index.
/// Only the audio track needs its media information for packet addressing.
fn audio<R: Read + Seek>(
    input: &mut R,
    range: Range<u64>,
) -> io::Result<bool> {
    let mut at = range.start;
    while let Some(item) = header(input, at, range.end)? {
        at = item.body.end;
        if &item.kind == b"hdlr" {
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
/// Keep child boxes on the two fixed paths from moov to mdia and ilst.
/// Why:
/// A nested covr or free atom can dwarf the entire playback index.
/// The whitelist bounds the call depth independently of the input.
/// In TypeScript,
/// `box.children.filter(usedForPlayback).map(keepTables)`.
fn select<R: Read + Seek>(
    input: &mut R,
    output: &mut Vec<u8>,
    parent: &[u8; 4],
    body: Range<u64>,
    allowance: usize,
) -> io::Result<()> {
    let mut at = body.start;
    let keep_media = parent == b"mdia" && audio(input, body.clone())?;
    if parent == b"meta" {
        let full_box = size_of::<u32>() as u64;
        if body.end - at < full_box {
            return Err(invalid("short MP4 metadata box"));
        }
        append(input, output, full_box, allowance)?;
        at += full_box;
    }
    while let Some(item) = header(input, at, body.end)? {
        at = item.body.end;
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
            _ => continue,
        };
        let at_size = output.len();
        if HEADER > allowance.saturating_sub(at_size) {
            return Err(unsupported("MP4 movie exceeds the metadata allowance"));
        }
        output.try_reserve(HEADER).map_err(io::Error::other)?;
        output.extend_from_slice(&[0; 4]);
        output.extend_from_slice(&item.kind);
        if nested {
            select(input, output, &item.kind, item.body, allowance)?;
        } else {
            append(input, output, item.body.end - item.body.start, allowance)?;
        }
        let Ok(size) = u32::try_from(output.len() - at_size) else {
            return Err(unsupported("oversized MP4 playback table"));
        };
        output[at_size..at_size + 4].copy_from_slice(&size.to_be_bytes());
    }
    return Ok(());
}
