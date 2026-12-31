// Monochromatic: Layer I decodes allocated bands and uses four-way synthesis.
// Monochromatic: Layer II uses the same optimized AArch64 synthesis as Layer III.
//! What:
//!     Decoding of MPEG-1 and MPEG-2 Audio Layer I and Layer II,
//!     the older kinds of MPEG audio (`.mp1` and `.mp2`,
//!     the second used by digital radio).
//!     Both split the sound into 32 frequency bands called subbands,
//!     store a small quantized number for every subband at every time slot,
//!     and send a few scalefactors that set each band's loudness.
//!     A Layer I frame carries 12 time slots per subband (12 * 32 = 384 output samples per channel);
//!     a Layer II frame carries three parts of 12 slots (36 * 32 = 1,152 output samples per channel).
//!     Neither layer uses Huffman coding,
//!     an inverse cosine transform or a bit reservoir,
//!     so every frame decodes on its own and a damaged frame costs only itself.
//! Why:
//!     `package/audio-decode/core-rust/src/elementary.rs` and `package/audio-decode/core-rust/src/mp3_packet.rs`
//!     decode `.mp1` and `.mp2` frames with this decoder,
//!     and both older layers finish in the same polyphase synthesis filterbank that Layer III uses.
//!     A reader can follow one frame from its four header bytes to sound:
//!     header -> bit allocation -> scalefactors -> quantized levels -> fixed-point values -> PCM.
//!
//! # How the numbers become sound
//!
//!     The encoder filters sound into 32 subbands and quantizes each subband's samples to a small integer
//!     chosen from a table of 3, 5, 7, 9, 15, 31, ... levels.
//!     The decoder reads each integer (plus a sign in the mapping tables),
//!     multiplies it by a per-band step recovered from the 6-bit scalefactor,
//!     and gets a number in Q23 fixed point:
//!     an integer counted in units of `2^-23` (about 0.000000119).
//!     Raising a subband's scalefactor by one multiplies that band's amplitude by `2^(-1/3)`, about 0.7937,
//!     which lowers the band by 2 dB in the final sound.
//!     Raising it by 3 multiplies by `0.5`, a 6 dB drop.
//!     A small example in numbers:
//!     in Layer II's 3-step grouped class a 5-bit codeword holds three samples in base 3.
//!     The codeword `01010` (10 decimal) is digits 1, 0, 1 (least significant first),
//!     and with the middle bias subtracted (`steps / 2 = 1`) the three levels are `0, -1, 0`.
//!     At scalefactor index 0 the `-1` level becomes `-11,184,811` in Q23,
//!     because the 3-step multiplier is `4/3 * 2^23 = 11,184,810.67`, rounded to `11,184,811`.
//!     Scaled by `2^-23` that is about `-1.3333` entering the synthesis filterbank.
//!     The synthesis filterbank mixes the 32 bands' samples over time into ordinary PCM samples,
//!     and that is the last step this code shares with Layer III.
//!
//! # How the code is organized
//!
//!     `frame_header` parses the four header bytes and computes the frame size and bitrate.
//!     `layer2_allocation_tables` holds the Layer II allocation and quantization tables.
//!     `requantization_tables` and `subband_sample_requantization` turn codewords into Q23 samples.
//!     `layer1_frame_reader` and `layer2_frame_reader` read one frame's bits in bitstream order.
//!     `frame_decoder` owns the persistent synthesis history and drives the shared filterbank.
//!     `sample_buffers` names the intermediate sample arrays the readers fill.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type Layer = 'I' | 'II';
//! export class Layer12Header { static parse(bytes: Uint8Array): Layer12Header; }
//! export class Layer12Decode {
//!   decodeFrame(header: Layer12Header, frame: Uint8Array): Float32Array;
//!   tryDecodeFrame(header: Layer12Header, frame: Uint8Array): Float32Array; // throws on bad frame
//!   reset(): void;
//! }
//! ```

// Parses untrusted bytes: narrowing casts are lint-enforced here (see the crate
// lint policy in Cargo.toml) -- every one is masked, typed, or states its bound.
#![warn(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]

/// What:
///     `frame_decoder` holds `Layer12Decode`,
///     the stateful decoder that keeps the synthesis filterbank
///     history between frames and calls the Layer I or Layer II reader for each frame.
/// Why:
///     The persistent history and the shared error handling sit in one place,
///     while the per-layer bit reading lives in the two reader files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as frameDecoder from './layer12/frame_decoder.ts';
/// ```
mod frame_decoder;

