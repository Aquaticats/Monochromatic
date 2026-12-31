// SPDX-License-Identifier: LGPL-3.0-or-later
//! The WAVE format chunk describes how to turn a block of bytes into one audio frame.
//!
//! Rust port of FFmpeg n9.1 `ff_get_wav_header` and `parse_waveformatex`
//! in `libavformat/riffdec.c` (copyright 2000 Fabrice Bellard,
//! LGPL 2.1 or later).
//! This port keeps samples in file order for uncompressed audio,
//! G.711 and block ADPCM.

/// What:
///     Bring the standard library's input trait and errors into this module.
/// Why:
///     A caller can retry an unsupported encoding with a different decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ErrorKind, type Read } from "io";
/// ```
use std::io::{
    self,
    Error,
    ErrorKind,
    Read,
};

/// The integer format tag from the WAVE codec table in FFmpeg's `libavformat/riff.c`.
const PCM: u32 = 1;
/// The IEEE floating point format tag from the same table.
const IEEE_FLOAT: u32 = 3;
/// The WAVE format tags for G.711 A-law and mu-law in FFmpeg's RIFF audio table.
const ALAW: u32 = 6;
const MULAW: u32 = 7;
/// This tag moves the actual encoding into the WAVEFORMATEXTENSIBLE subtype.
const EXTENSIBLE: u16 = 0xfffe;
/// FFmpeg's `FF_MEDIASUBTYPE_BASE_GUID` in `libavformat/riff.h`.
/// The first four bytes name the codec only if the rest of its identifier matches.
const MEDIA_SUBTYPE: [u8; 12] = [
    0x00, 0x00, 0x10, 0x00, 0x80, 0x00, 0x00, 0xaa, 0x00, 0x38, 0x9b, 0x71,
];

/// What:
///     A value of this type has exactly one of these representations.
///     `Copy` lets a caller pass it by value without taking it away from the reader.
/// Why:
///     The decoder can choose the conversion once per block instead of once per sample.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Encoding = "A-law" | "mu-law" | "ADPCM" | "u8" | "i16" | "i24" | "i32" | "i64" | "f32" | "f64";
/// ```
#[derive(Clone, Copy)]
pub(super) enum Encoding {
    /// One byte per channel,
    /// expanded according to G.711 A-law.
    ALaw,
    /// One byte per channel,
    /// expanded according to G.711 mu-law.
    MuLaw,
    /// Unsigned samples with silence at the midpoint.
    Unsigned8,
    /// A signed two-byte integer.
    Signed16,
    /// A signed three-byte integer,
    /// packed without a fourth byte.
    Signed24,
    /// A signed four-byte integer.
    Signed32,
    /// A signed eight-byte integer.
    Signed64,
    /// An IEEE single-precision sample.
    Float32,
    /// An IEEE double-precision sample.
    Float64,
    /// Compressed samples with independent predictor history per block.
    Adpcm(super::adpcm::Layout),
}

/// What:
///     `pub(super)` shares the checked fields with the WAVE reader and its decoder.
/// Why:
///     The reader needs the frame width for seeking as well as for decoding.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Format = { rate: number, channels: number, frameBytes: number, encoding: Encoding, mask: bigint };
/// ```
pub(super) struct Format {
    /// Frames per second on the source timeline.
    pub(super) rate: u32,
    /// Samples per frame,
    /// in the file's interleaved order.
    pub(super) channels: u16,
    /// Bytes in a complete stored block.
    /// PCM and G.711 have one audio frame per block.
    pub(super) frame_bytes: u16,
    /// The interpretation of each sample's bytes.
    pub(super) encoding: Encoding,
    /// Set only the significant bits of a left-aligned integer sample.
    pub(super) mask: i64,
}

/// WAVE nBlockAlign addresses compressed blocks and individual uncompressed samples differently.
impl Format {
    /// Use the verified samples-per-block value for both duration and absolute seeks.
    pub(super) fn frames_per_block(&self) -> u64 {
        return match self.encoding {
            Encoding::Adpcm(layout) => u64::from(layout.frames),
            _ => 1,
        };
    }
}

/// What:
///     `&mut impl Read` borrows any byte source exclusively while reading the extra fields.
///     The result is a pair containing the subtype and its significant bits per sample.
/// Why:
///     Integer samples can use fewer bits than their container,
///     for example 24 in 32.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readExtension(input: Read, size: number, channels: number): [number, number]
/// ```
fn read_extension(
    input: &mut impl Read,
    size: u32,
    channels: u16,
) -> io::Result<(u32, u16)> {
    // WAVEFORMATEX has 18 bytes including cbSize, then 22 defined extension bytes.
    const BASE_BYTES: u32 = 18;
    const EXTENSION_BYTES: u16 = 22;
    if size < BASE_BYTES + u32::from(EXTENSION_BYTES) {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "short WAVE format extension",
        ));
    }
    // What: A fixed-size array includes cbSize, precision, channel mask and subtype.
    // Why:  Even an oversized format chunk cannot force an allocation or cross a chunk boundary.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const extra = new Uint8Array(2 + extensionBytes);
    // input.readExactly(extra);
    // ```
    let mut extra = [0; size_of::<u16>() + EXTENSION_BYTES as usize];
    // The ? hands any short read or underlying I/O error back to the caller.
    input.read_exact(&mut extra)?;
    // Little-endian means that the least significant byte comes first.
    let declared = u16::from_le_bytes([extra[0], extra[1]]);
    if declared < EXTENSION_BYTES || BASE_BYTES + u32::from(declared) > size {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "inconsistent WAVE extension length",
        ));
    }
    // Extra codec data can change how samples are packed, even under the PCM tag.
    if declared != EXTENSION_BYTES {
        return Err(Error::new(
            ErrorKind::Unsupported,
            "unknown WAVE extension data",
        ));
    }
    let precision = u16::from_le_bytes([extra[2], extra[3]]);
    let speakers = u32::from_le_bytes([extra[4], extra[5], extra[6], extra[7]]);
    // A zero speaker mask leaves positions unspecified. Otherwise each set bit names a channel.
    if speakers != 0 && speakers.count_ones() != u32::from(channels) {
        return Err(Error::new(
            ErrorKind::Unsupported,
            "inconsistent WAVE speaker mask",
        ));
    }
    // Comparing the tail of the identifier prevents decoding another namespace as PCM.
    if extra[12..] != MEDIA_SUBTYPE {
        return Err(Error::new(
            ErrorKind::Unsupported,
            "unknown WAVE subtype identifier",
        ));
    }
    let subtype = u32::from_le_bytes([extra[8], extra[9], extra[10], extra[11]]);
    return Ok((subtype, precision));
}

