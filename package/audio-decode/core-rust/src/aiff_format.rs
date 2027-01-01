// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     Interpret AIFF and AIFF-C COMM chunks and expand their stored sample points.
//!     The COMM chunk says how many channels and frames a file has,
//!     its bit depth,
//!     its 80-bit sample rate and (in AIFF-C) its compression tag.
//! Why:
//!     Both forms store uncompressed PCM and the two G.711 laws in several byte orders,
//!     and this file turns each stored layout into the player's float samples.
//!     The port follows FFmpeg n9.1 `libavformat/aiffdec.c` `get_aiff_header` and `libavformat/aiff.c`,
//!     copyright 2006 Patrick Guimond (LGPL 2.1 or later).
//!     Apple AIFF-C sections 4 and 5 describe left alignment and frame interleaving,
//!     and the little-endian `23ni` tag is accepted as in the player's previous Symphonia reader.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Format {
//!   static fromComm(fields: Uint8Array, aifc: boolean): Format;
//!   channels(): number;
//!   rate(): number;
//!   bitsPerSample(): number | undefined;
//!   isFloat(): boolean;
//! }
//! ```

/// What:
///     `crate::pcm` is the shared PCM conversion module from `pcm.rs`.
///     Both containers use its integer scaling,
///     finite float checks and G.711 tables.
/// Why:
///     AIFF and WAVE differ in byte order and layout,
///     but must convert samples with one scale so the same audio sounds the same in both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as pcm from './pcm.ts';
/// ```
use crate::pcm;
/// What:
///     `std::io` is Rust's standard input and output module.
///     It is used through `io::Result`,
///     `Error` and `ErrorKind`.
/// Why:
///     Parsing COMM returns errors that name bad data or an unsupported encoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: throw an Error with a kind.
/// ```
use std::io::{
    self,
    Error,
    ErrorKind,
};

/// What:
///     `invalid` builds the error returned for a malformed COMM field.
///     `reason: &'static str` is a borrowed literal that lives for the whole program
///     (its sibling `String` would own an allocation for a fixed message).
/// Why:
///     A malformed field cannot describe a playable frame,
///     and the caller treats bad data differently from a device error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function invalid(reason: string): Error {
///   return Object.assign(new Error(reason), { kind: 'InvalidData' });
/// }
/// ```
pub(super) fn invalid(reason: &'static str) -> Error {
    // Build a new invalid-data error with the fixed reason.
    return Error::new(ErrorKind::InvalidData, reason);
}

