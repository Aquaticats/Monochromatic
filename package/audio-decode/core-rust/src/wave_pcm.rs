// SPDX-License-Identifier: LGPL-3.0-or-later
//! Convert a whole block of little-endian PCM into interleaved player samples.
//!
//! Rust port of FFmpeg n9.1 `pcm_decode_frame` in `libavcodec/pcm.c`
//! (copyright 2001 Fabrice Bellard,
//! LGPL 2.1 or later).
//! Normalize integers as part of unpacking so the player needs no intermediate sample buffer.

/// What:
///     Import the standard I/O error types.
/// Why:
///     A malformed sample should stop decoding before it can reach the player's mixer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ErrorKind } from "io";
/// ```
use std::io::{
    self,
    Error,
    ErrorKind,
};

/// The checked encoding determines how many bytes belong to each sample.
use super::format::{
    Encoding,
    Format,
};

/// What:
///     `N` is the number of bytes per integer.
///     The compiler specializes the loop for each width.
///     `unpack` reads one signed sample,
///     adjusting the bias for unsigned eight-bit PCM.
/// Why:
///     Decode all samples using the same scale and ignore unused low bits in extensible formats.
///     Dividing by the magnitude of the most negative value maps that value to exactly -1.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const magnitude = 2 ** (width * 8 - 1);
/// return samples.map(bytes => Number(unpack(bytes) & mask) / magnitude);
/// ```
fn integers<const N: usize>(
    bytes: &[u8],
    mask: i64,
    unpack: impl Fn([u8; N]) -> i64,
) -> Vec<f32> {
    // An unsigned shift also represents the magnitude of the most negative 64-bit integer.
    let magnitude = (1_u64 << (N * u8::BITS as usize - 1)) as f32;
    // The format and data checks guarantee that every frame and sample is complete.
    let (samples, _) = bytes.as_chunks::<N>();
    // Each array is copied by value so its bytes can go straight to from_le_bytes.
    return samples
        .iter()
        .map(|&sample| {
            return (unpack(sample) & mask) as f32 / magnitude;
        })
        .collect();
}

/// What:
///     Convert single and double precision to the player's f32 without clipping.
/// Why:
///     Finite values can legitimately exceed unity.
///     Reject infinities,
///     NaNs and any
///     double precision sample that would become infinite in the player's buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sample = Math.fround(unpack(bytes));
/// if (!Number.isFinite(sample)) throw Error("non-finite WAVE sample");
/// ```
fn floats<const N: usize>(
    bytes: &[u8],
    unpack: impl Fn([u8; N]) -> f32,
) -> io::Result<Vec<f32>> {
    let (samples, _) = bytes.as_chunks::<N>();
    // Reserve exactly one output slot per input sample, irrespective of the source width.
    let mut decoded = Vec::with_capacity(samples.len());
    for &sample in samples {
        let value = unpack(sample);
        if !value.is_finite() {
            return Err(Error::new(ErrorKind::InvalidData, "non-finite WAVE sample"));
        }
        decoded.push(value);
    }
    return Ok(decoded);
}

/// Select the unpacking loop once per block.
/// Byte order inside each sample is little-endian.
pub(super) fn decode(
    bytes: &[u8],
    format: &Format,
) -> io::Result<Vec<f32>> {
    let mask = format.mask;
    let decoded = match format.encoding {
        Encoding::Adpcm(_) => {
            return Err(Error::new(
                ErrorKind::InvalidData,
                "ADPCM needs block decoding",
            ));
        }
        Encoding::Unsigned8 => integers(bytes, mask, |[sample]| {
            // The midpoint is silence, so move it to zero before normalization.
            return i64::from(sample) + i64::from(i8::MIN);
        }),
        Encoding::Signed16 => {
            // Mask in the stored width before widening. Keeping the conversion at
            // 16 bits lets LLVM vectorize the contiguous loop on AVX2 and NEON.
            let precision = mask as i16;
            let (words, _) = bytes.as_chunks::<{ size_of::<i16>() }>();
            words
                .iter()
                .map(|&word| {
                    let signed = i16::from_le_bytes(word) & precision;
                    return f32::from(signed) * (1.0 / -f32::from(i16::MIN));
                })
                .collect()
        }
        Encoding::Signed24 => integers(bytes, mask, |[low, middle, high]| {
            // Align the high byte with the sign bit and shift back, repeating that sign.
            let aligned = i32::from_le_bytes([0, low, middle, high]);
            return i64::from(aligned >> u8::BITS);
        }),
        Encoding::Signed32 => integers(bytes, mask, |sample| {
            return i64::from(i32::from_le_bytes(sample));
        }),
        Encoding::Signed64 => integers(bytes, mask, i64::from_le_bytes),
        Encoding::Float32 => return floats(bytes, f32::from_le_bytes),
        Encoding::Float64 => {
            return floats(bytes, |sample| {
                return f64::from_le_bytes(sample) as f32;
            });
        }
    };
    return Ok(decoded);
}
