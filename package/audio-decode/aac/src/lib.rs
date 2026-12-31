//! What:
//!     The public entry point of the AAC decoder:
//!     reads `AudioSpecificConfig` and ADTS headers,
//!     holds one stream decoder,
//!     and returns interleaved PCM frames.
//! Why:
//!     Both music players call this crate through these types,
//!     and the crate root is also where the decoder modules and their re-exports are declared.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export { AacDecoder, AudioSpecificConfig, parseAudioSpecificConfig } from "./aac.ts";
//! ```
/// What:
///     `bits` is the MSB-first bit reader module,
///     used by header and config parsers.
/// Why:
///     The public `BitReader` is re-exported below and the bit reader lives in its own sibling file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as bits from "./bits.ts";
/// ```
mod bits;
/// What:
///     `codebook` holds the codeword-to-symbol lookup tables for the spectral Huffman books.
/// Why:
///     It is internal because callers only decode through packets,
///     not by reading a book directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as codebook from "./codebook.ts";
/// ```
mod codebook;
/// What:
///     `config` parses the full `AudioSpecificConfig` record,
///     including GA,
///     ELD,
///     PCE and SBR/PS signalling.
/// Why:
///     The raw configuration bytes are richer than the small `AudioSpecificConfig` struct,
///     and all of them are needed for HE-AAC and low-delay streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from "./config.ts";
/// ```
/// The full `AudioSpecificConfig` (GA/ELD/PCE/SBR/PS) — what a stream is.
pub mod config;
/// What:
///     `decode` holds the packet-to-PCM decoder internals:
///     channel parsing,
///     spectral decoding,
///     tools and synthesis.
/// Why:
///     The stream-level `AacDecoder` delegates one packet to it,
///     and tests reach some of its helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from "./decode/mod.ts";
/// ```
pub mod decode;
/// What:
///     `dsp` holds the fast transforms and window kernels,
///     including the vector twins.
/// Why:
///     The inverse transform is the hot loop,
///     and keeping its arithmetic and unsafe SIMD separate keeps decoding code readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as dsp from "./dsp.ts";
/// ```
mod dsp;
/// What:
///     `error` defines the crate error enum and the short `Result` alias.
/// Why:
///     Every fallible parser and decoder step returns the same error type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Error, Result } from "./error.ts";
/// ```
mod error;
/// What:
///     `huffman` implements table-driven Huffman decoding over the read-only `HuffBook` type.
/// Why:
///     Spectral and scalefactor codebooks are read through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as huffman from "./huffman.ts";
/// ```
mod huffman;
/// What:
///     `ics` holds the per-channel `ics_info` record and the test-only parser for its window and grouping fields.
/// Why:
///     The decoder needs this record before reading scale factors or synthesising a frame.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as ics from "./ics.ts";
/// ```
mod ics;
/// What:
///     `prof` provides stage timing scopes and the SIMD-versus-scalar element census,
///     compiled to no-ops without the `profile` feature.
/// Why:
///     The vectorisation work needed timings and reachability counts without paying for them in playback builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from "./prof.ts";
/// ```
/// Stage profiler + SIMD-arm census (feature `profile`;
/// no-ops without it).
pub mod prof;
/// What:
///     `sbr` implements HE-AAC spectral band replication and parametric stereo,
///     plus the capability report.
/// Why:
///     Both players decode SBR music and need to know which parts this decoder reconstructs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from "./sbr/mod.ts";
/// ```
/// HE-AAC (SBR / Parametric Stereo):
/// signalling,
/// capability reporting,
/// and the reconstruction itself.
/// See the module docs for exactly what is implemented.
pub mod sbr;
/// What:
///     `swb` holds the scalefactor-band boundary tables for the 1024 and 128-sample transforms.
/// Why:
///     The parser and spectral decoder look up band edges from these standard tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as swb from "./swb.ts";
/// ```
mod swb;
/// What:
///     `tables` holds the spectral and scalefactor Huffman codebook tables.
/// Why:
///     The entropy decoder looks up its codewords here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as tables from "./tables.ts";
/// ```
mod tables;
/// What:
///     `tables_ext` holds the standard tables for 960/120 and low-delay frames,
///     band limits,
///     LTP coefficients and ELD windows.
/// Why:
///     These values are generated data and kept out of the formatted source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as tablesExt from "./tables_ext.ts";
/// ```
#[rustfmt::skip] // generated data
mod tables_ext;

/// What:
///     `pub use bits::BitReader` re-exports the bit reader under the crate root,
///     so callers write `aac::BitReader` without knowing its file.
/// Why:
///     The reader is part of the small public surface other crates use for tests and tools.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { BitReader } from "./bits.ts";
/// ```
pub use bits::BitReader;
/// What:
///     `pub use error::{Error, Result}` re-exports the error enum and result alias at the crate root,
///     so callers catch `aac::Error` after one import.
/// Why:
///     The alias is used in every public signature,
///     and re-exporting avoids exposing the internal module path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Error, Result } from "./error.ts";
/// ```
pub use error::{
    Error,
    Result,
};
/// What:
///     `rusty_aac` is the original crate kept as a dev dependency;
///     these imports bring its encoder and config helper into the tests.
/// Why:
///     The tests generate real AAC packets with the upstream encoder and check that this decoder reproduces the requested samples.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AacEncoder, AacEncoderConfig } from "rusty_aac";
/// ```
#[cfg(test)]
use rusty_aac::{
    AacEncoder,
    AacEncoderConfig,
    audio_specific_config_bytes,
    encode,
};

