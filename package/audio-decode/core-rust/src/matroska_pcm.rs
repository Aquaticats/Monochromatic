// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Matroska PCM decoding:
//!     parsing the shared Audio element and unpacking interleaved samples.
//!     Matroska PCM has no CodecPrivate initialization record,
//!     so RFC 9559 section 5.1.4.1.29 supplies the Audio fields (sample rate,
//!     channels,
//!     bit depth).
//!     The Matroska codec mappings for A_PCM/INT/LIT,
//!     A_PCM/INT/BIG and A_PCM/FLOAT/IEEE supply byte order.
//! Why:
//!     Uncompressed Matroska audio needs its own sample clock and frame count
//!     before the shared PCM converter can turn bytes into player floats.
//!     Sample normalization and finite float checks are reused from the crate's PCM module,
//!     which is the same conversion AIFF and WAVE use.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function audioLayout(input: Input, audio?: [bigint, bigint]): [number, number, bigint];
//! export class Pcm {
//!   static read(input: Input, audio: [bigint, bigint] | undefined, id: string): Pcm;
//!   frames(byteLength: number): number;
//!   decode(data: Uint8Array, front: number, back: number): Float32Array;
//! }
//! ```

/// What:
///     `super` names the parent `matroska` module,
///     whose `elements` module supplies:
///     `Input` (the bounded EBML cursor),
///     `invalid` (an `InvalidData` error) and `unsupported`
///     (an `Unsupported` error for a layout this reader declines).
/// Why:
///     Audio fields are EBML elements read through the same checked cursor as every other header,
///     so a short or malformed Audio element fails with the same error kinds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Input, invalid, unsupported } from './matroska_elements.ts';
/// ```
use super::elements::{
    Input,
    invalid,
    unsupported,
};
/// What:
///     `crate::pcm` is this crate's shared PCM sample converter.
///     It provides `signed16`,
///     `integers` and `floats`,
///     which normalize samples and reject non-finite floats.
/// Why:
///     Matroska PCM uses the same signed scaling as WAVE and AIFF,
///     so reusing it keeps one normalization rule and one non-finite check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { signed16, integers, floats } from '../pcm.ts';
/// ```
use crate::pcm;
/// What:
///     `std::io` is Rust's standard input and output module.
///     `io` is the module path used as `io::Result` and `io::Error`,
///     and `Read` and `Seek` are the traits of the caller's byte source.
/// Why:
///     Reading Audio fields can fail on a short or broken file,
///     and the same error type flows back to the player.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: the reader throws an Error.
/// ```
use std::io::{
    self,
    Read,
    Seek,
};

/// What:
///     `Encoding` names the eight PCM sample layouts this reader decodes.
///     `#[derive(Clone, Copy)]` lets a layout be copied without writing a clone method.
/// Why:
///     The byte order and width determine how each stored frame becomes a player float,
///     and the layout stays fixed for the whole track.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Encoding = 'Little16' | 'Big16' | 'Little24' | 'Big24' | 'Little32' | 'Big32' | 'Float32' | 'Float64';
/// ```
#[derive(Clone, Copy)]
enum Encoding {
    /// Signed 16-bit integers stored little-endian.
    Little16,
    /// Signed 16-bit integers stored big-endian.
    Big16,
    /// Signed 24-bit integers packed little-endian into three bytes.
    Little24,
    /// Signed 24-bit integers packed big-endian into three bytes.
    Big24,
    /// Signed 32-bit integers stored little-endian.
    Little32,
    /// Signed 32-bit integers stored big-endian.
    Big32,
    /// 32-bit IEEE floats stored little-endian.
    Float32,
    /// 64-bit IEEE floats stored little-endian.
    Float64,
}

