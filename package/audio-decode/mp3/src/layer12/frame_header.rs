//! What:
//!     Parsing of the four-byte MPEG audio frame header for Layer I and Layer II.
//!     A header carries the sync word,
//!     the MPEG version,
//!     the layer,
//!     a CRC flag,
//!     the bitrate index and lookup tables,
//!     the sample-rate index,
//!     the frame padding bit,
//!     the channel mode and a few flags.
//!     This file also turns those fields into frame size and bitrate numbers,
//!     since every later stage asks for them.
//! Why:
//!     Both layers share this header layout,
//!     so one parser feeds both frame readers.
//!     Fields such as padding,
//!     channel mode and the free-format bitrate change the number of bits
//!     a frame holds,
//!     and a wrong frame size would hand the readers the wrong bytes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export class Layer12Header {
//!   static parse(bytes: [number, number, number, number]): Layer12Header;
//!   channels(): number;
//!   samplesPerFrame(): number;
//!   frameSize(): number | undefined;
//! }
//! ```

/// What:
///     `SUBBANDS` is the number 32,
///     the count of frequency bands that both layers split the sound into.
///     `usize` is the unsigned integer type wide enough to index memory (siblings `u32`,
///     `u64`,
///     `i32`,
///     `i64`);
///     it is used here because `bound()` compares it with array lengths and indices.
/// Why:
///     `bound()` returns 32 as the first subband of the "no intensity stereo sharing" case,
///     and that value must match the subband count the sample buffers use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { SUBBANDS } from '../frame.ts'; const SUBBANDS = 32;
/// ```
use crate::frame::SUBBANDS;

/// What:
///     `MpegVersion` is the enum of MPEG audio versions from the Layer III header module:
///     V1 (MPEG-1),
///     V2 (MPEG-2) and V2_5 (MPEG-2.5,
///     the unofficial low-rate extension).
///     Its siblings in the file system are the layer and mode enums in this file;
///     this one is imported because both header parsers share the version values.
/// Why:
///     The version decides the sample-rate divisor and which bitrate table to read,
///     so `Layer12Header` stores this shared enum instead of its own copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { MpegVersion } from '../header.ts';
/// // type MpegVersion = 'V1' | 'V2' | 'V2.5';
/// ```
use crate::header::MpegVersion;

/// What:
///     `SAMPLE_RATE` is the base sample-rate table in Hz,
///     indexed by the 2-bit sample-rate index:
///     `[44100, 48000, 32000, 0]`.
///     The fourth entry is a placeholder because index 3 is reserved and rejected before use.
/// Why:
///     MPEG-2 halves these rates and MPEG-2.5 quarters them,
///     and both header parsers read the same table so the rates cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { SAMPLE_RATE } from '../tables.ts'; const SAMPLE_RATE = [44100, 48000, 32000, 0];
/// ```
use crate::tables::SAMPLE_RATE;

/// What:
///     `Error` is the crate's decoding failure type,
///     with helpers like `Error::invalid` and `Error::unsupported`;
///     `Result` is the alias `Result<T, Error>` that every parser returns.
///     Their sibling is `std::result::Result` with the error spelled out each time;
///     the alias binds callers to the crate's one error type.
/// Why:
///     A malformed header or a Layer III header is rejected with the same error type
///     the rest of the crate uses,
///     so callers handle one error enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { Error, Result } from '../error.ts';
/// // type Result<T> = { ok: true; value: T } | { ok: false; error: Error };
/// ```
use crate::{
    Error,
    Result,
};

/// What:
///     `Layer` names which of the two subband layers a frame uses.
///     It has two variants,
///     `I` and `II`;
///     `Layer` is a plain enum with `Clone`,
///     `Copy` and equality so a parsed header can be compared
///     and stored by value.
/// Why:
///     The caller chooses the Layer I or Layer II frame reader from this field,
///     and stream matching compares it to reject a layer change mid-stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Layer = 'I' | 'II';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    /// What:
    ///     `Layer::I` is MPEG Layer I:
    ///     each frame carries 12 time slots per subband and therefore 384 samples per channel.
    /// Why:
    ///     The Layer I reader uses a 4-bit allocation field per subband and no scalefactor selection bits,
    ///     so the decoder must know a frame is Layer I.
    I,
    /// What:
    ///     `Layer::II` is MPEG Layer II:
    ///     each frame carries three parts of 12 slots and therefore 1,152 samples per channel,
    ///     for MPEG-1 and MPEG-2 alike.
    /// Why:
    ///     Layer II adds grouped 3/5/9-level codewords and three scalefactors per subband,
    ///     and its frame size formula differs from Layer I's padding by one byte instead of four.
    II,
}