/// What:
///     `SAMPLE_RATES` is the ISO/IEC 14496-3 sampling-frequency table for indices 0 through 12,
///     from 96000 Hz down to 7350 Hz.
/// Why:
///     An AAC config names a rate by this small index,
///     and every parser maps it back through this one table.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SAMPLE_RATES = [96000, 88200, 64000, 48000, 44100, 32000, 24000, 22050, 16000, 12000, 11025, 8000, 7350];
/// ```
pub const SAMPLE_RATES: [u32; 13] = [
    96000, 88200, 64000, 48000, 44100, 32000, 24000, 22050, 16000, 12000, 11025, 8000, 7350,
];

/// Map a 4-bit sampling-frequency index to a rate (0 for the reserved/escape values 13-15,
/// which require an explicit 24-bit rate).
/// What:
///     `sample_rate_for_index(idx)` maps a four-bit sampling-frequency index to its rate in hertz,
/// or 0 for the escape and reserved indices 13 through 15.
/// Why:
///     ADTS and the small config parser both turn an index into a rate,
/// and 0 lets the caller report an invalid or explicit-rate header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sampleRateForIndex(idx: number): number { return SAMPLE_RATES[idx] ?? 0; }
/// ```
#[must_use]
pub fn sample_rate_for_index(idx: u8) -> u32 {
    // What:     `SAMPLE_RATES.get(idx as usize)` looks up the slot and returns `Option<&u32>`; `.copied()` turns it into `Option<u32>` and `.unwrap_or(0)` returns 0 outside the table.
    // Why:      Indices 13 to 15 are reserved or mean "read a 24-bit rate next", and 0 signals that to the caller instead of panicking.
    // In TS you'd write (pseudocode):
    // ```ts
    // return SAMPLE_RATES[idx] ?? 0;
    // ```
    return SAMPLE_RATES.get(idx as usize).copied().unwrap_or(0);
}

/// Map a sampling rate to its 4-bit index,
/// or None if non-standard (the encoder
/// then uses the 0x0F + explicit-24-bit-rate escape).
/// What:
///     `sf_index_for_rate(rate)` finds the table index of an exact standard rate,
/// returning `None` for any other rate.
/// Why:
///     The simple encoder and decoder helpers need an index only when the rate is one of the thirteen standard ones;
/// other rates use the explicit 24-bit escape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sfIndexForRate(rate: number): number | undefined { return SAMPLE_RATES.indexOf(rate) ?? undefined; }
/// ```
#[must_use]
pub fn sf_index_for_rate(rate: u32) -> Option<u8> {
    // What:     `.iter().position(...)` finds the first slot equal to `rate`, returning `Option<usize>`; `.map(...)` narrows the index to `u8` inside `Option`.
    // Why:      A non-standard rate must stay `None` so the caller can use the escape field rather than pick a wrong table row.
    // In TS you'd write (pseudocode):
    // ```ts
    // const i = SAMPLE_RATES.indexOf(rate);
    // return i === -1 ? undefined : i;
    // ```
    return SAMPLE_RATES
        .iter()
        .position(|&r| return r == rate)
        .map(|i| return i as u8);
}

// ---------------------------------------------------------------------------
// AudioSpecificConfig — the MP4 `esds` DecoderSpecificInfo (raw AAC config).
// ---------------------------------------------------------------------------

/// What:
///     `AudioSpecificConfig` is the short parsed config an ADTS header or a simple `esds` payload describes:
///     object type,
///     sample rate and channel count.
/// Why:
///     Callers of the simple `parse_audio_specific_config` get these three fields;
///     the full config lives in `config::StreamConfig`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AudioSpecificConfig = { objectType: number; sampleRate: number; channels: number };
/// ```
/// Parsed `AudioSpecificConfig` (ISO 14496-3 §1.6.2.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AudioSpecificConfig {
    /// What:
    ///     `object_type` is the Audio Object Type number,
    /// where 2 means AAC-LC,
    /// the profile this simple path targets;
    /// `u8` holds the five-bit value.
    /// Why:
    ///      The decoder must know which profile the config names before parsing GA fields.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// objectType: number
    /// ```
    pub object_type: u8,
    /// What:
    ///     `sample_rate` is the core sample rate in hertz;
    /// `u32` holds rates up to the 24-bit escape field.
    /// Why:
    ///      Every timing and synthesis conversion scales by this rate.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sampleRate: number
    /// ```
    /// What:
    ///     `sample_rate` is the frame header's sampling rate in hertz,
    /// looked up from its four-bit index.
    /// Why:
    ///      A mid-stream ADTS header change reconfigures the decoder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sampleRate: number
    /// ```
    /// What:
    ///     `sample_rate` is the decoded output rate in hertz,
    /// which is the core rate or twice it for dual-rate HE-AAC.
    /// Why:
    ///      The player resamples or reports timing from this value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sampleRate: number
    /// ```
    pub sample_rate: u32,
    /// What:
    ///     `channels` is the four-bit channel configuration value where 1 is mono and 2 is stereo;
    /// `u16` matches the parsed field.
    /// Why:
    ///      The decoder allocates and interleaves this many channels.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels: number
    /// ```
    /// What:
    ///     `channels` is the three-bit ADTS channel configuration (1 mono,
    /// 2 stereo).
    /// Why:
    ///      The decoder allocates channel state from it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels: number
    /// ```
    /// What:
    ///     `channels` is the number of interleaved channels in `samples`.
    /// Why:
    ///      The player divides the flat sample list into frames by this count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels: number
    /// ```
    pub channels: u16,
}