/// What:
///     `sample_rate` converts the AIFF 80-bit extended float sample rate to whole hertz.
///     `exponent: u16` is the biased 15-bit exponent field (its sibling `i16` is signed),
///     and `significand: u64` is the 64-bit significand including its explicit leading one.
/// Why:
///     The AIFF sample rate is an extended binary float with a 64-bit significand,
///     and the player's control APIs take whole hertz.
///     Rounding directly to integer hertz as FFmpeg does avoids rounding twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sampleRate(exponent: number, significand: bigint): number {
///   return Number((significand + half) >> BigInt(fractionalBits));
/// }
/// ```
fn sample_rate(
    exponent: u16,
    significand: u64,
) -> io::Result<u32> {
    /// What:
    ///     `BIAS` is the 80-bit float exponent bias:
    ///     16383 (`(1 << 14) - 1`).
    ///     `u16` matches the exponent field's width.
    /// Why:
    ///     Subtracting the bias turns the stored exponent into a power of two.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const BIAS = 16383;
    /// ```
    const BIAS: u16 = (1 << 14) - 1;
    // What:
    //     `exponent.wrapping_sub(BIAS)` is the unbiased power of two.
    //     `wrapping_sub` subtracts modulo 2^16 so an exponent below the bias wraps high.
    // Why:
    //     The wrapped value then fails the range check below instead of underflowing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const power = (exponent - BIAS) & 0xffff;
    // ```
    let power = exponent.wrapping_sub(BIAS);
    // What:
    //     The check rejects an exponent outside 0 through 31 or a significand without its leading one.
    //     `power >= u32::BITS as u16` excludes the sign bit,
    //     infinity,
    //     denormals and NaNs before shifting;
    //     `significand.leading_zeros() != 0` requires bit 63 to be the explicit leading one.
    // Why:
    //     A positive frequency in the player's `u32` range has a power in 0 through 31,
    //     and the fixed shifts below assume the leading one is present.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (power >= 32 || countLeadingZeros64(significand) !== 0) throw invalid("invalid AIFF sample rate");
    // ```
    if power >= u32::BITS as u16 || significand.leading_zeros() != 0 {
        return Err(invalid("invalid AIFF sample rate"));
    }
    // What:
    //     `let fractional = u64::BITS - 1 - u32::from(power);` is how many significand bits lie below the integer part.
    //     The significand has 63 bits after its leading one,
    //     so a power of zero leaves 63 fractional bits.
    // Why:
    //     Shifting by this count places the integer hertz in the low bits for rounding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fractional = 63 - power;
    // ```
    let fractional = u64::BITS - 1 - u32::from(power);
    // What:
    //     `1_u128 << (fractional - 1)` is half of the least significant integer bit as a 128-bit integer.
    //     `u128` holds the rounding addition without overflow (its siblings `u64` and `u32` are narrower).
    // Why:
    //     Adding half before shifting rounds the rate to the nearest hertz.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const half = 1n << BigInt(fractional - 1);
    // ```
    let half = 1_u128 << (fractional - 1);
    // Add the half step and shift down; the quotient is the rounded rate in hertz.
    let rounded = (u128::from(significand) + half) >> fractional;
    // What:
    //     `match u32::try_from(rounded) { Ok(rate) => Ok(rate), Err(_) => Err(...) }`
    //     narrows the rounded rate to `u32`,
    //     returning the invalid-data error when it does not fit.
    // Why:
    //     The player's rate fields are 32-bit,
    //     and a larger rate must be reported rather than truncated.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (rounded > 0xffffffffn) throw invalid("AIFF sample rate exceeds u32");
    // return Number(rounded);
    // ```
    return match u32::try_from(rounded) {
        Ok(rate) => Ok(rate),
        Err(_) => Err(invalid("AIFF sample rate exceeds u32")),
    };
}

/// What:
///     `Encoding` names the one sample layout a COMM chunk selected.
///     Every variant stands for one byte order and decoding rule;
///     the enum is `Copy` so a format can pass it around by value.
/// Why:
///     The compression tag and bit count choose a decoder once per file,
///     and matching on this enum picks the conversion for each block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Encoding = 'Signed8' | 'Signed16' | 'Signed24' | 'Signed32' | 'Little16' | 'Little32' | 'Unsigned8' | 'Float32' | 'Float64' | 'ALaw' | 'MuLaw';
/// ```
#[derive(Clone, Copy)]
enum Encoding {
    /// One signed big-endian byte.
    Signed8,
    /// Two signed big-endian bytes.
    Signed16,
    /// Three signed big-endian bytes,
    /// packed without a fourth.
    Signed24,
    /// Four signed big-endian bytes.
    Signed32,
    /// Two signed little-endian bytes (`SOWT`).
    Little16,
    /// Four signed little-endian bytes.
    /// This is the `23ni` tag,
    /// the inverse spelling of `in32`.
    Little32,
    /// One unsigned byte with silence at the midpoint (`RAW `).
    Unsigned8,
    /// One IEEE single-precision float.
    Float32,
    /// One IEEE double-precision float.
    Float64,
    /// One G.711 A-law byte.
    ALaw,
    /// One G.711 mu-law byte.
    MuLaw,
}