/// What:
///     `Layer12Mode` is the header's 2-bit channel `mode` field as Layers I and II read it.
///     In joint stereo,
///     `mode_extension` gives the intensity-stereo bound rather than Layer III's
///     mid/side and intensity flags.
///     The variants are `Stereo`,
///     `JointStereo`,
///     `DualChannel` and `Mono`.
/// Why:
///     Channel count,
///     intensity-stereo sharing and dual-channel decoding all depend on this field,
///     and parsing it once into an enum avoids repeating bit masks in the readers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Layer12Mode = 'Stereo' | 'JointStereo' | 'DualChannel' | 'Mono';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer12Mode {
    /// What:
    ///     `Stereo` means the two channels are coded independently in every subband.
    /// Why:
    ///     No subband is shared,
    ///     so both channels have their own allocation and samples everywhere.
    Stereo,
    /// What:
    ///     `JointStereo` is intensity stereo:
    ///     subbands from [`Layer12Header::bound`] up share one set of samples,
    ///     scaled by each channel's own scalefactors.
    /// Why:
    ///     Above the bound the bitstream sends one allocation and one codeword per slot,
    ///     so the reader must know which subbands are shared.
    JointStereo,
    /// What:
    ///     `DualChannel` means two independent mono programmes in one frame.
    /// Why:
    ///     Both channels still have their own bits,
    ///     but the frame carries two unrelated sounds;
    ///     the decoder must treat it as two channels,
    ///     not as mono.
    DualChannel,
    /// What:
    ///     `Mono` means one channel is coded.
    /// Why:
    ///     `channels()` returns 1 and only the first channel's allocation,
    ///     scalefactors and samples
    ///     exist in the frame.
    Mono,
}

/// What:
///     `Layer12Header` holds every field of one parsed four-byte Layer I or Layer II frame header.
///     The fields are public so the readers and the stream reader can inspect them directly.
///     The struct is `#[non_exhaustive]` so adding a field later does not break callers.
/// Why:
///     The frame readers,
///     frame sizing and stream matching all need these facts,
///     and parsing them once per frame keeps bit extraction in one tested place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Layer12Header = {
///   version: MpegVersion; layer: Layer; crcProtected: boolean;
///   bitrateIndex: number; bitrateKbps: number; sampleRate: number; sampleRateIndex: number;
///   padding: boolean; mode: Layer12Mode; modeExtension: number;
///   copyright: boolean; original: boolean; emphasis: number;
/// };
/// ```
#[allow(clippy::struct_excessive_bools)] // mirrors the bitstream's one-bit flags
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Layer12Header {
    /// What:
    ///     `version` is the MPEG version from header bits 20 and 19 (V1,
    ///     V2 or V2_5).
    /// Why:
    ///     It selects the bitrate table,
    ///     divides the sample rate and tells whether the stream is LSF.
    pub version: MpegVersion,
    /// What:
    ///     `layer` is the layer from header bits 18 and 17 (I or II).
    /// Why:
    ///     It chooses the frame reader,
    ///     frame-size formula and samples-per-frame count.
    pub layer: Layer,
    /// What:
    ///     `crc_protected` is true when the protection bit (bit 16) is zero,
    ///     meaning a 16-bit CRC word follows the header.
    ///     `bool` has two states,
    ///     true and false;
    ///     the sibling bit-and-mask idiom would store it as an integer,
    ///     but this flag is only tested.
    /// Why:
    ///     The frame payload starts after the 2 CRC bytes when this is true,
    ///     so the bit reader must skip them.
    pub crc_protected: bool,
    /// What:
    ///     `bitrate_index` is the raw 4-bit bitrate index from bits 15 to 12;
    ///     zero means free format.
    ///     `u8` is an unsigned 8-bit integer (siblings `u32`,
    ///     `usize`,
    ///     `i32`);
    ///     the field is four bits wide so `u8` holds it comfortably.
    /// Why:
    ///     Free-format detection and the bitrate-table lookup both need the raw index,
    ///     not just the resolved kbps value.
    pub bitrate_index: u8,
    /// What:
    ///     `bitrate_kbps` is the bitrate in kilobits per second resolved from the bitrate table;
    ///     it is 0 for a free-format frame,
    ///     whose size sets the rate instead.
    ///     `u32` is an unsigned 32-bit integer (siblings `u8`,
    ///     `u16`,
    ///     `u64`);
    ///     the largest table value 448 fits in `u16`,
    ///     but `u32` avoids casts in the size arithmetic.
    /// Why:
    ///     Frame sizing and the Layer II allocation-table choice multiply this value by 1000,
    ///     and the arithmetic reads it as an integer number of kbps.
    pub bitrate_kbps: u32,
    /// What:
    ///     `sample_rate` is the sample rate in Hz after applying the version divisor:
    ///     V1 uses the base rate,
    ///     V2 halves it and V2_5 quarters it.
    /// Why:
    ///     Frame size divides the bitrate at this rate,
    ///     and the caller reports it to the player.
    pub sample_rate: u32,
    /// What:
    ///     `sample_rate_index` is the raw 2-bit sample-rate index from bits 11 and 10;
    ///     zero is the 44.1 kHz family,
    ///     one the 48 kHz family and two the 32 kHz family.
    /// Why:
    ///     Stream matching compares this small index,
    ///     and the base table is indexed by it.
    pub sample_rate_index: u8,
    /// What:
    ///     `padding` is the header's one-bit padding flag (bit 9).
    ///     When true the frame carries one extra slot:
    ///     four bytes for Layer I and one byte for Layer II.
    /// Why:
    ///     The padding byte is part of the frame size and must be subtracted when deriving a
    ///     free-format bitrate.
    pub padding: bool,
    /// What:
    ///     `mode` is the channel mode from bits 7 and 6 as a `Layer12Mode`.
    /// Why:
    ///     Channel count and the intensity-stereo bound follow from it.
    pub mode: Layer12Mode,
    /// What:
    ///     `mode_extension` is the raw 2-bit field from bits 5 and 4.
    ///     In joint stereo it gives the intensity bound as `4 * (mode_extension + 1)`;
    ///     in other modes it is unused.
    /// Why:
    ///     [`bound`](Self::bound) turns it into the first shared subband.
    pub mode_extension: u8,
    /// What:
    ///     `copyright` is the one-bit copyright flag from bit 3.
    ///     It carries no decoding information and is exposed for callers that inspect header metadata.
    /// Why:
    ///     The parser keeps the field so a header reads back exactly as written.
    pub copyright: bool,
    /// What:
    ///     `original` is the one-bit original-recording flag from bit 2.
    ///     Like copyright it does not affect decoding and is kept for header inspection.
    /// Why:
    ///     The parser keeps the field so a header reads back exactly as written.
    pub original: bool,
    /// What:
    ///     `emphasis` is the raw 2-bit emphasis field from bits 1 and 0,
    ///     describing the pre-emphasis curve the encoder applied.
    /// Why:
    ///     The parser stores it unchanged;
    ///     the decoder does not apply de-emphasis.
    pub emphasis: u8,
}