/// What:
///     `frame_header` holds the four-byte header parser,
///     the layer and mode enums,
///     the bitrate tables and the frame-size and bitrate calculations.
/// Why:
///     Every other part of the decoder asks the header for channel count,
///     sample rate and frame size,
///     so those facts are parsed once and shared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as frameHeader from './layer12/frame_header.ts';
/// ```
mod frame_header;

/// What:
///     `layer1_frame_reader` reads one Layer I frame's allocation,
///     scalefactors and 12 slots of samples into the Layer I sample buffer.
/// Why:
///     Layer I has a 4-bit allocation per subband and 12 independent slots,
///     so its bit layout does not match Layer II and gets its own reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as layer1FrameReader from './layer12/layer1_frame_reader.ts';
/// ```
mod layer1_frame_reader;

/// What:
///     `layer2_allocation_tables` holds the quantization classes and the five Layer II allocation tables,
///     and chooses one from bitrate,
///     channel count and sample rate.
/// Why:
///     Layer II's bit allocation field width and meaning depend on the chosen table,
///     so the table data and its selection rule live together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as layer2AllocationTables from './layer12/layer2_allocation_tables.ts';
/// ```
mod layer2_allocation_tables;

/// What:
///     `layer2_frame_reader` reads one Layer II frame's allocation,
///     scalefactor selection bits,
///     scalefactors and 36 slots of samples into the Layer II sample buffer.
/// Why:
///     Layer II adds grouped 3/5/9-level codewords and three scalefactors per subband,
///     which Layer I does not have.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as layer2FrameReader from './layer12/layer2_frame_reader.ts';
/// ```
mod layer2_frame_reader;

/// What:
///     `requantization_tables` holds the fixed-point multiplier tables that turn a quantized level
///     and a scalefactor into a Q23 sample value.
/// Why:
///     The multipliers are computed once at build time from the constants FFmpeg's float decoder uses,
///     so both readers start from the same exact numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as requantizationTables from './layer12/requantization_tables.ts';
/// ```
mod requantization_tables;

/// What:
///     `sample_buffers` names the intermediate arrays a frame's samples are read into,
///     one for Layer I and one for Layer II.
/// Why:
///     Both readers and the decoder name the same array shapes,
///     so the type aliases live in one small file instead of being repeated or forming a file loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export type SbSamples = number[][][]; // [channel][slot][subband]
/// export type Halves = number[][][]; // [half][channel][subband * 18 + slot]
/// ```
mod sample_buffers;

/// What:
///     `subband_sample_requantization` turns one subband's codeword bits into three Q23 samples,
///     with a scalar path and an AVX2 path on x86-64.
/// Why:
///     Both grouped and ungrouped Layer II classes and the per-field loop are hot code,
///     so the codeword tables,
///     the `Field` descriptor and its SIMD twin live together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as subbandSampleRequantization from './layer12/subband_sample_requantization.ts';
/// ```
mod subband_sample_requantization;

/// What:
///     `Layer12Decode` is the stateful Layer I and Layer II decoder.
///     It is re-exported here so the import path `crate::layer12::Layer12Decode` stays the same.
/// Why:
///     `package/audio-decode/core-rust/src/elementary.rs` and `mp3_packet.rs` import the decoder
///     through this module path,
///     and the re-export keeps that path unchanged after the split.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Layer12Decode } from './layer12/frame_decoder.ts';
/// ```
pub use frame_decoder::Layer12Decode;

/// What:
///     `Layer` names the two layers,
///     `Layer12Header` is the parsed header,
///     `Layer12Mode` is its channel mode.
///     They are re-exported here so the import path `crate::layer12::Layer12Header` and its
///     siblings stay the same.
/// Why:
///     `package/audio-decode/core-rust/src/elementary_packet.rs` and `mp3_packet.rs` import
///     `Layer` and `Layer12Header` through this module path,
///     and the re-export keeps that path and the adjacent `Layer12Mode` unchanged after the split.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Layer, Layer12Header, Layer12Mode } from './layer12/frame_header.ts';
/// ```
pub use frame_header::{
    Layer,
    Layer12Header,
    Layer12Mode,
};
