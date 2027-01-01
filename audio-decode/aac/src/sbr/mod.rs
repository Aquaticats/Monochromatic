//! What:
//!     Reading of the HE-AAC signalling and the entry points that tell a caller
//!     whether this decoder rebuilds the high band (SBR) and the stereo picture (PS).
//!     HE-AAC v1 wraps an AAC-LC core with SBR,
//!     which stands for Spectral Band Replication:
//!     the core codes the lower half of the spectrum at half the output rate,
//!     and SBR rebuilds the top half from it plus a small parameter stream.
//!     HE-AAC v2 adds PS,
//!     which stands for Parametric Stereo,
//!     and turns a mono core plus per-band stereo parameters into two channels.
//! Why:
//!     Broadcast and low-bitrate streaming mostly send HE-AAC,
//!     so a decoder that mishandles the signalling plays those streams at half speed or in mono.
//!     This module parses both explicit forms of the signalling
//!     (hierarchical `audioObjectType` 5 and 29 and the `0x2B7` backward-compatible sync extension)
//!     and detects SBR that is only announced by a fill element.
//!     It also states honestly which SBR variants are rebuilt:
//!     full SBR,
//!     downsampled SBR,
//!     and HE-AAC v2 with 10,
//!     20 or 34 stereo bands and inter-channel phase differences,
//!     while the low-delay SBR of ER AAC-ELD is decoded at the core rate only.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type SbrSupport = 'not-present' | 'full' | 'core-only';
//! export type SbrConfig = {
//!   sbrPresent: boolean;
//!   psPresent: boolean;
//!   coreSampleRate: number;
//!   outputSampleRate: number;
//!   coreObjectType: number;
//! };
//! export function parseSbrConfig(bytes: Uint8Array): SbrConfig { /* ... */ }
//! export function fillPayloadIsSbr(payload: Uint8Array): boolean { /* ... */ }
//! ```

/// What:
///     `dec` is the SBR reconstruction module beside this file:
///     QMF analysis of the core output,
///     envelope and noise decoding,
///     high-band generation and adjustment,
///     then QMF synthesis.
///     `pub(crate)` exposes it only inside this decoder crate,
///     because callers outside drive the decoder through `AacDecoder`.
/// Why:
///     The decoder's channel pipeline reaches the state and the `apply` entry point from `decode/mod.rs`,
///     and nothing outside the crate may depend on those internals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as dec from './sbr/dec.ts';
/// ```
pub(crate) mod dec;

/// What:
///     `ps` is the Parametric Stereo module beside this file.
///     It turns one SBR channel into a stereo pair in the QMF domain using per-band intensity,
///     coherence and phase parameters.
///     Like `dec`,
///     it stays `pub(crate)` because only the SBR decoder calls it.
/// Why:
///     SBR calls into PS while decoding one extended payload,
///     so PS must be reachable from `dec`,
///     while the public decoder API keeps only the stream-level configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as ps from './sbr/ps.ts';
/// ```
pub(crate) mod ps;

/// What:
///     `qmf` is the complex Quadrature Mirror Filter bank module:
///     the 32-band analysis bank that splits the core into subbands,
///     and the 64-band or 32-band synthesis bank that turns subbands back into samples.
///     It has no `pub` items and is private to this folder.
/// Why:
///     Only the SBR decoder uses these banks.
///     Keeping the module private lets the SIMD kernels change without touching the crate's API.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as qmf from './qmf.ts';
/// ```
mod qmf;

/// What:
///     `tables` holds the number tables of the SBR standard:
///     the window,
///     the start-frequency offsets,
///     the Huffman codebooks and the noise table.
///     `#[rustfmt::skip]` stops the formatter from reflowing the generated array rows,
///     and the `mod` stays private because the values are implementation detail.
/// Why:
///     The decoder reads these values by index,
///     and keeping them in one generated file keeps hand-written logic out of the data.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as tables from './tables.ts';
/// ```
#[rustfmt::skip] // generated data
mod tables;

/// What:
///     `crate::Result` is this crate's standard result alias:
///     `Result<T, crate::Error>`,
///     so a parse function writes `Result<SbrConfig>` without naming the error type each time.
///     Its sibling `std::result::Result` is the same type with the error spelled out;
///     the alias saves that repetition and binds every function to the crate's one error type.
/// Why:
///     `parse_sbr_config` fails with `crate::Error::InvalidData` on a truncated configuration,
///     and the rest of the crate's API reports errors the same way.
///     A plain `Option` was not chosen because the caller needs to know that the bytes were invalid,
///     not that the answer is absent.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: TypeScript functions throw an Error instead of returning a Result.
/// type Result<T> = { ok: true; value: T } | { ok: false; error: Error };
/// ```
use crate::Result;

