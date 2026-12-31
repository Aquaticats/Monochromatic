//! What:
//!     The full `AudioSpecificConfig` parser of ISO/IEC 14496-3 section 1.6.2.1,
//!     covering GA,
//!     ELD,
//!     program config elements and both SBR/PS signalling forms.
//!     A track's config bytes are the single place the decoder learns its object type,
//!     frame length (1024/960 for GA,
//!     512/480 for LD/ELD),
//!     channel layout,
//!     error-resilience flags and whether SBR or PS rides on top.
//!     For example the four bytes `EB 8A 08 00` name AOT 29 (PS) over a 22050 Hz
//!     AAC-LC core with a 44100 Hz extension,
//!     so the core rate comes first and the extension rate follows.
//! Why:
//!     Reading the two rates in the wrong order decodes the core at the wrong
//!     rate and parses the GA fields four bits early;
//!     one parser keeps the field order and every optional extension in one place.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function parseAudioSpecificConfig(data: Uint8Array): StreamConfig { /* ... */ }
//! ```

/// What:
///     `BitReader` is the MSB-first bit cursor the config parser pulls fields from.
/// Why:
///     The config is a bit-packed record and every field advances one reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BitReader } from "./bits.ts";
/// ```
use crate::bits::BitReader;
/// What:
///     `Error` and `Result` are this crate error enum and result alias.
/// Why:
///     A bad or unsupported config returns a typed error the player can report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Error, Result } from "./error.ts";
/// ```
use crate::{
    Error,
    Result,
};

/// What:
///     `object_types` holds the audio object type numbers,
///     the sample-rate table,
///     the rate-to-index lookup and the channel-count table.
/// Why:
///     ADTS headers,
///     config bytes and decoder setup share these numeric mappings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './object_types.ts';
/// ```
mod object_types;
/// What:
///     `pub use object_types::{...}` re-exports the sample-rate table,
///     the object-type constants,
///     the channel-count lookup and the rate index lookup at the `config` path callers already use.
/// Why:
///     Splitting the file keeps it under the code-line limit without changing any public path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { SAMPLE_RATES, aot, channelsForConfig, sfIndexForAnyRate } from './object_types.ts';
/// ```
pub use object_types::{
    SAMPLE_RATES,
    aot,
    channels_for_config,
    sf_index_for_any_rate,
};
/// What:
///     `program_config_element` parses the program config element that names a
///     channel layout when channel configuration is 0.
/// Why:
///     Streams with non-standard speaker layouts describe them there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './program_config_element.ts';
/// ```
mod program_config_element;
/// What:
///     `pub use program_config_element::{...}` re-exports the PCE record,
///     its element slots and the speaker position enum at the `config` path.
/// Why:
///     Callers and tests name `config::Pce` and reading code keeps those paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { Pce, PceElement, Position } from './program_config_element.ts';
/// ```
pub use program_config_element::{
    Pce,
    PceElement,
    Position,
};
/// What:
///     `sbr_header` holds the SBR header settings and the ELD-specific config.
/// Why:
///     ELD and in-band SBR both build these records and the main config stores them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './sbr_header.ts';
/// ```
mod sbr_header;
/// What:
///     `pub use sbr_header::{...}` re-exports the ELD config and SBR header records at the `config` path.
/// Why:
///     Callers name them through `config` and the parser stores them in `StreamConfig`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { EldConfig, SbrHeader } from './sbr_header.ts';
/// ```
pub use sbr_header::{
    EldConfig,
    SbrHeader,
};
/// What:
///     `stream_config` holds the complete parsed stream configuration record
///     with its plain LC constructor and queries.
/// Why:
///     Every decoder stage reads its stream parameters from that record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * from './stream_config.ts';
/// ```
mod stream_config;
/// What:
///     `pub use stream_config::StreamConfig` re-exports the stream configuration
///     record at the `config` path callers already use.
/// Why:
///     Splitting the file keeps it under the code-line limit without changing the public path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { StreamConfig } from './stream_config.ts';
/// ```
pub use stream_config::StreamConfig;

