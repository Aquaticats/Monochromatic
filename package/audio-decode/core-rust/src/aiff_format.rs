// SPDX-License-Identifier: LGPL-3.0-or-later
//! Interpret AIFF and AIFF-C common chunks and expand stored sample points.
//! Port of FFmpeg n9.1 libavformat/aiffdec.c get_aiff_header and libavformat/aiff.c,
//! copyright 2006 Patrick Guimond (LGPL 2.1 or later).
//! Apple AIFF-C sections 4 and 5 describe left alignment and frame interleaving.
//! Accept the 23ni little-endian tag as in the player's previous Symphonia reader.

/// Both containers use the same integer scaling,
/// finite float checks and G.711 tables.
use crate::pcm;
use std::io::{
    self,
    Error,
    ErrorKind,
};

/// A malformed field cannot describe a playable frame.
pub(super) fn invalid(reason: &'static str) -> Error {
    return Error::new(ErrorKind::InvalidData, reason);
}

/// What:
///     The AIFF sample rate is an 80-bit extended binary float.
/// Why:
///     Its 64-bit significand includes an explicit leading one.
///     Round directly to integer hertz as FFmpeg does,
///     avoiding double rounding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return Number((significand + half) >> fractionalBits);
/// ```
fn sample_rate(
    exponent: u16,
    significand: u64,
) -> io::Result<u32> {
    // A positive frequency in the player's u32 range has an unbiased exponent in 0..32.
    // This check excludes the sign bit, infinity, denormals and NaNs before shifting.
    const BIAS: u16 = (1 << 14) - 1;
    let power = exponent.wrapping_sub(BIAS);
    if power >= u32::BITS as u16 || significand.leading_zeros() != 0 {
        return Err(invalid("invalid AIFF sample rate"));
    }
    let fractional = u64::BITS - 1 - u32::from(power);
    let half = 1_u128 << (fractional - 1);
    let rounded = (u128::from(significand) + half) >> fractional;
    return u32::try_from(rounded).map_err(|_| return invalid("AIFF sample rate exceeds u32"));
}

/// Compressed G.711 storage has a fixed width even if COMM describes the original PCM.
#[derive(Clone, Copy)]
enum Encoding {
    Signed8,
    Signed16,
    Signed24,
    Signed32,
    Little16,
    Little32,
    Unsigned8,
    Float32,
    Float64,
    ALaw,
    MuLaw,
}

/// Select one decoder and a stored byte width per sample point.
fn encoding(
    mut tag: [u8; 4],
    bits: u16,
) -> io::Result<(Encoding, u32)> {
    tag.make_ascii_uppercase();
    return match (&tag, bits) {
        (b"NONE", 1..=8) => Ok((Encoding::Signed8, 1)),
        (b"NONE", 9..=16) | (b"TWOS", 16) => Ok((Encoding::Signed16, 2)),
        (b"NONE", 17..=24) | (b"IN24", 24) => Ok((Encoding::Signed24, 3)),
        (b"NONE", 25..=32) | (b"IN32", 32) => Ok((Encoding::Signed32, 4)),
        (b"SOWT", 16) => Ok((Encoding::Little16, 2)),
        (b"23NI", 32) => Ok((Encoding::Little32, 4)),
        (b"RAW ", 8) => Ok((Encoding::Unsigned8, 1)),
        (b"FL32", _) => Ok((Encoding::Float32, 4)),
        (b"FL64", _) => Ok((Encoding::Float64, 8)),
        (b"ALAW", _) => Ok((Encoding::ALaw, 1)),
        (b"ULAW", _) => Ok((Encoding::MuLaw, 1)),
        _ => Err(Error::new(
            ErrorKind::Unsupported,
            "unsupported AIFF compression or sample size",
        )),
    };
}

/// The stored width and original precision can differ,
/// even for uncompressed sound.
pub(super) struct Format {
    /// Interleaved samples per frame.
    pub(super) channels: u16,
    /// Presentation length,
    /// excluding any SSND block alignment.
    pub(super) frames: u32,
    /// Frames per second.
    pub(super) rate: u32,
    /// Stored bytes per frame,
    /// including every channel.
    pub(super) frame_bytes: u32,
    /// Byte order and decoding rule selected once from the compression tag.
    encoding: Encoding,
    /// Zero the unused low bits of left-aligned integers.
    mask: i64,
}

/// Read the fixed prefix of COMM.
/// Skip the optional display name in the chunk walker.
impl Format {
    /// Eighteen common bytes,
    /// plus the AIFF-C compression tag when present.
    pub(super) fn parse(
        fields: &[u8; 18],
        tag: [u8; 4],
    ) -> io::Result<Self> {
        let channels = u16::from_be_bytes([fields[0], fields[1]]);
        if channels == 0 {
            return Err(invalid("AIFF needs at least one channel"));
        }
        let frames = u32::from_be_bytes([fields[2], fields[3], fields[4], fields[5]]);
        let bits = u16::from_be_bytes([fields[6], fields[7]]);
        let exponent = u16::from_be_bytes([fields[8], fields[9]]);
        let mut mantissa = [0; size_of::<u64>()];
        mantissa.copy_from_slice(&fields[10..]);
        let rate = sample_rate(exponent, u64::from_be_bytes(mantissa))?;
        let (encoding, bytes) = encoding(tag, bits)?;
        let padding = (bytes * u8::BITS).saturating_sub(u32::from(bits));
        // The mask matters only for signed integers, all at most 32 bits wide.
        let mask = if matches!(
            encoding,
            Encoding::Signed8 | Encoding::Signed16 | Encoding::Signed24 | Encoding::Signed32
        ) {
            -1_i64 << padding
        } else {
            -1
        };
        return Ok(Self {
            channels,
            frames,
            rate,
            frame_bytes: bytes * u32::from(channels),
            encoding,
            mask,
        });
    }

    /// Preserve the order and headroom of all interleaved samples in this whole-frame block.
    pub(super) fn decode(
        &self,
        bytes: &[u8],
    ) -> io::Result<Vec<f32>> {
        let mask = self.mask;
        let result = match self.encoding {
            Encoding::Signed8 => pcm::integers(bytes, mask, |sample| {
                return i64::from(i8::from_be_bytes(sample));
            }),
            Encoding::Signed16 => pcm::signed16(bytes, mask, i16::from_be_bytes),
            Encoding::Signed24 => pcm::integers(bytes, mask, |[high, middle, low]| {
                let aligned = i32::from_be_bytes([high, middle, low, 0]);
                return i64::from(aligned >> u8::BITS);
            }),
            Encoding::Signed32 => pcm::integers(bytes, mask, |sample| {
                return i64::from(i32::from_be_bytes(sample));
            }),
            Encoding::Little16 => pcm::signed16(bytes, mask, i16::from_le_bytes),
            Encoding::Little32 => pcm::integers(bytes, mask, |sample| {
                return i64::from(i32::from_le_bytes(sample));
            }),
            Encoding::Unsigned8 => pcm::integers(bytes, mask, |[sample]| {
                return i64::from(sample) + i64::from(i8::MIN);
            }),
            Encoding::Float32 => return pcm::floats(bytes, f32::from_be_bytes),
            Encoding::Float64 => {
                return pcm::floats(bytes, |sample| return f64::from_be_bytes(sample) as f32);
            }
            Encoding::ALaw => pcm::alaw(bytes),
            Encoding::MuLaw => pcm::mulaw(bytes),
        };
        return Ok(result);
    }
}