/// Read the fixed prefix and,
/// where present,
/// the extensible format fields.
/// The caller skips any remaining bytes up to the next RIFF chunk.
pub(super) fn read_format(
    input: &mut impl Read,
    size: u32,
) -> io::Result<Format> {
    // WAVEFORMAT has no width field. FFmpeg assumes an eight-bit sample in that case.
    const LEGACY_SIZE: u32 = 14;
    const PCM_SIZE: u32 = 16;
    if size != LEGACY_SIZE && size < PCM_SIZE {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "short WAVE format chunk",
        ));
    }
    let mut fields = [0; PCM_SIZE as usize];
    let prefix = size.min(PCM_SIZE) as usize;
    input.read_exact(&mut fields[..prefix])?;
    let tag = u16::from_le_bytes([fields[0], fields[1]]);
    let channels = u16::from_le_bytes([fields[2], fields[3]]);
    let rate = u32::from_le_bytes([fields[4], fields[5], fields[6], fields[7]]);
    // Ignore the declared byte rate. The frame width and sample rate determine it exactly.
    let frame_bytes = u16::from_le_bytes([fields[12], fields[13]]);
    let bits = if size == LEGACY_SIZE {
        u8::BITS as u16
    } else {
        u16::from_le_bytes([fields[14], fields[15]])
    };
    // Adaptive differential PCM uses block alignment and samples per block together.
    if matches!(tag, super::adpcm::IMA | super::adpcm::MICROSOFT) {
        if rate == 0 || frame_bytes == 0 {
            return Err(Error::new(
                ErrorKind::InvalidData,
                "zero ADPCM rate or block size",
            ));
        }
        let layout = super::adpcm::Layout::read(input, size, tag, channels, frame_bytes, bits)?;
        return Ok(Format {
            rate,
            channels,
            frame_bytes,
            encoding: Encoding::Adpcm(layout),
            mask: -1,
        });
    }
    // Destructure the pair. Zero valid bits means use the whole sample.
    let (codec, precision) = if tag == EXTENSIBLE {
        read_extension(input, size, channels)?
    } else {
        // In wav_read_header FFmpeg recognizes Cool Edit's floating-point samples
        // by extra codec bytes under the ordinary 32-bit PCM tag.
        if size >= PCM_SIZE + size_of::<u16>() as u32 {
            let mut extra = [0; size_of::<u16>()];
            input.read_exact(&mut extra)?;
            if u16::from_le_bytes(extra) != 0 {
                return Err(Error::new(
                    ErrorKind::Unsupported,
                    "unknown WAVE codec extension",
                ));
            }
        }
        (u32::from(tag), bits)
    };
    // What: Match both fields together. The final pattern catches every other combination.
    // Why:  Integer and floating point samples can have identical widths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const encoding = supported.get(codec)?.get(bits) ?? unsupported();
    // ```
    let encoding = match (codec, bits) {
        (ALAW, 8) => Encoding::ALaw,
        (MULAW, 8) => Encoding::MuLaw,
        (PCM, 8) => Encoding::Unsigned8,
        (PCM, 16) => Encoding::Signed16,
        (PCM, 24) => Encoding::Signed24,
        (PCM, 32) => Encoding::Signed32,
        (PCM, 64) => Encoding::Signed64,
        (IEEE_FLOAT, 32) => Encoding::Float32,
        (IEEE_FLOAT, 64) => Encoding::Float64,
        _ => {
            return Err(Error::new(
                ErrorKind::Unsupported,
                "unsupported WAVE sample encoding",
            ));
        }
    };
    if rate == 0 || channels == 0 || frame_bytes == 0 {
        return Err(Error::new(
            ErrorKind::InvalidData,
            "zero WAVE rate, channels or frame width",
        ));
    }
    // Widen before multiplication to catch channel counts that overflow a WAVE block size.
    let expected = u32::from(channels) * (u32::from(bits) / u8::BITS);
    if expected != u32::from(frame_bytes) {
        return Err(Error::new(
            ErrorKind::Unsupported,
            "unsupported WAVE frame packing",
        ));
    }
    let significant = if precision == 0 { bits } else { precision };
    if significant > bits || (codec != PCM && significant != bits) {
        return Err(Error::new(
            ErrorKind::Unsupported,
            "unsupported WAVE sample precision",
        ));
    }
    // Shifting all ones left clears only the unused low bits. The shift is less than 64.
    let mask = -1_i64 << (bits - significant);
    return Ok(Format {
        rate,
        channels,
        frame_bytes,
        encoding,
        mask,
    });
}