/// What:
///     `encoding` selects the sample decoder and its stored byte width from the compression tag and bit count.
///     `mut tag: [u8; 4]` is the four-byte compression tag,
///     uppercased in place before matching
///     (its sibling `&str` would allocate or borrow text);
///     `bits: u16` is the declared bits per sample from COMM.
/// Why:
///     AIFF-C tags are four letters such as `NONE` and `SOWT`,
///     and the same tag can cover several declared bit counts.
///     G.711 storage has a fixed width even if COMM describes the original PCM.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function encoding(tag: Uint8Array, bits: number): [Encoding, number] {
///   const upper = asciiUppercase(tag);
///   // match the tag and bit count
/// }
/// ```
fn encoding(
    mut tag: [u8; 4],
    bits: u16,
) -> io::Result<(Encoding, u32)> {
    // What:
    //     `tag.make_ascii_uppercase()` uppercases the four tag bytes in place.
    // Why:
    //     Compression tags are case-insensitive letters,
    //     and uppercasing lets the match below list one spelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // tag = tag.map((b) => b >= 97 && b <= 122 ? b - 32 : b);
    // ```
    tag.make_ascii_uppercase();
    // What:
    //     `match (&tag, bits) { ... }` matches the borrowed four-byte tag together with the declared bit count.
    //     Each arm returns `Ok((Encoding, width))` with the stored bytes per sample point,
    //     or the `Err` unsupported compression error.
    //     `&tag` borrows the array for matching as byte-string patterns,
    //     `|` joins alternative patterns,
    //     ranges such as `1..=8` cover inclusive bit counts,
    //     and `_` in `(b"FL32", _)` ignores the declared bit count.
    // Why:
    //     `NONE` and `TWOS` name big-endian integers,
    //     `SOWT` little-endian,
    //     `RAW ` unsigned bytes,
    //     `FL32`/`FL64` floats and `ALAW`/`ULAW` the G.711 laws.
    //     An unknown tag or a bit count the tag cannot carry is refused as unsupported.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const key = tag + '/' + bits;
    // if (key === 'NONE/1..8') return [Signed8, 1];
    // // ...
    // throw Object.assign(new Error("unsupported AIFF compression or sample size"), { kind: 'Unsupported' });
    // ```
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
        // Any other tag or size needs a decoder this reader does not have.
        _ => Err(Error::new(
            ErrorKind::Unsupported,
            "unsupported AIFF compression or sample size",
        )),
    };
}

/// What:
///     `Format` is the parsed COMM record for one AIFF stream.
///     The stored width and the original precision can differ,
///     even for uncompressed sound,
///     because COMM may declare fewer bits than the stored bytes use for left-aligned padding.
/// Why:
///     Playback reads its frame stride,
///     sample count and conversion rule from these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Format = { channels: number; frames: number; rate: number; frameBytes: number; encoding: Encoding; mask: bigint };
/// ```
pub struct Format {
    /// What:
    ///     `channels: u16` is the number of interleaved samples per audio frame.
    ///     `u16` matches the two-byte COMM field (its siblings `u8` and `u32` are narrower or wider).
    /// Why:
    ///     Every frame holds this many samples,
    ///     and the frame width is the stored byte width times this count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels: number;
    /// ```
    pub(super) channels: u16,
    /// What:
    ///     `frames: u32` is the presentation length in audio frames,
    ///     excluding any SSND block alignment.
    ///     `u32` matches the four-byte COMM frame count (its siblings `u16` and `u64` are narrower or wider).
    /// Why:
    ///     Playback stops after this many frames and reports the duration from it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// frames: number;
    /// ```
    pub(super) frames: u32,
    /// What:
    ///     `rate: u32` is the sample rate in whole frames per second,
    ///     rounded from the COMM extended float.
    ///     `u32` matches the player's rate fields.
    /// Why:
    ///     Seeking multiplies seconds by this rate and duration divides frames by it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rate: number;
    /// ```
    pub(super) rate: u32,
    /// What:
    ///     `frame_bytes: u32` is the stored bytes per audio frame,
    ///     including every channel.
    ///     `u32` holds the product of a byte width and a channel count.
    /// Why:
    ///     Each read seeks and sizes its buffer by frames times this stride.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// frameBytes: number;
    /// ```
    pub(super) frame_bytes: u32,
    /// What:
    ///     `encoding` is the byte order and decoding rule selected once from the compression tag.
    /// Why:
    ///     Every block converts through the same selected variant.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// encoding: Encoding;
    /// ```
    encoding: Encoding,
    /// What:
    ///     `mask: i64` clears the unused low bits of a left-aligned integer sample.
    ///     `i64` holds a full 64-bit mask (its siblings `i32` and `u8` are narrower).
    /// Why:
    ///     A 24-bit sample stored in four bytes sits left-aligned,
    ///     and masking keeps only its declared precision.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mask: bigint;
    /// ```
    mask: i64,
}