/// What:
///     `read_aot(r)` reads a five-bit Audio Object Type,
///     escaping to 32 plus a six-bit continuation when the value is 31.
/// Why:
///     The full parser accepts object types above 30,
///     unlike the little config parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readAot(r: BitReader): number { /* 5 bits plus escape */ }
/// ```
fn read_aot(r: &mut BitReader) -> Result<u8> {
    let ot = r.read_u8(5)?;
    return Ok(if ot == 31 { 32 + r.read_u8(6)? } else { ot });
}

/// What:
///     `read_rate(r)` reads a four-bit sampling-frequency index and returns its table index and rate,
///     or reads a 24-bit explicit rate for index 15.
/// Why:
///     A config can carry any rate explicitly,
///     and returning both index and rate lets table lookups and timing share one read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readRate(r: BitReader): [number, number] { /* index and rate */ }
/// ```
fn read_rate(r: &mut BitReader) -> Result<(u8, u32)> {
    let idx = r.read_u8(4)?;
    if idx == 0x0F {
        let rate = r.read_bits(24)?;
        if rate == 0 {
            return Err(Error::invalid("aac config: zero explicit sampling rate"));
        }
        return Ok((sf_index_for_any_rate(rate), rate));
    } else if (idx as usize) < SAMPLE_RATES.len() {
        return Ok((idx, SAMPLE_RATES[idx as usize]));
    } else {
        return Err(Error::invalid(
            "aac config: reserved sampling frequency index",
        ));
    }
}

/// Number of SBR elements (hence `ld_sbr_header`s) a channel configuration implies.
/// What:
///     `sbr_elements_for_config(cc)` returns how many SBR elements an ELD channel configuration implies,
/// so the parser knows how many low-delay SBR headers follow.
/// Why:
///     Each ELD SBR header belongs to one SBR element,
/// and mono or stereo have one while surround layouts have more.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sbrElementsForConfig(cc: number): number { /* 1..4 */ }
/// ```
fn sbr_elements_for_config(cc: u8) -> usize {
    match cc {
        1 | 2 => return 1,
        3 => return 2,
        4 => return 3,
        5 | 6 => return 3,
        7 => return 4,
        _ => return 0,
    }
}

/// Parse a complete `AudioSpecificConfig` from its raw bytes.
///
/// # Errors
///
/// Returns [`Error::InvalidData`] for a truncated or malformed config and
/// [`Error::Unsupported`] for an object type or layout outside the decoded family
/// (e.g. USAC).
/// What:
///     `parse(data)` reads a complete `AudioSpecificConfig` from its raw bytes.
/// Why:
///     Callers with the `esds` or `StreamMuxConfig` bytes use this single entry point.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseConfig(data: Uint8Array): StreamConfig { /* ... */ }
/// ```
pub fn parse(data: &[u8]) -> Result<StreamConfig> {
    let mut r = BitReader::new(data);
    // `parse_from(&mut r, 0)` parses from the first bit of the data.
    return parse_from(&mut r, 0);
}

/// Parse from a reader positioned at an `AudioSpecificConfig` (e.g. inside a LATM `StreamMuxConfig`).
/// `align_base` is the bit position the config starts at.
///
/// # Errors
///
/// As [`parse`].
/// What:
///     `parse_from(r, align_base)` reads a config from a reader already positioned at it,
/// with `align_base` as the bit position the config starts at.
/// Why:
///     A LATM `StreamMuxConfig` embeds a config mid-stream after other fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseFrom(r: BitReader, alignBase: number): StreamConfig { /* ... */ }
/// ```
pub fn parse_from(
    r: &mut BitReader,
    align_base: usize,
) -> Result<StreamConfig> {
    // `parse_from_opts(r, align_base, true)` enables the backward-compatible sync extension probe.
    return parse_from_opts(r, align_base, true);
}