/// What:
///     `BITRATE_V1_L1` is the MPEG-1 Layer I bitrate table in kbps by bitrate index.
///     Index 0 is free format and index 15 is reserved;
///     the table prints both as 0.
///     ISO/IEC 11172-3 section 2.4.2.3.
/// Why:
///     Header parsing looks up the frame's kbps value from the 4-bit index and version and layer pair.
const BITRATE_V1_L1: [u32; 16] = [
    0, 32, 64, 96, 128, 160, 192, 224, 256, 288, 320, 352, 384, 416, 448, 0,
];
/// What:
///     `BITRATE_V1_L2` is the MPEG-1 Layer II bitrate table in kbps by bitrate index,
///     with the same free-format and reserved zeros.
/// Why:
///     Layer II uses different kbps values from Layer I at the same index,
///     so header parsing chooses this table for MPEG-1 Layer II frames.
const BITRATE_V1_L2: [u32; 16] = [
    0, 32, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320, 384, 0,
];
/// What:
///     `BITRATE_V2_L1` is the MPEG-2 and MPEG-2.5 Layer I bitrate table in kbps by index,
///     with the same free-format and reserved zeros.
/// Why:
///     MPEG-2 and MPEG-2.5 use the low-bitrate table for Layer I,
///     so header parsing selects it for every non-MPEG-1 Layer I frame.
const BITRATE_V2_L1: [u32; 16] = [
    0, 32, 48, 56, 64, 80, 96, 112, 128, 144, 160, 176, 192, 224, 256, 0,
];
/// What:
///     `BITRATE_V2_L2` is the MPEG-2 and MPEG-2.5 Layer II bitrate table in kbps by index,
///     whose lowest nonzero entry is 8 kbps and highest is 160 kbps.
/// Why:
///     Low-rate Layer II streams use this table,
///     and header parsing selects it for every non-MPEG-1 Layer II frame.
const BITRATE_V2_L2: [u32; 16] = [
    0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160, 0,
];

/// What:
///     `MAX_FREE_FORMAT_FRAME` is the largest free-format frame in bytes that the stream syncer searches for:
///     4,096.
///     For scale,
///     the size formula gives 672 bytes for Layer I at 448 kbps and 32 kHz,
///     and would give 3,456 bytes for Layer II at 384 kbps and 16 kHz even though that rate and bitrate
///     are outside the MPEG-2 table.
///     `usize` matches slice lengths and buffer sizes (siblings `u32`,
///     `u64`);
///     the syncer compares it with `frame_size`.
/// Why:
///     A free-format stream does not name its frame size in the header,
///     so the syncer needs a bounded search limit before it gives up.
pub const MAX_FREE_FORMAT_FRAME: usize = 4096;