/// What:
///     The `impl Format` block holds parsing COMM and the format queries and decoding.
/// Why:
///     A `Format` value is the checked description every playback read and file-details report uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on Format
/// ```
impl Format {
    /// What:
    ///     `from_comm` parses the fixed prefix of a COMM chunk.
    ///     `fields: &[u8]` borrows the bytes read from the chunk,
    ///     and `aifc: bool` says whether a four-byte compression tag follows the eighteen AIFF bytes.
    /// Why:
    ///     The fixed prefix is parsed without touching audio or optional text such as the display name.
    ///     AIFF needs 18 bytes,
    ///     and AIFF-C needs four additional bytes for the compression tag.
    ///
    /// # Errors
    /// Returns an invalid-data error for a short COMM or short compression tag,
    /// or the errors from `parse`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static fromComm(fields: Uint8Array, aifc: boolean): Format {
    ///   if (fields.length < 18) throw invalid("short AIFF COMM");
    ///   const tag = aifc ? fields.subarray(18, 22) : ascii("NONE");
    ///   return Format.parse(fields.subarray(0, 18), tag);
    /// }
    /// ```
    pub fn from_comm(
        fields: &[u8],
        aifc: bool,
    ) -> io::Result<Self> {
        // What:
        //     `fields.split_first_chunk::<18>()` splits the first eighteen bytes from any extra bytes,
        //     returning `Some((common, extra))` or `None` when the chunk is too short.
        //     The `let Some(...) = ... else` returns an invalid-data error on `None`.
        // Why:
        //     The fixed COMM fields always occupy the first eighteen bytes,
        //     and a short chunk cannot describe a stream.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (fields.length < 18) throw invalid("short AIFF COMM");
        // const common = fields.subarray(0, 18), extra = fields.subarray(18);
        // ```
        let Some((common, extra)) = fields.split_first_chunk::<18>() else {
            return Err(invalid("short AIFF COMM"));
        };
        // What:
        //     `let tag = if aifc { let Some(tag) = extra.first_chunk::<4>() else { ... }; *tag } else { *b"NONE" };`
        //     reads the four-byte AIFF-C compression tag or uses `NONE` for plain AIFF.
        //     `extra.first_chunk::<4>()` returns `Some(&[u8; 4])` when four bytes exist,
        //     `*tag` copies the array out of the borrow,
        //     and `*b"NONE"` copies the default four-byte tag.
        // Why:
        //     Plain AIFF is always uncompressed,
        //     while AIFF-C carries its tag after the eighteen fixed bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tag = aifc ? (extra.length < 4 ? throw invalid("short AIFF-C compression tag") : extra.subarray(0, 4)) : ascii("NONE");
        // ```
        let tag = if aifc {
            let Some(tag) = extra.first_chunk::<4>() else {
                return Err(invalid("short AIFF-C compression tag"));
            };
            *tag
        } else {
            *b"NONE"
        };
        // Parse the fixed fields with the selected compression tag.
        return Self::parse(common, tag);
    }

    /// What:
    ///     `channels` returns the number of interleaved samples per frame.
    /// Why:
    ///     The player needs the channel count to mix and lay out samples.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels(): number { return this.channels; }
    /// ```
    pub fn channels(&self) -> u16 {
        return self.channels;
    }

    /// What:
    ///     `rate` returns whole sample frames per second.
    /// Why:
    ///     Playback and seeking work in frames at this clock.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// rate(): number { return this.rate; }
    /// ```
    pub fn rate(&self) -> u32 {
        return self.rate;
    }

