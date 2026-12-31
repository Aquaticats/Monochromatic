// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     QuickTime File Format Sound Sample Descriptions versions zero and one.
//!     An uncompressed audio sample description names the sample size and byte order,
//!     and each ISO sample is one interleaved PCM frame.
//! Why:
//!     Progressive MP4 files from QuickTime can store integer or floating-point PCM
//!     instead of a compressed codec,
//!     and the decoder needs to know the byte order and sample width before reading bytes.
//!     FFmpeg n9.1 `libavformat/mov.c` `mov_read_enda` uses the `wave`/`enda` byte order
//!     for `in24` and `fl32`,
//!     which can differ from the machine's native byte order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export enum Pcm { I16Be, I16Le, I24Be, I24Le, F32Be, F32Le }
//! export function parsePcm(kind: string, declared: number, channels: number, extension: Uint8Array, children: Uint8Array): Pcm;
//! ```

/// What:
///     `super` names the parent `mp4_description` module.
///     It supplies the box helpers `child`,
///     `field` and `word`,
///     the `invalid` and `unsupported` error constructors,
///     the parent `Pcm` re-export and the shared PCM conversion module.
/// Why:
///     A sound description's `enda` atom is found with the same bounded box reader,
///     and a bad PCM layout must be reported with the same error kinds as the other descriptions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { child, field, word, invalid, unsupported, pcm } from './mp4_description.ts';
/// ```
use super::{
    boxes::{
        child,
        field,
        word,
    },
    invalid,
    unsupported,
};
/// What:
///     `crate::pcm` is this crate's PCM sample conversion module.
///     It converts integer and floating-point chunks into interleaved player `f32` samples.
/// Why:
///     AIFF,
///     WAVE and QuickTime PCM share the same normalization and non-finite checks,
///     so this file should not write a second converter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { signed16, integers, floats } from '../pcm.ts';
/// ```
use crate::pcm;
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io::Result` is `Result` with an `io::Error` failure type.
/// Why:
///     A malformed sample description and an incomplete PCM packet both return an error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: the function throws an Error.
/// ```
use std::io;

/// What:
///     `Pcm` names the six QuickTime uncompressed audio layouts this reader decodes.
///     Integer and float channels are interleaved in one sample entry's original channel order.
///     `#[derive(Clone, Copy, Debug, PartialEq, Eq)]` lets a codec value be copied,
///     printed in test failures and compared without writing those methods by hand.
/// Why:
///     A later `decode` call needs the same layout long after `parse` returns,
///     and equality lets the description tests compare a parsed layout to the expected one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pcm = 'I16Be' | 'I16Le' | 'I24Be' | 'I24Le' | 'F32Be' | 'F32Le';
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pcm {
    /// Signed 16-bit integers stored big-endian,
    /// the QuickTime `twos` codec.
    I16Be,
    /// Signed 16-bit integers stored little-endian,
    /// the QuickTime `sowt` codec.
    I16Le,
    /// Signed 24-bit integers packed big-endian,
    /// the QuickTime `in24` codec without `enda`.
    I24Be,
    /// Signed 24-bit integers packed little-endian,
    /// the QuickTime `in24` codec with `enda` set to 1.
    I24Le,
    /// 32-bit IEEE floats stored big-endian,
    /// the QuickTime `fl32` codec without `enda`.
    F32Be,
    /// 32-bit IEEE floats stored little-endian,
    /// the QuickTime `fl32` codec with `enda` set to 1.
    F32Le,
}

/// What:
///     The `impl Pcm` block holds parsing,
///     layout arithmetic and decoding for one PCM layout.
/// Why:
///     All methods describe the same layout value,
///     so they live beside the enum and need no separate decoder object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // functions that take a Pcm value
/// ```
impl Pcm {
    /// What:
    ///     `parse` turns one QuickTime sound sample entry into a `Pcm` layout.
    ///     `kind: &[u8; 4]` borrows the four-byte sample entry type (`twos`,
    ///     `sowt`,
    ///     `in24` or `fl32`);
    ///     `declared` is the 16-bit sample size from the sound description,
    ///     `channels` is its channel count,
    ///     `extension` is the optional 16-byte version-one sound extension,
    ///     and `children` is the box body after the sound description where `enda` lives.
    /// Why:
    ///     The byte order atom and the declared widths must agree before a packet decoder
    ///     interprets the PCM bytes;
    ///     rejecting a mismatch here prevents wrong-sounding output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// parse(kind: string, declared: number, channels: number, extension: Uint8Array, children: Uint8Array): Pcm {
    ///   const enda = child(children, 'enda');
    ///   const endian = enda !== undefined ? readU16(enda, 0) === 1 : false;
    ///   // choose layout by kind and endian; validate extension or declared bits
    /// }
    /// ```
    pub(super) fn parse(
        kind: &[u8; 4],
        declared: u16,
        channels: u16,
        extension: &[u8],
        children: &[u8],
    ) -> io::Result<Self> {
        // `enda` is a 16-bit value; 0 means big-endian and 1 means little-endian.
        let endian = match child(children, b"enda")? {
            Some(bytes) => match u16::from_be_bytes(field(bytes, 0)?) {
                0 => false,
                1 => true,
                _ => return Err(unsupported("unknown QuickTime PCM byte order")),
            },
            // Absent `enda` leaves big-endian as the default for `in24` and `fl32`.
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
            // Version one retains the legacy 16-bit size field and supplies the actual
            // bytes per packet and interleaved frame bytes in its extension.
            // The first word is samples per packet, which must be one for uncompressed audio.
            if word(extension, 0)? != 1
                || word(extension, 4)? != layout.bits() / u8::BITS
                || word(extension, 8)? != layout.frame_bytes(channels)
            {
                return Err(unsupported("inconsistent QuickTime PCM packet layout"));
            }
        } else if u32::from(declared) != layout.bits() {
            // Without the extension the sound description's 16-bit sample size is the only width statement.
            return Err(unsupported("inconsistent QuickTime PCM bit depth"));
        }
        return Ok(layout);
    }

