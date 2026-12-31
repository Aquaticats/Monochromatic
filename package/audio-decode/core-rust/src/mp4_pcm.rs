//! QuickTime File Format Sound Sample Descriptions versions zero and one.
//! Uncompressed audio lists one ISO sample per interleaved PCM frame.
//! FFmpeg n9.1 libavformat/mov.c mov_read_enda uses the wave/enda byte order
//! for in24 and fl32,
//! which can differ from the machine's native byte order.

use super::{
    boxes::{
        child,
        field,
        word,
    },
    invalid,
    unsupported,
};
use crate::pcm;
use std::io;

/// PCM packing in a QuickTime audio track.
/// Integer and float channels
/// are interleaved in one sample entry's original channel order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pcm {
    I16Be,
    I16Le,
    I24Be,
    I24Le,
    F32Be,
    F32Le,
}

impl Pcm {
    pub(super) fn parse(
        kind: &[u8; 4],
        declared: u16,
        channels: u16,
        extension: &[u8],
        children: &[u8],
    ) -> io::Result<Self> {
        let endian = match child(children, b"enda")? {
            Some(bytes) => match u16::from_be_bytes(field(bytes, 0)?) {
                0 => false,
                1 => true,
                _ => return Err(unsupported("unknown QuickTime PCM byte order")),
            },
            None => false,
        };
        let layout = match kind {
            b"twos" => Self::I16Be,
            b"sowt" => Self::I16Le,
            b"in24" if endian => Self::I24Le,
            b"in24" => Self::I24Be,
            b"fl32" if endian => Self::F32Le,
            b"fl32" => Self::F32Be,
            _ => return Err(unsupported("unknown QuickTime PCM type")),
        };
        if !extension.is_empty() {
            // Version one retains a legacy 16-bit size field and supplies
            // the actual channel and interleaved frame widths separately.
            if word(extension, 0)? != 1
                || word(extension, 4)? != layout.bits() / u8::BITS
                || word(extension, 8)? != layout.frame_bytes(channels)
            {
                return Err(unsupported("inconsistent QuickTime PCM packet layout"));
            }
        } else if u32::from(declared) != layout.bits() {
            return Err(unsupported("inconsistent QuickTime PCM bit depth"));
        }
        return Ok(layout);
    }

    /// Encoded precision per sample,
    /// before conversion to player floats.
    pub fn bits(self) -> u32 {
        return match self {
            Self::I16Be | Self::I16Le => i16::BITS,
            Self::I24Be | Self::I24Le => 3 * u8::BITS,
            Self::F32Be | Self::F32Le => u32::BITS,
        };
    }

    pub fn floating(self) -> bool {
        return matches!(self, Self::F32Be | Self::F32Le);
    }

    pub(crate) fn frame_bytes(
        self,
        channels: u16,
    ) -> u32 {
        return u32::from(channels) * (self.bits() / u8::BITS);
    }

    /// Reuse the same conversion and nonfinite rejection as AIFF and WAVE.
    pub(crate) fn decode(
        self,
        input: &[u8],
    ) -> io::Result<Vec<f32>> {
        if !input
            .len()
            .is_multiple_of((self.bits() / u8::BITS) as usize)
        {
            return Err(invalid("incomplete QuickTime PCM sample"));
        }
        return match self {
            Self::I16Be => Ok(pcm::signed16(input, -1, i16::from_be_bytes)),
            Self::I16Le => Ok(pcm::signed16(input, -1, i16::from_le_bytes)),
            Self::I24Be => Ok(pcm::integers(input, -1, signed24_big)),
            Self::I24Le => Ok(pcm::integers(input, -1, signed24_little)),
            Self::F32Be => pcm::floats(input, f32::from_be_bytes),
            Self::F32Le => pcm::floats(input, f32::from_le_bytes),
        };
    }
}

/// Decode one big-endian packed 24-bit signed sample.
fn signed24_big(bytes: [u8; 3]) -> i64 {
    let [high, middle, low] = bytes;
    return i64::from(i32::from_be_bytes([high, middle, low, 0]) >> 8);
}

/// Decode one little-endian packed 24-bit signed sample.
fn signed24_little(bytes: [u8; 3]) -> i64 {
    let [low, middle, high] = bytes;
    return i64::from(i32::from_le_bytes([0, low, middle, high]) >> 8);
}