    /// What:
    ///     `duration_secs` returns the audible duration declared by COMM,
    ///     excluding block alignment bytes.
    /// Why:
    ///     The player shows the length and bounds seeks with it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// durationSecs(): number { return this.frames / this.rate; }
    /// ```
    pub fn duration_secs(&self) -> f64 {
        return f64::from(self.frames) / f64::from(self.rate);
    }

    /// What:
    ///     `bits_per_sample` returns the significant linear PCM precision,
    ///     or `None` for G.711 codes.
    ///     `Option<u32>` is Rust's `u32 | undefined`;
    ///     `None` means the format has no fixed linear precision to report,
    ///     while `Some(bits)` carries a value.
    /// Why:
    ///     File details shows the precision,
    ///     and masked left-aligned integers report only their significant bits.
    ///     G.711 codes do not have a fixed linear precision.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bitsPerSample(): number | undefined {
    ///   if (encoding === 'ALaw' || encoding === 'MuLaw') return undefined;
    ///   return this.frameBytes / this.channels * 8 - trailingZeros(this.mask);
    /// }
    /// ```
    pub fn bits_per_sample(&self) -> Option<u32> {
        // What:
        //     `if matches!(self.encoding, Encoding::ALaw | Encoding::MuLaw) { return None; }`
        //     reports no fixed precision for the two companding laws.
        //     `matches!` tests the enum against both variants,
        //     and `None` is the absent `Option` value.
        // Why:
        //     A-law and mu-law pack a logarithmic code,
        //     not a linear sample of a fixed width.
        if matches!(self.encoding, Encoding::ALaw | Encoding::MuLaw) {
            return None;
        }
        // What:
        //     `let bits = self.frame_bytes / u32::from(self.channels) * u8::BITS;` is the stored bits per sample.
        //     Dividing the frame width by the channel count gives bytes per sample,
        //     and multiplying by `u8::BITS` (8) gives bits.
        // Why:
        //     A left-aligned sample stores its declared precision in the top bits of these stored bits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bits = this.frameBytes / this.channels * 8;
        // ```
        let bits = self.frame_bytes / u32::from(self.channels) * u8::BITS;
        // What:
        //     `Some(bits - self.mask.trailing_zeros())` subtracts the zero low bits of the mask.
        //     `.trailing_zeros()` counts the zero bits at the bottom of the mask,
        //     which equals the padding bits the mask clears.
        // Why:
        //     The declared precision is the stored bits minus the cleared padding.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return bits - trailingZeros(this.mask);
        // ```
        return Some(bits - self.mask.trailing_zeros());
    }

    /// What:
    ///     `is_float` reports whether the format stores IEEE single or double precision floats.
    /// Why:
    ///     File details shows float audio differently from integer PCM.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isFloat(): boolean { return this.encoding === 'Float32' || this.encoding === 'Float64'; }
    /// ```
    pub fn is_float(&self) -> bool {
        return matches!(self.encoding, Encoding::Float32 | Encoding::Float64);
    }

    /// What:
    ///     `bit_rate_bps` returns the exact data rate in bits per second
    ///     from the stored frame width including all channels.
    /// Why:
    ///     File details reports it without decoding the file.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bitRateBps(): number { return this.frameBytes * this.rate * 8; }
    /// ```
    pub fn bit_rate_bps(&self) -> u64 {
        return u64::from(self.frame_bytes) * u64::from(self.rate) * u64::from(u8::BITS);
    }