/// Parse an `AudioSpecificConfig` from its raw bytes (the `esds`/`stsd` config).
///
/// # Errors
///
/// Returns [`Error::InvalidData`] for a truncated or malformed config.
/// What:
///     `parse_audio_specific_config(data)` reads object type,
/// rate index or explicit rate,
/// and channel count from the first two bytes of an `esds` or ADTS config.
/// Why:
///     The simple caller path only needs those three values,
/// and a zero rate is rejected instead of decoding at an impossible rate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseAudioSpecificConfig(data: Uint8Array): AudioSpecificConfig { /* ... */ }
/// ```
pub fn parse_audio_specific_config(data: &[u8]) -> Result<AudioSpecificConfig> {
    // What:     `BitReader::new(data)` starts a cursor at bit 0 of the borrowed config bytes; `&mut r` lends the cursor mutably to each reader below.
    // Why:      The config fields are packed with bit widths, so reading proceeds through one shared cursor.
    // In TS you'd write (pseudocode):
    // ```ts
    // const r = new BitReader(data);
    // ```
    let mut r = BitReader::new(data);
    // What:     `read_object_type(&mut r)?` reads five bits plus the six-bit escape when 31 appears; `?` returns the error on truncation.
    // Why:      Object type is the first field and decides how the rest is read.
    // In TS you'd write (pseudocode):
    // ```ts
    // const objectType = readObjectType(r);
    // ```
    let object_type = read_object_type(&mut r)?;
    let sf_index = r.read_u8(4)?;
    // What:     The `if` reads a 24-bit explicit rate when `sf_index` is 15, otherwise looks the index up in `SAMPLE_RATES`; the sibling path is the explicit escape.
    // Why:      AAC can carry any custom rate in the escape field, and standard rates are smaller to store.
    // In TS you'd write (pseudocode):
    // ```ts
    // const sampleRate = sfIndex === 0x0f ? r.readBits(24) : sampleRateForIndex(sfIndex);
    // ```
    let sample_rate = if sf_index == 0x0F {
        r.read_bits(24)?
    } else {
        sample_rate_for_index(sf_index)
    };
    let channels = r.read_u16(4)?;
    // What:     The `if` rejects a zero rate, which means a reserved index or an explicit zero; `Err(Error::invalid(...))` builds the failure value.
    // Why:      A zero rate cannot divide time and usually means a corrupt or unsupported config.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (sampleRate === 0) throw invalid('aac: invalid sampling frequency in config');
    // ```
    if sample_rate == 0 {
        return Err(Error::invalid("aac: invalid sampling frequency in config"));
    }
    // What:     `Ok(AudioSpecificConfig { ... })` constructs the success record with the three parsed fields; it is the tail expression and returns directly.
    // Why:      The caller gets the complete config or an error.
    // In TS you'd write (pseudocode):
    // ```ts
    // return { objectType, sampleRate, channels };
    // ```
    return Ok(AudioSpecificConfig {
        object_type,
        sample_rate,
        channels,
    });
}

/// Read the (possibly escaped) 5-bit Audio Object Type.
/// What:
///     `read_object_type(r)` reads the five-bit Audio Object Type,
/// adding 32 and reading six more bits when the first value is the escape 31.
/// Why:
///     AAC object types above 30,
/// including USAC and ELD,
/// need the escape form,
/// and callers must see the real number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readObjectType(r: BitReader): number { /* 5 bits, escape 31 */ }
/// ```
fn read_object_type(r: &mut BitReader) -> Result<u8> {
    // `r.read_u8(5)?` reads the five-bit object type field.
    let ot = r.read_u8(5)?;
    // What:     When the five bits are 31, `32 + r.read_bits(6)?` reads the six-bit continuation and adds the offset 32; `as u8` narrows the small sum.
    // Why:      The standard encodes object types 32 to 95 this way.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (ot === 31) return 32 + r.readBits(6);
    // ```
    if ot == 31 {
        return Ok((32 + r.read_bits(6)?) as u8);
    } else {
        // `Ok(ot)` returns the plain five-bit type as the success value.
        return Ok(ot);
    }
}

// ---------------------------------------------------------------------------
// ADTS — the `.aac` elementary-stream frame header.
// ---------------------------------------------------------------------------

/// What:
///     `AdtsHeader` is the parsed seven- or nine-byte ADTS frame header:
///     profile,
///     rate,
///     channels,
///     total length and header size.
/// Why:
///     An ADTS elementary stream carries its configuration in every frame header,
///     and the decoder strips this header before decoding the raw block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AdtsHeader = { objectType: number; sampleRate: number; channels: number; frameLength: number; headerLen: number };
/// ```
/// A parsed ADTS frame header (ISO 14496-3 §1.A.2.2.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdtsHeader {
    /// What:
    ///     `object_type` is the two-bit ADTS profile plus one,
    /// so profile 1 signals AAC-LC (object type 2).
    /// Why:
    ///      ADTS stores profile minus one,
    /// and the decoder and config code speak object types.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// objectType: number
    /// ```
    pub object_type: u8,
    /// What:
    ///     `sample_rate` is the rate in hertz for this block or header.
    /// Why:
    ///      The player reads the rate from this field.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sampleRate: number
    /// ```
    pub sample_rate: u32,
    /// What:
    ///     `channels` is the channel count this block or header describes.
    /// Why:
    ///      The player splits samples by this count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels: number
    /// ```
    pub channels: u16,
    /// What:
    ///     `frame_length` is the whole ADTS frame length in bytes including the header;
    /// `usize` indexes the packet slice and its siblings `u16` or `u32` would need casts.
    /// Why:
    ///      The stream decoder cuts each packet at this boundary.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// frameLength: number
    /// ```
    pub frame_length: usize,
    /// What:
    ///     `header_len` is 7 bytes without CRC or 9 with CRC,
    /// telling where the raw data starts.
    /// Why:
    ///      The payload begins after this many bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// headerLen: number
    /// ```
    pub header_len: usize,
}