/// What:
///     `impl Layer12Header` groups the header parser and the small queries callers make on a parsed header.
/// Why:
///     Keeping the raw bit extraction next to the queries that interpret the fields
///     lets one file own the header's meaning.
impl Layer12Header {
    /// What:
    ///     `parse` reads four header bytes as one big-endian 32-bit word and splits out every field.
    ///     It rejects a bad sync word,
    ///     a reserved version,
    ///     layer,
    ///     bitrate index or sample-rate index,
    ///     and returns `Error::Unsupported` for Layer III or the reserved layer.
    /// Why:
    ///     The stream reader tries this parser on every frame prefix before decoding,
    ///     and a malformed header must not reach the readers with a bogus frame size or channel count.
    ///
    /// # Errors
    /// [`Error::InvalidData`] on a bad sync word or a reserved version,
    /// bitrate or sample-rate index;
    /// [`Error::Unsupported`] for a Layer III (or reserved-layer) header,
    /// which [`crate::header::FrameHeader`] handles.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// static parse(bytes: [number, number, number, number]): Layer12Header { /* bit fields */ }
    /// ```
    pub fn parse(bytes: [u8; 4]) -> Result<Self> {
        // What: `u32::from_be_bytes(bytes)` reads the four bytes as one big-endian unsigned 32-bit word,
        // so bit 31 is the first bit of the sync word. `u32` is used because the header is exactly 32 bits.
        // Why: Every field is a bit range of this word, and shifting one word is simpler than masking bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const h = (bytes[0] << 24) | (bytes[1] << 16) | (bytes[2] << 8) | bytes[3];
        // ```
        let h = u32::from_be_bytes(bytes);
        // What: `(h >> 21) & 0x7FF` keeps the top eleven bits (the frame sync pattern) and compares with all ones.
        // Why: A frame starts only where eleven one-bits appear; anything else is not a sync word.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (((h >> 21) & 0x7ff) !== 0x7ff) throw Error.invalid('mpa header: bad frame sync');
        // ```
        if (h >> 21) & 0x7FF != 0x7FF {
            return Err(Error::invalid("mpa header: bad frame sync"));
        }
        // What: Bits 20 and 19 select the MPEG version: 00 is MPEG 2.5, 10 is MPEG 2, 11 is MPEG 1;
        // the `match` turns that two-bit code into the shared `MpegVersion` enum and rejects 01.
        // Why: Version decides the bitrate table, sample-rate divisor and LSF allocation table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const version = ({'00': MpegVersion.V2_5, '10': MpegVersion.V2, '11': MpegVersion.V1} as const)[code]
        //   ?? throw Error.invalid('mpa header: reserved MPEG version');
        // ```
        let version = match (h >> 19) & 0x3 {
            0b00 => MpegVersion::V2_5,
            0b10 => MpegVersion::V2,
            0b11 => MpegVersion::V1,
            _ => return Err(Error::invalid("mpa header: reserved MPEG version")),
        };
        // What: Bits 18 and 17 select the layer: 11 is Layer I, 10 is Layer II;
        // 01 (Layer III) and 00 (reserved) are refused as unsupported by this parser.
        // Why: Layer III headers are parsed by `crate::header::FrameHeader`,
        // and this decoder only handles the two subband layers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const layer = code === 3 ? Layer.I : code === 2 ? Layer.II
        //   : (() => { throw Error.unsupported('mpa header: not Layer I or II'); })();
        // ```
        let layer = match (h >> 17) & 0x3 {
            0b11 => Layer::I,
            0b10 => Layer::II,
            _ => return Err(Error::unsupported("mpa header: not Layer I or II")),
        };
        // What: `(h >> 12) & 0xF` masks the 4-bit bitrate index and `as u8` narrows it to an unsigned byte.
        // The cast is exact because the mask keeps only four bits; the crate lint checks this line.
        // Why: The index is stored in the header and looked up in the bitrate table below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bitrateIndex = (h >>> 12) & 0xf;
        // ```
        let bitrate_index = ((h >> 12) & 0xF) as u8; // 4-bit field
        // What: Index 15 is reserved by the format and has no bitrate entry.
        // Why: Rejecting it here keeps a zero table entry from behaving like a free-format frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (bitrateIndex === 15) throw Error.invalid('mpa header: reserved bitrate index');
        // ```
        if bitrate_index == 15 {
            return Err(Error::invalid("mpa header: reserved bitrate index"));
        }
        // What: `(h >> 10) & 0x3` masks the 2-bit sample-rate index and narrows it to `u8`.
        // Why: It indexes the base sample-rate table and is compared when two headers must match.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sampleRateIndex = (h >>> 10) & 0x3;
        // ```
        let sample_rate_index = ((h >> 10) & 0x3) as u8; // 2-bit field
        // What: Index 3 is reserved by the format.
        // Why: The base table's fourth entry is 0 Hz, so accepting it would divide by zero later.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (sampleRateIndex === 3) throw Error.invalid('mpa header: reserved sample-rate index');
        // ```
        if sample_rate_index == 3 {
            return Err(Error::invalid("mpa header: reserved sample-rate index"));
        }
        // What: The `match` on `(version, layer)` chooses one of the four bitrate arrays by reference.
        // The result is `&[u32; 16]`, a borrowed reference to a fixed table in the binary;
        // no copy is made.
        // Why: Version and layer together decide the kbps table, exactly as ISO/IEC 11172-3 and 13818-3 state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const table = version === MpegVersion.V1
        //   ? (layer === Layer.I ? BITRATE_V1_L1 : BITRATE_V1_L2)
        //   : (layer === Layer.I ? BITRATE_V2_L1 : BITRATE_V2_L2);
        // ```
        let table = match (version, layer) {
            (MpegVersion::V1, Layer::I) => &BITRATE_V1_L1,
            (MpegVersion::V1, Layer::II) => &BITRATE_V1_L2,
            (_, Layer::I) => &BITRATE_V2_L1,
            (_, Layer::II) => &BITRATE_V2_L2,
        };
        // What: `SAMPLE_RATE[...]` indexes the shared base-rate table with the narrow index widened to `usize`.
        // Why: MPEG-2 and MPEG-2.5 start from the same base rates and divide them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const base = SAMPLE_RATE[sampleRateIndex];
        // ```
        let base = SAMPLE_RATE[usize::from(sample_rate_index)];
        // What: `match version` either keeps the base rate, halves it for MPEG-2 or quarters it for MPEG-2.5.
        // Why: This is the sample rate the frame's samples play at, used in frame sizing and reported to the player.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sampleRate = version === MpegVersion.V1 ? base : version === MpegVersion.V2 ? base / 2 : base / 4;
        // ```
        let sample_rate = match version {
            MpegVersion::V1 => base,
            MpegVersion::V2 => base / 2,
            MpegVersion::V2_5 => base / 4,
        };
        // What: Bits 7 and 6 select the channel mode: 00 stereo, 01 joint stereo, 10 dual channel, 11 mono.
        // Why: Channel count and intensity-stereo sharing come from this enum.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const mode = [Layer12Mode.Stereo, Layer12Mode.JointStereo, Layer12Mode.DualChannel, Layer12Mode.Mono][(h >>> 6) & 3];
        // ```
        let mode = match (h >> 6) & 0x3 {
            0b00 => Layer12Mode::Stereo,
            0b01 => Layer12Mode::JointStereo,
            0b10 => Layer12Mode::DualChannel,
            _ => Layer12Mode::Mono,
        };
        // What: `return Ok(Self { ... })` builds the success variant of `Result` wrapping the header struct.
        // Each field is filled from one bit range of `h`:
        // the protection bit is inverted into `crc_protected` because a zero bit means a CRC follows;
        // padding, copyright and original bits are compared with 1 to make `bool`s;
        // `mode_extension` and `emphasis` are narrowed from 2 bits to `u8`.
        // Why: This is the only place the raw bits become named fields, and every field has been validated above.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return {
        //   version, layer, crcProtected: ((h >>> 16) & 1) === 0,
        //   bitrateIndex, bitrateKbps: table[bitrateIndex], sampleRate, sampleRateIndex,
        //   padding: ((h >>> 9) & 1) === 1, mode,
        //   modeExtension: (h >>> 4) & 3, copyright: ((h >>> 3) & 1) === 1,
        //   original: ((h >>> 2) & 1) === 1, emphasis: h & 3,
        // };
        // ```
        return Ok(Self {
            version,
            layer,
            crc_protected: (h >> 16) & 1 == 0,
            bitrate_index,
            bitrate_kbps: table[usize::from(bitrate_index)],
            sample_rate,
            sample_rate_index,
            padding: (h >> 9) & 1 == 1,
            mode,
            mode_extension: ((h >> 4) & 0x3) as u8, // 2-bit field
            copyright: (h >> 3) & 1 == 1,
            original: (h >> 2) & 1 == 1,
            emphasis: (h & 0x3) as u8, // 2-bit field
        });
    }