/// As [`parse_from`],
/// choosing whether to look for the backward-compatible SBR/PS sync extension after the core config.
/// A config embedded in a LATM `StreamMuxConfig` (audioMuxVersion 0) is followed directly by mux fields,
/// so probing there would read them as a sync word;
/// the reference does not probe.
///
/// # Errors
///
/// As [`parse`].
/// What:
///     `parse_from_opts(r, align_base, sync_extension)` is the shared parser;
/// `sync_extension` turns probing for the backward-compatible SBR/PS sync word on or off.
/// Why:
///     A LATM config is followed directly by mux fields,
/// so probing there would read those fields as a sync word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseFromOpts(r: BitReader, alignBase: number, syncExtension: boolean): StreamConfig { /* ... */ }
/// ```
pub fn parse_from_opts(
    r: &mut BitReader,
    align_base: usize,
    sync_extension: bool,
) -> Result<StreamConfig> {
    // What:     `read_aot(r)?` reads the object type, `read_rate(r)?` returns the core rate index and hertz value, and `read_u8(4)?` reads the channel configuration; `?` returns errors early.
    // Why:      The hierarchical SBR/PS form starts with the core object type and core rate before the extension fields.
    // In TS you'd write (pseudocode):
    // ```ts
    // const objectType = readAot(r);
    // const [sfIndex, sampleRate] = readRate(r);
    // const channelConfig = r.readU8(4);
    // ```
    let mut object_type = read_aot(r)?;
    let (sf_index, sample_rate) = read_rate(r)?;
    let channel_config = r.read_u8(4)?;
    // `StreamConfig::lc(...)` starts a plain LC record with the fields read so far, then `c.sf_index = sf_index` stores the exact index.
    let mut c = StreamConfig::lc(object_type, sample_rate, channel_config);
    c.sf_index = sf_index;

    let mut ext_aot = 0u8;
    if object_type == aot::SBR || object_type == aot::PS {
        ext_aot = aot::SBR;
        c.sbr = true;
        c.ps = object_type == aot::PS;
        let (_, ext_rate) = read_rate(r)?;
        c.ext_sample_rate = ext_rate;
        object_type = read_aot(r)?;
        if object_type == aot::ER_BSAC {
            let _ext_channel_config = r.read_bits(4)?;
        }
    }
    c.object_type = object_type;

    match object_type {
        1 | 2 | 3 | 4 | 6 | 7 | 17 | 19 | 20 | 21 | 22 | 23 => {
            ga_specific_config(r, &mut c, align_base)?;
        }
        aot::ER_AAC_ELD => eld_specific_config(r, &mut c)?,
        aot::USAC => {
            return Err(Error::unsupported(
                "aac config: USAC (xHE-AAC) is a separate codec (ISO 23003-3)",
            ));
        }
        other => {
            return Err(Error::unsupported(format!(
                "aac config: audio object type {other} is not an AAC-family type"
            )));
        }
    }

    if matches!(
        object_type,
        17 | 19 | 20 | 21 | 22 | 23 | 24 | 25 | 26 | 27 | 39
    ) {
        c.ep_config = r.read_u8(2)?;
        if c.ep_config >= 2 {
            return Err(Error::unsupported(
                "aac config: ErrorProtectionSpecificConfig (epConfig 2/3) not supported",
            ));
        }
    }

    // Backward-compatible SBR/PS signalling after the core config.
    // The sync word may follow padding, so it is searched bit by bit.
    // (Hierarchical signalling with an extension rate equal to the core rate
    // is downsampled SBR: the output stays at the core rate.)
    // What:     The `while` scans for the 11-bit SBR sync word while bits remain and no hierarchical SBR was already parsed; `r.peek_bits(11)` and `r.skip(1)?` advance one bit at a time.
    // Why:      Padding can sit before the sync word, so the parser searches bit by bit rather than assuming alignment.
    // In TS you'd write (pseudocode):
    // ```ts
    // while (syncExtension && extAot !== SBR && r.bitsLeft() > 15) { /* scan */ }
    // ```
    while sync_extension && ext_aot != aot::SBR && r.bits_left() > 15 {
        if r.peek_bits(11) != 0x2B7 {
            r.skip(1)?;
            continue;
        }
        r.skip(11)?;
        let e = read_aot(r)?;
        if e == aot::SBR {
            if r.read_bool()? {
                let (_, ext_rate) = read_rate(r)?;
                if ext_rate == c.sample_rate {
                    // No distinct rate: SBR presence stays implicit.
                    c.ext_sample_rate = c.sample_rate;
                    c.ext_rate_signalled = true;
                } else {
                    c.sbr = true;
                    c.ext_sample_rate = ext_rate;
                }
            } else {
                c.sbr_explicitly_absent = true;
            }
        }
        if r.bits_left() > 11 && r.read_bits(11)? == 0x548 {
            c.ps = r.read_bool()?;
        }
        break;
    }
    if c.sbr_explicitly_absent {
        c.ps = false;
    }
    if let Some(e) = &c.eld
        && e.ld_sbr
    {
        c.sbr = true;
        c.ext_sample_rate = if e.ld_sbr_dual_rate {
            c.sample_rate * 2
        } else {
            c.sample_rate
        };
    }
    return Ok(c);
}