/// True if `data` begins with an ADTS syncword (0xFFF,
/// layer 00).
/// What:
///     `is_adts(data)` returns true when the first twelve bits are the ADTS sync word `0xFFF` and the layer bits are `00`.
/// Why:
///     A bare MP4 access unit has no ADTS header,
/// so this test decides which input shape the decoder receives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isAdts(data: Uint8Array): boolean { return data.length >= 2 && data[0] === 0xff && (data[1] & 0xf6) === 0xf0; }
/// ```
#[must_use]
pub fn is_adts(data: &[u8]) -> bool {
    // What:     `data.len() >= 2 && data[0] == 0xFF && (data[1] & 0xF6) == 0xF0` checks the two-byte sync and layer mask; `&` keeps the sync and layer bits.
    // Why:      The mask `0xF6` ignores the protection bit so both CRC forms match.
    // In TS you'd write (pseudocode):
    // ```ts
    // return data.length >= 2 && data[0] === 0xff && (data[1] & 0xf6) === 0xf0;
    // ```
    return data.len() >= 2 && data[0] == 0xFF && (data[1] & 0xF6) == 0xF0;
}

/// Parse an ADTS header from the start of `data`.
///
/// # Errors
///
/// Returns [`Error::InvalidData`] if `data` does not start with a valid ADTS header.
/// What:
///     `parse_adts(data)` reads one ADTS header from the start of `data` and checks the sync word,
/// length and sample rate.
/// Why:
///     The stream decoder needs the frame length,
/// header size and configuration of each ADTS packet before stripping its header.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseAdts(data: Uint8Array): AdtsHeader { /* bit fields */ }
/// ```
pub fn parse_adts(data: &[u8]) -> Result<AdtsHeader> {
    // What:     The `if` rejects a packet without the sync word or shorter than one header; `Err(Error::invalid(...))` builds the failure value.
    // Why:      Reading fields past a short packet would fail later with a less clear message.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!isAdts(data) || data.length < 7) throw invalid('aac: not an ADTS frame');
    // ```
    if !is_adts(data) || data.len() < 7 {
        return Err(Error::invalid("aac: not an ADTS frame"));
    }
    let mut r = BitReader::new(data);
    // What:     `r.skip(12)?`, `skip(1)?` and `skip(2)?` pass the sync word, MPEG version and layer bits; `?` returns errors on a short packet.
    // Why:      The fields we read begin at the protection bit, and skipping keeps the cursor at the standard's offsets.
    // In TS you'd write (pseudocode):
    // ```ts
    // r.skip(12); r.skip(1); r.skip(2);
    // ```
    r.skip(12)?; // syncword
    r.skip(1)?; // MPEG version
    r.skip(2)?; // layer (00)
    let protection_absent = r.read_bool()?;
    let profile = r.read_u8(2)?; // object_type - 1
    let sf_index = r.read_u8(4)?;
    r.skip(1)?; // private
    let channel_config = r.read_u16(3)?;
    r.skip(4)?; // original/home/copyright id+start
    // What:     `r.read_bits(13)? as usize` reads the thirteen-bit frame length and widens it for slice indexing.
    // Why:      The frame length cuts the packet and must fit a slice index.
    // In TS you'd write (pseudocode):
    // ```ts
    // const frameLength = r.readBits(13);
    // ```
    let frame_length = r.read_bits(13)? as usize;
    // remaining: buffer_fullness(11) + num_raw_data_blocks(2) — not needed here.
    let sample_rate = sample_rate_for_index(sf_index);
    // What:     The `if` rejects a reserved rate index or a frame length shorter than the header itself; both make the frame unusable.
    // Why:      A frame shorter than seven bytes cannot hold a header plus payload.
    // In TS you'd write (pseudocode):
    // ```ts
    // if (sampleRate === 0 || frameLength < 7) throw invalid('aac: invalid ADTS header');
    // ```
    if sample_rate == 0 || frame_length < 7 {
        return Err(Error::invalid("aac: invalid ADTS header"));
    }
    // What:     `Ok(AdtsHeader { ... })` builds the success record; `if protection_absent { 7 } else { 9 }` selects the header size including CRC.
    // Why:      The caller strips `header_len` bytes and reads the rest as the raw block.
    // In TS you'd write (pseudocode):
    // ```ts
    // return { objectType: profile + 1, sampleRate, channels: channelConfig, frameLength, headerLen: protectionAbsent ? 7 : 9 };
    // ```
    return Ok(AdtsHeader {
        object_type: profile + 1,
        sample_rate,
        channels: channel_config,
        frame_length,
        header_len: if protection_absent { 7 } else { 9 },
    });
}

// ---------------------------------------------------------------------------
// Decoded PCM — the decoder's native output.
// ---------------------------------------------------------------------------

/// What:
///     `DecodedAudio` is one decoded block of PCM:
///     the rate,
///     channel count,
///     interleaved floating-point samples and the timestamp the caller passed in.
/// Why:
///     The player receives these blocks and converts them to its output format,
///     and interleaving lets one flat array feed both channels.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DecodedAudio = { sampleRate: number; channels: number; samples: Float32Array; pts?: bigint };
/// ```
/// One decoded frame of PCM:
/// interleaved `f32` samples in [-1,
/// 1].
#[derive(Debug, Clone)]
pub struct DecodedAudio {
    /// What:
    ///     `sample_rate` is the rate in hertz for this block or header.
    /// Why:
    ///      The player reads the rate from this field.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sampleRate: number
    /// ```
    pub sample_rate: u32,
    /// What:
    ///     `channels` is the channel count this block or header describes.
    /// Why:
    ///      The player splits samples by this count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channels: number
    /// ```
    pub channels: u16,
    /// What:
    ///     `samples` is the owned,
    /// growable list of interleaved `f32` samples in [-1,
    /// 1],
    /// with `len = frames * channels`;
    /// `Vec<f32>` owns the block that the caller keeps,
    /// while its sibling `&[f32]` would borrow decoder state that changes on the next packet.
    /// Why:
    ///      The player hands each block on without copying it again.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// samples: Float32Array
    /// ```
    pub samples: Vec<f32>,
    /// What:
    ///     `pts` is the caller's presentation timestamp for this block,
    /// or absent when the caller passed none;
    /// `Option<i64>` is Rust's value-or-nothing type,
    /// with `i64` signed because timestamps can be negative.
    /// Its sibling `u64` cannot hold a timestamp before zero.
    /// Why:
    ///      The block carries the caller's timestamp through unchanged so a player can place it on the timeline.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pts?: bigint
    /// ```
    pub pts: Option<i64>,
}