/// What:
///     `Pcm` holds one Matroska PCM track's fixed frame geometry and its byte encoding.
///     Stored frame geometry is constant,
///     though individual packet lengths can vary.
/// Why:
///     Every packet of the track uses the same byte width,
///     channel count and encoding,
///     so parsing the Audio element once gives all later frame counts and decodes their layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Pcm = { rate: number; channels: number; step: number; width: number; encoding: Encoding };
/// ```
pub(super) struct Pcm {
    /// Output sample rate from the Audio element,
    /// in frames per second.
    /// `u32` matches the Matroska unsigned integer range and the clock's rate type;
    /// its siblings `u16` would truncate sample rates and `usize` varies by platform.
    pub(super) rate: u32,
    /// Number of interleaved channels,
    /// from the Audio element.
    /// `u16` matches the codec interface's channel type;
    /// `u32` would need narrowing later and `u8` cannot hold surround counts.
    pub(super) channels: u16,
    /// Learn the initial block geometry for cue timestamps rounded to segment ticks.
    /// `u32` matches packet frame counts;
    /// its siblings `u64` and `usize` are wider or platform-sized.
    pub(super) step: u32,
    /// Bytes in one interleaved frame across all channels,
    /// used to count frames in a packet.
    /// `usize` matches slice length division;
    /// `u32` would need widening before index arithmetic.
    width: usize,
    /// Byte order and sample width used to convert each stored frame.
    encoding: Encoding,
}

/// What:
///     `audio_layout` parses the shared Audio element and returns its sample rate,
///     channel count and bit depth.
///     `audio: Option<(u64, u64)>` is the optional byte range of the Audio element,
///     with `Some((start, end))` or `None`.
///     Its sibling `Result<T, E>` carries an error when parsing fails.
/// Why:
///     Both raw PCM and MPEG audio in Matroska use this same Audio element for their sample clock,
///     so one parser supplies both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function audioLayout(input: Input, audio?: [bigint, bigint]): [number, number, bigint] {
///   if (audio === undefined) throw invalid('missing Matroska Audio description');
///   // walk fields 0xb5 (rate), 0x9f (channels), 0x6264 (bits), restore cursor, validate range
/// }
/// ```
pub(super) fn audio_layout(
    input: &mut Input<impl Read + Seek>,
    audio: Option<(u64, u64)>,
) -> io::Result<(u32, u16, u64)> {
    let Some((start, end)) = audio else {
        return Err(invalid("missing Matroska Audio description"));
    };
    // Save the cursor so parsing the Audio element does not move the caller past the TrackEntry.
    let next = input.at;
    input.jump(start)?;
    // RFC 9559 defaults to mono at 8 kHz when those fields are absent.
    let mut rate = 8_000.0;
    let mut channels = 1;
    let mut bits = 0;
    while let Some(field) = input.next(Some(end))? {
        let limit = field.limit()?;
        match field.id {
            0xb5 => {
                // SampleRate is a float stored in 4 or 8 bytes.
                rate = match limit - input.at {
                    4 => f64::from(f32::from_be_bytes(input.field(limit)?)),
                    8 => f64::from_be_bytes(input.field(limit)?),
                    _ => return Err(invalid("invalid Matroska sample rate width")),
                }
            }
            // Channels is an unsigned EBML integer.
            0x9f => channels = input.integer(limit, false)?,
            // BitsPerSample is an unsigned EBML integer.
            0x6264 => bits = input.integer(limit, false)?,
            // Unknown Audio children are skipped by their declared extent.
            _ => {}
        }
        input.skip(limit)?;
    }
    // Restore the caller's cursor after reading the Audio element.
    input.jump(next)?;
    if !rate.is_finite()
        || rate < 1.0
        || rate > f64::from(u32::MAX)
        || channels == 0
        || channels > u64::from(u16::MAX)
    {
        return Err(invalid("invalid Matroska audio rate or channel count"));
    }
    // `round` converts the float rate to whole frames per second before narrowing to `u32`.
    return Ok((rate.round() as u32, channels as u16, bits));
}