/// What:
///     `AOT_SBR` is the `audioObjectType` number 5,
///     the hierarchical HE-AAC v1 configuration that names SBR as its outer object type.
///     `u8` is an unsigned 8-bit integer (siblings:
///     `u16`,
///     `u32`,
///     `usize`,
///     `i8`,
///     `i32`);
///     it fits because an `audioObjectType` is a 5-bit field in the config bytes,
///     so no value above 31 is possible.
/// Why:
///     The configuration parser compares the object type against this named value,
///     and tests build config bytes from the same value so the two cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AOT_SBR = 5;
/// ```
pub const AOT_SBR: u8 = 5;

/// What:
///     `AOT_AAC_LC` is the `audioObjectType` number 2,
///     AAC Low Complexity.
///     It is the core object type that SBR wraps:
///     the SBR parameters describe how to extend an AAC-LC coded spectrum.
///     `u8` because the field is 5 bits wide in the configuration.
/// Why:
///     Tests and the hierarchical configuration reader check that the core beneath AOT 5 or 29 is AAC-LC,
///     and the low-delay core (AOT 23) is the case that is not fully reconstructed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AOT_AAC_LC = 2;
/// ```
pub const AOT_AAC_LC: u8 = 2;

/// What:
///     `AOT_PS` is the `audioObjectType` number 29,
///     HE-AAC v2:
///     an outer object type that implies both SBR and Parametric Stereo.
///     `u8` because the object type field is five bits wide.
/// Why:
///     The configuration parser sets `ps_present` when it sees this type,
///     and tests encode it into configuration bytes as the input the player reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const AOT_PS = 29;
/// ```
pub const AOT_PS: u8 = 29;

/// What:
///     `SYNC_EXT_SBR` is the 11-bit sync extension type `0x2B7` that marks backward-compatible SBR signalling.
///     `u32` holds the 11-bit value the bit reader returns and the shift that comments compare against.
///     Its siblings `u16` and `usize` would also fit the small value,
///     but the bit reader yields `u32` for every field it reads,
///     so `u32` avoids a cast at each use.
/// Why:
///     Only tests read or write this marker:
///     it feeds the synthetic configs that prove the parser accepts
///     the backward-compatible form a legacy AOT 2 stream uses to announce SBR after its AAC-LC fields.
///     The `cfg(test)` attribute keeps it out of the decoder binary,
///     where the parser reads the marker directly from `config::parse`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SYNC_EXT_SBR = 0x2b7;
/// ```
#[cfg(test)]
const SYNC_EXT_SBR: u32 = 0x2B7;

/// What:
///     `SYNC_EXT_PS` is the second 11-bit sync extension type `0x548`,
///     which announces Parametric Stereo after the SBR sync extension in a backward-compatible config.
///     `u32` for the same reason as the SBR marker:
///     the bit writer and reader work in `u32`.
/// Why:
///     A test appends this marker after the SBR marker to prove the parser turns PS on for the stacked form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SYNC_EXT_PS = 0x548;
/// ```
#[cfg(test)]
const SYNC_EXT_PS: u32 = 0x548;

/// What:
///     `EXT_SBR_DATA` is the 4-bit `extension_type` 13 that marks a fill element payload as carrying SBR data.
///     `u32` because `fil_payload_is_sbr` forms it by shifting a byte right four bits.
/// Why:
///     A fill element has no header naming its kind,
///     so the decoder compares the first four bits
///     against this value and against the CRC variant to detect SBR without explicit signalling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXT_SBR_DATA = 13;
/// ```
const EXT_SBR_DATA: u32 = 13;

/// What:
///     `EXT_SBR_DATA_CRC` is the 4-bit `extension_type` 14,
///     the same SBR data preceded by a CRC field.
///     `u32` for comparison with the shifted nibble.
/// Why:
///     Some encoders include the cyclic redundancy check before the SBR payload,
///     and the stream still has to be recognised as SBR so the decoder can strip the check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EXT_SBR_DATA_CRC = 14;
/// ```
const EXT_SBR_DATA_CRC: u32 = 14;

