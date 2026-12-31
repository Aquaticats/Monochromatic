//! Building,
//! configuring and rewinding an AAC `Decoder`.
//!
//! What:
//!     `with_stream_config` checks the profile's supported options,
//!     chooses the cached synthesis windows,
//!     allocates channel storage and the element table,
//!     and configures the initial output layout.
//!     `new` builds a plain AAC-LC stereo decoder,
//!     `rewind_lc` clears state for a seek without reallocating,
//!     and the SBR phase methods store or report the phase at a repeated in-band header.
//! Why:
//!     Windows are computed once per transform length and shared,
//!     while a seek should reuse buffers
//!     when the stream layout cannot have changed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // class Decoder { static new(rate: number): Decoder; static withStreamConfig(cfg: StreamConfig): Decoder; rewindLc(): boolean; }
//! ```

/// What:
///     the channel state and syntax types construction and rewind touch.
/// Why:
///     the module is split by role,
///     so each sibling lists the names it uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import from ./channel.ts
/// ```
use super::channel::{
    Ics,
    Syntax,
};
/// What:
///     `Element` is one channel element's persistent state,
///     stored boxed in the decoder's table.
/// Why:
///     `with_stream_config` builds the empty four-by-sixteen element table that routing later fills.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { Element } from './element.ts';
/// ```
use super::element::Element;
/// What:
///     the names imported on this `use` line.
/// Why:
///     this file reads or calls them,
///     so they are imported instead of written as full paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import those names from the module named on the use line
/// ```
use super::layout::{
    self,
    OutputConfig,
    TYPE_CPE,
    TYPE_SCE,
};
/// What:
///     the names imported on this `use` line.
/// Why:
///     this file reads or calls them,
///     so they are imported instead of written as full paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import those names from the module named on the use line
/// ```
use super::{
    INITIAL_RNG,
    synth,
};
/// What:
///     the names imported on this `use` line.
/// Why:
///     this file reads or calls them,
///     so they are imported instead of written as full paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import those names from the module named on the use line
/// ```
use crate::config::StreamConfig;
/// What:
///     the names imported on this `use` line.
/// Why:
///     this file reads or calls them,
///     so they are imported instead of written as full paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import those names from the module named on the use line
/// ```
use crate::config::aot;
/// What:
///     the names imported on this `use` line.
/// Why:
///     this file reads or calls them,
///     so they are imported instead of written as full paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import those names from the module named on the use line
/// ```
use crate::sbr::dec::SbrPhase;
/// What:
///     the names imported on this `use` line.
/// Why:
///     this file reads or calls them,
///     so they are imported instead of written as full paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import those names from the module named on the use line
/// ```
use crate::{
    Error,
    Result,
};

/// What:
///     the methods grouped on the type named on this `impl` line.
/// Why:
///     grouping methods on one type keeps its state and its operations together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class C { /* methods */ }
/// ```
impl super::Decoder {
    /// Monochromatic:
    /// use a phase observed at the same packet during uninterrupted playback of this stream.
    /// Applies only to the next packet.
    pub fn restore_sbr_phase(
        &mut self,
        phase: SbrPhase,
    ) {
        self.restore_sbr = Some(phase);
    }

    /// The noise and sinusoid positions before synthesis of the last valid in-band SBR header.
    /// A packet without a header has no observation.
    #[must_use]
    pub fn observed_sbr_phase(&self) -> Option<SbrPhase> {
        return self.observed_sbr;
    }