/// What:
///     The `impl Pcm` block reads one PCM track and decodes its packets.
/// Why:
///     The Audio element and codec identifier together decide the fixed layout,
///     and every packet decode uses that layout without re-reading the header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Pcm
/// ```
impl Pcm {
    /// What:
    ///     `read` parses the Audio element and codec identifier into one stable PCM layout.
    ///     `id` borrows the codec identifier bytes such as `A_PCM/INT/LIT`.
    ///     Other codecs have their own descriptions and never call this function.
    /// Why:
    ///     A PCM track is decodable only when the codec name and BitDepth select a supported width and byte order;
    ///     an unrecognized combination is declined as `Unsupported`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static read(input: Input, audio: [bigint, bigint] | undefined, id: string): Pcm {
    ///   const [rate, channels, bits] = audioLayout(input, audio);
    ///   const encoding = chooseEncoding(id, bits); // or throw unsupported
    ///   const width = (bits * channels) / 8;
    ///   return { rate, channels, step: 0, width, encoding };
    /// }
    /// ```
    pub(super) fn read(
        input: &mut Input<impl Read + Seek>,
        audio: Option<(u64, u64)>,
        id: &[u8],
    ) -> io::Result<Self> {
        let (rate, channels, bits) = audio_layout(input, audio)?;
        let encoding = match (id, bits) {
            (b"A_PCM/INT/LIT", 16) => Encoding::Little16,
            (b"A_PCM/INT/BIG", 16) => Encoding::Big16,
            (b"A_PCM/INT/LIT", 24) => Encoding::Little24,
            (b"A_PCM/INT/BIG", 24) => Encoding::Big24,
            (b"A_PCM/INT/LIT", 32) => Encoding::Little32,
            (b"A_PCM/INT/BIG", 32) => Encoding::Big32,
            (b"A_PCM/FLOAT/IEEE", 32) => Encoding::Float32,
            (b"A_PCM/FLOAT/IEEE", 64) => Encoding::Float64,
            _ => return Err(unsupported("unsupported Matroska PCM sample layout")),
        };
        // Bits per sample times channels, divided by eight bits per byte, gives frame width.
        let width = (bits * u64::from(channels) / u64::from(u8::BITS)) as usize;
        return Ok(Self {
            rate,
            channels,
            step: 0,
            width,
            encoding,
        });
    }

    /// What:
    ///     `frames` counts how many sample frames a packet of `bytes` bytes contains.
    ///     Every lace must independently hold a whole number of nonempty frames.
    /// Why:
    ///     The packet clock needs each packet's frame count before decoding,
    ///     and a partial frame would desynchronize every later channel sample.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// frames(byteLength: number): number {
    ///   if (byteLength === 0 || byteLength % this.width !== 0) throw invalid('partial or empty Matroska PCM frame');
    ///   if (byteLength / this.width > 0xffffffff) throw invalid('oversized Matroska PCM packet');
    ///   return byteLength / this.width;
    /// }
    /// ```
    pub(super) fn frames(
        &self,
        bytes: usize,
    ) -> io::Result<u32> {
        if bytes == 0 || !bytes.is_multiple_of(self.width) {
            return Err(invalid("partial or empty Matroska PCM frame"));
        }
        // `try_from` reports when the frame count exceeds the 32-bit packet counter.
        let Ok(frames) = u32::try_from(bytes / self.width) else {
            return Err(invalid("oversized Matroska PCM packet"));
        };
        return Ok(frames);
    }