/// What:
///     `frames()` returns the number of PCM frames,
///     one sample per channel,
///     by dividing the flat sample count by the channel count.
/// Why:
///     Callers count time in frames rather than interleaved samples,
///     and they get that count without walking the list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// frames(): number { return this.samples.length / Math.max(1, this.channels); }
/// ```
impl DecodedAudio {
    /// Number of PCM frames (samples per channel).
    #[must_use]
    pub fn frames(&self) -> usize {
        // What:     `self.channels.max(1) as usize` avoids a division by zero, widening the channel count for the sample length; `/` divides the sample count into frames.
        // Why:      A zero-channel block should read as one frame per sample rather than panic.
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.samples.length / Math.max(1, this.channels);
        // ```
        return self.samples.len() / self.channels.max(1) as usize;
    }
}

// ---------------------------------------------------------------------------
// Decoder — stream-level: ADTS stripping + lazy core init.
// ---------------------------------------------------------------------------

/// What:
///     `AacDecoder` is the stream-level decoder that keeps one configuration and one open decoder,
///     and accepts either ADTS frames or bare MP4 access units.
/// Why:
///     The player feeds packets one at a time,
///     and this type hides lazy decoder creation,
///     ADTS stripping and reconfiguration when a stream header changes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AacDecoder { decode(packet: Uint8Array, pts?: bigint): DecodedAudio {} }
/// ```
/// Stream-level AAC-LC decoder:
/// accepts either ADTS frames (`.aac` elementary
/// streams — the config is read from the header) or bare raw access units
/// (MP4 — configure via [`AacDecoder::with_config`] from the `esds` [`AudioSpecificConfig`]).
#[derive(Default)]
pub struct AacDecoder {
    /// What:
    ///     `config` is the short configuration known so far,
    /// absent until a header or config bytes arrive;
    /// `Option` lets an unconfigured decoder exist.
    /// Why:
    ///      `output_sample_rate` can answer before the full decoder is built.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// config?: AudioSpecificConfig
    /// ```
    config: Option<AudioSpecificConfig>,
    /// What:
    ///     `stream` is the full parsed stream configuration,
    /// absent until known.
    /// Why:
    ///      The heavy decoder is created lazily from it on the first packet.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stream?: StreamConfig
    /// ```
    stream: Option<config::StreamConfig>,
    /// What:
    ///     `decoder` is the open packet decoder once a packet has built it;
    /// `None` means it will be built on the next packet.
    /// Why:
    ///      Building it allocates channel buffers and windows,
    /// so an unused decoder avoids that cost.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decoder?: Decoder
    /// ```
    decoder: Option<decode::Decoder>,
    /// What:
    ///     `sbr` is the HE-AAC signalling summary when the decoder was built from raw config bytes;
    /// `Option` keeps it absent for plain ADTS.
    /// Why:
    ///      Callers ask whether this stream's SBR can be reconstructed before decoding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sbr?: SbrConfig
    /// ```
    sbr: Option<sbr::SbrConfig>,
    /// What:
    ///     `adts_key` is the (object type,
    /// sample rate,
    /// channel count) tuple of the last ADTS header;
    /// `Option` means no ADTS frame was seen yet.
    /// Why:
    ///      A changed header means a stream switch,
    /// and the decoder must be rebuilt rather than continue with old windows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// adtsKey?: [number, number, number]
    /// ```
    adts_key: Option<(u8, u32, u16)>,
}

/// What:
///     `impl AacDecoder` holds the constructors,
///     configuration queries and the packet decode entry point.
/// Why:
///     All callers build and drive the decoder through these methods,
///     so the stream state stays private to this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AacDecoder { /* methods */ }
/// ```
impl AacDecoder {
    /// A decoder that learns its parameters from the stream (ADTS headers).
    /// What:
    ///     `new()` builds an unconfigured decoder that learns its parameters from the first ADTS header.
    /// Why:
    ///     A caller reading an `.aac` elementary stream does not have a separate config to pass.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function newAacDecoder(): AacDecoder { return new AacDecoder(); }
    /// ```
    #[must_use]
    pub fn new() -> Self {
        // What:     `Self::default()` fills every field with its absent default; the derive above generated it.
        // Why:      An unconfigured decoder has no config, stream or decoder yet.
        // In TS you'd write (pseudocode):
        // ```ts
        // return new AacDecoder();
        // ```
        return Self::default();
    }

    /// A decoder pre-configured from an out-of-band [`AudioSpecificConfig`]
    /// (the MP4 `esds` payload) — required for bare raw access units.
    /// What:
    ///     `with_config(cfg)` builds a decoder from the short config struct,
    /// treating it as a plain AAC-LC stream at the given rate and channels.
    /// Why:
    ///     MP4 callers that only have the small `esds` values use this path;
    /// the raw-bytes path handles richer configs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function withConfig(cfg: AudioSpecificConfig): AacDecoder { /* ... */ }
    /// ```
    #[must_use]
    pub fn with_config(cfg: AudioSpecificConfig) -> Self {
        // What:     `StreamConfig::lc(...)` builds the plain LC config; `cfg.channels as u8` narrows the channel count, and `..Default::default()` fills the remaining decoder fields empty.
        // Why:      A short config carries no SBR or PCE, so the fields it lacks take their absent defaults.
        // In TS you'd write (pseudocode):
        // ```ts
        // return new AacDecoder({ stream: StreamConfig.lc(cfg.objectType, cfg.sampleRate, cfg.channels), config: cfg });
        // ```
        return Self {
            stream: Some(config::StreamConfig::lc(
                cfg.object_type,
                cfg.sample_rate,
                cfg.channels as u8,
            )),
            config: Some(cfg),
            ..Default::default()
        };
    }

