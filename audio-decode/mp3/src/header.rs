// Monochromatic: keep header reading only.
//! What:
//!     The 32-bit Layer III frame header parser and its description of one frame.
//!     It reads the sync word,
//!     MPEG version,
//!     layer,
//!     CRC flag,
//!     bitrate index,
//!     sample-rate index,
//!     padding bit,
//!     channel mode and extension,
//!     copyright,
//!     original and emphasis bits of the four-byte header.
//!     From those fields it derives the frame size in bytes,
//!     the decoded samples per frame,
//!     and the side-information length.
//! Why:
//!     Every frame of the stream starts with these four bytes,
//!     and the decoder here and the players' file reader (`package/audio-decode/core-rust`)
//!     need the same validated description of the frame that follows them.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type FrameHeader = {
//!   version: "V1" | "V2" | "V2_5";
//!   crcProtected: boolean;
//!   bitrateKbps: number;
//!   sampleRate: number;
//!   padding: boolean;
//!   channelMode: ChannelMode;
//!   copyright: boolean;
//!   original: boolean;
//!   emphasis: number;
//! };
//! function parseHeader(bytes: Uint8Array): FrameHeader;
//! ```
//!
//! The four-byte header layout is the one ISO/IEC 11172-3 and ISO/IEC 13818-3 define:
//!
//! ```text
//!  syncword(11) | version(2) | layer(2) | crc(1)
//!  bitrate_idx(4) | samplerate_idx(2) | padding(1) | private(1)
//!  channel_mode(2) | mode_ext(2) | copyright(1) | original(1) | emphasis(2)
//! ```

// Parses untrusted bytes: narrowing casts are lint-enforced here (see the crate
// lint policy in Cargo.toml): every one is masked, typed, or states its bound.
#![warn(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]

/// What:
///     `crate::Error` is this crate's failure enum.
///     `crate::Result` is the crate's result alias fixing that error type.
/// Why:
///     A bad header must return the same error type every decoder stage uses,
///     and the alias keeps the function signatures short.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Error, Result } from './error.ts';
/// ```
use crate::{
    Error,
    Result,
};

/// What:
///     `ChannelMode` is the enum that names the header's stereo or mono layout.
///     It is defined in `frame.rs` because every frame structure uses it,
///     and the header parser here constructs its joint-stereo variant from the `mode_extension` bits.
/// Why:
///     The parser must turn the two mode bits and two extension bits into the same channel-layout
///     value the rest of the decoder matches on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChannelMode } from './frame.ts';
/// ```
use crate::frame::ChannelMode;

/// What:
///     `tables` is the module of constant tables from ISO/IEC 11172-3 and ISO/IEC 13818-3.
///     The parser reads `BITRATE_V1_L3`,
///     `BITRATE_V2_L3` and `SAMPLE_RATE` from it.
/// Why:
///     The bitrate and sample-rate lookup values come from the standard's tables,
///     and one module owns those numbers for the decoder and the reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as tables from './tables.ts';
/// ```
use crate::tables;

/// What:
///     `pub enum MpegVersion` names the MPEG audio version encoded in the header's two-bit version field.
///     `V1` is MPEG-1 (ISO/IEC 11172-3),
///     `V2` is MPEG-2 low-sampling-frequency (ISO/IEC 13818-3),
///     and `V2_5` is the unofficial low-sample-rate extension.
///     `#[derive(Debug, Clone, Copy, PartialEq, Eq)]` gives debug printing,
///     copy semantics for a two-bit code,
///     and equality comparison.
/// Why:
///     The version decides the bitrate table,
///     the sample-rate divisor,
///     the granule count and the side-information length,
///     so every frame carries it as one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MpegVersion = "V1" | "V2" | "V2_5";
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MpegVersion {
    /// What:
    ///     `V1` is MPEG-1:
    ///     two granules per frame and 1152 decoded PCM samples per channel.
    /// Why:
    ///     It selects the MPEG-1 bitrate table and the two-granule side-information layout.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// "V1"
    /// ```
    V1,
    /// What:
    ///     `V2` is MPEG-2 low-sample-rate:
    ///     one granule per frame and 576 decoded PCM samples per channel.
    /// Why:
    ///     It selects the MPEG-2 bitrate table and halves the MPEG-1 base sample rates.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// "V2"
    /// ```
    V2,
    /// What:
    ///     `V2_5` is the unofficial MPEG-2.5 low-sample-rate extension:
    ///     one granule per frame and one quarter of the MPEG-1 base sample rate.
    /// Why:
    ///     The bitstreams exist in the wild and use the MPEG-2 bitrate table and side-info sizes,
    ///     so the parser accepts them and distinguishes their sample-rate shift from `V2`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// "V2_5"
    /// ```
    V2_5,
}

