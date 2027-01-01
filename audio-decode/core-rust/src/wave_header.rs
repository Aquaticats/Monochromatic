// SPDX-License-Identifier: LGPL-3.0-or-later
//! Walk a little-endian RIFF file one chunk at a time to locate its WAVE audio.
//!
//! Rust port of FFmpeg n9.1 `wav_read_header` in `libavformat/wavdec.c`
//! (copyright 2001,
//! 2002 Fabrice Bellard,
//! LGPL 2.1 or later).
//! The player needs the format and data bounds.
//! It can skip other chunks without loading them.

/// What:
///     Import the traits for reading headers and jumping past unknown chunks.
/// Why:
///     The reader works with the player's held bytes as well as a file or an in-memory cursor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ErrorKind, type Read, type Seek } from "io";
/// ```
use std::io::{
    self,
    Error,
    ErrorKind,
    Read,
    Seek,
    SeekFrom,
};

/// Resolve the format parser from this module's parent,
/// the WAVE reader.
use super::format::{
    Format,
    read_format,
};

/// Every RIFF chunk starts with a four-byte name and a four-byte payload length.
const CHUNK_HEADER: u64 = 2 * size_of::<u32>() as u64;

/// What:
///     A checked format and its contiguous audio range,
///     shared with the parent module.
/// Why:
///     Seeking can use absolute offsets even when a WAVE file starts inside another stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Header = { format: Format, start: bigint, frames: bigint };
/// ```
pub(super) struct Header {
    /// The format that establishes frame width and interleaving.
    pub(super) format: Format,
    /// Absolute byte offset of the first frame.
    pub(super) start: u64,
    /// Number of whole frames in the data chunk,
    /// excluding RIFF alignment padding.
    pub(super) frames: u64,
}

/// What:
///     Add two unsigned offsets and turn a numerical overflow into an input error.
/// Why:
///     A valid RIFF length can still wrap when the input starts near the end of a stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (offset + length > MAX_U64) throw Error("WAVE offset overflow");
/// return offset + length;
/// ```
fn advance(
    offset: u64,
    length: u64,
) -> io::Result<u64> {
    // The closure constructs an error only if checked addition returned no offset.
    return offset.checked_add(length).ok_or_else(|| {
        return Error::new(ErrorKind::InvalidData, "WAVE offset overflow");
    });
}

/// What:
///     Read exactly the name and length,
///     leaving the cursor at the payload.
/// Why:
///     A large length must never size the allocation used to examine a chunk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytes = input.readExactly(8);
/// return [bytes.slice(0, 4), new DataView(bytes.buffer).getUint32(4, true)];
/// ```
fn read_chunk(input: &mut impl Read) -> io::Result<([u8; 4], u32)> {
    let mut fields = [0; CHUNK_HEADER as usize];
    // The ? returns a short read or an error from the source to the caller.
    input.read_exact(&mut fields)?;
    let name = [fields[0], fields[1], fields[2], fields[3]];
    let size = u32::from_le_bytes([fields[4], fields[5], fields[6], fields[7]]);
    // Streaming writers sometimes leave the final length unknown until they finish.
    if size == u32::MAX {
        return Err(Error::new(ErrorKind::Unsupported, "unsized WAVE chunk"));
    }
    return Ok((name, size));
}

/// Check the RIFF and WAVE identifiers before interpreting the contents of a chunk.
fn read_container(
    input: &mut impl Read,
    origin: u64,
) -> io::Result<(u64, u64)> {
    let (name, size) = read_chunk(input)?;
    // A byte string compares directly against the on-disk name, without text conversion.
    if &name != b"RIFF" || size == 0 {
        return Err(Error::new(
            ErrorKind::Unsupported,
            "expected a sized RIFF container",
        ));
    }
    let mut form = [0; 4];
    input.read_exact(&mut form)?;
    if &form != b"WAVE" {
        return Err(Error::new(ErrorKind::Unsupported, "RIFF form is not WAVE"));
    }
    // RIFF's declared length includes the WAVE identifier but excludes its own chunk header.
    let body = advance(origin, CHUNK_HEADER)?;
    let first = advance(body, form.len() as u64)?;
    let end = advance(body, u64::from(size))?;
    return Ok((first, end));
}

/// Find a single PCM stream.
/// A second data region or format requires a different reader.
pub(super) fn read_header(
    input: &mut (impl Read + Seek),
    origin: u64,
    inspect_footer: bool,
) -> io::Result<Header> {
    let (mut position, end) = read_container(input, origin)?;
    // What: Options record which chunks have appeared, in either order.
    // Why:  A missing chunk must remain distinct from an empty audio stream.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let description: Format | undefined;
    // let audio: [bigint, bigint] | undefined;
    // ```
    let mut description = None;
    let mut audio = None;
    // Every iteration consumes at least the chunk header, even for a zero-length chunk.
    while end.saturating_sub(position) >= CHUNK_HEADER {
        let (name, size) = read_chunk(input)?;
        // The loop condition guarantees that the header fits within the RIFF boundary.
        let payload = position + CHUNK_HEADER;
        let finish = advance(payload, u64::from(size))?;
        if finish > end {
            // FFmpeg trusts a sized data chunk when the outer size is short. Check the
            // physical end only on this path, as in the documented divertimenti sample.
            if &name != b"data" || input.seek(SeekFrom::End(0))? < finish {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    "WAVE chunk exceeds its container",
                ));
            }
        }
        match &name {
            b"fmt " => {
                if description.is_some() {
                    return Err(Error::new(
                        ErrorKind::Unsupported,
                        "multiple WAVE format chunks",
                    ));
                }
                description = Some(read_format(input, size)?);
            }
            b"data" => {
                if audio.is_some() || (size == 0 && finish < end) {
                    return Err(Error::new(
                        ErrorKind::Unsupported,
                        "multiple or unsized WAVE data chunks",
                    ));
                }
                audio = Some((payload, u64::from(size)));
                // Playback can begin as soon as the format and data range are known.
                // A following LIST or ID3 chunk is metadata, outside the sample region.
                if !inspect_footer && description.is_some() {
                    break;
                }
            }
            // Preserve the previous player's complete-block duration even when a fact
            // chunk names fewer samples. The final coded block still contains audible PCM.
            _ => {}
        }
        if finish >= end {
            break;
        }
        // Odd byte counts have a single alignment byte outside the declared payload.
        position = finish + u64::from(size & 1);
        if position < end {
            input.seek(SeekFrom::Start(position))?;
        }
    }
    // A let-else pattern unwraps both values or immediately reports the incomplete header.
    let (Some(format), Some((start, length))) = (description, audio) else {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "missing WAVE format or data chunk",
        ));
    };
    let width = u64::from(format.frame_bytes);
    // The old player reads complete PCM frames in a recording ending mid-frame.
    // The ten-channel desktop read-ahead control ends with 32 spare bytes.
    // Never deliver part of a frame or a truncated predictor block.
    if !length.is_multiple_of(width) && (length < width || format.frames_per_block() != 1) {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "partial frame at end of WAVE data",
        ));
    }
    // The format or footer may have followed the audio, or we may have checked the file size.
    input.seek(SeekFrom::Start(start))?;
    // The data size fits a u32 and frames per block fits a u16.
    let frames = (length / width) * format.frames_per_block();
    return Ok(Header {
        format,
        start,
        frames,
    });
}