/// What:
///     `ga_specific_config(r, c, align_base)` reads the GA-specific fields into `c`:
///     frame length flag,
///     core coder delay,
///     optional PCE,
///     scalable layer and resilience flags.
/// Why:
///     The GA families share this block and differ only in which optional fields follow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function gaSpecificConfig(r: BitReader, c: StreamConfig, alignBase: number): void { /* ... */ }
/// ```
fn ga_specific_config(
    r: &mut BitReader,
    c: &mut StreamConfig,
    align_base: usize,
) -> Result<()> {
    let frame_length_flag = r.read_bool()?;
    c.frame_length = match (c.object_type, frame_length_flag) {
        (aot::ER_AAC_LD, false) => 512,
        (aot::ER_AAC_LD, true) => 480,
        (_, false) => 1024,
        (_, true) => 960,
    };
    c.depends_on_core_coder = r.read_bool()?;
    if c.depends_on_core_coder {
        c.core_coder_delay = r.read_u16(14)?;
    }
    let extension_flag = r.read_bool()?;
    if c.channel_config == 0 {
        c.pce = Some(Pce::parse(r, align_base)?);
    }
    if c.object_type == aot::AAC_SCALABLE || c.object_type == aot::ER_AAC_SCALABLE {
        let _layer_nr = r.read_bits(3)?;
    }
    if extension_flag {
        if c.object_type == aot::ER_BSAC {
            let _num_of_sub_frame = r.read_bits(5)?;
            let _layer_length = r.read_bits(11)?;
        }
        if matches!(c.object_type, 17 | 19 | 20 | 23) {
            c.section_data_resilience = r.read_bool()?;
            c.scalefactor_data_resilience = r.read_bool()?;
            c.spectral_data_resilience = r.read_bool()?;
        }
        let _extension_flag3 = r.read_bool()?;
    }
    return Ok(());
}

/// What:
///     `eld_specific_config(r, c)` reads the ELD frame length,
///     resilience flags,
///     low-delay SBR headers and extension blocks into `c`.
/// Why:
///     ELD has its own config shape with 512 or 480-sample frames and extension length fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function eldSpecificConfig(r: BitReader, c: StreamConfig): void { /* ... */ }
/// ```
fn eld_specific_config(
    r: &mut BitReader,
    c: &mut StreamConfig,
) -> Result<()> {
    c.frame_length = if r.read_bool()? { 480 } else { 512 };
    c.section_data_resilience = r.read_bool()?;
    c.scalefactor_data_resilience = r.read_bool()?;
    c.spectral_data_resilience = r.read_bool()?;
    let mut e = EldConfig {
        ld_sbr: r.read_bool()?,
        ..Default::default()
    };
    if e.ld_sbr {
        e.ld_sbr_dual_rate = r.read_bool()?;
        e.ld_sbr_crc = r.read_bool()?;
        for _ in 0..sbr_elements_for_config(c.channel_config) {
            e.sbr_headers.push(SbrHeader::parse(r)?);
        }
    }
    loop {
        let ext_type = r.read_bits(4)?;
        if ext_type == 0 {
            break; // ELDEXT_TERM
        }
        let mut len = r.read_bits(4)? as usize;
        if len == 15 {
            len += r.read_bits(8)? as usize;
            if len == 15 + 255 {
                len += r.read_bits(16)? as usize;
            }
        }
        r.skip(8 * len)?;
    }
    c.eld = Some(e);
    return Ok(());
}

/// What:
///     The unit tests for this file live in its own sidecar file `config_tests.rs`.
/// Why:
///     The linter asks unit tests to stay out of the source file so only decoder code lives here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { describe, expect, it } from 'vitest';
/// describe('config', () => { /* tests */ });
/// ```
#[cfg(test)]
#[path = "config_tests.rs"]
mod tests;