    /// Monochromatic:
    /// restart an ordinary mono or stereo AAC-LC stream without releasing and reallocating its channels.
    /// In-band layout changes,
    /// incomplete packets and extension profiles need a new decoder instead.
    pub fn rewind_lc(&mut self) -> bool {
        let cc = self.cfg.channel_config;
        if self.cfg.object_type != aot::AAC_LC
            || self.cfg.sbr
            || self.cfg.ps
            || self.cfg.pce.is_some()
            || !matches!(cc, 1 | 2)
            || self.chan_config != cc
            || self.saw_sbr
            || self.partial
            || self.discovery.is_some()
        {
            return false;
        }
        let ty = if cc == 1 { TYPE_SCE } else { TYPE_CPE };
        // Keep only the original one-element layout. Two separate single-channel
        // elements may have replaced a pair without changing the channel count.
        if self.oc.map.len() != 1
            || self.oc.map[0].syn_ele != ty
            || self.oc.map[0].id != 0
            || self.oc.outputs.len() != usize::from(cc)
            || self.elements.iter().flatten().flatten().count() != 1
        {
            return false;
        }
        let Some(element) = self.elements[usize::from(ty)][0].as_deref_mut() else {
            return false;
        };
        for channel in &mut element.ch[..usize::from(cc)] {
            channel.ics = Ics::default();
            channel.data.band_type.fill(0);
            channel.data.sfo.fill(0);
            channel.data.tns = Default::default();
            channel.data.coeffs.fill(0.0);
            channel.data.quant.fill(0);
            channel.saved.fill(0.0);
            channel.output.fill(0.0);
        }
        // Prediction and long-term prediction are absent from AAC-LC. Mono's
        // unused second channel is touched only by extensions excluded here.
        element.present = false;
        element.ms_mask.fill(false);
        element.ms_present = 0;
        element.common_window = false;
        self.buf.fill(0.0);
        self.tags_mapped = 0;
        self.rng = INITIAL_RNG;
        self.locked = false;
        return true;
    }

    /// A plain AAC-LC decoder at `sample_rate` (layout learned from the stream).
    ///
    /// # Panics
    ///
    /// Never:
    /// an unsupported `sample_rate` falls back to 44.1 kHz,
    /// and that AAC-LC stereo configuration is always accepted.
    #[must_use]
    pub fn new(sample_rate: u32) -> Self {
        // Cannot fail: AAC-LC stereo at 44.1 kHz is always a supported configuration.
        return match Self::with_stream_config(StreamConfig::lc(2, sample_rate, 0)) {
            Ok(decoder) => decoder,
            Err(_) => {
                return Self::with_stream_config(StreamConfig::lc(2, 44100, 0))
                    .expect("AAC-LC stereo at 44.1 kHz is always accepted");
            }
        };
    }