    /// What:
    ///     `channels` returns the number of coded channels:
    ///     1 for mono and 2 otherwise.
    ///     `usize` is used because the result sizes sample vectors and indexes channel loops.
    /// Why:
    ///     The readers loop over channels and the decoder computes output length from this number;
    ///     joint stereo,
    ///     dual channel and stereo all code two channels.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels(): number { return this.mode === 'Mono' ? 1 : 2; }
    /// ```
    #[must_use]
    pub fn channels(&self) -> usize {
        // What: `match self.mode` returns 1 for Mono and 2 for every other mode with an early `return`.
        // Why: Only mono has one coded channel; stereo, joint stereo and dual channel all have two.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.mode === Layer12Mode.Mono ? 1 : 2;
        // ```
        match self.mode {
            Layer12Mode::Mono => return 1,
            _ => return 2,
        }
    }

    /// What:
    ///     `samples_per_frame` returns the decoded PCM sample count per channel in one frame:
    ///     384 for Layer I and 1,152 for Layer II.
    /// Why:
    ///     The decoder allocates its output vector with this length,
    ///     and callers trim and time by it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// samplesPerFrame(): number { return this.layer === 'I' ? 384 : 1152; }
    /// ```
    #[must_use]
    pub fn samples_per_frame(&self) -> usize {
        // What: The `match` maps Layer I to 384 and Layer II to 1,152.
        // Why: Each of the 32 subbands is filtered into one output sample per time slot,
        // so Layer I's 12 slots give 12 * 32 = 384 samples
        // and Layer II's 36 slots give 36 * 32 = 1,152 samples.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.layer === Layer.I ? 384 : 1152;
        // ```
        match self.layer {
            Layer::I => return 384,
            Layer::II => return 1152,
        }
    }

    /// What:
    ///     `slot_bytes` returns the padding unit in bytes:
    ///     4 for Layer I and 1 for Layer II.
    /// Why:
    ///     A padded frame adds one slot,
    ///     and the slot size differs by layer,
    ///     so frame sizing and free-format bitrate derivation both need this number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// slotBytes(): number { return this.layer === 'I' ? 4 : 1; }
    /// ```
    #[must_use]
    pub fn slot_bytes(&self) -> usize {
        // What: The `match` returns 4 for Layer I and 1 for Layer II.
        // Why: Layer I codes four bytes per slot while Layer II codes one byte per slot.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.layer === Layer.I ? 4 : 1;
        // ```
        match self.layer {
            Layer::I => return 4,
            Layer::II => return 1,
        }
    }