/// What:
///     `impl MpegVersion` is an inherent implementation block on `MpegVersion`.
/// Why:
///     The frame layout questions below (granule count and samples per frame) depend only on the
///     version and are asked by the decoder,
///     the header and the outer reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // methods on the MpegVersion union
/// ```
impl MpegVersion {
    /// What:
    ///     `granules(self)` returns 2 for MPEG-1 and 1 for MPEG-2 and MPEG-2.5.
    ///     `self` is the version value copied by the call;
    ///     `#[must_use]` warns when the answer is ignored.
    ///     `usize` is the count type used by array indexing and loop bounds;
    ///     `u8` would need casts at the call sites and `u32` is not the platform index type.
    /// Why:
    ///     MPEG-1 frames carry two granules while MPEG-2 and MPEG-2.5 carry one,
    ///     and the side-information and entropy loops must run that many times.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function granules(version: MpegVersion): number {
    ///   return version === "V1" ? 2 : 1;
    /// }
    /// ```
    #[must_use]
    pub fn granules(self) -> usize {
        // What:
        //     `match self { Self::V1 => return 2, _ => return 1 }` returns two for MPEG-1
        //     and one for both low-rate versions;
        //     `Self` names this enum and `_` matches every other variant.
        //     `return` exits with the count instead of using a tail expression.
        // Why:
        //     Only MPEG-1 differs;
        //     the two low-rate versions share the wildcard.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (self === "V1") return 2;
        // return 1;
        // ```
        match self {
            Self::V1 => return 2,
            _ => return 1,
        }
    }
    /// What:
    ///     `samples_per_frame(self)` returns the decoded PCM samples per channel in one frame:
    ///     `granules() * GRANULE_LINES`,
    ///     which is 1152 for MPEG-1 and 576 for MPEG-2 and MPEG-2.5.
    ///     `#[must_use]` warns when the answer is ignored;
    ///     `usize` is the count type used for sample-buffer lengths and indexing.
    ///     `crate::frame::GRANULE_LINES` is 576,
    ///     the frequency lines one granule holds per channel in Layer III.
    /// Why:
    ///     The outer reader and timing code need the frame's sample count to advance the playback
    ///     clock and to size allocations,
    ///     and deriving it from the granule count keeps both versions consistent.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function samplesPerFrame(version: MpegVersion): number {
    ///   return granules(version) * GRANULE_LINES;
    /// }
    /// ```
    #[must_use]
    pub fn samples_per_frame(self) -> usize {
        // What:
        //     `self.granules() * crate::frame::GRANULE_LINES` multiplies the version's granule
        //     count by 576 and returns the product through the implicit tail expression.
        //     The `crate::frame::` path reaches the constant from the crate root without another import.
        // Why:
        //     One formula covers both frame layouts and keeps the count next to the constant it uses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return granules(self) * GRANULE_LINES;
        // ```
        return self.granules() * crate::frame::GRANULE_LINES;
    }
}

