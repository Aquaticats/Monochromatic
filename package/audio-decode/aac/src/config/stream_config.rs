//! What:
//!     The `StreamConfig` record that holds everything a parsed `AudioSpecificConfig` says about one stream,
//!     with its plain LC constructor and two queries.
//! Why:
//!     Every decoder stage reads its stream parameters from this record instead of re-parsing the config.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type StreamConfig = { objectType: number; /* ... */ };
//! ```

/// What:
///     `channels_for_config` maps a channel configuration number to its channel count.
/// Why:
///      The `channels` query falls back to it when no PCE is supplied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { channelsForConfig } from './object_types.ts';
/// ```
use super::object_types::channels_for_config;
/// What:
///     `sf_index_for_any_rate` maps a rate to its band-table index.
/// Why:
///      The plain LC constructor stores that index beside the rate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sfIndexForAnyRate } from './object_types.ts';
/// ```
use super::object_types::sf_index_for_any_rate;
/// What:
///     `channels_for_config` maps a channel configuration number to its channel count.
/// Why:
///      The `channels` query falls back to it when no PCE is present.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { channelsForConfig } from './object_types.ts';
/// ```
/// What:
///     `Pce` is the program config element the channel layout may come from.
/// Why:
///      A stream with channel configuration 0 names its channels through a PCE.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Pce } from './program_config_element.ts';
/// ```
use super::program_config_element::Pce;
/// What:
///     `EldConfig` is the ELD-specific configuration record.
/// Why:
///      An ELD stream's low-delay SBR settings live in this optional field.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { EldConfig } from './sbr_header.ts';
/// ```
use super::sbr_header::EldConfig;

/// What:
///     `StreamConfig` is the complete result of parsing an `AudioSpecificConfig`:
///     core object type,
///     rates,
///     channel layout,
///     frame length,
///     resilience flags and SBR/PS signalling.
/// Why:
///     Every decoder stage takes its stream parameters from this one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StreamConfig = { objectType: number; sampleRate: number; /* ... */ };
/// ```
/// Everything an `AudioSpecificConfig` says about a stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamConfig {
    /// The CORE audio object type (5/29 unwrapped to what they extend).
    pub object_type: u8,
    /// Core `samplingFrequencyIndex` as used for table lookups (escaped rates are mapped to the nearest table,
    /// ISO Table 4.82).
    pub sf_index: u8,
    /// Core sample rate.
    /// What:
    ///     `sample_rate` is the core sample rate in hertz.
    /// Why:
    ///      The decoder reads it to configure parsing,
    /// synthesis or SBR.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sample_rate: unknown
    /// ```
    pub sample_rate: u32,
    /// What:
    ///     `channel_config` is the four-bit channel configuration value,
    /// 0 when a PCE supplies the layout.
    /// Why:
    ///      The decoder reads it to configure parsing,
    /// synthesis or SBR.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// channel_config: unknown
    /// ```
    pub channel_config: u8,
    /// Present when `channel_config == 0` (and possibly also in-band).
    /// What:
    ///     `pce` is the optional program config element when channel_config is 0.
    /// Why:
    ///      The decoder reads it to configure parsing,
    /// synthesis or SBR.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// pce: unknown
    /// ```
    pub pce: Option<Pce>,
    /// Samples per channel per frame of the core:
    /// 1024/960 (GA),
    /// 512/480 (LD/ELD).
    /// What:
    ///     `frame_length` is the samples per channel per frame:
    /// 1024 or 960 for GA,
    /// 512 or 480 for LD/ELD.
    /// Why:
    ///      The decoder reads it to configure parsing,
    /// synthesis or SBR.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// frame_length: unknown
    /// ```
    pub frame_length: usize,
    /// What:
    ///     `depends_on_core_coder` is whether a core coder delay follows.
    /// Why:
    ///      The decoder reads it to configure parsing,
    /// synthesis or SBR.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// depends_on_core_coder: unknown
    /// ```
    pub depends_on_core_coder: bool,
    /// What:
    ///     `core_coder_delay` is the fourteen-bit core coder delay when present.
    /// Why:
    ///      The decoder reads it to configure parsing,
    /// synthesis or SBR.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// core_coder_delay: unknown
    /// ```
    pub core_coder_delay: u16,
    /// What:
    ///     `section_data_resilience` is the ER section resilience flag.
    /// Why:
    ///      The decoder reads it to configure parsing,
    /// synthesis or SBR.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// section_data_resilience: unknown
    /// ```
    pub section_data_resilience: bool,
    /// What:
    ///     `scalefactor_data_resilience` is the ER scale-factor resilience flag.
    /// Why:
    ///      The decoder reads it to configure parsing,
    /// synthesis or SBR.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// scalefactor_data_resilience: unknown
    /// ```
    pub scalefactor_data_resilience: bool,
    /// What:
    ///     `spectral_data_resilience` is the ER spectral resilience flag.
    /// Why:
    ///      The decoder reads it to configure parsing,
    /// synthesis or SBR.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// spectral_data_resilience: unknown
    /// ```
    pub spectral_data_resilience: bool,
    /// `epConfig` (ER object types only;
    /// 0 = no error protection).
    /// What:
    ///     `ep_config` is the two-bit error-protection selector for ER object types.
    /// Why:
    ///      The decoder reads it to configure parsing,
    /// synthesis or SBR.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ep_config: unknown
    /// ```
    pub ep_config: u8,
    /// SBR explicitly signalled present (hierarchical or backward-compatible).
    /// What:
    ///     `sbr` is whether SBR is explicitly signalled present.
    /// Why:
    ///      The decoder reads it to configure parsing,
    /// synthesis or SBR.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sbr: unknown
    /// ```
    pub sbr: bool,
    /// SBR explicitly signalled ABSENT (`sbrPresentFlag = 0`):
    /// implicit SBR in the fill elements must then be ignored.
    /// What:
    ///     `sbr_explicitly_absent` is whether SBR was explicitly signalled absent,
    /// so in-band fill SBR is ignored.
    /// Why:
    ///      The decoder reads it to configure parsing,
    /// synthesis or SBR.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sbr_explicitly_absent: unknown
    /// ```
    pub sbr_explicitly_absent: bool,
    /// What:
    ///     `ps` is whether parametric stereo is signalled.
    /// Why:
    ///      The decoder reads it to configure parsing,
    /// synthesis or SBR.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ps: unknown
    /// ```
    pub ps: bool,
    /// Output rate after SBR (equals `sample_rate` when there is no SBR).
    /// What:
    ///     `ext_sample_rate` is the output rate after SBR,
    /// equal to sample_rate without SBR.
    /// Why:
    ///      The decoder reads it to configure parsing,
    /// synthesis or SBR.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ext_sample_rate: unknown
    /// ```
    pub ext_sample_rate: u32,
    /// An extension rate was signalled even though SBR presence stays
    /// implicit (a sync extension naming the core rate).
    /// If SBR then appears it runs downsampled,
    /// at this rate.
    /// What:
    ///     `ext_rate_signalled` is whether an extension rate was signalled while SBR presence stays implicit.
    /// Why:
    ///      The decoder reads it to configure parsing,
    /// synthesis or SBR.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// ext_rate_signalled: unknown
    /// ```
    pub ext_rate_signalled: bool,
    /// What:
    ///     `eld` is the optional ELD-specific configuration.
    /// Why:
    ///      The decoder reads it to configure parsing,
    /// synthesis or SBR.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// eld: unknown
    /// ```
    pub eld: Option<EldConfig>,
}

