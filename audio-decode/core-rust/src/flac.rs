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
/// Bounded handling of native packets that contain multiple physical FLAC frames.
#[path = "flac_joined.rs"]
pub mod joined;
/// Decode the channel subframes at their encoded precision.
#[path = "flac_prediction.rs"]
mod prediction;

/// Recover missing totals from the final physical frame of complete files.
#[path = "flac_duration.rs"]
mod duration;
/// Native metadata,
/// including seek tables stored relative to the audio start.
#[path = "flac_metadata.rs"]
mod metadata;
/// Playback over an already open reader.
#[path = "flac_playback.rs"]
mod playback;
/// Compressed input buffering and frame boundaries shared by playback and seeking.
#[path = "flac_window.rs"]
mod window;
/// What:
/// expose an optional file probe and a player-independent playback cursor.
/// Why:
/// both applications use the same native frame decoder and sample clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { FlacPlayback, FlacProbe } from "./flac_playback";
/// ```
pub use playback::{
    FlacPlayback,
    FlacProbe,
};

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
/// the part of FLAC STREAMINFO that constrains audio playback.
/// Why:
/// a frame may supply its own layout or refer to its stream.
/// The output
/// device expects one consistent sample rate and channel count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StreamInfo = Readonly<{ sampleRate: number, channels: number, bits: number, maxBlock: number }>;
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StreamInfo {
    /// Samples per second,
    /// stored in the stream as an unsigned 20-bit integer.
    pub sample_rate: u32,
    /// Original channel count,
    /// including both channels for stereo.
    pub channels: u16,
    /// Precision before stereo coding or the removal of common low zero bits.
    pub bits_per_sample: u8,
    /// Largest block the stream declares,
    /// in samples per channel.
    pub(crate) max_block: u16,
    /// Fixed-length blocks use a block number.
    /// Variable blocks carry a sample number.
    pub(crate) fixed_blocks: bool,
    /// A zero count means that the encoder did not know the final duration.
    pub(crate) total: u64,
}

/// Resolve the stream once when the container supplies its codec configuration.
impl StreamInfo {
    /// The FLAC sample count is per channel and excludes all framing bytes.
    /// A live encoder can leave it zero when the final length is unknown.
    pub fn duration_secs(&self) -> Option<f64> {
        if self.total == 0 {
            return None;
        }
        return Some(self.total as f64 / f64::from(self.sample_rate));
    }

    /// Translate fixed frame numbers and variable sample numbers to the same time axis.
    fn position(
        self,
        header: FrameHeader,
    ) -> u64 {
        // A fixed-block frame index is at most 31 bits. Its block size fits in 16.
        if self.fixed_blocks && !header.variable_block_size {
            return header.number * u64::from(self.max_block);
        }
        // Early variable-block streams use sample numbers even with the strategy bit clear.
        return header.number;
    }

