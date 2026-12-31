//! Building,
//! configuring and rewinding an AAC `Decoder`.
//!
//! What:
//!     `Decoder::with_stream_config` checks the configuration a stream declares
//!     (object type,
//!     error-resilience tools,
//!     frame length and channel layout),
//!     picks the synthesis windows for the frame length,
//!     allocates the element table and the decoder's working buffers,
//!     and runs `configure_initial` to build the first output layout and speaker order.
//!     `Decoder::new` builds a plain AAC-LC stereo decoder with a fallback rate,
//!     `Decoder::rewind_lc` clears a fixed-layout AAC-LC stream for a seek without reallocating,
//!     and the SBR phase methods store or report the noise and sinusoid positions of a repeated in-band SBR header.
//! Why:
//!     A song's AudioSpecificConfig arrives before the first packet,
//!     so the decoder must reject profiles it cannot run and size everything once per stream.
//!     Windows are expensive to compute and never change for a transform length,
//!     while a seek should reuse the channel buffers when the stream layout cannot have changed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // class Decoder {
//! //   static new(rate: number): Decoder;
//! //   static withStreamConfig(cfg: StreamConfig): Decoder;
//! //   rewindLc(): boolean;
//! //   restoreSbrPhase(phase: SbrPhase): void;
//! //   observedSbrPhase(): SbrPhase | undefined;
//! // }
//! ```

/// What:
///     `Ics`,
///     a channel's side information,
///     is the type `rewind_lc` resets with `Ics::default()`.
///     `Syntax`,
///     one stream's object type,
///     sampling-frequency index and frame length,
///     is the small copy every channel parser receives.
/// Why:
///     `with_stream_config` builds `Syntax` once from the stream configuration,
///     and `rewind_lc` clears each active channel's `Ics` so a seek starts from default window state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { Ics, Syntax } from './channel.ts';
/// ```
use super::channel::{
    Ics,
    Syntax,
};
/// What:
///     `Element` is one channel element's persistent decode state:
///     its one or two channels,
///     common-window flags,
///     M/S mask,
///     coupling data and SBR payload.
/// Why:
///     `with_stream_config` builds an empty four-by-sixteen table of optional elements,
///     and `rewind_lc` clears the one element an ordinary mono or stereo stream owns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { Element } from './element.ts';
/// ```
use super::element::Element;
/// What:
///     `layout` is the layout module,
///     read here for its `POS_CC` group code;
///     `OutputConfig` is the resolved output speaker layout;
///     `TYPE_CPE` and `TYPE_SCE` are the element types of a channel pair and a single channel.
/// Why:
///     `with_stream_config` starts from an empty `OutputConfig`,
///     `rewind_lc` checks the element type `TYPE_SCE` or `TYPE_CPE` is the only one left,
///     `configure_initial` counts channels by checking `TYPE_CPE` rows,
///     and `POS_CC` marks a row whose position is coupling,
///     not a loudspeaker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { layout, OutputConfig, TYPE_CPE, TYPE_SCE } from './layout.ts';
/// ```
use super::layout::{
    self,
    OutputConfig,
    TYPE_CPE,
    TYPE_SCE,
};
/// What:
///     `INITIAL_RNG` is the seed of the decoder's linear-congruential noise generator,
///     and `synth` is the synthesis module whose `Windows` type is cached here.
/// Why:
///     `rewind_lc` resets `self.rng` to the same seed a fresh decoder starts with,
///     and `with_stream_config` asks `synth::Windows::new` to build a cached window pair.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { INITIAL_RNG, synth } from './index.ts';
/// ```
use super::{
    INITIAL_RNG,
    synth,
};
/// What:
///     `StreamConfig` carries everything an AudioSpecificConfig declared:
///     object type,
///     sample rate,
///     frame length,
///     channel configuration and PCE,
///     resilience flags and SBR/PS presence and rates.
/// Why:
///     The decoder copies it into `self.cfg` and reads it again on every rewind check
///     and when output rate or SBR behaviour is queried.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { StreamConfig } from '../config.ts';
/// ```
use crate::config::StreamConfig;
/// What:
///     `aot` is the module of Audio Object Type constants (AAC Main,
///     LC,
///     SSR,
///     LTP,
///     ER AAC LC/LTP/LD/ELD),
///     read here to recognise supported profiles and low-delay ones.
/// Why:
///     `with_stream_config` matches `cfg.object_type` against these names,
///     and `rewind_lc` requires the plain `aot::AAC_LC` profile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { aot } from '../config.ts';
/// ```
use crate::config::aot;
/// What:
///     `SbrPhase` is the pair of noise and sinusoid table positions one SBR channel reached
///     before its last valid in-band header.
/// Why:
///     The public restore/observe methods pass this copyable value to and from the MP4 caller
///     without exposing the SBR decoder's internal state type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import type { SbrPhase } from '../sbr/dec.ts';
/// ```
use crate::sbr::dec::SbrPhase;
/// What:
///     `Error` is the crate's error type,
///     with constructors for invalid data and unsupported features;
///     `Result<T>` is shorthand for `Result<T, Error>`.
/// Why:
///     `with_stream_config` and `configure_initial` return `Result<Self>` or `Result<()>`
///     and report an unsupported profile,
///     configuration or transform length through `Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { Error, type Result } from '../lib.ts';
/// ```
use crate::{
    Error,
    Result,
};