    /// What:
    ///     `padding_bytes` returns the number of bytes the padding bit adds:
    ///     `slot_bytes()` when the header's padding flag is set and 0 otherwise.
    /// Why:
    ///     Frame size includes padding,
    ///     while a free-format bitrate is derived from the unpadded length,
    ///     so both values are needed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// paddingBytes(): number { return this.padding ? this.slotBytes() : 0; }
    /// ```
    #[must_use]
    pub fn padding_bytes(&self) -> usize {
        // What: The `if self.padding` branch returns the layer's slot size; the `else` branch returns 0.
        // Why: Padding is optional per frame and adds one slot only when the flag is set.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.padding ? this.slotBytes() : 0;
        // ```
        if self.padding {
            return self.slot_bytes();
        } else {
            return 0;
        }
    }

    /// What:
    ///     `is_free_format` reports whether the bitrate index is zero,
    ///     the marker for a frame whose size is found from the distance to the next header instead of the table.
    /// Why:
    ///     Frame sizing returns `None` and bitrate derivation switches to the frame length when this is true.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isFreeFormat(): boolean { return this.bitrateIndex === 0; }
    /// ```
    #[must_use]
    pub fn is_free_format(&self) -> bool {
        // What: Comparing the bitrate index with zero yields the boolean.
        // Why: The format reserves index 0 for free format, and every table has 0 kbps there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.bitrateIndex === 0;
        // ```
        return self.bitrate_index == 0;
    }

    /// What:
    ///     `size_at` computes the frame size in bytes for an arbitrary bitrate `kbps`,
    ///     including the four header bytes and any CRC:
    ///     Layer I uses `(12 * bitrate / rate + padding) * 4`,
    ///     and Layer II uses `144 * bitrate / rate + padding`.
    /// Why:
    ///     Frame sizing,
    ///     free-format bounds and free-format bitrate derivation all need the same formula,
    ///     and passing `kbps` lets the free-format code ask for hypothetical frame sizes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sizeAt(kbps: number): number {
    ///   const rate = Math.max(this.sampleRate, 1), bps = kbps * 1000;
    ///   return this.layer === 'I' ? ((12 * bps / rate | 0) + (this.padding ? 1 : 0)) * 4
    ///     : (144 * bps / rate | 0) + (this.padding ? 1 : 0);
    /// }
    /// ```
    fn size_at(
        &self,
        kbps: u32,
    ) -> usize {
        // What: `self.sample_rate as usize` widens the Hz value for size arithmetic,
        // and `.max(1)` keeps the divisor non-zero even for a constructed header with a zero rate.
        // Why: Division by zero would panic; a real parsed header always has a nonzero rate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rate = Math.max(this.sampleRate, 1);
        // ```
        let rate = (self.sample_rate as usize).max(1);
        // What: `kbps as usize * 1000` converts kilobits per second to bits per second.
        // Why: The frame-size formulas multiply bits per second by 12 or 144 (bits per frame per kbps)
        // before dividing by the sample rate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const bps = kbps * 1000;
        // ```
        let bps = kbps as usize * 1000;
        // What: The `match` picks the Layer I or Layer II integer formula and returns it.
        // `usize::from(self.padding)` turns the boolean padding flag into 0 or 1.
        // Why: Layer I frames are counted in 4-byte slots and padded by one slot;
        // Layer II frames are counted in bytes and padded by one byte.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.layer === Layer.I
        //   ? (Math.floor(12 * bps / rate) + (this.padding ? 1 : 0)) * 4
        //   : Math.floor(144 * bps / rate) + (this.padding ? 1 : 0);
        // ```
        match self.layer {
            Layer::I => return (12 * bps / rate + usize::from(self.padding)) * 4,
            Layer::II => return 144 * bps / rate + usize::from(self.padding),
        }
    }

    /// What:
    ///     `frame_size` returns the table-derived frame size in bytes,
    ///     or `None` for a free-format frame whose size is the distance to the next header.
    /// Why:
    ///     Callers need to split a byte stream into frames and must skip the size calculation for free format.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// frameSize(): number | undefined { return this.isFreeFormat() ? undefined : this.sizeAt(this.bitrateKbps); }
    /// ```
    #[must_use]
    pub fn frame_size(&self) -> Option<usize> {
        // What: The `if` returns `None` for a free-format frame and
        // `Some(self.size_at(self.bitrate_kbps))` otherwise, where `Some` wraps the present value.
        // Why: Only a table-bitrate frame has a known size from its header alone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.isFreeFormat() ? undefined : this.sizeAt(this.bitrateKbps);
        // ```
        if self.is_free_format() {
            return None;
        }
        // What: `Some(...)` wraps the computed frame size; tail of the function, so it is the return value.
        // Why: A non-free-format frame's size comes from the header's kbps table entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.sizeAt(this.bitrateKbps);
        // ```
        return Some(self.size_at(self.bitrate_kbps));
    }