/// What:
///     `impl StreamConfig` holds the plain LC constructor and the two configuration queries the decoder uses.
/// Why:
///     A stream config can be built from an ADTS header or queried for its channel count or ER status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class StreamConfig { /* lc, isEr, channels */ }
/// ```
impl StreamConfig {
    /// A plain AAC-LC configuration (what an ADTS header or the simple `AudioSpecificConfig` describes).
    #[must_use]
    /// What:
    ///     `lc(object_type, sample_rate, channel_config)` builds a plain AAC-LC config with a 1024-sample frame and no SBR or resilience flags.
    /// Why:
    ///     ADTS headers and the short `AudioSpecificConfig` path describe only this simple shape.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function lc(objectType: number, sampleRate: number, channelConfig: number): StreamConfig { /* defaults */ }
    /// ```
    pub fn lc(
        object_type: u8,
        sample_rate: u32,
        channel_config: u8,
    ) -> Self {
        return Self {
            object_type,
            sf_index: sf_index_for_any_rate(sample_rate),
            sample_rate,
            channel_config,
            pce: None,
            frame_length: 1024,
            depends_on_core_coder: false,
            core_coder_delay: 0,
            section_data_resilience: false,
            scalefactor_data_resilience: false,
            spectral_data_resilience: false,
            ep_config: 0,
            sbr: false,
            sbr_explicitly_absent: false,
            ps: false,
            ext_sample_rate: sample_rate,
            ext_rate_signalled: false,
            eld: None,
        };
    }

    /// Is this an error-resilient (ER) object type,
    /// i.e. `er_raw_data_block`?
    /// What:
    ///     `is_er()` is true for the error-resilient object types 17 through 27 and ELD 39.
    /// Why:
    ///     ER streams use a different raw data block shape and carry an error-protection selector.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// isEr(): boolean { return [17, 19, 20, 21, 22, 23, 24, 25, 26, 27, 39].includes(this.objectType); }
    /// ```
    #[must_use]
    pub fn is_er(&self) -> bool {
        return matches!(
            self.object_type,
            17 | 19 | 20 | 21 | 22 | 23 | 24 | 25 | 26 | 27 | 39
        );
    }

    /// Channels described by the configuration (0 if unknown).
    #[must_use]
    pub fn channels(&self) -> usize {
        if let Some(p) = &self.pce {
            return p.channels();
        }
        return channels_for_config(self.channel_config);
    }
}
