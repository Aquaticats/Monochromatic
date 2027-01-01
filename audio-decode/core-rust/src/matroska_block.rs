// SPDX-License-Identifier: LGPL-3.0-or-later
//! Split a Matroska or WebM Block into frames while borrowing all encoded bytes.
//! Lacing means packing several consecutive frames together.
//! The caller resolves the track,
//! cluster timestamp and frame durations.
//!
//! Rust port of `ebml_read_num`,
//! `matroska_ebmlnum_sint`,
//! `matroska_parse_laces`
//! and the header of `matroska_parse_block` in FFmpeg n9.1 `libavformat/matroskadec.c`.
//! Copyright (c) 2003-2008 The FFmpeg Project.
//! Original authors Ronald Bultje,
//! Moritz Bunkus and Aurelien Jacobs.
//! Changes on 2026-12-31 include checked slicing,
//! borrowed output and rejection
//! of single-frame lacing as required by RFC 9559 section 10.3.
//! The original source grants LGPL-2.1-or-later.

/// Import standard input errors.
/// What:
/// `io::Result` carries either a valid value or an `io::Error`.
/// Why:
/// The caller can distinguish corrupt data from a disconnected drive.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: an ordinary return or a thrown Error.
/// ```
use std::io;

/// What:
/// `'a` ties the lifetime of the views to the bytes passed to `parse_block`.
/// Why:
/// The reader must finish with the frames before reusing its packet buffer.
/// A `Vec` owns a variable number of views.
/// Each `&[u8]` borrows its frame,
/// whereas `Vec<u8>` per frame would duplicate the audio and a fixed array
/// would reserve space for the largest lace even for a single frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Block = { track: bigint; relativeTime: number; flags: number; frames: Uint8Array[] };
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct Block<'a> {
    /// Track number,
    /// up to 56 bits in the variable-width header.
    pub track: u64,
    /// Signed ticks from the start of the surrounding cluster.
    pub relative_time: i16,
    /// Original flag byte,
    /// including the keyframe and lacing bits.
    pub flags: u8,
    /// Consecutive frames in storage order,
    /// including empty frames.
    pub frames: Vec<&'a [u8]>,
}

/// The two lacing bits of a Block or SimpleBlock,
/// in their on-disk positions.
const LACE_MASK: u8 = 0b0000_0110;
/// Xiph stores each length as the sum of bytes ending in one below 255.
const XIPH: u8 = 0b0000_0010;
/// Fixed lacing splits the body into equally sized frames.
const FIXED: u8 = 0b0000_0100;
/// Each byte adds seven data bits after the integer's width marker.
const DATA_BITS_PER_BYTE: u32 = u8::BITS - 1;

/// What:
/// A static string is borrowed for the whole program.
/// Why:
/// Each failure has one fixed explanation,
/// so no formatted string is needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function invalid(reason: string): Error { return new Error(reason); }
/// ```
fn invalid(reason: &'static str) -> io::Error {
    // All bytes of this block are already present. A missing field means bad data.
    return io::Error::new(io::ErrorKind::InvalidData, reason);
}

