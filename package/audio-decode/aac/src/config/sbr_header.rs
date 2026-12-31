//! What:
//!     The SBR header and ELD-specific configuration records of ISO/IEC 14496-3 sections 4.4.1.2 and 4.4.2.8.
//!     An SBR header holds the band,
//!     noise and limiter settings;
//!     the ELD config says whether low-delay SBR rides on the core and carries one SBR header per SBR element.
//! Why:
//!     ELD and in-band SBR both need these records,
//!     and keeping them with their parser isolates the SBR settings from the main config flow.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type SbrHeader = { bsAmpRes: number; /* ... */ };
//! export type EldConfig = { ldSbr: boolean; /* ... */ };
//! ```

/// What:
///     `Error` and `Result` are the crate error enum and its result alias.
/// Why:
///      A truncated SBR header returns `InvalidData`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Error, Result } from '../error.ts';
/// ```
use crate::Result;
/// What:
///     `BitReader` is the MSB-first bit cursor the header parser pulls fields from.
/// Why:
///      SBR fields are bit-packed with optional groups.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BitReader } from '../bits.ts';
/// ```
use crate::bits::BitReader;

/// What:
///     `SbrHeader` holds the SBR header fields that control frequency bands,
///     noise and limiter behaviour,
///     keeping the bitstream names.
/// Why:
///     SBR reconstruction needs the same header settings the encoder used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SbrHeader = { bsAmpRes: number; bsStartFreq: number; /* ... */ };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct SbrHeader {
    /// What:
    ///     `bs_amp_res` is the one-bit amplitude resolution flag.
    /// Why:
    ///      The SBR decoder reads it to build the frequency bands and limiter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bs_amp_res: number
    /// ```
    pub bs_amp_res: u8,
    /// What:
    ///     `bs_start_freq` is the four-bit start frequency index.
    /// Why:
    ///      The SBR decoder reads it to build the frequency bands and limiter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bs_start_freq: number
    /// ```
    pub bs_start_freq: u8,
    /// What:
    ///     `bs_stop_freq` is the four-bit stop frequency index.
    /// Why:
    ///      The SBR decoder reads it to build the frequency bands and limiter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bs_stop_freq: number
    /// ```
    pub bs_stop_freq: u8,
    /// What:
    ///     `bs_xover_band` is the three-bit crossover band index.
    /// Why:
    ///      The SBR decoder reads it to build the frequency bands and limiter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bs_xover_band: number
    /// ```
    pub bs_xover_band: u8,
    /// What:
    ///     `bs_freq_scale` is the two-bit frequency scale setting.
    /// Why:
    ///      The SBR decoder reads it to build the frequency bands and limiter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bs_freq_scale: number
    /// ```
    pub bs_freq_scale: u8,
    /// What:
    ///     `bs_alter_scale` is the one-bit alternate scale flag.
    /// Why:
    ///      The SBR decoder reads it to build the frequency bands and limiter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bs_alter_scale: number
    /// ```
    pub bs_alter_scale: u8,
    /// What:
    ///     `bs_noise_bands` is the two-bit noise band count setting.
    /// Why:
    ///      The SBR decoder reads it to build the frequency bands and limiter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bs_noise_bands: number
    /// ```
    pub bs_noise_bands: u8,
    /// What:
    ///     `bs_limiter_bands` is the two-bit limiter band setting.
    /// Why:
    ///      The SBR decoder reads it to build the frequency bands and limiter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bs_limiter_bands: number
    /// ```
    pub bs_limiter_bands: u8,
    /// What:
    ///     `bs_limiter_gains` is the two-bit limiter gain setting.
    /// Why:
    ///      The SBR decoder reads it to build the frequency bands and limiter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bs_limiter_gains: number
    /// ```
    pub bs_limiter_gains: u8,
    /// What:
    ///     `bs_interpol_freq` is the one-bit frequency interpolation flag.
    /// Why:
    ///      The SBR decoder reads it to build the frequency bands and limiter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bs_interpol_freq: number
    /// ```
    pub bs_interpol_freq: u8,
    /// What:
    ///     `bs_smoothing_mode` is the one-bit smoothing mode flag.
    /// Why:
    ///      The SBR decoder reads it to build the frequency bands and limiter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// bs_smoothing_mode: number
    /// ```
    pub bs_smoothing_mode: u8,
}

