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
    float64_little,
    floats,
    integers,
    mulaw,
    signed16,
    signed24_little,
    signed32_little,
    signed64,
    unsigned8,
};

/// Select the unpacking loop once per block.
/// Byte order inside each sample is little-endian.
pub(super) fn decode(
    bytes: &[u8],
    format: &Format,
) -> io::Result<Vec<f32>> {
    // WAVE keeps a 64-bit mask for its 64-bit PCM layout; every narrower layout uses its low 32 bits.
    let full_mask = format.mask;
    let mask = full_mask as i32;
    let decoded = match format.encoding {
        Encoding::ALaw => alaw(bytes),
        Encoding::MuLaw => mulaw(bytes),
        Encoding::Adpcm(_) => {
            return Err(Error::new(
                ErrorKind::InvalidData,
                "ADPCM needs block decoding",
            ));
        }
        Encoding::Unsigned8 => integers(bytes, mask, unsigned8),
        Encoding::Signed16 => signed16(bytes, mask, i16::from_le_bytes),
        Encoding::Signed24 => integers(bytes, mask, signed24_little),
        Encoding::Signed32 => integers(bytes, mask, signed32_little),
        Encoding::Signed64 => signed64(bytes, full_mask),
        Encoding::Float32 => return floats(bytes, f32::from_le_bytes),
        Encoding::Float64 => {
            return floats(bytes, float64_little);
        }
    };
    return Ok(decoded);
}