/// What:
///     `impl super::Decoder` adds stream setup,
///     rewind and SBR phase access to the decoder type defined in `mod.rs`.
/// Why:
///     Setup and reset run once per stream open or seek rather than per frame,
///     so they live in their own file while still parking their state on `Decoder`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class Decoder { /* setup methods */ }
/// ```
impl super::Decoder {
    /// What:
    ///     `restore_sbr_phase(phase)` stores the SBR noise and sinusoid table positions
    ///     that uninterrupted playback observed for this stream.
    ///     `advance` clears the stored phase after the next packet,
    ///     so the value applies to one packet only.
    /// Why:
    ///     After a seek the MP4 caller replays a repeated in-band header;
    ///     restoring the phase makes the high-frequency noise and sinusoids continue
    ///     where continuous playback left them instead of restarting at zero.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // restoreSbrPhase(phase: SbrPhase): void { this.restoreSbr = phase; }
    /// ```
    pub fn restore_sbr_phase(
        &mut self,
        phase: SbrPhase,
    ) {
        // What: `self.restore_sbr = Some(phase)` wraps the copyable `SbrPhase` in the present
        // `Option` variant and stores it on the decoder; `&mut self` borrows the decoder
        // for mutation because the field changes.
        // Why: The next `advance` and `synthesis` can then take it.
        // Gotcha: `Some(phase)` is not a TS type wrapper; it is the present branch of
        // `Option<SbrPhase>`, the Rust shape of `SbrPhase | undefined`.
        // In TS you'd write (pseudocode):
        // ```ts
        // this.restoreSbr = phase;
        // ```
        self.restore_sbr = Some(phase);
    }

    /// What:
    ///     `observed_sbr_phase()` returns the noise and sinusoid positions that the last
    ///     decoded packet's valid in-band SBR header recorded,
    ///     or `None` if that packet had no header.
    /// Why:
    ///     The MP4 caller uses this value to build the seek history and replay it later;
    ///     reading the field does not change the decoder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // observedSbrPhase(): SbrPhase | undefined { return this.observedSbr; }
    /// ```
    #[must_use]
    pub fn observed_sbr_phase(&self) -> Option<SbrPhase> {
        // What: `return self.observed_sbr;` copies the `Option<SbrPhase>` field out of the
        // borrowed decoder (`&self` is a read-only borrow, and `Option<SbrPhase>` is `Copy`).
        // Why: The caller learns whether a header was seen and its positions without borrowing state.
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.observedSbr;
        // ```
        return self.observed_sbr;
    }