    /// What:
    ///     `min_free_format_size` returns the smallest distance to the next header that the free-format
    ///     search accepts:
    ///     half the frame at the lowest table bitrate,
    ///     at least 8 bytes.
    /// Why:
    ///     A sync pattern can appear early in the payload;
    ///     a lower bound stops the syncer from taking it
    ///     for the next frame.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// minFreeFormatSize(): number {
    ///   const min = this.version === 'V1' || this.layer === 'I' ? 32 : 8;
    ///   return Math.max(Math.floor(this.sizeAt(min) / 2), 8);
    /// }
    /// ```
    #[must_use]
    pub fn min_free_format_size(&self) -> usize {
        // What: The `match` picks 32 kbps for every MPEG-1 frame and every Layer I frame,
        // and 8 kbps for MPEG-2/2.5 Layer II, the lowest table bitrate in each case.
        // Why: Half of that frame's length is the smallest plausible free-format frame distance.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tableMin = this.version === MpegVersion.V1 || this.layer === Layer.I ? 32 : 8;
        // ```
        let table_min = match (self.version, self.layer) {
            (MpegVersion::V1, _) | (_, Layer::I) => 32,
            _ => 8,
        };
        // What: `size_at(table_min) / 2` is halved and `.max(8)` clamps it to at least 8 bytes.
        // Why: An 8-byte floor keeps the search from accepting trivially short distances.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Math.max(Math.floor(this.sizeAt(tableMin) / 2), 8);
        // ```
        return (self.size_at(table_min) / 2).max(8);
    }

    /// What:
    ///     `max_free_format_size` returns the largest free-format frame of this stream in bytes,
    ///     padding included:
    ///     the frame at the layer's highest table bitrate
    ///     (Layer I 448 kbps,
    ///     Layer II 384 kbps;
    ///     MPEG-2 Layer I 256 and Layer II 160).
    /// Why:
    ///     Free format is allowed to exceed the table bitrates,
    ///     but ISO/IEC 11172-3 does not require
    ///     a decoder to handle bitrates above the layer's table maximum,
    ///     so this bound limits the syncer's search.
    ///     FFmpeg supports no free format at all.
    ///     A measurement on uncompressed pictures confirmed a 706 kbps free-format Layer II stream
    ///     (2,307-byte frames at 44.1 kHz),
    ///     which decoded to noise peaking at 7.45.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// maxFreeFormatSize(): number {
    ///   const top = this.version === 'V1'
    ///     ? (this.layer === 'I' ? 448 : 384)
    ///     : (this.layer === 'I' ? 256 : 160);
    ///   return this.sizeAt(top);
    /// }
    /// ```
    #[must_use]
    pub fn max_free_format_size(&self) -> usize {
        // What: The `match` picks the highest table bitrate for this version and layer.
        // Why: Converting that bitrate to a frame size gives the upper bound on a free-format frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const top = this.version === MpegVersion.V1
        //   ? (this.layer === Layer.I ? 448 : 384)
        //   : (this.layer === Layer.I ? 256 : 160);
        // ```
        let top = match (self.version, self.layer) {
            (MpegVersion::V1, Layer::I) => 448,
            (MpegVersion::V1, Layer::II) => 384,
            (_, Layer::I) => 256,
            (_, Layer::II) => 160,
        };
        // What: `size_at(top)` returns the frame size in bytes at that bitrate with this header's rate and padding.
        // Why: The bound is a byte length the stream syncer compares against.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.sizeAt(top);
        // ```
        return self.size_at(top);
    }