    /// What:
    /// read the 34-byte STREAMINFO payload without a metadata block header.
    /// Ported on 2026-12-31 from FFmpeg n9.1 libavcodec/flac.c,
    /// copyright (c)
    /// 2009 Justin Ruggles,
    /// with both block bounds checked per RFC 9639 section 8.2.
    /// Why:
    /// a fixed-length checked slice prevents a malformed size from controlling allocation.
    ///
    /// # Errors
    ///
    /// Returns invalid data for incorrect length,
    /// impossible block bounds,
    /// zero audio rate or a depth below four bits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function readStreamInfo(metadata: Uint8Array): StreamInfo;
    /// ```
    pub fn read(metadata: &[u8]) -> io::Result<Self> {
        // Table 3 packs 18 bytes of sizes and audio parameters, then a 16-byte checksum.
        if metadata.len() != 34 {
            // The demuxer supplies just the payload.
            return Err(bits::invalid("FLAC STREAMINFO must occupy 34 bytes"));
        }
        // The first two 16-bit words are the block sizes in samples per channel.
        let min_block = u16::from_be_bytes([metadata[0], metadata[1]]);
        let max_block = u16::from_be_bytes([metadata[2], metadata[3]]);
        if min_block < 16 || min_block > max_block {
            // Even the shortest valid stream declares a minimum of 16.
            return Err(bits::invalid("FLAC STREAMINFO has invalid block bounds"));
        }
        // Skip the two 24-bit compressed sizes. The next word contains the rate,
        // channel count, precision and four high bits of the total sample count.
        let word = u32::from_be_bytes([metadata[10], metadata[11], metadata[12], metadata[13]]);
        let sample_rate = word >> 12;
        // The three-bit channel and five-bit width fields both store actual value minus one.
        let channels = ((word >> 9) & 7) as u16 + 1;
        let bits_per_sample = ((word >> 4) & 31) as u8 + 1;
        if sample_rate == 0 || bits_per_sample < 4 {
            // A rate of zero is permitted only for non-audio uses of FLAC.
            return Err(bits::invalid(
                "FLAC STREAMINFO has no playable audio layout",
            ));
        }
        // Keep only the fields used to check packet layout.
        return Ok(Self {
            sample_rate,
            channels,
            bits_per_sample,
            max_block,
            fixed_blocks: min_block == max_block,
            // The low nibble of the layout word and the next 32 bits form the sample count.
            total: (u64::from(word & 15) << 32)
                | u64::from(u32::from_be_bytes([
                    metadata[14],
                    metadata[15],
                    metadata[16],
                    metadata[17],
                ])),
        });
    }

    /// Decode one packet and discard container delay and padding in whole frames.
    /// Applying trimming while interleaving keeps the start of a seek sample-exact.
    ///
    /// # Errors
    ///
    /// Reports invalid frame data as in `decode_frame`,
    /// or a block or layout that
    /// cannot be played with the stream configuration.
    pub fn decode_packet(
        &self,
        packet: &[u8],
        trim_start: u64,
        trim_end: u64,
    ) -> io::Result<Vec<f32>> {
        // Normal container packets must contain a single complete frame.
        let header = self.checked_header(packet)?;
        return decode_body(packet, header, trim_start, trim_end);
    }

    /// Validate the layout independently for every frame,
    /// including those following a seek.
    fn checked_header(
        &self,
        packet: &[u8],
    ) -> io::Result<FrameHeader> {
        // Only the final block may be shorter than the stream minimum. The demuxer
        // may have supplied just that packet, so enforce the upper bound here.
        let header = frame_header(packet, self.bits_per_sample)?;
        if header.samples > u32::from(self.max_block)
            || u16::from(header.channels) != self.channels
            || (header.sample_rate != 0 && header.sample_rate != self.sample_rate)
        {
            // A changed layout requires reopening or a different decoder.
            return Err(bits::invalid("FLAC frame disagrees with its stream layout"));
        }
        return Ok(header);
    }
}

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
    // The single-frame interface returns all samples, including any container padding.
    return decode_body(packet, header, 0, 0);
}

/// Decode every subframe,
/// then emit just the part the container wants to present.
fn decode_body(
    packet: &[u8],
    header: FrameHeader,
    trim_start: u64,
    trim_end: u64,
) -> io::Result<Vec<f32>> {
    // The single-frame API rejects even a second valid frame.
    let (samples, bytes) = decode_prefix(packet, header, trim_start, trim_end)?;
    if bytes != packet.len() {
        return Err(bits::invalid("FLAC packet has trailing data"));
    }
    return Ok(samples);
}