    /// A decoder configured from the **raw** `AudioSpecificConfig` bytes.
    ///
    /// Prefer this over [`with_config`](Self::with_config) whenever the raw bytes
    /// are available (they always are — `esds`,
    /// `StreamMuxConfig`):
    /// HE-AAC signalling,
    /// PCE channel layouts,
    /// the 960-sample frame flag and the LD/ELD parameters all live in fields the plain [`AudioSpecificConfig`]
    /// does not carry.
    ///
    /// # Errors
    ///
    /// As [`config::parse`],
    /// plus [`Error::Unsupported`] for a configuration the decoder cannot run.
    /// What:
    ///     `with_config_bytes(data)` parses the raw `AudioSpecificConfig` bytes and returns a decoder configured with every field,
    /// or an error.
    /// Why:
    ///     Raw bytes carry HE-AAC signalling,
    /// PCE layouts,
    /// 960-sample flags and LD/ELD fields the short struct lacks.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function withConfigBytes(data: Uint8Array): AacDecoder { const stream = parseConfig(data); return fromStream(stream); }
    /// ```
    pub fn with_config_bytes(data: &[u8]) -> Result<Self> {
        // What:     `config::parse(data)?` parses the raw bytes and propagates the error; `Ok(...)` wraps the configured decoder.
        // Why:      The full parser is the only one that reads SBR and PCE fields.
        // In TS you'd write (pseudocode):
        // ```ts
        // const stream = parseConfig(data);
        // return withStreamConfig(stream);
        // ```
        let stream = config::parse(data)?;
        return Ok(Self::with_stream_config(stream));
    }

    /// A decoder for an already-parsed [`config::StreamConfig`].
    /// What:
    ///     `with_stream_config(stream)` builds a decoder and its HE-AAC summary from an already parsed full config.
    /// Why:
    ///     Callers that parsed the config themselves avoid parsing it twice.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function withStreamConfig(stream: StreamConfig): AacDecoder { /* ... */ }
    /// ```
    #[must_use]
    pub fn with_stream_config(stream: config::StreamConfig) -> Self {
        // What:     `SbrConfig { ... }` describes the HE-AAC tool in one value; the `if` picks the extension rate when SBR runs at twice the core rate, else the core rate.
        // Why:      ELD low-delay SBR is not reconstructed here, so its output stays at the core rate, while ordinary SBR outputs at the rate the config names.
        // In TS you'd write (pseudocode):
        // ```ts
        // const sbr = { sbrPresent: stream.sbr, psPresent: stream.ps, coreSampleRate: stream.sampleRate, outputSampleRate: stream.sbr && stream.objectType !== ELD ? stream.extSampleRate : stream.sampleRate, coreObjectType: stream.objectType };
        // ```
        let sbr = sbr::SbrConfig {
            sbr_present: stream.sbr,
            ps_present: stream.ps,
            core_sample_rate: stream.sample_rate,
            // ELD's low-delay SBR is not reconstructed: output stays at the core rate.
            output_sample_rate: if stream.sbr && stream.object_type != config::aot::ER_AAC_ELD {
                stream.ext_sample_rate
            } else {
                stream.sample_rate
            },
            core_object_type: stream.object_type,
        };
        // What:     `Self { ... }` fills the short config from the stream, stores the stream and HE-AAC summary, and leaves `decoder` and `adts_key` absent; `stream.channels() as u16` narrows the count for the short struct.
        // Why:      The packet decoder is created lazily on the first packet.
        // In TS you'd write (pseudocode):
        // ```ts
        // return new AacDecoder({ config: { objectType: stream.objectType, sampleRate: stream.sampleRate, channels: stream.channels() }, stream, decoder: undefined, sbr, adtsKey: undefined });
        // ```
        return Self {
            config: Some(AudioSpecificConfig {
                object_type: stream.object_type,
                sample_rate: stream.sample_rate,
                channels: stream.channels() as u16,
            }),
            stream: Some(stream),
            decoder: None,
            sbr: Some(sbr),
            adts_key: None,
        };
    }

    /// HE-AAC parameters,
    /// when the decoder was built from raw config bytes.
    /// What:
    ///     `sbr_config()` returns a copy of the HE-AAC summary when raw config bytes told us about it.
    /// Why:
    ///     A caller checks whether SBR or PS rides on this stream before playback.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sbrConfig(): SbrConfig | undefined { return this.sbr; }
    /// ```
    #[must_use]
    pub fn sbr_config(&self) -> Option<sbr::SbrConfig> {
        // `self.sbr` is copied out because `SbrConfig` is `Copy`; absence stays `None`.
        return self.sbr;
    }

    /// How much of this stream can actually be reconstructed.
    /// What:
    ///     `sbr_support()` reports whether this stream has no SBR and how much of its SBR and PS this decoder can reconstruct.
    /// Why:
    ///     The player uses the report to decide whether to keep decoding SBR audio or fall back.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sbrSupport(): SbrSupport { return this.sbr ? this.sbr.support() : SbrSupport.NotPresent; }
    /// ```
    #[must_use]
    pub fn sbr_support(&self) -> sbr::SbrSupport {
        // What:     The `match` returns the support report when `sbr` was built from config bytes, and `NotPresent` when it was absent.
        // Why:      Plain ADTS streams have no SBR summary, so they report no SBR.
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.sbr ? this.sbr.support() : SbrSupport.NotPresent;
        // ```
        match self.sbr {
            Some(s) => return s.support(),
            None => return sbr::SbrSupport::NotPresent,
        }
    }