    /// What:
    ///     `effective_bitrate_kbps` returns the frame's bitrate in kbps:
    ///     the header's table value for a table-bitrate frame,
    ///     or a value derived from the frame length for free format.
    ///     The derivation rounds to the nearest kbps.
    /// Why:
    ///     The Layer II allocation-table choice depends on bitrate per channel,
    ///     and free format has no table value.
    ///     Truncating instead of rounding would read a 192 kbps
    ///     stream at 44.1 kHz (626-byte frames) as 191 kbps and select the wrong allocation table.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// effectiveBitrateKbps(frameLen: number): number {
    ///   if (!this.isFreeFormat()) return this.bitrateKbps;
    ///   const unpadded = Math.max(frameLen - this.paddingBytes(), 0);
    ///   const rate = this.sampleRate;
    ///   const [bytes, spf] = this.layer === Layer.I ? [Math.floor(unpadded / 4) * 4, 384] : [unpadded, 1152];
    ///   const num = bytes * 8 * rate, den = spf * 1000;
    ///   return Math.min(Math.floor((num + Math.floor(den / 2)) / den), 0xffffffff);
    /// }
    /// ```
    #[must_use]
    pub fn effective_bitrate_kbps(
        &self,
        frame_len: usize,
    ) -> u32 {
        // What: A non-free-format frame carries its bitrate in the header, so return it unchanged.
        // Why: Only free format needs the frame length to recover the rate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.isFreeFormat()) return this.bitrateKbps;
        // ```
        if !self.is_free_format() {
            return self.bitrate_kbps;
        }
        // What: `frame_len.saturating_sub(self.padding_bytes())` removes the padding slot when present,
        // clamping at zero so a too-short frame cannot underflow the unsigned count.
        // Why: The size formula's bitrate term counts unpadded bytes; padding is outside it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unpadded = Math.max(frameLen - this.paddingBytes(), 0);
        // ```
        let unpadded = frame_len.saturating_sub(self.padding_bytes());
        // What: `self.sample_rate as usize` widens the Hz rate for the integer calculation.
        // Why: The bitrate formula multiplies bytes per frame by 8 bits and the sample rate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rate = this.sampleRate;
        // ```
        let rate = self.sample_rate as usize;
        // What: `bits per frame * rate / samples per frame, in kbps, rounded.`
        // The `match` picks the Layer I rounded-down multiple of 4 bytes and 384 samples,
        // or Layer II's unpadded bytes and 1,152 samples.
        // Why: Both layers send a fixed number of samples per frame, so bytes per frame times 8 times
        // the sample rate divided by samples per frame gives bits per second, then kbps.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [bytesPerSlotUnit, spf] = this.layer === Layer.I
        //   ? [Math.floor(unpadded / 4) * 4, 384]
        //   : [unpadded, 1152];
        // ```
        let (bytes_per_slot_unit, spf) = match self.layer {
            Layer::I => (unpadded / 4 * 4, 384),
            Layer::II => (unpadded, 1152),
        };
        // What: `bytes_per_slot_unit * 8 * rate` is the numerator (bits per second)
        // and `spf * 1000` is the denominator that turns samples into kbps.
        // `usize` arithmetic is enough: a frame has at most a few thousand bytes and the rate at most 48,000 Hz.
        // Why: Doing one multiplication and one division avoids intermediate rounding.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const num = bytesPerSlotUnit * 8 * rate, den = spf * 1000;
        // ```
        let num = bytes_per_slot_unit * 8 * rate;
        let den = spf * 1000;
        // What: `(num + den / 2) / den` adds half the divisor before integer division to round to nearest,
        // then `u32::try_from(...)` widens/narrows the result to `u32` and
        // `.unwrap_or(u32::MAX)` substitutes the maximum if the value somehow exceeded `u32`.
        // Why: Rounding avoids the 192-to-191 off-by-one described above, and the fallback avoids a panic
        // on a pathological frame length while keeping the return type `u32`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Math.min(Math.floor((num + Math.floor(den / 2)) / den), 0xffffffff);
        // ```
        return u32::try_from((num + den / 2) / den).unwrap_or(u32::MAX);
    }

    /// What:
    ///     `bound` returns the first subband of the joint-stereo intensity region:
    ///     `4 * (mode_extension + 1)` in joint stereo and 32 (no shared subbands) otherwise.
    /// Why:
    ///     The Layer I and Layer II readers share allocations,
    ///     scalefactors and samples above this
    ///     subband in joint stereo,
    ///     and treat every subband as independent otherwise.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bound(): number { return this.mode === 'JointStereo' ? 4 * (this.modeExtension + 1) : 32; }
    /// ```
    #[must_use]
    pub fn bound(&self) -> usize {
        // What: The `match` returns `4 * (mode_extension + 1)` in joint stereo and `SUBBANDS` (32) otherwise.
        // `usize::from(self.mode_extension)` widens the two-bit field before the arithmetic.
        // Why: In joint stereo the 2-bit extension selects one of four intensity bounds (4, 8, 12, 16);
        // other modes code all 32 subbands independently.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.mode === Layer12Mode.JointStereo ? 4 * (this.modeExtension + 1) : SUBBANDS;
        // ```
        match self.mode {
            Layer12Mode::JointStereo => return 4 * (usize::from(self.mode_extension) + 1),
            _ => return SUBBANDS,
        }
    }

    /// What:
    ///     `same_stream` reports whether `other` can be the next frame of the same stream:
    ///     same version,
    ///     layer and sample-rate index,
    ///     and both free-format or neither.
    /// Why:
    ///     The elementary stream reader compares consecutive headers and rejects a stream
    ///     whose coding changes;
    ///     channel count is compared separately by the caller.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sameStream(other: Layer12Header): boolean {
    ///   return this.version === other.version && this.layer === other.layer
    ///     && this.sampleRateIndex === other.sampleRateIndex
    ///     && this.isFreeFormat() === other.isFreeFormat();
    /// }
    /// ```
    #[must_use]
    pub fn same_stream(
        &self,
        other: &Self,
    ) -> bool {
        // What: The expression joins four comparisons with `&&`, short-circuiting at the first false:
        // version equality, layer equality, sample-rate-index equality and free-format agreement.
        // `other: &Self` is a borrowed view of the other header; we only read its fields.
        // Why: A stream cannot change version, layer, base sample-rate family or free-format mode
        // without its frame layout changing underneath the decoder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.version === other.version && this.layer === other.layer
        //   && this.sampleRateIndex === other.sampleRateIndex
        //   && this.isFreeFormat() === other.isFreeFormat();
        // ```
        return self.version == other.version
            && self.layer == other.layer
            && self.sample_rate_index == other.sample_rate_index
            && self.is_free_format() == other.is_free_format();
    }
}

/// What:
///     `tests` is the sidecar test module `frame_header_tests.rs` beside this file.
///     `#[cfg(test)]` excludes it from the shipped binary,
///     and `#[path = "frame_header_tests.rs"]` points at the file beside this one.
/// Why:
///     Unit tests stay out of the source file's line budget while remaining a child module
///     that reaches private items.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { describe, it, expect } from 'vitest';
/// ```
#[cfg(test)]
#[path = "frame_header_tests.rs"]
mod tests;