/// What:
///     `pub struct FrameHeader` is the parsed description of one Layer III frame header.
///     `#[allow(clippy::struct_excessive_bools)]` silences Clippy's advice to replace the
///     boolean fields with an enum,
///     because each `bool` mirrors one bit of the header's fixed layout.
///     `#[derive(Debug, Clone)]` gives debug printing and a way to copy the header.
/// Why:
///     The parser returns this value so the decoder,
///     the frame size calculation and the side-information parser all read the same validated
///     fields instead of re-reading bits from the input bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FrameHeader = {
///   version: MpegVersion;
///   crcProtected: boolean;
///   bitrateKbps: number;
///   sampleRate: number;
///   padding: boolean;
///   channelMode: ChannelMode;
///   copyright: boolean;
///   original: boolean;
///   emphasis: number;
/// };
/// ```
#[allow(clippy::struct_excessive_bools)] // mirrors the bitstream's one-bit flags
#[derive(Debug, Clone)]
pub struct FrameHeader {
    /// What:
    ///     `version: MpegVersion` is the MPEG audio version read from the header's two version bits.
    ///     Its sibling representation as a raw `u8` would lose the named variants the decoder matches on.
    /// Why:
    ///     The version selects the bitrate table,
    ///     sample-rate divisor and granule count for this frame.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// version: MpegVersion
    /// ```
    pub version: MpegVersion,
    /// What:
    ///     `crc_protected: bool` is true when the header's protection bit is zero,
    ///     meaning a 16-bit CRC follows the header.
    ///     Its sibling `u8` would store the raw bit;
    ///     the decoder only asks whether the CRC is present,
    ///     so `bool` is direct.
    /// Why:
    ///     The side-information and main-data offsets move by two bytes when the CRC is present.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// crcProtected: boolean
    /// ```
    pub crc_protected: bool,
    /// What:
    ///     `bitrate_kbps: u32` is the frame's bitrate in kilobits per second after table lookup.
    ///     `u32` holds the standard's highest rate (320) and the later multiplications by 1000
    ///     that compute frame size;
    ///     its siblings `u16` would fit the rate itself but need widening in the size formula,
    ///     and `u64` would be wider than any frame calculation needs.
    /// Why:
    ///     The frame-size formula needs the bitrate:
    ///     the more bits a second of sound gets,
    ///     the longer the frame.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bitrateKbps: number
    /// ```
    pub bitrate_kbps: u32,
    /// What:
    ///     `sample_rate: u32` is the frame's sample rate in hertz after version adjustment:
    ///     44100,
    ///     48000 or 32000 for MPEG-1,
    ///     halved for MPEG-2 and quartered for MPEG-2.5.
    ///     `u32` matches the standard's table and the frame-size arithmetic;
    ///     its siblings `u16` would be narrower than the arithmetic and `u64` wider.
    /// Why:
    ///     Playback timing,
    ///     frame sizing and the scalefactor-band tables all need the sample rate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sampleRate: number
    /// ```
    pub sample_rate: u32,
    /// What:
    ///     `padding: bool` is true when the header's padding bit is one,
    ///     meaning this frame has one extra byte to fit the bitrate.
    ///     Its sibling `u8` would store the raw bit;
    ///     the frame-size formula only adds zero or one,
    ///     so `bool` is direct.
    /// Why:
    ///     The next frame starts one byte later when padding is set.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// padding: boolean
    /// ```
    pub padding: bool,
    /// What:
    ///     `channel_mode: ChannelMode` is the channel layout read from the header's two mode bits
    ///     and two mode-extension bits.
    ///     Its sibling raw two-bit value would lose the named stereo,
    ///     joint-stereo,
    ///     dual-mono and mono cases the decoder matches on.
    /// Why:
    ///     The decoder needs the channel count and the joint-stereo flags to decode the frame.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channelMode: ChannelMode
    /// ```
    pub channel_mode: ChannelMode,
    /// What:
    ///     `copyright: bool` is the header's copyright bit.
    ///     Its sibling `u8` would store the raw bit;
    ///     callers only ask whether it is set,
    ///     so `bool` is direct.
    /// Why:
    ///     The parent reader exposes stream properties,
    ///     and the parsed header keeps every descriptive field so callers need not re-read bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// copyright: boolean
    /// ```
    pub copyright: bool,
    /// What:
    ///     `original: bool` is the header's original-media bit.
    ///     Its sibling `u8` would store the raw bit;
    ///     callers only ask whether it is set,
    ///     so `bool` is direct.
    /// Why:
    ///     The parsed header keeps the descriptive bits together for callers that inspect them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// original: boolean
    /// ```
    pub original: bool,
    /// What:
    ///     `emphasis: u8` is the header's two-bit emphasis field (0 through 3).
    ///     `u8` holds a 2-bit value;
    ///     its siblings `u16` and `u32` would be wider than the field,
    ///     and `bool` cannot represent the four values.
    /// Why:
    ///     The parsed header keeps every field of the four-byte header so nothing is lost between
    ///     the parser and its callers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// emphasis: number
    /// ```
    pub emphasis: u8,
}