    /// What:
    ///     `codec_name` returns the compression name for the player,
    ///     or plain `PCM` for an uncompressed layout.
    /// Why:
    ///     The player displays the codec in file details.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// codecName(): string { return this.encoding === 'ALaw' ? 'A-law' : this.encoding === 'MuLaw' ? 'mu-law' : 'PCM'; }
    /// ```
    pub fn codec_name(&self) -> &'static str {
        // What:
        //     `match self.encoding` returns a string literal borrowed for the whole program.
        //     `&'static str` is a borrowed text slice that lives as long as the binary
        //     (its sibling `String` would allocate a copy);
        //     the `_` arm covers every uncompressed integer and float layout.
        // Why:
        //     The names are fixed constants that need no allocation per call.
        return match self.encoding {
            Encoding::ALaw => "A-law",
            Encoding::MuLaw => "mu-law",
            _ => "PCM",
        };
    }

    /// What:
    ///     `parse` reads the eighteen fixed COMM bytes and the compression tag into a checked `Format`.
    ///     `fields: &[u8; 18]` borrows the fixed fields by reference to a known eighteen-byte array;
    ///     `tag: [u8; 4]` takes the compression tag by value.
    /// Why:
    ///     Every field is validated here before playback uses it as a divisor or buffer bound.
    ///
    /// # Errors
    /// Returns errors for a zero channel count,
    /// an invalid sample rate,
    /// an unsupported encoding or a rate that overflows `u32`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static parse(fields: Uint8Array, tag: Uint8Array): Format {
    ///   // read channels, frames, bits, exponent and significand, then validate
    /// }
    /// ```
    fn parse(
        fields: &[u8; 18],
        tag: [u8; 4],
    ) -> io::Result<Self> {
        // What:
        //     `u16::from_be_bytes([fields[0], fields[1]])` reads the two-byte big-endian channel count.
        // Why:
        //     The first COMM field is the channel count.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const channels = (fields[0] << 8) | fields[1];
        // ```
        let channels = u16::from_be_bytes([fields[0], fields[1]]);
        // Zero channels would make the frame width zero and divide by zero in bit-rate math.
        if channels == 0 {
            return Err(invalid("AIFF needs at least one channel"));
        }
        // What:
        //     `u32::from_be_bytes([fields[2], fields[3], fields[4], fields[5]])` reads the four-byte frame count.
        // Why:
        //     Playback stops after this many frames.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const frames = readU32BE(fields, 2);
        // ```
        let frames = u32::from_be_bytes([fields[2], fields[3], fields[4], fields[5]]);
        // Read the two-byte declared bit depth at bytes 6 and 7.
        let bits = u16::from_be_bytes([fields[6], fields[7]]);
        // Read the two-byte exponent of the 80-bit sample rate at bytes 8 and 9.
        let exponent = u16::from_be_bytes([fields[8], fields[9]]);
        // What:
        //     `let mut mantissa = [0; size_of::<u64>()];` makes an eight-byte array for the significand.
        //     `mantissa.copy_from_slice(&fields[10..])` copies the remaining eight COMM bytes into it.
        //     `&fields[10..]` borrows the tail of the fixed fields.
        // Why:
        //     The 64-bit significand is the last eight bytes of the eighteen-byte prefix.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const mantissa = fields.subarray(10, 18);
        // ```
        let mut mantissa = [0; size_of::<u64>()];
        mantissa.copy_from_slice(&fields[10..]);
        // Convert the extended float rate to whole hertz, returning its error early.
        let rate = sample_rate(exponent, u64::from_be_bytes(mantissa))?;
        // Select the sample decoder and stored byte width from the tag and bit depth.
        let (encoding, bytes) = encoding(tag, bits)?;
        // What:
        //     `let padding = (bytes * u8::BITS).saturating_sub(u32::from(bits));`
        //     is how many low bits of each stored sample are unused.
        //     `saturating_sub` stops at zero instead of underflowing when the stored width equals the declared bits;
        //     `u32::from(bits)` widens the declared count.
        // Why:
        //     Left-aligned samples can declare fewer bits than their stored bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const padding = Math.max(0, bytes * 8 - bits);
        // ```
        let padding = (bytes * u8::BITS).saturating_sub(u32::from(bits));
        // What:
        //     The `if matches!(encoding, Encoding::Signed8 | ... | Encoding::Signed32) { -1_i64 << padding } else { -1 }`
        //     expression builds the significant-bit mask.
        //     For signed integers it shifts all-ones left by the padding bits,
        //     and every other encoding gets the all-ones mask `-1`.
        //     `-1_i64` is a typed literal: the `_i64` suffix picks signed 64-bit.
        // Why:
        //     The mask matters only for signed integers,
        //     all at most 32 bits wide,
        //     and the shift clears exactly the unused low bits.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const mask = isSignedInteger(encoding) ? (-1n << BigInt(padding)) : -1n;
        // ```
        let mask = if matches!(
            encoding,
            Encoding::Signed8 | Encoding::Signed16 | Encoding::Signed24 | Encoding::Signed32
        ) {
            -1_i64 << padding
        } else {
            -1
        };
        // What:
        //     `Ok(Self { ... })` wraps the checked format.
        //     `frame_bytes: bytes * u32::from(channels)` is the stored bytes per frame across all channels.
        // Why:
        //     Every field is validated or derived and ready for playback.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { channels, frames, rate, frameBytes: bytes * channels, encoding, mask };
        // ```
        return Ok(Self {
            channels,
            frames,
            rate,
            frame_bytes: bytes * u32::from(channels),
            encoding,
            mask,
        });
    }

    /// What:
    ///     `decode` converts one whole-frame block of stored bytes into interleaved player samples.
    ///     `bytes: &[u8]` borrows exactly one or more complete frames.
    /// Why:
    ///     The audio bytes are already in file channel order,
    ///     and every layout keeps its channel order and headroom on the way to the player's floats.
    ///
    /// # Errors
    /// Returns the errors from float conversion when a sample is non-finite.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decode(bytes: Uint8Array): Float32Array {
    ///   // switch on this.encoding and call the matching pcm helper
    /// }
    /// ```
    pub(super) fn decode(
        &self,
        bytes: &[u8],
    ) -> io::Result<Vec<f32>> {
        // Copy the mask out of the borrowed format so the closure-free helpers can take it by value.
        let mask = self.mask;
        // What:
        //     `match self.encoding { ... }` selects the conversion for the stored layout.
        //     Big-endian and little-endian integer arms read each sample with the matching byte-order constructor,
        //     the float arms return early with `pcm::floats` because its non-finite check can fail,
        //     and the G.711 arms look up their tables.
        // Why:
        //     Each compression tag selects exactly one byte order and decoding rule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (this.encoding) {
        //   case 'Signed8': return pcm.integers(bytes, mask, signed8);
        //   // ...
        // }
        // ```
        let result = match self.encoding {
            Encoding::Signed8 => pcm::integers(bytes, mask, signed8),
            Encoding::Signed16 => pcm::signed16(bytes, mask, i16::from_be_bytes),
            Encoding::Signed24 => pcm::integers(bytes, mask, signed24_big),
            Encoding::Signed32 => pcm::integers(bytes, mask, signed32_big),
            Encoding::Little16 => pcm::signed16(bytes, mask, i16::from_le_bytes),
            Encoding::Little32 => pcm::integers(bytes, mask, signed32_little),
            Encoding::Unsigned8 => pcm::integers(bytes, mask, unsigned8),
            // Floats can fail the finite check, so return their result directly.
            Encoding::Float32 => return pcm::floats(bytes, f32::from_be_bytes),
            // Double precision narrows to the player's single precision inside `float64_big`.
            Encoding::Float64 => {
                return pcm::floats(bytes, float64_big);
            }
            // The two G.711 laws expand one byte per sample through shared tables.
            Encoding::ALaw => pcm::alaw(bytes),
            Encoding::MuLaw => pcm::mulaw(bytes),
        };
        // What:
        //     `Ok(result)` wraps the converted integer samples as the success value.
        // Why:
        //     The integer conversions cannot fail,
        //     and the caller expects one result type for every layout.
        return Ok(result);
    }
}