    /// The stream's **output** sample rate (twice the coded rate for dual-rate HE-AAC).
    /// Returns `None` until the configuration is known.
    /// What:
    ///     `output_sample_rate()` returns the rate the decoded PCM will have:
    /// the open decoder's rate,
    /// the HE-AAC output rate,
    /// or the core rate,
    /// and `None` before any config is known.
    /// Why:
    ///     A player needs the output rate before the first packet to set up its audio sink.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// outputSampleRate(): number | undefined { return this.decoder?.outputSampleRate() ?? (this.sbr?.sbrPresent ? this.sbr.outputSampleRate : this.config?.sampleRate); }
    /// ```
    #[must_use]
    pub fn output_sample_rate(&self) -> Option<u32> {
        // What:     `if let Some(d) = &self.decoder` returns the open decoder's rate, borrowing it so the decoder is not moved.
        // Why:      Once a packet has built the decoder, its actual output rate is authoritative.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.decoder) return this.decoder.outputSampleRate();
        // ```
        if let Some(d) = &self.decoder {
            return Some(d.output_sample_rate());
        }
        // What:     The `match` returns the SBR extension rate when SBR is present, otherwise maps the short config to its rate; `None` means no config yet.
        // Why:      HE-AAC doubles the coded rate before a decoder exists.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.sbr?.sbrPresent) return this.sbr.outputSampleRate;
        // return this.config?.sampleRate;
        // ```
        match self.sbr {
            Some(s) if s.sbr_present => return Some(s.output_sample_rate),
            _ => return self.config.map(|c| return c.sample_rate),
        }
    }

    /// What:
    ///     `ensure_decoder()` builds the packet decoder from the stored stream config when it is absent and returns a mutable borrow of it.
    /// Why:
    ///     Every packet path needs the open decoder,
    ///     and building it lazily keeps construction cheap until the first packet.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ensureDecoder(): Decoder { if (!this.decoder) this.decoder = new Decoder(this.stream!); return this.decoder; }
    /// ```
    fn ensure_decoder(&mut self) -> Result<&mut decode::Decoder> {
        // What:     `if self.decoder.is_none()` enters the lazy build path only when no decoder exists yet.
        // Why:      An already-open decoder keeps its history across packets.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.decoder) { /* build */ }
        // ```
        if self.decoder.is_none() {
            // What:     `self.stream.clone()` copies the config because constructing the decoder needs an owned value; `.ok_or_else(...)?` turns an absent stream into `InvalidData` and returns it.
            // Why:      A caller must supply config before decoding bare access units.
            // In TS you'd write (pseudocode):
            // ```ts
            // const stream = this.stream ?? throw invalid('aac: stream parameters unknown');
            // ```
            let stream = self
                .stream
                .clone()
                .ok_or_else(|| return Error::invalid("aac: stream parameters unknown"))?;
            // `decode::Decoder::with_stream_config(stream)?` builds the decoder and propagates an unsupported-config error.
            self.decoder = Some(decode::Decoder::with_stream_config(stream)?);
        }
        // Cannot fail: `self.decoder` was filled just above when absent.
        // What:     `self.decoder.as_mut()` borrows the decoder mutably as an `Option`, and `unwrap()` takes it; `Ok(...)` wraps the borrow.
        // Why:      The caller needs mutable access to decode the next packet.
        // Gotcha:   `unwrap()` relies on the assignment above; the comment records that proof.
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.decoder;
        // ```
        return Ok(self.decoder.as_mut().unwrap());
    }