/// What:
/// Read an EBML variable-size integer,
/// returning its unsigned data
/// and byte width.
/// The first one bit marks the width and is not data.
/// `&mut &[u8]` lets this function advance the caller's view without editing bytes.
/// Why:
/// Track numbers use the raw value,
/// signed differences also need the width,
/// and only an element-size reader should interpret all ones as unknown length.
/// A `u64` fits the 56 data bits on both 32-bit and 64-bit machines.
///
/// # Errors
/// Invalid or truncated integers leave the input untouched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readVint(cursor: {bytes: Uint8Array}): [bigint, number]
/// ```
pub(crate) fn read_vint(bytes: &mut &[u8]) -> io::Result<(u64, u32)> {
    // What: The slice pattern borrows the first byte and all remaining bytes.
    // Why: There is no valid width marker on empty input.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!cursor.bytes.length) throw invalid("missing integer");
    // const first = cursor.bytes[0], afterFirst = cursor.bytes.subarray(1);
    // ```
    let [first, after_first @ ..] = *bytes else {
        // Return the error to the reader before it advances its cursor.
        return Err(invalid("Matroska integer is missing"));
    };
    // Most track numbers and short Opus block sizes occupy one byte.
    // The leading bit is the entire width marker in this case.
    if first & 0x80 != 0 {
        *bytes = after_first;
        return Ok((u64::from(first & 0x7f), 1));
    }
    // A zero byte has no marker and would make the shift larger than a byte.
    if *first == 0 {
        return Err(invalid("Matroska integer has no width marker"));
    }
    // What: Leading zeros count the remaining bytes, always zero through seven.
    // Why: Slice offsets use usize, while leading_zeros returns u32.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const extra = Math.clz32(first) - 24;
    // const tail = afterFirst.subarray(0, extra);
    // if (tail.length !== extra) throw invalid("incomplete integer");
    // const rest = afterFirst.subarray(extra);
    // ```
    let extra = first.leading_zeros();
    // split_at_checked returns None when a declared byte is missing.
    let Some((tail, rest)) = after_first.split_at_checked(extra as usize) else {
        return Err(invalid("Matroska integer ends before its last byte"));
    };
    // What: Remove the marker from the first byte, then append subsequent bytes.
    // Why: Keep the value exact even when it exceeds JS's safe integer range.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let value = BigInt(first & (0x7f >>> extra));
    // for (const b of tail) value = (value << 8n) | BigInt(b);
    // ```
    let data_mask = (u8::MAX >> 1) >> extra;
    let mut value = u64::from(*first & data_mask);
    // Each following byte contributes all its bits, most significant byte first.
    for &byte in tail {
        value = (value << u8::BITS) | u64::from(byte);
    }
    // Commit the cursor only once every byte has been read.
    *bytes = rest;
    // Return the integer and total width including its first byte.
    return Ok((value, extra + 1));
}

/// What:
/// Sum one Xiph size,
/// consuming the terminating byte too.
/// Why:
/// Multiples of 255 have an extra zero after the continuation bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function xiphSize(cursor: {bytes: Uint8Array}): number
/// ```
fn xiph_size(bytes: &mut &[u8]) -> io::Result<usize> {
    // A frame cannot be longer than the memory slice holding the block.
    let mut size = 0usize;
    // Take one byte at a time so no search or second pass is needed.
    while let Some((&byte, rest)) = bytes.split_first() {
        // Exclude the size byte from the frame data.
        *bytes = rest;
        // The previous sum fits a slice length (at most isize::MAX), so adding
        // a byte to the unsigned count fits even on a 32-bit player.
        size += usize::from(byte);
        // Even the current frame alone must fit in the remaining bytes.
        if size > rest.len() {
            return Err(invalid("Matroska Xiph frame exceeds the block"));
        }
        if byte != u8::MAX {
            return Ok(size);
        }
    }
    return Err(invalid("Matroska Xiph frame length is incomplete"));
}

/// What:
/// Decode the first size as an absolute length,
/// then signed changes.
/// Why:
/// EBML uses a bias determined by the encoded width.
/// A wider encoding
/// of a small change must use the bias for the wider field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function ebmlSizes(cursor: {bytes: Uint8Array}, sizes: Uint32Array): void
/// ```
fn ebml_sizes(
    bytes: &mut &[u8],
    sizes: &mut [usize],
) -> io::Result<()> {
    // What: Walk the borrowed size slots by index and value, stopping at the
    // first broken integer. The question mark propagates that exact error.
    // Why: The implicit final frame consumes no size field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < sizes.length; index++) {
    //   const [raw, width] = readVint(cursor);
    //   const bias = index === 0 ? 0n : (1n << BigInt(7 * width - 1)) - 1n;
    //   const size = previous + raw - bias;
    // }
    // ```
    let mut previous = 0u64;
    for (index, slot) in sizes.iter_mut().enumerate() {
        // The first integer is absolute and the following integers are biased.
        let (raw, width) = read_vint(bytes)?;
        let bias = if index == 0 {
            0
        } else {
            // FFmpeg matroska_ebmlnum_sint subtracts half the data range minus one.
            (1u64 << (DATA_BITS_PER_BYTE * width - 1)) - 1
        };
        // Previous is at most INT_MAX. Adding a 56-bit value fits in u64.
        let Some(size) = (previous + raw).checked_sub(bias) else {
            return Err(invalid("Matroska EBML frame length would be negative"));
        };
        // FFmpeg matroska_parse_laces caps both first and subsequent sizes at INT_MAX.
        if size > i32::MAX as u64 {
            return Err(invalid(
                "Matroska EBML frame exceeds the signed packet size",
            ));
        }
        // A validated 31-bit size fits both 32-bit and 64-bit slice indexes.
        *slot = size as usize;
        previous = size;
    }
    // The length table is complete.
    return Ok(());
}