/// What:
///     `signed8` reads one stored signed byte and widens it to the shared integer sample type.
/// Why:
///     `pcm::integers` takes an unpacking function,
///     and a named function gives the same conversion for every caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signed8(sample: Uint8Array): bigint { return BigInt(new Int8Array(sample.buffer)[0]); }
/// ```
fn signed8(sample: [u8; 1]) -> i64 {
    // What:
    //     `i64::from(i8::from_be_bytes(sample))` reads the byte as signed `i8`
    //     and widens it to signed 64-bit.
    //     A one-byte array has no byte order, but the constructor keeps every width uniform.
    // Why:
    //     The shared integer converter works in signed 64-bit values.
    return i64::from(i8::from_be_bytes(sample));
}

/// What:
///     `signed24_big` reads one three-byte big-endian integer and sign-extends it by its high byte.
///     Its input is a three-byte array (a fixed-size array whose length is part of the type).
/// Why:
///     AIFF's 24-bit samples are packed without a fourth byte,
///     and the integer converter needs a signed 64-bit value at the right scale.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signed24Big([high, middle, low]: Uint8Array): bigint {
///   return BigInt((high << 24 | middle << 16 | low << 8) >> 8);
/// }
/// ```
fn signed24_big([high, middle, low]: [u8; 3]) -> i64 {
    // What:
    //     `i32::from_be_bytes([high, middle, low, 0])` puts the three bytes in the top of a 32-bit word,
    //     then `>> u8::BITS` shifts right eight bits with sign extension.
    //     `u8::BITS` is 8,
    //     and `i64::from(...)` widens the signed result.
    // Why:
    //     Filling the low byte with zero and shifting back repeats the high byte's sign bit,
    //     which turns a packed 24-bit value into a signed 32-bit one.
    let aligned = i32::from_be_bytes([high, middle, low, 0]);
    return i64::from(aligned >> u8::BITS);
}