/// What:
///     `impl FrameHeader` is an inherent implementation block with the parser and the two derived
///     sizes for a parsed header.
/// Why:
///     The header validates itself once in `parse`,
///     and every size question is answered from the validated fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class FrameHeader {
///   static parse(bytes: Uint8Array): FrameHeader { ... }
///   frameSize(): number { ... }
///   sideInfoLen(): number { ... }
/// }
/// ```
impl FrameHeader {
    /// What:
    ///     `parse(bytes)` reads exactly four header bytes and returns a `FrameHeader`.
    ///     `bytes: [u8; 4]` is a fixed array of four unsigned bytes (its sibling `&[u8]` is a
    ///     variable-length borrowed slice;
    ///     the caller must already have four bytes);
    ///     `Result<Self>` is the crate's result alias,
    ///     so success wraps the header and failure carries a crate `Error`.
    ///     `Error::invalid` reports a bad sync word or a reserved field,
    ///     and `Error::unsupported` reports a layer other than III or a free-format bitrate.
    /// Why:
    ///     Untrusted file bytes must not panic,
    ///     and every caller that walks frames needs the same field validation before it trusts
    ///     the frame length or channel layout.
    ///
    /// # Errors
    /// Returns [`Error::InvalidData`](crate::Error::InvalidData) on a bad sync word or a
    /// reserved version,
    /// bitrate or sample-rate index;
    /// returns [`Error::Unsupported`](crate::Error::Unsupported)
    /// for a layer other than III or the free-format bitrate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static parse(bytes: Uint8Array): FrameHeader {
    ///   const h = (bytes[0] << 24) | (bytes[1] << 16) | (bytes[2] << 8) | bytes[3];
    ///   if (((h >>> 21) & 0x7ff) !== 0x7ff) throw Error.invalid("mp3 header: bad frame sync");
    ///   // ... version, layer, bitrate, sample rate, mode checks ...
    ///   return header;
    /// }
    /// ```
    pub fn parse(bytes: [u8; 4]) -> Result<Self> {
        // What:
        //     `let h = u32::from_be_bytes(bytes);` packs the four bytes into one 32-bit unsigned integer.
        //     `u32` is a 32-bit unsigned integer (its siblings `u64` and `usize` are wider,
        //     and `i32` is signed);
        //     `u32::from_be_bytes` reads the array in big-endian order,
        //     so `bytes[0]` lands in the top eight bits and matches the standard's left-to-right field order.
        // Why:
        //     The header fields are bit ranges inside one four-byte word,
        //     and one integer lets the parser shift and mask them instead of indexing bytes with offsets.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const h = (bytes[0] << 24) | (bytes[1] << 16) | (bytes[2] << 8) | bytes[3];
        // ```
        let h = u32::from_be_bytes(bytes);

        // What:
        //     `if (h >> 21) & 0x7FF != 0x7FF { return Err(...) }` checks the top eleven bits
        //     of `h` for the all-ones frame sync word.
        //     `>>` shifts right (removing low bits) and `&` keeps only the low eleven bits of the result;
        //     `0x7FF` is hexadecimal for eleven one-bits.
        //     `return Err(Error::invalid("..."))` exits with the crate's invalid-data variant.
        // Why:
        //     Without the sync word the four bytes are not an MPEG header at all,
        //     and the parser must refuse them before reading fields that only make sense after a sync.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (((h >>> 21) & 0x7ff) !== 0x7ff) return failure(Error.invalid("mp3 header: bad frame sync"));
        // ```
        if (h >> 21) & 0x7FF != 0x7FF {
            return Err(Error::invalid("mp3 header: bad frame sync"));
        }
        // What:
        //     `let version = match (h >> 19) & 0x3 { ... }` reads the two version bits just below
        //     the sync word and maps each bit pattern to an `MpegVersion` variant.
        //     `match` is Rust's pattern selection;
        //     `0b00` and `0b10` and `0b11` are binary literals for 0, 2 and 3,
        //     and the final `_` arm rejects the reserved value 1 with `Error::invalid`.
        // Why:
        //     The version changes every later table lookup and frame calculation,
        //     and rejecting the reserved pattern keeps malformed headers from being decoded as a real version.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const versionBits = (h >>> 19) & 0x3;
        // const version =
        //   versionBits === 0 ? "V2_5" :
        //   versionBits === 2 ? "V2" :
        //   versionBits === 3 ? "V1" :
        //   throw new Error("mp3 header: reserved MPEG version");
        // ```
        let version = match (h >> 19) & 0x3 {
            // What: `0b00` is the unofficial MPEG-2.5 version code.
            // Why: Low-rate files encode it as the all-zero version pair.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 0b00: return "V2_5";
            // ```
            0b00 => MpegVersion::V2_5,
            // What: `0b10` is the MPEG-2 low-sample-rate version code.
            // Why: ISO/IEC 13818-3 files encode it as binary 10.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 0b10: return "V2";
            // ```
            0b10 => MpegVersion::V2,
            // What: `0b11` is the MPEG-1 version code.
            // Why: ISO/IEC 11172-3 files encode it as binary 11.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 0b11: return "V1";
            // ```
            0b11 => MpegVersion::V1,
            // What: `_` matches every other two-bit value (only binary 01 is reserved)
            // and reuses `Error::invalid` to return the reserved-version failure.
            // Why: An undefined version must not be guessed as MPEG-1.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // default: return failure(Error.invalid("mp3 header: reserved MPEG version"));
            // ```
            _ => return Err(Error::invalid("mp3 header: reserved MPEG version")),
        };
        // What:
        //     `if (h >> 17) & 0x3 != 0b01 { return Err(Error::unsupported(...)) }`
        //     reads the two layer bits and rejects anything except binary 01,
        //     which is Layer III.
        //     `Error::unsupported` marks a valid MPEG layer this decoder does not implement.
        // Why:
        //     This crate decodes only Layer III frames;
        //     Layer I and II use different headers and are handled by `layer12.rs`,
        //     so a Layer I/II file must be reported as unsupported rather than misparsed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (((h >>> 17) & 0x3) !== 0b01) return failure(Error.unsupported("mp3 header: only Layer III is supported"));
        // ```
        if (h >> 17) & 0x3 != 0b01 {
            return Err(Error::unsupported(
                "mp3 header: only Layer III is supported",
            ));
        }
        // What:
        //     `let crc_protected = (h >> 16) & 1 == 0;` reads bit 16 and stores true when it is zero.
        //     The bit is active-low: a zero means a 16-bit CRC follows the header.
        // Why:
        //     The CRC's two bytes shift the side information and main data,
        //     and storing the positive question ("is it protected?") makes the offset arithmetic readable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const crcProtected = ((h >>> 16) & 1) === 0;
        // ```
        let crc_protected = (h >> 16) & 1 == 0;

        // What:
        //     `let bitrate_index = ((h >> 12) & 0xF) as usize;` extracts the four-bit bitrate index
        //     and converts it to `usize` so it can index the standard's array.
        //     `0xF` keeps the low four bits;
        //     `as usize` is a widening conversion from `u32` to the platform's index type.
        // Why:
        //     The index is only a table position,
        //     and `usize` is the type Rust arrays are indexed with;
        //     the two checks below reject the free and reserved indices before any lookup.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bitrateIndex = (h >>> 12) & 0xf;
        // ```
        let bitrate_index = ((h >> 12) & 0xF) as usize;
        // What:
        //     `if bitrate_index == 0 { return Err(Error::unsupported(...)) }` tests the standard's
        //     free-format marker and returns the unsupported-feature error.
        // Why:
        //     Free-format frames carry their bitrate in the frame length,
        //     not in this table,
        //     and this decoder does not search for that distance yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (bitrateIndex === 0) return failure(Error.unsupported("mp3 header: free-format bitrate"));
        // ```
        if bitrate_index == 0 {
            return Err(Error::unsupported("mp3 header: free-format bitrate"));
        }
        // What:
        //     `if bitrate_index == 15 { return Err(Error::invalid(...)) }` rejects the standard's
        //     reserved bitrate index with the malformed-input error.
        // Why:
        //     No valid frame uses index 15,
        //     and indexing the table at 15 would silently yield 0 kbps.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (bitrateIndex === 15) return failure(Error.invalid("mp3 header: reserved bitrate index"));
        // ```
        if bitrate_index == 15 {
            return Err(Error::invalid("mp3 header: reserved bitrate index"));
        }
        // What:
        //     `let bitrate_kbps = match version { MpegVersion::V1 => tables::BITRATE_V1_L3[bitrate_index], _ => tables::BITRATE_V2_L3[bitrate_index] }`
        //     looks up the bitrate in the MPEG-1 Layer III table for MPEG-1 and in the MPEG-2/2.5
        //     table for both low-rate versions.
        //     `tables::BITRATE_V1_L3[bitrate_index]` indexes a fixed `[u32; 16]` array and yields the
        //     rate in kbps.
        // Why:
        //     The same four-bit index means different rates in the two versions,
        //     so the version selects the table before the lookup.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bitrateKbps = version === "V1" ? tables.BITRATE_V1_L3[bitrateIndex] : tables.BITRATE_V2_L3[bitrateIndex];
        // ```
        let bitrate_kbps = match version {
            MpegVersion::V1 => tables::BITRATE_V1_L3[bitrate_index],
            _ => tables::BITRATE_V2_L3[bitrate_index],
        };

        // What:
        //     `let samplerate_index = ((h >> 10) & 0x3) as usize;` reads the two sample-rate bits
        //     as an array index, using the same mask-and-widen pattern as the bitrate index.
        // Why:
        //     The sample-rate index selects one of the three base rates and is rejected below
        //     when it holds the reserved value 3.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const samplerateIndex = (h >>> 10) & 0x3;
        // ```
        let samplerate_index = ((h >> 10) & 0x3) as usize;
        // What:
        //     `if samplerate_index == 3 { return Err(Error::invalid(...)) }` rejects the reserved
        //     sample-rate index before the table lookup.
        // Why:
        //     Index 3 has no sample rate in the standard and would read the table's zero fallback.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (samplerateIndex === 3) return failure(Error.invalid("mp3 header: reserved sample-rate index"));
        // ```
        if samplerate_index == 3 {
            return Err(Error::invalid("mp3 header: reserved sample-rate index"));
        }
        // What:
        //     `let base = tables::SAMPLE_RATE[samplerate_index];` reads the MPEG-1 base rate
        //     (44100, 48000 or 32000 Hz) for this index.
        // Why:
        //     MPEG-2 halves this base rate and MPEG-2.5 quarters it,
        //     so one table value feeds all three versions.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const base = tables.SAMPLE_RATE[samplerateIndex];
        // ```
        let base = tables::SAMPLE_RATE[samplerate_index];
        // What:
        //     `let sample_rate = match version { ... }` returns `base` for MPEG-1,
        //     `base / 2` for MPEG-2 and `base / 4` for MPEG-2.5.
        //     `base / 2` is integer division on `u32`;
        //     every base rate is divisible by four, so the shifts are exact.
        // Why:
        //     The header stores only the MPEG-1 base index;
        //     the version tells how far the real sample rate is shifted down,
        //     and frame size and playback timing need the resulting rate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sampleRate = version === "V1" ? base : version === "V2" ? base / 2 : base / 4;
        // ```
        let sample_rate = match version {
            MpegVersion::V1 => base,
            MpegVersion::V2 => base / 2,
            MpegVersion::V2_5 => base / 4,
        };

        // What:
        //     `let padding = (h >> 9) & 1 == 1;` reads bit 9 and records whether it is one.
        // Why:
        //     A padded frame carries one extra byte and the frame-size helper adds it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const padding = ((h >>> 9) & 1) === 1;
        // ```
        let padding = (h >> 9) & 1 == 1;
        // What:
        //     `let mode_ext = ((h >> 4) & 0x3) as u8;` extracts the two mode-extension bits
        //     as an unsigned byte for the joint-stereo flags below.
        //     `as u8` narrows the masked two-bit value; its siblings `u16` and `u32` would be wider
        //     than a two-bit code needs.
        // Why:
        //     Joint stereo uses these two bits for mid/side and intensity on/off,
        //     while the other modes ignore them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const modeExt = (h >>> 4) & 0x3;
        // ```
        let mode_ext = ((h >> 4) & 0x3) as u8;
        // What:
        //     `let channel_mode = match (h >> 6) & 0x3 { ... }` maps the two channel-mode bits
        //     to the channel layout enum.
        //     For binary `01` it builds the `ChannelMode::JointStereo` struct variant,
        //     with `ms_stereo` from mode-extension bit 1 (value 2) and `intensity_stereo` from
        //     bit 0 (value 1);
        //     the expression `mode_ext & 0x2 != 0` isolates and tests one bit.
        // Why:
        //     The decoder branches on this enum to choose mono,
        //     stereo or joint-stereo processing,
        //     and the joint-stereo stage needs the two flags from the same header.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const modeBits = (h >>> 6) & 0x3;
        // const channelMode =
        //   modeBits === 0 ? { kind: "Stereo" } :
        //   modeBits === 1 ? { kind: "JointStereo", msStereo: (modeExt & 2) !== 0, intensityStereo: (modeExt & 1) !== 0 } :
        //   modeBits === 2 ? { kind: "DualMono" } :
        //   { kind: "Mono" };
        // ```
        let channel_mode = match (h >> 6) & 0x3 {
            // What: `0b00` is ordinary two-channel stereo.
            // Why: No joint-stereo flags apply to this mode.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 0b00: return { kind: "Stereo" };
            // ```
            0b00 => ChannelMode::Stereo,
            // What: `0b01` is joint stereo, built as a struct variant whose two boolean fields
            // read the mode-extension bits (value 2 is mid/side, value 1 is intensity).
            // Why: The two bits are independent switches that the stereo stage reads separately.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 0b01: return { kind: "JointStereo", msStereo: (modeExt & 0x2) !== 0, intensityStereo: (modeExt & 0x1) !== 0 };
            // ```
            0b01 => ChannelMode::JointStereo {
                ms_stereo: mode_ext & 0x2 != 0,
                intensity_stereo: mode_ext & 0x1 != 0,
            },
            // What: `0b10` is dual mono, two independent mono channels.
            // Why: The layout still has two coded channels but is not stereo.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case 0b10: return { kind: "DualMono" };
            // ```
            0b10 => ChannelMode::DualMono,
            // What: `_` covers binary `11`, the single-channel mono layout.
            // Why: Mono is the only remaining valid two-bit mode value.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // default: return { kind: "Mono" };
            // ```
            _ => ChannelMode::Mono,
        };

        // What:
        //     `return Ok(Self { ... })` constructs the `FrameHeader` value and wraps it in
        //     the success variant `Ok` of `Result`,
        //     which is the function's tail return.
        //     `Self` means `FrameHeader`;
        //     each remaining field is read from its bit position with the same shift-and-mask pattern:
        //     copyright at bit 3,
        //     original at bit 2,
        //     and emphasis in the low two bits.
        // Why:
        //     Every validated field is stored once in the struct so callers read names rather than
        //     repeating bit arithmetic.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return {
        //   version,
        //   crcProtected,
        //   bitrateKbps,
        //   sampleRate,
        //   padding,
        //   channelMode,
        //   copyright: ((h >>> 3) & 1) === 1,
        //   original: ((h >>> 2) & 1) === 1,
        //   emphasis: h & 0x3,
        // };
        // ```
        return Ok(Self {
            version,
            crc_protected,
            bitrate_kbps,
            sample_rate,
            padding,
            channel_mode,
            copyright: (h >> 3) & 1 == 1,
            original: (h >> 2) & 1 == 1,
            emphasis: (h & 0x3) as u8,
        });
    }