/// What:
///     `impl SbrHeader` holds the bitstream parser and the spec-default constructor for an SBR header.
/// Why:
///     Both the ELD config and an in-band SBR header build the same record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SbrHeader { /* parse and defaults */ }
/// ```
impl SbrHeader {
    /// Parse `sbr_header()`;
    /// absent optional groups take their spec defaults.
    ///
    /// # Errors
    ///
    /// What:
    ///     `parse(r)` reads an SBR header,
    ///     taking spec defaults for optional extra fields when their flags are clear.
    /// Why:
    ///     An in-band or ELD header has to fully determine the SBR band settings before reconstruction.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function parseSbrHeader(r: BitReader): SbrHeader { /* ... */ }
    /// ```
    pub fn parse(r: &mut BitReader) -> Result<Self> {
        let mut h = Self {
            bs_amp_res: r.read_u8(1)?,
            bs_start_freq: r.read_u8(4)?,
            bs_stop_freq: r.read_u8(4)?,
            bs_xover_band: r.read_u8(3)?,
            ..Self::defaults()
        };
        let _reserved = r.read_bits(2)?;
        let extra1 = r.read_bool()?;
        let extra2 = r.read_bool()?;
        if extra1 {
            h.bs_freq_scale = r.read_u8(2)?;
            h.bs_alter_scale = r.read_u8(1)?;
            h.bs_noise_bands = r.read_u8(2)?;
        }
        if extra2 {
            h.bs_limiter_bands = r.read_u8(2)?;
            h.bs_limiter_gains = r.read_u8(2)?;
            h.bs_interpol_freq = r.read_u8(1)?;
            h.bs_smoothing_mode = r.read_u8(1)?;
        }
        return Ok(h);
    }

    /// What:
    ///     `defaults()` returns the fixed spec defaults for fields absent when `bs_header_extra_1` or `_2` is zero.
    /// Why:
    ///     The parser starts from these defaults so absent groups still have defined values.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function sbrDefaults(): SbrHeader { return { /* defaults */ }; }
    /// ```
    #[must_use]
    pub fn defaults() -> Self {
        return Self {
            bs_amp_res: 1,
            bs_freq_scale: 2,
            bs_alter_scale: 1,
            bs_noise_bands: 2,
            bs_limiter_bands: 2,
            bs_limiter_gains: 2,
            bs_interpol_freq: 1,
            bs_smoothing_mode: 1,
            ..Default::default()
        };
    }
}

/// What:
///     `EldConfig` holds the ELD-specific configuration:
///     low-delay SBR presence,
///     its rate mode,
///     CRC flag and SBR headers.
/// Why:
///     ELD streams put low-delay SBR settings inside this config block.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EldConfig = { ldSbr: boolean; ldSbrDualRate: boolean; ldSbrCrc: boolean; sbrHeaders: SbrHeader[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EldConfig {
    /// What:
    ///     `ld_sbr` is whether low-delay SBR rides on the ELD core.
    /// Why:
    ///      The ELD decoder reads it to decide SBR rate and parse headers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ld_sbr: unknown
    /// ```
    pub ld_sbr: bool,
    /// What:
    ///     `ld_sbr_dual_rate` is whether low-delay SBR runs at twice the core rate.
    /// Why:
    ///      The ELD decoder reads it to decide SBR rate and parse headers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ld_sbr_dual_rate: unknown
    /// ```
    pub ld_sbr_dual_rate: bool,
    /// What:
    ///     `ld_sbr_crc` is whether low-delay SBR carries a CRC.
    /// Why:
    ///      The ELD decoder reads it to decide SBR rate and parse headers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ld_sbr_crc: unknown
    /// ```
    pub ld_sbr_crc: bool,
    /// What:
    ///     `sbr_headers` is the SBR headers,
    /// one per SBR element.
    /// Why:
    ///      The ELD decoder reads it to decide SBR rate and parse headers.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sbr_headers: unknown
    /// ```
    pub sbr_headers: Vec<SbrHeader>,
}