    /// Decode one packet (an ADTS frame or a bare raw access unit) into PCM.
    ///
    /// ADTS framing,
    /// if present,
    /// is stripped (and configures the decoder;
    /// a header change mid-stream reconfigures it).
    /// An ADTS frame carrying several raw data blocks decodes to all of them.
    /// Returns [`Error::Again`] for an empty packet (nothing to decode — feed the next one).
    ///
    /// # Errors
    ///
    /// [`Error::Again`] for an empty packet;
    /// [`Error::InvalidData`] for a malformed one and [`Error::Unsupported`] for unimplemented syntax.
    /// A failed packet leaves the decoder usable.
    /// What:
    ///     `decode(packet, pts)` decodes one ADTS frame or bare MP4 access unit into a block of PCM,
    /// stripping and applying an ADTS header when present.
    /// Why:
    ///     This is the single call the player makes per compressed packet.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decode(packet: Uint8Array, pts?: bigint): DecodedAudio { /* ... */ }
    /// ```
    pub fn decode(
        &mut self,
        packet: &[u8],
        pts: Option<i64>,
    ) -> Result<DecodedAudio> {
        // What:     `if !is_adts(packet)` is the bare-access-unit path; an empty packet returns `Error::Again`, otherwise `ensure_decoder()?` opens the decoder and decodes.
        // Why:      MP4 packets have no ADTS header, and an empty packet asks the caller to feed more input.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!isAdts(packet)) { if (packet.length === 0) throw Again; return this.ensureDecoder().decode(packet, pts); }
        // ```
        if !is_adts(packet) {
            if packet.is_empty() {
                return Err(Error::Again);
            }
            return self.ensure_decoder()?.decode(packet, pts);
        }
        // What:     `parse_adts(packet)?` reads the header and `let key = (...)` packs its three configuration fields into a tuple for comparison.
        // Why:      The stream decoder reconfigures only when those values change.
        // In TS you'd write (pseudocode):
        // ```ts
        // const header = parseAdts(packet);
        // const key = [header.objectType, header.sampleRate, header.channels];
        // ```
        let header = parse_adts(packet)?;
        let key = (header.object_type, header.sample_rate, header.channels);
        // What:     `self.adts_key != Some(key)` detects a first header or a changed one; `reconfigure` is true when a decoder already exists or no stream was configured.
        // Why:      A real stream switch must rebuild the decoder, while the first header of a pre-configured stream need not.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.adtsKey?.join() !== key.join()) { const reconfigure = this.adtsKey !== undefined || this.stream === undefined; this.adtsKey = key; /* ... */ }
        // ```
        if self.adts_key != Some(key) {
            let reconfigure = self.adts_key.is_some() || self.stream.is_none();
            self.adts_key = Some(key);
            if reconfigure {
                self.config = Some(AudioSpecificConfig {
                    object_type: header.object_type,
                    sample_rate: header.sample_rate,
                    channels: header.channels,
                });
                self.stream = Some(config::StreamConfig::lc(
                    header.object_type,
                    header.sample_rate,
                    header.channels as u8,
                ));
                // `self.decoder = None` drops the old decoder so the next packet builds one with the new configuration.
                self.decoder = None;
            }
        }
        // What:     `header.frame_length.min(packet.len())` clamps the frame end to the bytes present; `adts_raw_blocks(packet) as usize` counts the raw data blocks, and `header.header_len == 9` tells whether a CRC is present.
        // Why:      A truncated final frame decodes only its available bytes, and CRC headers carry block positions.
        // In TS you'd write (pseudocode):
        // ```ts
        // const end = Math.min(header.frameLength, packet.length);
        // const blocks = adtsRawBlocks(packet);
        // const protected = header.headerLen === 9;
        // ```
        let end = header.frame_length.min(packet.len());
        let blocks = adts_raw_blocks(packet) as usize;
        let protected = header.header_len == 9;
        // What:     `blocks == 0` is the ordinary one-block frame; `packet.get(header.header_len..end).unwrap_or(&[])` slices the payload and returns an empty slice if the range is bad.
        // Why:      Most ADTS frames carry one raw block, and an empty payload means no data yet.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (blocks === 0) { const data = packet.subarray(header.headerLen, end); if (!data.length) throw Again; return this.ensureDecoder().decode(data, pts); }
        // ```
        if blocks == 0 {
            let data = packet.get(header.header_len..end).unwrap_or(&[]);
            if data.is_empty() {
                return Err(Error::Again);
            }
            return self.ensure_decoder()?.decode(data, pts);
        }
        // Several raw_data_blocks: with protection the header carries their
        // positions (and each block a CRC); without, they simply follow each
        // other, each byte-aligned.
        // What:     `pos` starts after the block-position header when CRC is present and at byte 7 otherwise; `out` holds the first decoded frame so later blocks append samples.
        // Why:      Several raw data blocks share one ADTS frame and their samples form one output block.
        // In TS you'd write (pseudocode):
        // ```ts
        // let pos = protected ? 7 + 2 * blocks + 2 : 7;
        // let out: DecodedAudio | undefined;
        // ```
        let mut pos = if protected { 7 + 2 * blocks + 2 } else { 7 };
        let mut out: Option<DecodedAudio> = None;
        // What:     `for _ in 0..=blocks` repeats for the first block through the count; the loop breaks when the remaining slice is empty, and `decode_block(data, pts)?` returns the frame and bytes used.
        // Why:      Each block is decoded separately, and `pos` advances by the bytes used plus a CRC word when present.
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i <= blocks; i++) { const data = packet.subarray(pos, end); if (!data.length) break; const [frame, used] = this.ensureDecoder().decodeBlock(data, pts); /* ... */ }
        // ```
        for _ in 0..=blocks {
            let data = packet.get(pos..end).unwrap_or(&[]);
            if data.is_empty() {
                break;
            }
            let (frame, used) = self.ensure_decoder()?.decode_block(data, pts)?;
            pos += used + if protected { 2 } else { 0 };
            // What:     The `match` appends a later block's samples to the first frame's `Vec` or stores the first frame; `out.as_mut()` borrows the option without taking it.
            // Why:      All blocks in one ADTS frame are delivered as one PCM block.
            // In TS you'd write (pseudocode):
            // ```ts
            // if (out) out.samples.push(...frame.samples); else out = frame;
            // ```
            match out.as_mut() {
                Some(o) => o.samples.extend_from_slice(&frame.samples),
                None => out = Some(frame),
            }
        }
        // What:     `out.ok_or(Error::Again)` unwraps the option or returns `Again`, because no block decoded means more input is needed.
        // Why:      The caller should not mistake an empty frame for a finished song.
        // In TS you'd write (pseudocode):
        // ```ts
        // return out ?? (() => { throw Again; })();
        // ```
        return out.ok_or(Error::Again);
    }
}

/// `number_of_raw_data_blocks_in_frame` of an ADTS header (0 = one block).
/// What:
///     `adts_raw_blocks(data)` returns the two-bit raw-data-block count from ADTS byte 6,
/// or 0 when the packet is too short.
/// Why:
///     An ADTS frame can carry several raw AAC blocks after its header,
/// and the count tells the loop how many follow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function adtsRawBlocks(data: Uint8Array): number { return (data[6] ?? 0) & 0x03; }
/// ```
#[must_use]
pub fn adts_raw_blocks(data: &[u8]) -> u8 {
    return data.get(6).map_or(0, |b| return b & 0x03);
}

/// What:
///     `speed_tests` holds the encode-and-compare timing test in its own sidecar file.
/// Why:
///     It compares this decoder with upstream in timed turns and is not part of the packet tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './speed_tests.ts';
/// ```
#[cfg(test)]
#[path = "speed_tests.rs"]
mod speed_tests;

/// What:
///     The crate-root tests:
///     config parsing,
///     ADTS headers and a full encode-to-decode round trip.
/// Why:
///     These tests check the public entry points the players use,
///     not a private helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// describe('aac crate root', () => { /* tests */ });
/// ```
/// What:
///     The unit tests for this file live in its own sidecar file `lib_tests.rs`.
/// Why:
///     The linter asks unit tests to stay out of the source file so only decoder code lives here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { describe, expect, it } from 'vitest';
/// describe('lib', () => { /* tests */ });
/// ```
#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
