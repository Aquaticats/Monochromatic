// SPDX-License-Identifier: LGPL-3.0-or-later
//! Convert a whole block of PCM into interleaved player samples.
//!
//! Rust port of FFmpeg n9.1 `pcm_decode_frame` in `libavcodec/pcm.c`
//! (copyright 2001 Fabrice Bellard,
//! LGPL 2.1 or later).
//! Normalize integers as part of unpacking so the player needs no intermediate sample buffer.
//! G.711 expansion follows FFmpeg n9.1 `libavcodec/pcm_tablegen.h`,
//! copyright 2010 Reimar Döffinger (LGPL 2.1 or later),
//! derived from Sun Microsystems' unrestricted `g711.c`.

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

/// What:
///     `N` is the number of bytes per integer.
///     The compiler specializes the loop for each width.
///     `unpack` reads one signed sample,
///     adjusting the bias for unsigned eight-bit PCM.
/// Why:
///     Decode all samples using the same scale and ignore unused low bits in left-aligned PCM.
///     Dividing by the magnitude of the most negative value maps that value to exactly -1.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const magnitude = 2 ** (width * 8 - 1);
/// return samples.map(bytes => Number(unpack(bytes) & mask) / magnitude);
/// ```
pub(crate) fn integers<const N: usize>(
    bytes: &[u8],
    mask: i64,
    unpack: impl Fn([u8; N]) -> i64,
) -> Vec<f32> {
    // An unsigned shift also represents the magnitude of the most negative 64-bit integer.
    let magnitude = (1_u64 << (N * u8::BITS as usize - 1)) as f32;
    // The format and data checks guarantee that every frame and sample is complete.
    let (samples, _) = bytes.as_chunks::<N>();
    // Each array is copied by value so its bytes can go straight to the integer constructor.
    let mut decoded = Vec::with_capacity(samples.len());
    for &sample in samples {
        decoded.push((unpack(sample) & mask) as f32 / magnitude);
    }
    return decoded;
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
/// if (!Number.isFinite(sample)) throw Error("non-finite PCM sample");
/// ```
pub(crate) fn floats<const N: usize>(
    bytes: &[u8],
    unpack: impl Fn([u8; N]) -> f32,
) -> io::Result<Vec<f32>> {
    let (samples, _) = bytes.as_chunks::<N>();
    // Reserve exactly one output slot per input sample, irrespective of the source width.
    let mut decoded = Vec::with_capacity(samples.len());
    for &sample in samples {
        let value = unpack(sample);
        if !value.is_finite() {
            return Err(Error::new(ErrorKind::InvalidData, "non-finite PCM sample"));
        }
        decoded.push(value);
    }
    return Ok(decoded);
}

/// Accept the stored byte order as a function so both containers use the same inner loop.
pub(crate) fn signed16(
    bytes: &[u8],
    mask: i64,
    unpack: impl Fn([u8; size_of::<i16>()]) -> i16,
) -> Vec<f32> {
    // Mask in the stored width before widening. Keeping the conversion at
    // 16 bits lets LLVM vectorize the contiguous loop on AVX2 and NEON.
    let precision = mask as i16;
    let (words, _) = bytes.as_chunks::<{ size_of::<i16>() }>();
    let mut decoded = Vec::with_capacity(words.len());
    for &word in words {
        let signed = unpack(word) & precision;
        decoded.push(f32::from(signed) * (1.0 / -f32::from(i16::MIN)));
    }
    return decoded;
}

/// Preserve the previous player's packet boundaries for AIFF and WAVE G.711.
/// Symphonia bf59f2e symphonia-format-riff/src/common.rs MAX_FRAMES_PER_PACKET
/// applies to both,
/// independent of channel count or stored sample width.
pub(crate) const PACKET_FRAMES: u32 = 1152;

/// G.711 uses a single byte to encode each sample in both laws.
const CODES: usize = 1 << u8::BITS;

/// What:
///     Expand all G.711 codewords once at compile time.
///     The high bit of the stored byte denotes positive values for both encodings.
/// Why:
///     Playback needs one table lookup per byte,
///     including exact integer zero for both signs of mu-law silence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const samples = Float32Array.from(codes, expand);
/// ```
const fn law_table(mu: bool) -> [f32; CODES] {
    // Complement all bits in mu-law or alternating bits in A-law, then extract
    // the three-bit segment and the low four-bit quantization interval.
    const SIGN: u8 = 0x80;
    const ALTERNATING: u8 = 0x55;
    const BIAS: i32 = 0x84;
    let mut table = [0.0; CODES];
    let mut index = 0;
    while index < CODES {
        let byte = index as u8;
        let code = if mu { !byte } else { byte ^ ALTERNATING };
        let segment = (code & 0x70) >> 4;
        let interval = (code & 0x0f) as i32;
        let magnitude = if mu {
            (((interval << 3) + BIAS) << segment) - BIAS
        } else if segment == 0 {
            (2 * interval + 1) << 3
        } else {
            (2 * interval + 1 + 32) << (segment + 2)
        };
        let signed = if byte & SIGN != 0 {
            magnitude
        } else {
            -magnitude
        };
        table[index] = signed as f32 / -(i16::MIN as f32);
        index += 1;
    }
    return table;
}

/// Expand G.711 A-law without changing the channel order.
pub(crate) fn alaw(bytes: &[u8]) -> Vec<f32> {
    const TABLE: [f32; CODES] = law_table(false);
    let mut decoded = Vec::with_capacity(bytes.len());
    for &byte in bytes {
        decoded.push(TABLE[usize::from(byte)]);
    }
    return decoded;
}

/// Expand G.711 mu-law without changing the channel order.
pub(crate) fn mulaw(bytes: &[u8]) -> Vec<f32> {
    const TABLE: [f32; CODES] = law_table(true);
    let mut decoded = Vec::with_capacity(bytes.len());
    for &byte in bytes {
        decoded.push(TABLE[usize::from(byte)]);
    }
    return decoded;
}