/// What:
///     `SbrSupport` names how much of an SBR stream this build reconstructs.
///     It has three variants:
///     `NotPresent` for no SBR signalled,
///     `Full` for rebuilt SBR and PS,
///     `CoreOnly` for the low-delay SBR of ER AAC-ELD that only plays the core.
///     `#[derive(Debug, Clone, Copy, PartialEq, Eq)]` generates the debug printer,
///     the implicit copy,
///     and equality,
///     and `#[non_exhaustive]` keeps callers from assuming only these three cases forever.
/// Why:
///     A caller asks "can this decoder give me the stream I asked for?"
///     before playback.
///     Returning an enum makes the limitation visible at the API surface,
///     so no caller guesses whether the high band was dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SbrSupport = 'not-present' | 'full' | 'core-only';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum SbrSupport {
    /// What:
    ///     `NotPresent` means the configuration did not signal SBR.
    ///     Implicit SBR that is only found in fill elements later is still decoded in full.
    /// Why:
    ///     A plain AAC-LC stream reports this so the caller knows the core output is complete
    ///     and no extension is dropped.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'not-present'
    /// ```
    NotPresent,
    /// What:
    ///     `Full` means SBR and,
    ///     when signalled,
    ///     Parametric Stereo are reconstructed.
    /// Why:
    ///     This is the case the decoder supports completely,
    ///     and the caller can play the stream without any caveat.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'full'
    /// ```
    Full,
    /// What:
    ///     `CoreOnly` means the stream is low-delay SBR (ER AAC-ELD),
    ///     so the core is decoded and played at the core rate without rebuilding the high band.
    /// Why:
    ///     Low-delay SBR uses a different complex filterbank that this decoder does not implement.
    ///     Saying so lets the caller report the limitation instead of silently playing muffled sound.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// 'core-only'
    /// ```
    CoreOnly,
}

/// What:
///     `SbrConfig` is the HE-AAC part of an `AudioSpecificConfig`:
///     whether SBR and PS are signalled,
///     the core sample rate,
///     the intended output sample rate,
///     and the core object type.
///     All fields are public so a caller can read them directly.
///     `Default` gives all-false and zero values for tests or absent configs,
///     and the other derives generate printing,
///     copying and equality as on `SbrSupport`.
/// Why:
///     The player needs the output rate to configure the audio device and to report duration correctly.
///     An HE-AAC stream codes at half rate and outputs at double rate,
///     so reading `output_sample_rate` from this struct is what stops playback at half speed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SbrConfig = {
///   sbrPresent: boolean;
///   psPresent: boolean;
///   coreSampleRate: number;
///   outputSampleRate: number;
///   coreObjectType: number;
/// };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SbrConfig {
    /// What:
    ///     `sbr_present: bool` says whether the configuration signalled SBR.
    ///     `bool` is a two-state value (its siblings `u8` and an enum would carry more states than exist).
    /// Why:
    ///     The decoder branches on it to decide whether to construct SBR state for the stream.
    pub sbr_present: bool,
    /// What:
    ///     `ps_present: bool` says whether Parametric Stereo was signalled,
    ///     either by AOT 29 or by the PS sync extension.
    /// Why:
    ///     The player uses it to know the stream is HE-AAC v2,
    ///     and SBR uses it to allow PS payload parsing.
    pub ps_present: bool,
    /// What:
    ///     `core_sample_rate: u32` is the sample rate the AAC core actually decodes at,
    ///     in frames per second.
    ///     `u32` is an unsigned 32-bit integer (siblings `u16`,
    ///     `u64`,
    ///     `usize`,
    ///     `i32`);
    ///     a sample rate needs more than 16 bits for 96 kHz streams,
    ///     and is never negative,
    ///     so `i32`/`i64` are out.
    ///     `u64` and `usize` would be wider than the 24-bit field in the config bytes.
    /// Why:
    ///     The core decoder's timing and the SBR analysis rate both depend on this number.
    pub core_sample_rate: u32,
    /// What:
    ///     `output_sample_rate: u32` is the rate the player should play the decoded samples at,
    ///     normally twice `core_sample_rate` for SBR and equal to it otherwise.
    ///     `u32` for the same reason as `core_sample_rate`.
    /// Why:
    ///     An HE-AAC stream codes at half rate and rebuilds the top octave,
    ///     so reporting the doubled rate is what makes it play at the right pitch and speed.
    pub output_sample_rate: u32,
    /// What:
    ///     `core_object_type: u8` is the AAC object type beneath the extension,
    ///     2 for HE-AAC over AAC-LC and 23 for ER AAC-ELD.
    ///     `u8` because the field is five bits wide in the config bytes.
    /// Why:
    ///     `support` reads it to tell full SBR from the low-delay SBR that is only core-decoded.
    pub core_object_type: u8,
}