    /// A decoder for a fully parsed configuration.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Unsupported`] or [`Error::InvalidData`] for a configuration this decoder cannot run.
    pub fn with_stream_config(cfg: StreamConfig) -> Result<Self> {
        let syntax = Syntax {
            aot: cfg.object_type,
            sf_index: cfg.sf_index,
            frame_len: cfg.frame_length,
        };
        match cfg.object_type {
            aot::AAC_MAIN
            | aot::AAC_LC
            | aot::AAC_SSR
            | aot::AAC_LTP
            | aot::ER_AAC_LC
            | aot::ER_AAC_LTP => {}
            aot::ER_AAC_LD => {
                if !(3..=7).contains(&cfg.sf_index) {
                    return Err(Error::invalid("aac: invalid low-delay sampling rate"));
                }
            }
            aot::ER_AAC_ELD => {}
            o => {
                return Err(Error::unsupported(format!(
                    "aac: object type {o} not supported"
                )));
            }
        }
        if cfg.section_data_resilience
            || cfg.scalefactor_data_resilience
            || cfg.spectral_data_resilience
        {
            return Err(Error::unsupported(
                "aac: error-resilience data tools (HCR/RVLC/VCB11) are not supported",
            ));
        }
        // The LTP history and its state update are built on 1024-sample frames;
        // a 960-sample LTP stream used to reach them and index past the frame.
        if cfg.object_type == aot::AAC_LTP && cfg.frame_length != 1024 {
            return Err(Error::unsupported(
                "aac: AAC-LTP with 960-sample frames is not supported",
            ));
        }
        // Each legal transform length has a distinct immutable window.
        // Computing a Kaiser-Bessel derived window on every open dominated setup.
        // Low-delay transforms use their own sine windows and never index the
        // general-audio window at the low-delay length.
        let fl = cfg.frame_length;
        let low = matches!(cfg.object_type, aot::ER_AAC_LD | aot::ER_AAC_ELD);
        let win_len = if low { 1024 } else { fl };
        /// What:
        ///     a process-wide cache value.
        /// Why:
        ///     it is built once and shared by every decoder instead of per stream.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // static const value: T
        /// ```
        static LONG: std::sync::OnceLock<synth::Windows> = std::sync::OnceLock::new();
        /// What:
        ///     a process-wide cache value.
        /// Why:
        ///     it is built once and shared by every decoder instead of per stream.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // static const value: T
        /// ```
        static SHORT: std::sync::OnceLock<synth::Windows> = std::sync::OnceLock::new();
        let windows = match win_len {
            1024 => &LONG,
            960 => &SHORT,
            _ => return Err(Error::unsupported("unsupported AAC transform length")),
        };
        let cached_windows = match windows.get() {
            Some(existing) => existing,
            None => {
                let _ = windows.set(synth::Windows::new(win_len));
                windows.get().expect("the window was just initialised")
            }
        };
        let mut elements: Vec<Vec<Option<Box<Element>>>> = Vec::with_capacity(4);
        for _ in 0..4 {
            let mut row = Vec::with_capacity(16);
            for _ in 0..16 {
                row.push(None);
            }
            elements.push(row);
        }
        let mut d = Self {
            windows: cached_windows,
            syntax,
            partial: false,
            ld_sine: if low {
                crate::dsp::sine_window(2 * fl)[..fl].to_vec()
            } else {
                Vec::new()
            },
            ld_low_overlap: if low {
                crate::dsp::sine_window(2 * (fl / 4))[..fl / 4].to_vec()
            } else {
                Vec::new()
            },
            elements,
            oc: OutputConfig::default(),
            chan_config: cfg.channel_config,
            tags_mapped: 0,
            rng: INITIAL_RNG,
            saw_sbr: false,
            restore_sbr: None,
            observed_sbr: None,
            sbr_state: if cfg.sbr {
                Some(true)
            } else if cfg.sbr_explicitly_absent {
                Some(false)
            } else {
                None
            },
            ps_state: if cfg.ps { Some(true) } else { None },
            locked: false,
            buf: vec![0.0; 2048],
            discovery: if cfg.channel_config == 0 && cfg.pce.is_none() {
                Some(Vec::new())
            } else {
                None
            },
            cfg,
        };
        d.configure_initial()?;
        return Ok(d);
    }

    /// The configuration this decoder runs.
    #[must_use]
    pub fn stream_config(&self) -> &StreamConfig {
        return &self.cfg;
    }

    /// What:
    ///     a function of this module.
    /// Why:
    ///     another function here calls it for its step of decoding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function name(...) { /* ... */ }
    /// ```
    fn configure_initial(&mut self) -> Result<()> {
        let map = if let Some(p) = &self.cfg.pce {
            layout::pce_layout(p)
        } else if self.cfg.channel_config != 0 {
            match layout::default_layout(self.cfg.channel_config, false) {
                Some(rows) => rows,
                None => return Err(Error::unsupported("aac: unsupported channel configuration")),
            }
        } else {
            return Ok(()); // layout learned from an in-band PCE
        };
        // A mono program carrying SBR may carry implicit PS: FFmpeg outputs it
        // as stereo, and so do we.
        let mut channel_count = 0usize;
        for tag in map.iter() {
            channel_count += 1 + usize::from(tag.syn_ele == TYPE_CPE) * usize::from(tag.pos != 5);
        }
        let mono = channel_count <= 1;
        if !mono {
            self.ps_state = Some(false);
        } else if self.sbr_state == Some(true) && self.ps_state.is_none() {
            self.ps_state = Some(true);
        }
        self.output_configure(map);
        return Ok(());
    }
}
