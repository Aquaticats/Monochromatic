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

/// Shared conversion includes the vectorized signed sixteen-bit loop.
use crate::pcm::{
    alaw,
    floats,
    integers,
    mulaw,
    signed16,
};

/// Select the unpacking loop once per block.
/// Byte order inside each sample is little-endian.
pub(super) fn decode(
    bytes: &[u8],
    format: &Format,
) -> io::Result<Vec<f32>> {
    let mask = format.mask;
    let decoded = match format.encoding {
        Encoding::ALaw => alaw(bytes),
        Encoding::MuLaw => mulaw(bytes),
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
        Encoding::Signed16 => signed16(bytes, mask, i16::from_le_bytes),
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