/// What:
///     `signed32_big` reads one four-byte big-endian integer as signed 64-bit.
/// Why:
///     `pcm::integers` expects a named unpacking function of this shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signed32Big(sample: Uint8Array): bigint { return BigInt(new DataView(sample.buffer).getInt32(0, false)); }
/// ```
fn signed32_big(sample: [u8; 4]) -> i64 {
    // Read four bytes big-endian as signed 32-bit, then widen to signed 64-bit.
    return i64::from(i32::from_be_bytes(sample));
}

/// What:
///     `signed32_little` reads one four-byte little-endian integer as signed 64-bit.
/// Why:
///     The `23ni` and `SOWT` tags store samples least-significant byte first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function signed32Little(sample: Uint8Array): bigint { return BigInt(new DataView(sample.buffer).getInt32(0, true)); }
/// ```
fn signed32_little(sample: [u8; 4]) -> i64 {
    // Read four bytes little-endian as signed 32-bit, then widen to signed 64-bit.
    return i64::from(i32::from_le_bytes(sample));
}

/// What:
///     `unsigned8` moves an unsigned eight-bit sample's midpoint to signed silence at zero.
/// Why:
///     The `RAW ` tag stores unsigned bytes with 128 as silence,
///     while the shared converter expects signed integers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function unsigned8([sample]: Uint8Array): bigint { return BigInt(sample) + -128n; }
/// ```
fn unsigned8([sample]: [u8; 1]) -> i64 {
    // What:
    //     `i64::from(sample) + i64::from(i8::MIN)` subtracts 128 by adding the most negative signed byte.
    // Why:
    //     Unsigned bytes above the midpoint must become small negative signed values,
    //     and adding the signed minimum performs that bias shift.
    return i64::from(sample) + i64::from(i8::MIN);
}

/// What:
///     `float64_big` reads one big-endian double-precision sample and narrows it to the player's single precision.
/// Why:
///     The float converter works on 32-bit floats,
///     and a double-precision sample must lose its excess precision here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function float64Big(sample: Uint8Array): number { return Math.fround(new DataView(sample.buffer).getFloat64(0, false)); }
/// ```
fn float64_big(sample: [u8; 8]) -> f32 {
    // `f64::from_be_bytes(sample) as f32` reinterprets the eight bytes as a double and narrows it to single precision.
    // The narrowing can turn a finite double into an infinity, which `pcm::floats` then rejects.
    return f64::from_be_bytes(sample) as f32;
}