    /// What:
    ///     `rewind_lc()` clears the mutable decode state of an ordinary mono or stereo
    ///     AAC-LC stream so it can start reading from a new position,
    ///     and returns `true` when it did so.
    ///     It returns `false` for any other stream or layout,
    ///     telling the caller to build a fresh decoder instead.
    /// Why:
    ///     Seeking in a plain AAC-LC song repeats packet decoding from an earlier point.
    ///     Reusing the allocated channel buffers saves an allocation and keeps the stream's
    ///     shared windows pointer intact;
    ///     HE-AAC,
    ///     PS,
    ///     PCE and layout changes need fresh state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // rewindLc(): boolean {
    /// //   if (this.cfg.object_type !== AAC_LC || this.cfg.sbr || ...) return false;
    /// //   const ty = this.cfg.channel_config === 1 ? TYPE_SCE : TYPE_CPE;
    /// //   if (this.oc.map.length !== 1 || this.oc.map[0].syn_ele !== ty || ...) return false;
    /// //   const element = this.elements[ty][0]; if (!element) return false;
    /// //   for (const channel of element.ch.slice(0, this.cfg.channel_config)) resetChannel(channel);
    /// //   resetElement(element); this.buf.fill(0); this.tags_mapped = 0; this.rng = INITIAL_RNG; this.locked = false; return true;
    /// // }
    /// ```
    pub fn rewind_lc(&mut self) -> bool {
        // What: `cc` copies the configured channel count (1 mono or 2 stereo) as `u8`.
        // Why: Both the guard below and the per-channel reset loop need the number.
        // In TS you'd write (pseudocode):
        // ```ts
        // const cc = this.cfg.channel_config;
        // ```
        let cc = self.cfg.channel_config;
        // What: `if ...` rejects every stream whose state cannot be cleared safely:
        // not AAC-LC, SBR or PS flags set, a PCE layout,
        // a channel configuration other than mono/stereo, a configuration changed in-band
        // (`self.chan_config != cc`), an SBR payload seen, a half-failed previous packet,
        // or a discovered layout still collecting.
        // Why: Those streams either allocate extension state, change the layout later,
        // or have partially parsed elements that a reset would not make consistent;
        // a fresh decoder is safer for them.
        // Gotcha: `matches!(cc, 1 | 2)` is Rust's pattern test for "cc is 1 or 2";
        // it compiles to a simple comparison without allocating.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.cfg.object_type !== AAC_LC || this.cfg.sbr || this.cfg.ps || this.cfg.pce !== undefined || !(cc === 1 || cc === 2) || this.chanConfig !== cc || this.sawSbr || this.partial || this.discovery !== undefined) return false;
        // ```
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
            // What: `return false;` tells the caller to construct a fresh decoder instead.
            // Why: None of the above streams can be made identical to a new decoder by clearing fields.
            return false;
        }
        // What: `ty` is the element table row type this stream uses: `TYPE_SCE` for one mono
        // channel or `TYPE_CPE` for a stereo pair.
        // Why: The original one-element layout row must still be that element type.
        // In TS you'd write (pseudocode):
        // ```ts
        // const ty = cc === 1 ? TYPE_SCE : TYPE_CPE;
        // ```
        let ty = if cc == 1 { TYPE_SCE } else { TYPE_CPE };
        // Keep only the original one-element layout. Two separate single-channel
        // elements may have replaced a pair without changing the channel count.
        // What: This compound condition checks that `oc.map` has exactly one row,
        // whose element type is `ty`, whose tag is 0, whose output count equals `cc`,
        // and that the element table holds exactly one allocated `Box<Element>`.
        // Why: A changed map (for example stereo rewritten to two SCEs by a mis-tagged stream)
        // is not the original allocation; resetting it would leave the wrong number of channels.
        // `iter().flatten().flatten()` walks the two-level table's present `Option<Box<Element>>`s
        // and counts them.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.oc.map.length !== 1 || this.oc.map[0].syn_ele !== ty || this.oc.map[0].id !== 0 || this.oc.outputs.length !== cc || countPresentElements(this.elements) !== 1) return false;
        // ```
        if self.oc.map.len() != 1
            || self.oc.map[0].syn_ele != ty
            || self.oc.map[0].id != 0
            || self.oc.outputs.len() != usize::from(cc)
            || self.elements.iter().flatten().flatten().count() != 1
        {
            // What: `return false;` sends the seek to a fresh decoder when the layout is not original.
            // Why: Reusing a changed layout could route old channel state into new output channels.
            return false;
        }
        // What: `let Some(element) = ... else { return false; };` borrows the single element
        // mutably from `elements[ty][0]`; `as_deref_mut()` turns `&mut Option<Box<Element>>`
        // into `Option<&mut Element>`. The `else` runs when that slot is `None`.
        // Why: The reset loop needs `&mut Element`; `let ... else` keeps the failure path
        // next to the destructuring instead of nesting the whole function in a match.
        // Gotcha: `&mut` is a mutable borrow checked by the compiler; no other borrow of
        // `self.elements` may live while `element` is used.
        // In TS you'd write (pseudocode):
        // ```ts
        // const element = this.elements[ty][0];
        // if (element === undefined) return false;
        // ```
        let Some(element) = self.elements[usize::from(ty)][0].as_deref_mut() else {
            return false;
        };
        // What: `for channel in &mut element.ch[..usize::from(cc)]` iterates only the active
        // channel states of the element, one for mono and two for stereo.
        // Why: Mono's unused second `Sce` is never written by AAC-LC decoding
        // (the guard above excludes the extensions that might touch it via SBR/PS).
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const channel of element.ch.slice(0, cc)) { ... }
        // ```
        for channel in &mut element.ch[..usize::from(cc)] {
            // What: `channel.ics = Ics::default();` resets side information to a fresh default.
            // Why: A new decoder starts with default window sequence, shape, bands and selection.
            // In TS you'd write (pseudocode):
            // ```ts
            // channel.ics = defaultIcs();
            // ```
            channel.ics = Ics::default();
            // What: `.fill(0)` overwrites every entry of the fixed arrays and lists below:
            // band types, scalefactors, TNS filter state, spectrum coefficients, quantised scratch,
            // overlap history (`saved`) and current output (`output`).
            // Why: All of them survive packets, so a seek must start with silence and zeroed state
            // exactly like a new decoder; `fill` reuses the allocated capacity.
            // In TS you'd write (pseudocode):
            // ```ts
            // channel.data.band_type.fill(0); channel.data.sfo.fill(0); channel.data.tns = defaultTns();
            // channel.data.coeffs.fill(0); channel.data.quant.fill(0); channel.saved.fill(0); channel.output.fill(0);
            // ```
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
        // What: These four fields of the element are cleared:
        // `present` marks whether the frame parsed this element,
        // `ms_mask` is the per-band M/S stereo mask,
        // `ms_present` is its 2-bit code,
        // and `common_window` says whether both channels share one window.
        // Why: The next frame sets them as it parses; a seek must not let a stale
        // `present` flag render old samples or an old mask change stereo.
        // In TS you'd write (pseudocode):
        // ```ts
        // element.present = false; element.msMask.fill(false); element.msPresent = 0; element.commonWindow = false;
        // ```
        element.present = false;
        element.ms_mask.fill(false);
        element.ms_present = 0;
        element.common_window = false;
        // What: `self.buf.fill(0.0)` zeroes the 2048-sample scratch buffer that the inverse MDCT
        // writes before windowing.
        // Why: No previous frame's transform scratch may leak into the next window.
        // In TS you'd write (pseudocode):
        // ```ts
        // this.buf.fill(0);
        // ```
        self.buf.fill(0.0);
        // What: `tags_mapped = 0` restarts the per-frame element arrival counter,
        // `rng = INITIAL_RNG` reseeds the noise generator,
        // and `locked = false` forgets that audio has been parsed.
        // Why: All three behave exactly as on a new stream; in particular the noise generator
        // must produce the same sample sequence after a seek.
        // In TS you'd write (pseudocode):
        // ```ts
        // this.tagsMapped = 0; this.rng = INITIAL_RNG; this.locked = false;
        // ```
        self.tags_mapped = 0;
        self.rng = INITIAL_RNG;
        self.locked = false;
        // What: `return true;` reports that the decoder was successfully rewound in place.
        // Why: The caller then continues feeding packets without allocating a new decoder.
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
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
        // What: `match Self::with_stream_config(...)` tries an AAC-LC stereo decoder at the
        // requested rate. `Ok(decoder)` returns it; `Err(_)` falls into the fallback branch
        // that uses 44,100 Hz, whose `.expect(...)` makes a panic impossible.
        // Why: A caller's rate may be unsupported; falling back to 44.1 kHz lets the decoder
        // still open, while the configuration is otherwise identical.
        // Gotcha: `Ok(...)` and `Err(...)` are the two variants of `Result`;
        // `Err(_)` ignores the error value because only the fallback matters here.
        // In TS you'd write (pseudocode):
        // ```ts
        // try { return new Decoder(lc(2, sample_rate, 0)); } catch { return new Decoder(lc(2, 44100, 0)); }
        // ```
        return match Self::with_stream_config(StreamConfig::lc(2, sample_rate, 0)) {
            Ok(decoder) => decoder,
            Err(_) => {
                // What: `Self::with_stream_config(StreamConfig::lc(2, 44100, 0)).expect(...)`
                // builds the fallback and panics only if it unexpectedly fails.
                // Why: The configuration assertion at construction says AAC-LC stereo at 44.1 kHz
                // is always supported, so this unwrap-like call documents that invariant.
                // In TS you'd write (pseudocode):
                // ```ts
                // return new Decoder(lc(2, 44100, 0));
                // ```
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
        // What: `syntax` copies the three values every channel parser needs:
        // audio object type, sampling-frequency index and frame length.
        // Why: Passing the small `Syntax` avoids handing the whole `StreamConfig` to parsers.
        // In TS you'd write (pseudocode):
        // ```ts
        // const syntax = { aot: cfg.object_type, sf_index: cfg.sf_index, frame_len: cfg.frame_length };
        // ```
        let syntax = Syntax {
            aot: cfg.object_type,
            sf_index: cfg.sf_index,
            frame_len: cfg.frame_length,
        };
        // What: `match cfg.object_type` accepts AAC Main, LC, SSR and LTP, and the error-resilient
        // LC/LTP/LD/ELD object types; for `ER_AAC_LD` it requires the sampling-frequency index
        // to be 3..=7 (the low-delay rate table), and every other object type returns
        // `Error::unsupported` naming the number.
        // Why: The decoder implements those profiles and refuses USAC, BSAC and scalable types
        // instead of silently producing wrong samples.
        // Gotcha: `o =>` is a wildcard arm that binds the unmatched object type to `o`.
        // `format!("... {o} ...")` inserts `o` into the error message at run time.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (![1,2,3,4,17,19].includes(cfg.object_type)) { if (cfg.object_type === 23) { if (cfg.sf_index < 3 || cfg.sf_index > 7) throw invalid("..."); } else if (cfg.object_type !== 39) throw unsupported(`aac: object type ${cfg.object_type} not supported`); }
        // ```
        match cfg.object_type {
            aot::AAC_MAIN
            | aot::AAC_LC
            | aot::AAC_SSR
            | aot::AAC_LTP
            | aot::ER_AAC_LC
            | aot::ER_AAC_LTP => {}
            aot::ER_AAC_LD => {
                if !(3..=7).contains(&cfg.sf_index) {
                    // What: `return Err(Error::invalid(...))` builds an "invalid data" error
                    // and returns it early from `with_stream_config`.
                    // Why: Low-delay streams index rate tables that only exist for sampling
                    // frequency indices 3 through 7.
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // throw invalid("aac: invalid low-delay sampling rate");
                    // ```
                    return Err(Error::invalid("aac: invalid low-delay sampling rate"));
                }
            }
            aot::ER_AAC_ELD => {}
            // What: `o => return Err(Error::unsupported(format!(...)))` rejects an unknown or
            // unimplemented object type with its number in the message.
            // Why: A caller learns which AOT failed instead of reading a generic failure.
            // In TS you'd write (pseudocode):
            // ```ts
            // throw unsupported(`aac: object type ${o} not supported`);
            // ```
            o => {
                return Err(Error::unsupported(format!(
                    "aac: object type {o} not supported"
                )));
            }
        }
        // What: This guard rejects any stream that uses section, scalefactor or spectral
        // data resilience (HCR, RVLC or VCB11).
        // Why: Those error-resilience tools change the element bitstream and are not implemented;
        // returning unsupported avoids misreading their bits as ordinary AAC.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (cfg.section_data_resilience || cfg.scalefactor_data_resilience || cfg.spectral_data_resilience) throw unsupported("...");
        // ```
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
        // What: This guard refuses an AAC-LTP stream whose frame length is not 1024.
        // Why: The LTP history and update code index fixed 1024-sample blocks;
        // a 960-sample LTP frame would run past their end.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (cfg.object_type === AAC_LTP && cfg.frame_length !== 1024) throw unsupported("...");
        // ```
        if cfg.object_type == aot::AAC_LTP && cfg.frame_length != 1024 {
            return Err(Error::unsupported(
                "aac: AAC-LTP with 960-sample frames is not supported",
            ));
        }
        // Each legal transform length has a distinct immutable window.
        // Computing a Kaiser-Bessel derived window on every open dominated setup.
        // Low-delay transforms use their own sine windows and never index the
        // general-audio window at the low-delay length.
        // What: `fl` is the core frame length from the configuration;
        // `low` is true for the two low-delay profiles ER AAC-LD and ER AAC-ELD;
        // `win_len` is the cached window length: 1024 for low-delay profiles (they use
        // separate sine windows, not the cached KBD window) and `fl` (1024 or 960) otherwise.
        // Why: Low-delay transforms are 512 or 480 samples, and the general window cache only
        // has the 1024- and 960-sample Kaiser-Bessel derived windows.
        // In TS you'd write (pseudocode):
        // ```ts
        // const fl = cfg.frame_length; const low = cfg.object_type === 23 || cfg.object_type === 39; const win_len = low ? 1024 : fl;
        // ```
        let fl = cfg.frame_length;
        let low = matches!(cfg.object_type, aot::ER_AAC_LD | aot::ER_AAC_ELD);
        let win_len = if low { 1024 } else { fl };
        /// What:
        ///     `LONG` is a process-wide one-time cache slot for the 1024-sample synthesis windows
        ///     (`synth::Windows`),
        ///     and `SHORT` is the same for the 960-sample windows.
        ///     `OnceLock<T>` is a cell that holds one value initialised by the first thread that reaches it;
        ///     its sibling `Mutex<T>` would lock on every read,
        ///     and `RefCell<T>` is not shareable across threads.
        /// Why:
        ///     Building a Kaiser-Bessel derived window is expensive and the window never changes
        ///     for a transform length,
        ///     so every decoder in the process shares one copy instead of recomputing it on open.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // let LONG: Windows | undefined; let SHORT: Windows | undefined;
        /// ```
        static LONG: std::sync::OnceLock<synth::Windows> = std::sync::OnceLock::new();
        /// The process-wide cache slot for the 960-sample general-audio synthesis windows.
        static SHORT: std::sync::OnceLock<synth::Windows> = std::sync::OnceLock::new();
        // What: `windows` borrows the cache slot matching `win_len` (`&LONG` or `&SHORT`),
        // or returns an unsupported error for any other length.
        // Why: Only the two legal general-audio frame lengths have cached windows;
        // selecting the statics first keeps the initialisation branch below one copy.
        // In TS you'd write (pseudocode):
        // ```ts
        // const windows = win_len === 1024 ? longSlot : win_len === 960 ? shortSlot : throwUnsupported();
        // ```
        let windows = match win_len {
            1024 => &LONG,
            960 => &SHORT,
            _ => return Err(Error::unsupported("unsupported AAC transform length")),
        };
        // What: `cached_windows` is the shared `&'static synth::Windows`.
        // `windows.get()` returns `Some(existing)` if another decoder already built it;
        // in the `None` branch `windows.set(synth::Windows::new(win_len))` tries to store a new one
        // and `windows.get().expect(...)` reads it back.
        // Why: `OnceLock` ensures only one window pair is built even when several streams open at once;
        // ignoring `set`'s error covers losing that race to another thread that stored its own copy.
        // Gotcha: `Some(existing)` borrows the cached value for `'static`, so `self.windows` can hold
        // a reference with no owner to free. The `expect` panics only if the lock is somehow empty
        // right after a set, which cannot happen here.
        // In TS you'd write (pseudocode):
        // ```ts
        // let cachedWindows = windows.get();
        // if (!cachedWindows) { windows.set(new Windows(win_len)); cachedWindows = windows.get(); }
        // ```
        let cached_windows = match windows.get() {
            Some(existing) => existing,
            None => {
                let _ = windows.set(synth::Windows::new(win_len));
                windows.get().expect("the window was just initialised")
            }
        };
        // What: `elements` is the four-by-sixteen element table:
        // `Vec<Vec<Option<Box<Element>>>>` with capacity reserved for four type rows
        // and sixteen tag columns, each pushed as `None` (empty):
        // row type 0 SCE, 1 CPE, 2 CCE, 3 LFE, column tag 0..15.
        // Why: Routing finds an element's state by `[type][tag]`;
        // `Option` leaves unused tags absent, `Box` keeps each element's large channel buffers
        // off the table's own footprint, and pre-sizing avoids reallocating as tags arrive.
        // The sibling `HashMap<(u8, u8), Element>` would hash on every element lookup;
        // a flat `[Option<Box<Element>>; 64]` would fix the size at compile time but
        // cannot be initialised with default values without clones and hides the type/tag shape.
        // In TS you'd write (pseudocode):
        // ```ts
        // const elements: (Element | undefined)[][] = Array.from({ length: 4 }, () => Array.from({ length: 16 }, () => undefined));
        // ```
        let mut elements: Vec<Vec<Option<Box<Element>>>> = Vec::with_capacity(4);
        for _ in 0..4 {
            let mut row = Vec::with_capacity(16);
            for _ in 0..16 {
                row.push(None);
            }
            elements.push(row);
        }
        // What: `d` is the assembled decoder value: the cached windows pointer,
        // the syntax copy, `partial` false, the two low-delay sine windows (half of a full
        // sine window for LD and quarter-frame overlap window, or empty `Vec::new()` for
        // other profiles), the element table, an empty `OutputConfig`,
        // the channel config, zeroed routing counter and RNG seed,
        // SBR/PS state options, no observation/restore, `locked` false,
        // a zeroed 2048-sample scratch buffer, and a discovery list only when the
        // layout is unknown (channel config 0 and no PCE).
        // Why: Every field must start in the state a fresh stream needs:
        // unknown SBR/PS stays `None` so the first in-band fill can turn it on,
        // while explicit config flags become `Some(true)`/`Some(false)`.
        // The low-delay windows are owned `Vec<f32>` copies (not `'static` refs) because
        // their values depend on the frame length and there are only two sizes in use;
        // `Vec::new()` avoids allocating for non-low-delay profiles.
        // In TS you'd write (pseudocode):
        // ```ts
        // const d = { windows: cachedWindows, syntax, partial: false, ldSine: low ? sineWindow(2*fl).slice(0, fl) : [], ldLowOverlap: low ? sineWindow(2*(fl/4)).slice(0, fl/4) : [], elements, oc: defaultOutputConfig(), chanConfig: cfg.channel_config, tagsMapped: 0, rng: INITIAL_RNG, sawSbr: false, restoreSbr: undefined, observedSbr: undefined, sbrState: cfg.sbr ? true : cfg.sbr_explicitly_absent ? false : undefined, psState: cfg.ps ? true : undefined, locked: false, buf: new Float32Array(2048), discovery: cfg.channel_config === 0 && !cfg.pce ? [] : undefined, cfg };
        // ```
        let mut d = Self {
            windows: cached_windows,
            syntax,
            partial: false,
            ld_sine: if low {
                // What: `sine_window(2 * fl)[..fl].to_vec()` builds the full sine window
                // of twice the frame length and copies its first half into a new `Vec<f32>`.
                // Why: AAC-LD/ELD long-window synthesis uses the rising half of a KBD-free
                // sine window; only that half is stored.
                // In TS you'd write (pseudocode):
                // ```ts
                // sineWindow(2 * fl).slice(0, fl)
                // ```
                crate::dsp::sine_window(2 * fl)[..fl].to_vec()
            } else {
                Vec::new()
            },
            ld_low_overlap: if low {
                // What: `sine_window(2 * (fl / 4))[..fl / 4].to_vec()` builds and keeps the
                // first quarter-frame samples of the low-overlap window.
                // Why: A low-delay low-overlap transition overlaps only a quarter frame with
                // the previous block.
                // In TS you'd write (pseudocode):
                // ```ts
                // sineWindow(2 * (fl / 4)).slice(0, fl / 4)
                // ```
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
        // What: `d.configure_initial()?` builds the initial output layout from `d.cfg`
        // and propagates a layout error out of `with_stream_config` before returning.
        // Why: An unsupported channel configuration must fail construction,
        // not surface later as a missing output.
        // In TS you'd write (pseudocode):
        // ```ts
        // d.configureInitial();
        // ```
        d.configure_initial()?;
        // What: `return Ok(d);` wraps the ready decoder as the success value of `Result<Self>`.
        // Why: The caller receives either a configured decoder or the earlier error.
        // In TS you'd write (pseudocode):
        // ```ts
        // return d;
        // ```
        return Ok(d);
    }

    /// What:
    ///     `stream_config()` returns a shared borrow of the configuration this decoder was built with.
    /// Why:
    ///     The MP4 caller and SBR stage read the core and extension rates and profile flags
    ///     without cloning the configuration.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // streamConfig(): StreamConfig { return this.cfg; }
    /// ```
    #[must_use]
    pub fn stream_config(&self) -> &StreamConfig {
        // What: `&self.cfg` borrows the configuration field as a read-only reference.
        // Why: The caller only reads it, and borrowing avoids copying the PCE and vectors inside.
        // Gotcha: `&` makes a borrowed reference; its lifetime is tied to `&self`,
        // so the caller cannot outlive the decoder with it.
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.cfg;
        // ```
        return &self.cfg;
    }

    /// What:
    ///     `configure_initial()` builds the first channel layout for `self.cfg`:
    ///     a parsed PCE's rows if the config carries one,
    ///     otherwise the numbered configuration's default rows,
    ///     otherwise it leaves the layout empty for an in-band PCE to supply.
    ///     It counts channels to decide implicit Parametric Stereo for a mono SBR stream,
    ///     then calls `output_configure` to allocate elements and set the output order.
    /// Why:
    ///     Opening a stream with a known configuration needs its elements allocated before
    ///     the first frame routes them;
    ///     a stream with configuration 0 learns its layout in-band.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // configureInitial(): void {
    /// //   let map: Tag[];
    /// //   if (this.cfg.pce) map = pceLayout(this.cfg.pce);
    /// //   else if (this.cfg.channel_config !== 0) { map = defaultLayout(this.cfg.channel_config, false) ?? throwUnsupported(); }
    /// //   else return;
    /// //   const channelCount = map.reduce((n, tag) => n + 1 + (tag.syn_ele === TYPE_CPE && tag.pos !== POS_CC ? 1 : 0), 0);
    /// //   const mono = channelCount <= 1;
    /// //   if (!mono) this.psState = false;
    /// //   else if (this.sbrState === true && this.psState === undefined) this.psState = true;
    /// //   this.outputConfigure(map);
    /// // }
    /// ```
    fn configure_initial(&mut self) -> Result<()> {
        // What: `map` chooses the layout row source:
        // `if let Some(p) = &self.cfg.pce` uses the PCE's own rows,
        // else a nonzero `channel_config` uses `default_layout`,
        // else returns `Ok(())` early with no layout (the stream will carry an in-band PCE).
        // Why: A stream can describe its layout in the AudioSpecificConfig or only in its frames;
        // an unsupported configuration number becomes `Error::unsupported` here.
        // Gotcha: `&self.cfg.pce` borrows the optional PCE; `if let Some(p)` extracts a `&Pce`
        // without copying it.
        // In TS you'd write (pseudocode):
        // ```ts
        // let map: Tag[];
        // if (this.cfg.pce) map = pceLayout(this.cfg.pce);
        // else if (this.cfg.channel_config !== 0) { const rows = defaultLayout(this.cfg.channel_config, false); if (!rows) return unsupported("..."); map = rows; }
        // else return;
        // ```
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
        // What: `channel_count` sums the output channels over the layout rows:
        // each row contributes one channel, plus one more when it is a CPE (two channels)
        // and its position is not POS_CC (`5`, the coupling group, which is not a loudspeaker).
        // Why: `mono` decides whether implicit Parametric Stereo may apply and whether
        // an SBR stream should output two channels.
        // In TS you'd write (pseudocode):
        // ```ts
        // let channelCount = 0;
        // for (const tag of map) channelCount += 1 + (tag.syn_ele === TYPE_CPE && tag.pos !== 5 ? 1 : 0);
        // ```
        let mut channel_count = 0usize;
        for tag in map.iter() {
            channel_count += 1 + usize::from(tag.syn_ele == TYPE_CPE) * usize::from(tag.pos != 5);
        }
        // What: `mono` is true when the layout has at most one channel;
        // a non-mono layout sets `ps_state = Some(false)`,
        // while a mono layout with explicit SBR (`sbr_state == Some(true)`) and unknown PS
        // sets `ps_state = Some(true)`.
        // Why: Parametric Stereo only exists on a mono core and turns it into stereo output;
        // FFmpeg treats a mono SBR stream as implicit PS, and so does this decoder.
        // In TS you'd write (pseudocode):
        // ```ts
        // const mono = channelCount <= 1; if (!mono) this.psState = false; else if (this.sbrState === true && this.psState === undefined) this.psState = true;
        // ```
        let mono = channel_count <= 1;
        if !mono {
            self.ps_state = Some(false);
        } else if self.sbr_state == Some(true) && self.ps_state.is_none() {
            self.ps_state = Some(true);
        }
        // What: `self.output_configure(map)` hands the row list to the routing module,
        // which builds the `OutputConfig`, clears layout discovery and allocates the needed elements.
        // Why: All layout changes (initial setup, in-band PCE, PS turned on) go through that one method.
        // In TS you'd write (pseudocode):
        // ```ts
        // this.outputConfigure(map);
        // ```
        self.output_configure(map);
        // What: `return Ok(());` reports that the initial layout is ready.
        // Why: `with_stream_config` uses `?` on this result and then returns the decoder.
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return Ok(());
    }
}