    /// What:
    ///     `frame_size(&self)` returns the total frame length in bytes,
    ///     including the four-byte header,
    ///     optional CRC,
    ///     side information and main data.
    ///     The formula is `floor(samples_per_frame / 8 * bitrate / sample_rate) + padding`,
    ///     the Layer III frame-size rule from ISO/IEC 11172-3 and ISO/IEC 13818-3.
    ///     `&self` borrows the header read-only;
    ///     `#[must_use]` warns when the computed length is discarded.
    /// Why:
    ///     The players' file reader walks from one frame to the next with it,
    ///     while it plays and while it looks for a place to seek to
    ///     (`mp3_frames.rs` and `mp3_packet.rs` in `package/audio-decode/core-rust/src`),
    ///     and one method keeps the rounding rule and padding in one place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// frameSize(): number {
    ///   const spf = samplesPerFrame(this.version);
    ///   const rate = Math.max(this.sampleRate, 1);
    ///   const bytes = Math.floor((spf / 8) * (this.bitrateKbps * 1000) / rate);
    ///   return bytes + (this.padding ? 1 : 0);
    /// }
    /// ```
    #[must_use]
    pub fn frame_size(&self) -> usize {
        // What:
        //     `let spf = self.version.samples_per_frame();` reads samples per channel in this frame
        //     (1152 for MPEG-1, 576 for MPEG-2/2.5) from the version helper.
        // Why:
        //     The frame-size formula divides this sample count by eight to get the bytes per bitrate
        //     unit before multiplying by the bitrate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const spf = samplesPerFrame(self.version);
        // ```
        let spf = self.version.samples_per_frame();
        // What:
        //     `let rate = (self.sample_rate as usize).max(1);` converts the `u32` sample rate to
        //     `usize` and clamps it to at least 1 with `max`.
        //     `as usize` widens the rate for the formula's index-width arithmetic.
        //     The clamp keeps the division from ever dividing by zero:
        //     `parse` takes the rate from a table that holds no zero,
        //     but the compiler cannot see that through a public struct,
        //     so without the clamp every call would carry a panic path for division by zero.
        //     `max` compiles to a conditional move instead of a branch.
        // Why:
        //     The file reader asks for the size of every frame it passes,
        //     and a branch-free guard keeps the division path tight while remaining safe.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rate = Math.max(self.sampleRate, 1);
        // ```
        let rate = (self.sample_rate as usize).max(1);
        // What:
        //     `let bytes = (spf / 8) * (self.bitrate_kbps as usize * 1000) / rate;`
        //     computes the frame's byte length without padding.
        //     `spf / 8` is 144 for MPEG-1 and 72 for MPEG-2;
        //     the bitrate is widened to `usize` and multiplied by 1000 to turn kbps into bits per second;
        //     multiplication before division keeps the floor of the result exact.
        // Why:
        //     The standard's frame length is this product divided by the sample rate,
        //     and doing integer multiplication then division preserves the floor rule for every
        //     supported rate and bitrate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bytes = Math.floor((spf / 8) * (self.bitrateKbps * 1000) / rate);
        // ```
        let bytes = (spf / 8) * (self.bitrate_kbps as usize * 1000) / rate;
        // What:
        //     `return bytes + usize::from(self.padding);` adds one when the padding bit is set.
        //     `usize::from(bool)` converts `false` to 0 and `true` to 1 without a cast;
        //     its sibling `as usize` is not allowed on `bool` in Rust.
        // Why:
        //     A padded frame carries one extra slot,
        //     and the explicit conversion keeps the arithmetic in the same `usize` type as `bytes`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return bytes + (self.padding ? 1 : 0);
        // ```
        return bytes + usize::from(self.padding);
    }