    /// Encoded precision per sample,
    /// before conversion to player floats.
    /// `u32` matches the bit-count arithmetic used by `frame_bytes`;
    /// `u16` would truncate a 32-bit float count and `usize` is platform-sized.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bits(): number { return this === 'I16Be' || this === 'I16Le' ? 16 : /* ... */ }
    /// ```
    pub fn bits(self) -> u32 {
        return match self {
            Self::I16Be | Self::I16Le => i16::BITS,
            Self::I24Be | Self::I24Le => 3 * u8::BITS,
            Self::F32Be | Self::F32Le => u32::BITS,
        };
    }

    /// True when the samples are IEEE floating point rather than signed integers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// floating(): boolean { return this === 'F32Be' || this === 'F32Le'; }
    /// ```
    pub fn floating(self) -> bool {
        return matches!(self, Self::F32Be | Self::F32Le);
    }

    /// Bytes in one interleaved frame across all `channels` channels,
    /// used to size a decode block and to check a version-one extension.
    /// `u32` holds the product of a 16-bit channel count and a 32-bit sample width;
    /// `u16` would overflow above 65,535 bytes and `usize` varies by platform.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// frameBytes(channels: number): number { return channels * (this.bits() / 8); }
    /// ```
    pub(crate) fn frame_bytes(
        self,
        channels: u16,
    ) -> u32 {
        return u32::from(channels) * (self.bits() / u8::BITS);
    }

    /// Reuse the same conversion and nonfinite rejection as AIFF and WAVE.
    /// `input: &[u8]` borrows the compressed packet bytes for the duration of the call.
    /// It returns `Ok(Vec<f32>)`,
    /// an owned list of interleaved player floats;
    /// `Vec<f32>` is chosen over a borrowed `&[f32]` because the caller keeps the samples.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decode(input: Uint8Array): Float32Array {
    ///   if (input.length % (this.bits() / 8) !== 0) throw invalid('incomplete QuickTime PCM sample');
    ///   // unpack each sample width and reject non-finite floats
    /// }
    /// ```
    pub(crate) fn decode(
        self,
        input: &[u8],
    ) -> io::Result<Vec<f32>> {
        // Every sample has an integer number of bytes before it can be unpacked.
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

/// Decode one big-endian packed 24-bit signed sample from its three bytes,
/// sign-extending the top byte into the 32-bit integer and shifting off the alignment padding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signed24Big([high, middle, low]: Uint8Array): number {
///   return new DataView(new Uint8Array([high, middle, low, 0]).buffer).getInt32(0, false) >> 8;
/// }
/// ```
fn signed24_big(bytes: [u8; 3]) -> i64 {
    let [high, middle, low] = bytes;
    // `from_be_bytes` reads the four bytes as a signed 32-bit integer, then `>> 8` drops the padding.
    return i64::from(i32::from_be_bytes([high, middle, low, 0]) >> 8);
}

/// Decode one little-endian packed 24-bit signed sample from its three bytes,
/// placing the bytes in the upper part of a 32-bit word and shifting the padding back out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signed24Little([low, middle, high]: Uint8Array): number {
///   return new DataView(new Uint8Array([0, low, middle, high]).buffer).getInt32(0, true) >> 8;
/// }
/// ```
fn signed24_little(bytes: [u8; 3]) -> i64 {
    let [low, middle, high] = bytes;
    // `from_le_bytes` reads the same padded word in little-endian order.
    return i64::from(i32::from_le_bytes([0, low, middle, high]) >> 8);
}