/// Read a single physical frame and report the exact byte after its checksum.
/// Calculating the boundary from the subframes avoids scanning for sync inside compressed data.
fn decode_prefix(
    packet: &[u8],
    header: FrameHeader,
    trim_start: u64,
    trim_end: u64,
) -> io::Result<(Vec<f32>, usize)> {
    // Exclude both footer bytes from subframe reads, including on truncated input.
    let footer = packet.len().saturating_sub(size_of::<u16>());
    // `get` checks the full range before returning a borrowed slice.
    let Some(payload) = packet.get(header.header_bytes..footer) else {
        // A complete header alone leaves no frame checksum.
        return Err(bits::invalid("FLAC frame checksum is missing"));
    };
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
    // When the difference is a constant zero, remember the original channel's offset.
    let mut identical = None;
    // Each disjoint plane contains exactly one channel.
    for (channel, plane) in planes.chunks_exact_mut(count).enumerate() {
        // Convert true to one extra bit for a stereo difference.
        let width = header.bits_per_sample + u8::from(is_side(header.assignment, channel));
        // Advance the bit reader and fill this channel in place.
        let silent = prediction::subframe(&mut bits, plane, width)?;
        if silent && width > header.bits_per_sample {
            // Side-right stores the original channel second. Left-side and mid-side store it first.
            identical = Some(if channel == 0 { count } else { 0 });
        }
    }
    // The last subframe ends with zero padding to a byte boundary.
    bits.finish()?;
    // Two bytes were excluded when constructing the reader. Subtracting unread bytes
    // therefore includes the physical frame's own footer, even if more frames follow.
    let frame_bytes = packet.len() - bits.unread_bytes();
    if header::crc16(&packet[..frame_bytes]) != 0 {
        // Never treat a zero aggregate remainder as proof of individual frame checksums.
        return Err(bits::invalid("FLAC frame checksum mismatch"));
    }
    if header.assignment >= header::LEFT_SIDE && identical.is_none() {
        // Restore the original stereo channels before converting to floating point.
        restore_stereo(&mut planes, header)?;
    }
    // A power-of-two scale maps the most negative representable integer exactly to -1.
    let scale = 1.0 / ((1_i64 << (header.bits_per_sample - 1)) as f32);
    // The container expresses both trims in whole frames. Clamp before narrowing to
    // a slice index, including on 32-bit targets and packets trimmed entirely away.
    let end = u64::from(header.samples).saturating_sub(trim_end);
    let start = trim_start.min(end);
    // Reserve the exact output once. Fixed mono and stereo loops let the compiler
    // interleave sample pairs and convert several at a time.
    let range = start as usize..end as usize;
    let mut output = vec![0.0; range.len() * channels];
    if channels == 1 {
        // After stereo restoration the signed values fit i32, allowing packed float conversion.
        for (value, &sample) in output.iter_mut().zip(&planes[range]) {
            *value = sample as i32 as f32 * scale;
        }
    } else if let Some(offset) = identical {
        // The original plane already has the stream's precision. Scale each value once.
        let original = &planes[offset..offset + count];
        for (pair, &sample) in output
            .as_chunks_mut::<2>()
            .0
            .iter_mut()
            .zip(&original[range])
        {
            *pair = [sample as i32 as f32 * scale; 2];
        }
    } else if channels == 2 {
        let (left, right) = planes.split_at(count);
        let stereo = output.as_chunks_mut::<2>().0;
        for ((pair, &l), &r) in stereo
            .iter_mut()
            .zip(&left[range.clone()])
            .zip(&right[range])
        {
            *pair = [l as i32 as f32 * scale, r as i32 as f32 * scale];
        }
    } else {
        // Other layouts keep native FLAC channel order.
        for (frame, position) in output.chunks_exact_mut(channels).zip(range) {
            for (value, plane) in frame.iter_mut().zip(planes.chunks_exact(count)) {
                *value = plane[position] as f32 * scale;
            }
        }
    }
    // Hand the interleaved buffer to the caller.
    return Ok((output, frame_bytes));
}

/// Compiled only for test builds,
/// with input fixtures shared by the player.
#[cfg(test)]
#[path = "flac_tests.rs"]
mod tests;

/// Test STREAMINFO and per-packet trimming with the players' shared recordings.
#[cfg(test)]
#[path = "flac_stream_tests.rs"]
mod stream_tests;

/// Native playback and source handoff checks,
/// including actual file boundaries.
#[cfg(test)]
#[path = "flac_playback_tests.rs"]
mod playback_tests;