    /// What:
    ///     `side_info_len(&self)` returns the side-information length in bytes for this header's
    ///     version and channel count.
    ///     The sizes are the Layer III side-information layouts of ISO/IEC 11172-3 and ISO/IEC 13818-3:
    ///     MPEG-1 stereo 32 bytes and mono 17;
    ///     MPEG-2/2.5 stereo 17 and mono 9.
    ///     `&self` borrows the header read-only;
    ///     `#[must_use]` warns when the length is discarded.
    ///     `usize` is the offset type used to skip the block in the frame;
    ///     its sibling `u8` would need casts when added to header offsets.
    /// Why:
    ///     The decoder and the parent reader find the main data after the header,
    ///     CRC and this block,
    ///     and the length differs by version and channel count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sideInfoLen(): number {
    ///   const stereo = channels(this.channelMode) === 2;
    ///   if (this.version === "V1" && stereo) return 32;
    ///   if ((this.version === "V1" && !stereo) || stereo) return 17;
    ///   return 9;
    /// }
    /// ```
    #[must_use]
    pub fn side_info_len(&self) -> usize {
        // What:
        //     `let stereo = self.channel_mode.channels() == 2;` asks the channel mode for its
        //     channel count and reduces it to a boolean: true for two channels,
        //     false for mono.
        // Why:
        //     The side-information table has one row per channel count,
        //     and the two-channel modes (stereo,
        //     joint stereo and dual mono) share the same lengths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stereo = channels(self.channelMode) === 2;
        // ```
        let stereo = self.channel_mode.channels() == 2;
        // What:
        //     `match (self.version, stereo) { ... }` matches a two-element tuple of the version and
        //     the stereo flag against three patterns, returning the byte length for each row.
        //     `(MpegVersion::V1, true) => return 32` is MPEG-1 stereo;
        //     `(MpegVersion::V1, false) | (_, true) => return 17` is MPEG-1 mono or any low-rate stereo;
        //     `(_, false) => return 9` is low-rate mono.
        //     `|` in a pattern is or-pattern: either alternative matches.
        // Why:
        //     These are the four standard side-information sizes,
        //     and matching both facts at once maps each combination to its size without nested branches.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (self.version === "V1" && stereo) return 32;
        // if ((self.version === "V1" && !stereo) || stereo) return 17;
        // return 9;
        // ```
        match (self.version, stereo) {
            // What: MPEG-1 with two channels uses the 32-byte side-information block.
            // Why: MPEG-1 has two granules and private bits per channel here.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 32;
            // ```
            (MpegVersion::V1, true) => return 32,
            // What: MPEG-1 mono and either MPEG-2/2.5 two-channel layout use 17 bytes.
            // Why: The two cases share the same block length despite different versions.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 17;
            // ```
            (MpegVersion::V1, false) | (_, true) => return 17,
            // What: The remaining case is MPEG-2/2.5 mono, whose side-information block is 9 bytes.
            // Why: The low-rate single-channel layout is the shortest one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 9;
            // ```
            (_, false) => return 9,
        }
    }
}
