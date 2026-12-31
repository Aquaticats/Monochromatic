//! Decode a demuxed FLAC frame into interleaved floating-point PCM.
//!
//! Safe Rust port of FFmpeg n9.1 `libavcodec/flacdec.c`
//! (Copyright (c) 2003 Alex Beregszaszi) and `libavcodec/flacdsp_template.c`
//! (Copyright (c) 2012 Mans Rullgard).
//! Modified on 2026-12-31 for borrowed packets,
//! mandatory
//! checksums,
//! 64-bit intermediate samples and a single interleaved output format.
//! LGPL-3.0-or-later.
//! See the crate's `NOTICE.md`.
//!
//! `flac_bits` provides the bounded bit reader for `flac_header` and `flac_prediction`.
//! This module validates the complete packet and recombines the channels.

/// What:
/// the path attribute loads this module from a sibling source file.
/// Why:
/// packet parsing and prediction need the same bit order and end-of-input checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as bits from "./flac_bits";
/// ```
#[path = "flac_bits.rs"]
mod bits;
/// Read timing,
/// stream layout,
/// and both FLAC checksums.
#[path = "flac_header.rs"]
mod header;
/// Decode the channel subframes at their encoded precision.
#[path = "flac_prediction.rs"]
mod prediction;

/// What:
/// expose the checked header and its parser at the same boundary as the decoder.
/// Why:
/// stream readers need to recognize a frame before they know its packet length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { type FrameHeader, frameHeader } from "./flac_header";
/// ```
pub use header::{
    FrameHeader,
    frame_header,
};
/// What:
/// Rust's standard I/O result type carries both input and codec errors.
/// Why:
/// a container reader can propagate either with the same error path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in. Throw an Error and let the caller handle it.
/// ```
use std::io;

/// What:
/// one stereo difference can be one bit wider than either input sample.
/// Why:
/// the extra bit belongs to the side channel,
/// whose position depends on the assignment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isSide(assignment: number, channel: number): boolean;
/// ```
fn is_side(
    assignment: u8,
    channel: usize,
) -> bool {
    // Match the two cases in which encoder order is [difference, right] or [left/average, difference].
    return matches!(
        (assignment, channel),
        (header::RIGHT_SIDE, 0) | (header::LEFT_SIDE | header::MID_SIDE, 1)
    );
}

/// What:
/// `&mut [i64]` permits changing the caller's channel planes in place.
/// Why:
/// signed `i64` has room for the 33-bit difference and intermediate sums.
/// `i32` cannot represent a full-scale difference,
/// and `u32` or `u64` lose the sign.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restoreStereo(samples: BigInt64Array, header: FrameHeader): void;
/// ```
fn restore_stereo(
    samples: &mut [i64],
    header: FrameHeader,
) -> io::Result<()> {
    // The header guarantees two channels when a stereo assignment is present.
    let (first, second) = samples.split_at_mut(header.samples as usize);
    // The final samples must fit the original signed width.
    let limit = 1_i64 << (header.bits_per_sample - 1);
    // `zip` walks matching positions in both planes, borrowing each pair for one iteration.
    for (a, b) in first.iter_mut().zip(second) {
        // `*` reads or changes the sample behind a mutable reference.
        match header.assignment {
            // Difference = left - right.
            header::LEFT_SIDE => *b = *a - *b,
            header::RIGHT_SIDE => *a += *b,
            _ => {
                // Average rounds down. The signed shift preserves parity even for a negative odd side.
                let right = *a - (*b >> 1);
                *a = right + *b;
                *b = right;
            }
        }
        if !(-limit..limit).contains(a) || !(-limit..limit).contains(b) {
            // `Err` reports a malformed frame before a sample can escape at the wrong amplitude.
            return Err(bits::invalid("FLAC stereo sample exceeds the stream depth"));
        }
    }
    // `Ok(())` signals that the caller can now use the modified samples.
    return Ok(());
}

/// What:
/// decode a complete FLAC frame,
/// including both checksums,
/// at the original channel count.
/// Why:
/// the caller receives interleaved `f32` values scaled by the original bit depth.
/// `bits_per_sample` is the STREAMINFO width or zero if the header must supply it.
/// No container trimming or channel conversion happens here.
///
/// # Errors
///
/// Reports invalid data for missing or extra bytes,
/// bad checksums,
/// invalid coding parameters
/// or reconstructed samples outside the declared precision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decodeFrame(packet: Uint8Array, bitsPerSample: number): Float32Array;
/// ```
pub fn decode_frame(
    packet: &[u8],
    bits_per_sample: u8,
) -> io::Result<Vec<f32>> {
    // `?` returns any header error immediately. The validated header includes its own checksum.
    let header = frame_header(packet, bits_per_sample)?;
    // Exclude both footer bytes from subframe reads, including on truncated input.
    let footer = packet.len().saturating_sub(size_of::<u16>());
    // `get` checks the full range before returning a borrowed slice.
    let Some(payload) = packet.get(header.header_bytes..footer) else {
        // A complete header alone leaves no frame checksum.
        return Err(bits::invalid("FLAC frame checksum is missing"));
    };
    // The CRC of a frame including the correct footer is zero.
    if header::crc16(packet) != 0 {
        // Avoid allocating channel storage for corrupted packets.
        return Err(bits::invalid("FLAC frame checksum mismatch"));
    }
    // `usize` is the index type for slices. The header already limited this to 65535.
    let count = header.samples as usize;
    // Widen the channel count to match the slice length.
    let channels = usize::from(header.channels);
    // What: `vec!` allocates a growable `Vec<T>` with zeroed elements.
    // Why: up to eight variable-length planes share a heap allocation. A borrowed
    // `&[T]` supplies no storage and a fixed `[T; N]` would reserve the maximum on the stack.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const planes = new BigInt64Array(count * channels);
    // ```
    let mut planes = vec![0_i64; count * channels];
    // Subframes share a reader because the next channel may begin mid-byte.
    let mut bits = bits::Bits::new(payload);
    // Each disjoint plane contains exactly one channel.
    for (channel, plane) in planes.chunks_exact_mut(count).enumerate() {
        // Convert true to one extra bit for a stereo difference.
        let width = header.bits_per_sample + u8::from(is_side(header.assignment, channel));
        // Advance the bit reader and fill this channel in place.
        prediction::subframe(&mut bits, plane, width)?;
    }
    // The last subframe ends with zero padding to a byte boundary.
    bits.finish()?;
    if header.assignment >= header::LEFT_SIDE {
        // Restore the original stereo channels before converting to floating point.
        restore_stereo(&mut planes, header)?;
    }
    // A power-of-two scale maps the most negative representable integer exactly to -1.
    let scale = 1.0 / ((1_i64 << (header.bits_per_sample - 1)) as f32);
    // The owned vector is what the caller keeps after the borrowed input expires.
    let mut output = Vec::with_capacity(planes.len());
    for position in 0..count {
        // One sample per channel in native FLAC channel order.
        for plane in planes.chunks_exact(count) {
            // Convert only the final signed sample to the player's floating-point precision.
            output.push(plane[position] as f32 * scale);
        }
    }
    // Hand the interleaved buffer to the caller.
    return Ok(output);
}

/// Compiled only for test builds,
/// with input fixtures shared by the player.
#[cfg(test)]
#[path = "flac_tests.rs"]
mod tests;
