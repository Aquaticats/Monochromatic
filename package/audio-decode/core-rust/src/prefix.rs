// SPDX-License-Identifier: LGPL-3.0-or-later
//! Locate audio after ID3v2 and APEv2 tags and leading zero padding.
//! This is a framing step only.
//! A candidate signature still has to pass its
//! ordinary format reader before the caller gives up the original handle.
//! Tag sizes and footer handling share the FFmpeg n9.1 ID3v2 port in mp3_timing.rs.

/// What:
/// read a signature without consuming bytes from the selected decoder.
/// Why:
/// restoring the absolute offset also works for a stream embedded in a larger source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Located = { start: bigint, signature: Uint8Array };
/// ```
use std::io::{
    self,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// The same maximum search distance as the previous Symphonia reader's
/// ProbeOptions::default().max_probe_depth in symphonia-core/src/formats/probe.rs.
/// ID3 payloads have their own declared lengths and are skipped without scanning.
const PADDING_LIMIT: u64 = 1024 * 1024;
/// A file type box includes a four-byte length before its signature.
const SIGNATURE: usize = 8;

/// APE fields and ID3v1 trailing data use fixed-size records.
#[path = "prefix_tags.rs"]
mod tags;
pub use tags::{
    ApeHeader,
    ape_header,
    read_ape_footer,
    read_ape_header,
    trailing_start,
};

/// Zero bytes preceding an audio file or its tags.
/// Reuse the same counter
/// for the whole file so that an intervening tag cannot reset the search.
#[derive(Default)]
pub struct Padding {
    /// Number of bytes already skipped,
    /// excluding tag and atom headers.
    skipped: u64,
}

impl Padding {
    /// Stop before metadata as well as audio.
    /// File details must read the
    /// fields that playback can skip.
    /// The input is restored on a declined
    /// signature and otherwise points at the next record.
    ///
    /// # Errors
    ///
    /// A read or seek failure is returned to the caller.
    pub fn next_record(
        &mut self,
        input: &mut (impl Read + Seek),
        origin: u64,
    ) -> io::Result<Option<(u64, [u8; SIGNATURE])>> {
        return position_at(input, origin, self, false);
    }
}

/// The four-byte length before `ftyp` may start with up to three zeros
/// even when all those bytes fall in a run of leading file padding.
const LENGTH_ZEROS: usize = size_of::<u32>() - 1;

/// What:
///     `is_nonzero` reports whether a borrowed byte is not zero.
/// Why:
///     Both the signature window and the padding chunk scan use the same
///     predicate to find the first non-zero byte through `position`.
fn is_nonzero(byte: &u8) -> bool {
    return *byte != 0;
}

fn find(
    input: &mut (impl Read + Seek),
    mut offset: u64,
    padding: &mut Padding,
    skip_tags: bool,
) -> io::Result<Option<(u64, [u8; SIGNATURE])>> {
    let mut bytes = [0; SIGNATURE];
    input.read_exact(&mut bytes)?;
    loop {
        if skip_tags && &bytes == tags::APE {
            let Some(end) = tags::after_header(input, offset)? else {
                return Ok(None);
            };
            offset = end;
            input.read_exact(&mut bytes)?;
            continue;
        }
        if &bytes[4..] == b"ftyp" || (bytes[0] != 0 && (!skip_tags || !bytes.starts_with(b"ID3"))) {
            return Ok(Some((offset, bytes)));
        }
        if bytes.starts_with(b"ID3") {
            input.seek(SeekFrom::Start(offset))?;
            let (payload, prefix) = crate::mp3::first_after_id3(input, offset)?;
            offset = payload;
            bytes[..prefix.len()].copy_from_slice(&prefix);
            input.read_exact(&mut bytes[prefix.len()..])?;
            continue;
        }
        // Scan only padding, never arbitrary payload for an accidental frame sync.
        let mut zeros = bytes.iter().position(is_nonzero).unwrap_or(bytes.len());
        if zeros == SIGNATURE {
            // Read at most one KiB at a time from a damaged all-zero source.
            let mut chunk = [0; 1024];
            loop {
                let used = padding.skipped + zeros as u64;
                let maximum = PADDING_LIMIT + LENGTH_ZEROS as u64;
                if used > maximum {
                    return Ok(None);
                }
                let available = (maximum - used + 1) as usize;
                let limit = available.min(chunk.len());
                let count = match input.read(&mut chunk[..limit]) {
                    Ok(0) => return Ok(None),
                    Ok(count) => count,
                    Err(error) if error.kind() == ErrorKind::Interrupted => continue,
                    Err(error) => return Err(error),
                };
                if let Some(nonzero) = chunk[..count].iter().position(is_nonzero) {
                    zeros += nonzero;
                    break;
                }
                zeros += count;
            }
        }
        let Some(next) = offset.checked_add(zeros as u64) else {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                "padding offset overflow",
            ));
        };
        offset = next;
        input.seek(SeekFrom::Start(offset))?;
        input.read_exact(&mut bytes)?;
        // Restore length bytes only when the next signature really is
        // a file type box. Do not search through arbitrary stream data.
        for back in 1..=zeros.min(LENGTH_ZEROS) {
            let at = size_of::<u32>() - back;
            if bytes[at..].starts_with(b"ftyp") {
                bytes.copy_within(..SIGNATURE - back, back);
                bytes[..back].fill(0);
                offset -= back as u64;
                zeros -= back;
                break;
            }
        }
        padding.skipped += zeros as u64;
        if padding.skipped > PADDING_LIMIT {
            return Ok(None);
        }
    }
}

/// Read eight bytes at the payload start and leave the source positioned there.
/// Invalid tags and incomplete signatures return the input to its original offset.
/// The caller must also restore that offset if a subsequent format probe declines.
///
/// # Errors
///
/// Returns failures reading or repositioning the source.
pub fn locate(input: &mut (impl Read + Seek)) -> io::Result<Option<(u64, [u8; SIGNATURE])>> {
    let origin = input.stream_position()?;
    return locate_at(input, origin);
}

/// Use a position already recorded by the caller so a normal open does not
/// ask the underlying drive for the cursor twice.
///
/// # Errors
///
/// Returns the same storage and positioning failures as `locate`.
pub fn locate_at(
    input: &mut (impl Read + Seek),
    origin: u64,
) -> io::Result<Option<(u64, [u8; SIGNATURE])>> {
    return position_at(input, origin, &mut Padding::default(), true);
}

fn position_at(
    input: &mut (impl Read + Seek),
    origin: u64,
    padding: &mut Padding,
    skip_tags: bool,
) -> io::Result<Option<(u64, [u8; SIGNATURE])>> {
    let result = find(input, origin, padding, skip_tags);
    let resume = match &result {
        Ok(Some((start, _))) => *start,
        _ => origin,
    };
    input.seek(SeekFrom::Start(resume))?;
    return match result {
        Err(error)
            if matches!(
                error.kind(),
                ErrorKind::InvalidData | ErrorKind::UnexpectedEof
            ) =>
        {
            Ok(None)
        }
        other => other,
    };
}

#[cfg(test)]
#[path = "prefix_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "prefix_tag_tests.rs"]
mod tag_tests;