/// What:
///     The methods of `SbrConfig` turn the parsed fields into the answer the player asks for.
/// Why:
///     Keeping the decision here keeps every caller from writing its own match over object types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// namespace SbrConfig {
///   export function support(config: SbrConfig): SbrSupport { /* ... */ }
/// }
/// ```
impl SbrConfig {
    /// What:
    ///     `support` maps the configuration to `SbrSupport`:
    ///     no SBR signalled gives `NotPresent`,
    ///     ER AAC-ELD (object type 23) gives `CoreOnly`,
    ///     and every other SBR stream gives `Full`.
    ///     `#[must_use]` makes the compiler warn if a caller discards the answer.
    /// Why:
    ///     The caller needs one honest answer about this stream,
    ///     and deriving it here keeps the low-delay exception in one place.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function support(self: SbrConfig): SbrSupport {
    ///   if (!self.sbrPresent) return 'not-present';
    ///   if (self.coreObjectType === 23) return 'core-only';
    ///   return 'full';
    /// }
    /// ```
    #[must_use]
    pub fn support(&self) -> SbrSupport {
        // What:     a `match` on the tuple of the two deciding fields: first whether SBR is
        //           present, then which core object type sits beneath it. Each arm returns early,
        //           so the reader sees the three outcomes in order of precedence.
        // Why:      ER AAC-ELD is the one object type named in the standard whose low-delay SBR is
        //           not rebuilt, and every other present SBR stream uses the standard filterbank.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (`${self.sbrPresent}:${self.coreObjectType}`) {
        //   case 'false:*': return 'not-present';
        //   case 'true:23': return 'core-only';
        //   default: return 'full';
        // }
        // ```
        match (self.sbr_present, self.core_object_type) {
            // What:     the tuple pattern `(false, _)` matches SBR absent regardless of the core
            //           object type; the wildcard `_` ignores the other tuple slot.
            // Why:      a plain AAC-LC stream has no extension to reconstruct, so it reports
            //           `NotPresent` before the object type matters.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!self.sbrPresent) return 'not-present';
            // ```
            (false, _) => return SbrSupport::NotPresent,
            // What:     the pattern `(true, crate::config::aot::ER_AAC_ELD)` matches SBR present
            //           with the low-delay core object type 23; `crate::...` is the full path to
            //           a constant declared in another module of this crate.
            // Why:      ER AAC-ELD uses the complex low-delay filterbank that this decoder does not
            //           rebuild, so only its core is played.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (self.coreObjectType === ER_AAC_ELD) return 'core-only';
            // ```
            (true, crate::config::aot::ER_AAC_ELD) => return SbrSupport::CoreOnly,
            // What:     `(true, _)` is SBR present with any other core object type.
            // Why:      every remaining present-SBR stream is the full standard filterbank
            //           this decoder reconstructs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return 'full';
            // ```
            (true, _) => return SbrSupport::Full,
        }
    }
}