    /// What:
    ///     `decode` trims whole PCM frames from both ends and converts the middle to player floats.
    ///     `data` borrows the compressed packet bytes,
    ///     `front` and `back` are counts of sample frames to drop at each end.
    /// Why:
    ///     Matroska timestamps can cut into a PCM packet,
    ///     and trimming whole frames before conversion avoids converting discarded samples.
    ///     No prior sample contributes to a PCM frame,
    ///     so no decoder history is needed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decode(data: Uint8Array, front: number, back: number): Float32Array {
    ///   const start = front * this.width;
    ///   const end = data.length - back * this.width;
    ///   return convert(this.encoding, data.subarray(start, end));
    /// }
    /// ```
    pub(super) fn decode(
        &self,
        data: &[u8],
        front: u32,
        back: u32,
    ) -> io::Result<Vec<f32>> {
        // Slice indexes count bytes: frame counts multiply by the constant frame width.
        let bytes = &data[front as usize * self.width..data.len() - back as usize * self.width];
        let result = match self.encoding {
            Encoding::Little16 => pcm::signed16(bytes, -1, i16::from_le_bytes),
            Encoding::Big16 => pcm::signed16(bytes, -1, i16::from_be_bytes),
            Encoding::Little24 => pcm::integers(bytes, -1, signed24_little),
            Encoding::Big24 => pcm::integers(bytes, -1, signed24_big),
            Encoding::Little32 => pcm::integers(bytes, -1, signed32_little),
            Encoding::Big32 => pcm::integers(bytes, -1, signed32_big),
            Encoding::Float32 => return pcm::floats(bytes, f32::from_le_bytes),
            Encoding::Float64 => return pcm::floats(bytes, float64_little),
        };
        // `Ok(result)` wraps the converted sample list as a successful packet decode.
        return Ok(result);
    }
}

/// What:
///     `signed24_little` decodes one little-endian packed 24-bit signed sample from three bytes.
///     `[u8; 3]` is a fixed three-byte array copied by value;
///     its sibling `&[u8]` would borrow a slice.
/// Why:
///     The shared integer converter takes one sample at a time,
///     and 24-bit Matroska PCM stores the bytes low first without a fourth padding byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signed24Little(bytes: Uint8Array): number {
///   return new DataView(new Uint8Array([0, bytes[0], bytes[1], bytes[2]]).buffer).getInt32(0, true) >> 8;
/// }
/// ```
fn signed24_little(bytes: [u8; 3]) -> i64 {
    let [low, middle, high] = bytes;
    // Pad at the low end, read as a little-endian i32, then shift the padding out with sign extension.
    return i64::from(i32::from_le_bytes([0, low, middle, high]) >> u8::BITS);
}

/// What:
///     `signed24_big` decodes one big-endian packed 24-bit signed sample from three bytes.
/// Why:
///     Big-endian Matroska PCM stores the high byte first,
///     and the sign bit must be extended before comparing samples.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signed24Big(bytes: Uint8Array): number {
///   return new DataView(new Uint8Array([bytes[0], bytes[1], bytes[2], 0]).buffer).getInt32(0, false) >> 8;
/// }
/// ```
fn signed24_big(bytes: [u8; 3]) -> i64 {
    let [high, middle, low] = bytes;
    // Pad at the low end, read as a big-endian i32, then shift the padding out with sign extension.
    return i64::from(i32::from_be_bytes([high, middle, low, 0]) >> u8::BITS);
}

/// Decode one little-endian 32-bit signed sample for the shared integer converter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signed32Little(bytes: Uint8Array): number {
///   return new DataView(bytes.buffer).getInt32(0, true);
/// }
/// ```
fn signed32_little(bytes: [u8; 4]) -> i64 {
    return i64::from(i32::from_le_bytes(bytes));
}

/// Decode one big-endian 32-bit signed sample for the shared integer converter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signed32Big(bytes: Uint8Array): number {
///   return new DataView(bytes.buffer).getInt32(0, false);
/// }
/// ```
fn signed32_big(bytes: [u8; 4]) -> i64 {
    return i64::from(i32::from_be_bytes(bytes));
}

/// What:
///     `float64_little` reads one little-endian 64-bit float and narrows it to the player's 32-bit float.
/// Why:
///     The shared float converter checks finiteness after conversion,
///     and a double that overflows `f32` becomes infinite so the converter rejects it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function float64Little(bytes: Uint8Array): number {
///   return Math.fround(new DataView(bytes.buffer).getFloat64(0, true));
/// }
/// ```
fn float64_little(bytes: [u8; 8]) -> f32 {
    return f64::from_le_bytes(bytes) as f32;
}

/// The PCM layout tests live in a sidecar file beside this module.
#[cfg(test)]
#[path = "matroska_pcm_tests.rs"]
mod tests;