/// What:
/// Split one complete SimpleBlock or Block payload after its element
/// ID and size have been removed.
/// Frame slices borrow the caller's buffer.
/// Why:
/// Length fields precede all frames.
/// Only the one-byte count minus one
/// can determine how many frame views are allocated,
/// at most 256.
///
/// # Errors
/// Returns `InvalidData` for a malformed header,
/// illegal track number,
/// single-frame lacing or sizes that cannot describe this payload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseBlock(payload: Uint8Array): Block
/// ```
pub fn parse_block(payload: &[u8]) -> io::Result<Block<'_>> {
    // Borrow the payload as a cursor. The caller's slice stays intact.
    let mut bytes = payload;
    // The first variable-width integer is a track number, never an element size.
    let (track, _) = read_vint(&mut bytes)?;
    if track == 0 {
        return Err(invalid("Matroska block names track zero"));
    }
    // A block's signed offset and its flags follow the variable-width track.
    let [high, low, flags, data @ ..] = bytes else {
        return Err(invalid("Matroska block timestamp or flags are incomplete"));
    };
    // Big-endian signed offsets may put a frame before the cluster timestamp.
    let relative_time = i16::from_be_bytes([*high, *low]);
    // Ignore other flag bits when splitting frames. Return the original byte.
    let frames = split_frames(*flags, data)?;
    return Ok(Block {
        track,
        relative_time,
        flags: *flags,
        frames,
    });
}

/// What:
/// Read sizes before borrowing the contiguous frames they describe.
/// Why:
/// No frame is safe to return until every size fits the block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function splitFrames(flags: number, data: Uint8Array): Uint8Array[]
/// ```
fn split_frames(
    flags: u8,
    data: &[u8],
) -> io::Result<Vec<&[u8]>> {
    let mode = flags & LACE_MASK;
    if mode == 0 {
        // A single frame consumes the full remainder, even if it is empty.
        return Ok(vec![data]);
    }
    // RFC 9559 section 10.3 forbids lacing a single frame.
    let Some((&stored_count, mut body)) = data.split_first() else {
        return Err(invalid("Matroska block is missing its lace count"));
    };
    if stored_count == 0 {
        return Err(invalid("Matroska lacing requires at least two frames"));
    }
    // A byte stores one fewer than the number of frames, including the last.
    let explicit = usize::from(stored_count);
    let count = explicit + 1;
    // The last frame always takes whatever is left. Use bounded scratch for
    // the others so an advertised frame length never drives an allocation.
    let mut lengths = [0usize; u8::MAX as usize];
    let sizes = &mut lengths[..explicit];
    match mode {
        XIPH => {
            // Only the size bytes are inspected at this stage.
            for size in sizes.iter_mut() {
                *size = xiph_size(&mut body)?;
            }
        }
        FIXED => {
            // Reject a trailing partial frame instead of dropping its bytes.
            if !body.len().is_multiple_of(count) {
                return Err(invalid("Matroska fixed lace has unequal frame sizes"));
            }
            // Equal lengths may be zero. No zero-sized chunks iterator is needed.
            sizes.fill(body.len() / count);
        }
        // Both lacing bits set means EBML. Zero returned before reading a count.
        _ => ebml_sizes(&mut body, sizes)?,
    }
    // Reserve only references. No copied compressed data.
    let mut frames = Vec::with_capacity(count);
    // Checked splits validate the cumulative size without summing into an integer.
    for &len in sizes.iter() {
        let Some((frame, remaining)) = body.split_at_checked(len) else {
            return Err(invalid("Matroska laced frame exceeds the remaining block"));
        };
        frames.push(frame);
        body = remaining;
    }
    // The implicit final frame includes all remaining bytes.
    frames.push(body);
    return Ok(frames);
}

/// Reader checks exercise the same entry point as the player.
#[cfg(test)]
#[path = "matroska_block_tests.rs"]
mod tests;