/// What:
///     `parse_sbr_config` reads an `AudioSpecificConfig` byte slice and returns the HE-AAC
///     signalling as an `SbrConfig`.
///     It delegates the bit parsing to `crate::config::parse`,
///     which handles both explicit forms:
///     in the hierarchical AOT 5/29 form the first rate is the core rate and the extension rate
///     follows `channelConfiguration`.
/// Why:
///     The player receives configuration bytes from an MP4 or Matroska track and must learn the
///     output rate before it creates the decoder,
///     so this function turns those bytes into the one struct the caller can inspect.
/// # Errors
///     Returns `crate::Error::InvalidData` when the config bytes are truncated or malformed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function parseSbrConfig(bytes: Uint8Array): SbrConfig {
///   const c = parseAudioSpecificConfig(bytes); // throws on malformed bytes
///   return {
///     sbrPresent: c.sbr,
///     psPresent: c.ps,
///     coreSampleRate: c.sampleRate,
///     outputSampleRate: c.sbr && c.objectType !== ER_AAC_ELD ? c.extSampleRate : c.sampleRate,
///     coreObjectType: c.objectType,
///   };
/// }
/// ```
pub fn parse_sbr_config(data: &[u8]) -> Result<SbrConfig> {
    // What:     `?` is the error-propagation operator: it calls `crate::config::parse`,
    //           and if that returns `Err`, it returns the same error from this function at once.
    //           `&[u8]` is a borrowed slice of bytes: the caller still owns the configuration
    //           buffer and only lends it for the call (unlike `Vec<u8>`, which would take ownership,
    //           and `[u8; N]`, which fixes the length at compile time).
    // Why:      The caller keeps its config bytes for later packets, so we borrow instead of copying,
    //           and a malformed config ends this function immediately.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const c = parseAudioSpecificConfig(data); // throws instead of returning Err
    // ```
    let c = crate::config::parse(data)?;
    // What:     `Ok(SbrConfig { ... })` wraps the constructed struct in the success variant of
    //           `Result`. The struct literal fills every field by name.
    //           Inside it the `if` expression picks the output rate: for SBR on a non-ELD core it is
    //           the extension rate, otherwise the core rate.
    // Why:      The player is told the doubled rate for HE-AAC streams, which keeps their speed right,
    //           and the low-delay core keeps its own rate because its SBR is not rebuilt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return {
    //   sbrPresent: c.sbr,
    //   psPresent: c.ps,
    //   coreSampleRate: c.sampleRate,
    //   outputSampleRate: c.sbr && c.objectType !== ER_AAC_ELD ? c.extSampleRate : c.sampleRate,
    //   coreObjectType: c.objectType,
    // };
    // ```
    return Ok(SbrConfig {
        sbr_present: c.sbr,
        ps_present: c.ps,
        core_sample_rate: c.sample_rate,
        output_sample_rate: if c.sbr && c.object_type != crate::config::aot::ER_AAC_ELD {
            c.ext_sample_rate
        } else {
            c.sample_rate
        },
        core_object_type: c.object_type,
    });
}

/// What:
///     `fil_payload_is_sbr` answers whether a fill element payload carries SBR data.
///     `payload` is the fill payload after the count field,
///     so its first four bits are the `extension_type`;
///     the function shifts the first byte right four bits and compares it with the plain and CRC SBR extension types.
///     `#[must_use]` warns when the caller discards the answer.
/// Why:
///     Some broadcast streams never signal SBR in the configuration and announce it only through fill elements.
///     The decoder asks this per fill element to switch into SBR decoding for such a stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fillPayloadIsSbr(payload: Uint8Array): boolean {
///   if (payload.length === 0) return false;
///   const ext = payload[0] >> 4;
///   return ext === EXT_SBR_DATA || ext === EXT_SBR_DATA_CRC;
/// }
/// ```
#[must_use]
pub fn fil_payload_is_sbr(payload: &[u8]) -> bool {
    // What:     `payload.is_empty()` is true for a zero-length slice;
    //           an empty payload cannot carry the four-bit extension type.
    // Why:      Without this check the next line would index past the end and panic.
    //           An empty fill element is legal, so this is not "never happens".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (payload.length === 0) return false;
    // ```
    if payload.is_empty() {
        // What:     `return false` hands "not SBR" back to the caller early.
        // Why:      There is no extension type to read, so the answer is no.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return false;
        // ```
        return false;
    }
    // What:     `payload[0] >> 4` takes the first byte and shifts it right four bits,
    //           leaving the high nibble (the extension type);
    //           `u32::from` widens the byte to `u32` so the comparison type matches the constants.
    // Why:      The standard packs the extension type in the top bits of the first payload byte.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ext = payload[0] >> 4;
    // ```
    let ext = u32::from(payload[0] >> 4);
    // What:     this `return` compares `ext` against both SBR extension types with `||`,
    //           returning `true` when either matches.
    // Why:      Both encodings carry SBR data, with or without a CRC prefix, so either one means
    //           this fill element holds SBR.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return ext === EXT_SBR_DATA || ext === EXT_SBR_DATA_CRC;
    // ```
    return ext == EXT_SBR_DATA || ext == EXT_SBR_DATA_CRC;
}

/// What:
///     `tests` is the sidecar test module `mod_tests.rs`,
///     loaded only in test builds.
///     `#[cfg(test)]` excludes it from the shipped binary,
///     and `#[path = "mod_tests.rs"]` points at the file beside this one.
/// Why:
///     The repository keeps unit tests out of source files so the module's own code reads
///     without test fixtures in the middle.
///     The tests check signalling parsing and the doubled output rate against synthetic config bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import './mod_tests.ts'; // only in the test runner
/// ```
#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;
