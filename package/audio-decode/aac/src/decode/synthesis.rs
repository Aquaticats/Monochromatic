//! Applying the filterbank and coupling order for every element of one frame.
//!
//! What:
//!     One AAC frame holds element spectra.
//!     For each element `spectral_to_sample` runs the tools in the standard's order:
//!     dependent coupling before TNS,
//!     LTP prediction for AAC-LTP,
//!     TNS filtering,
//!     dependent coupling between TNS and the inverse MDCT,
//!     the inverse MDCT plus window and overlap-add,
//!     optional SBR expansion to a higher sample rate,
//!     and independent (time-domain) coupling after the IMDCT.
//!     `apply_coupling` and `couple` add a coupling channel's scaled spectrum or time output into target elements,
//!     `apply_ltp` predicts one channel's spectrum from its history,
//!     and `synthesize` turns one channel's 1024 spectral coefficients into 1024 time samples
//!     that overlap the previous frame.
//! Why:
//!     The order of coupling,
//!     TNS,
//!     prediction and transform is part of ISO/IEC 14496-3:
//!     run one in the wrong order and a multichannel or LTP stream plays wrong samples.
//!     The loop in one place shows the whole per-element pipeline and walks elements in FFmpeg's order
//!     (LFE,
//!     CCE,
//!     CPE,
//!     SCE) so coupled channels are ready before their targets are synthesized.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function spectralToSample(decoder: Decoder): void {
//! //   for (const element of elementsInReverseTypeOrder) {
//! //     if (!element.present) zeroOutput(element);
//! //     else { applyCoupling(BEFORE_TNS); applyLtp(); applyTns(); applyCoupling(BETWEEN_TNS_AND_IMDCT); synthesize(); applySbr(); applyCoupling(AFTER_IMDCT); }
//! //     element.present = false;
//! //   }
//! // }
//! ```

/// What:
///     `MAX_LTP_LONG_SFB` is the largest number of long-window scalefactor bands AAC-LTP can predict (40 bands),
///     used to bound the `ltp.used` loop in `apply_ltp`.
/// Why:
///     The `used` table has 40 entries,
///     so a stream with more `max_sfb` must not index past it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { MAX_LTP_LONG_SFB } from './channel.ts';
/// ```
use super::channel::MAX_LTP_LONG_SFB;
/// What:
///     `Element` is a channel element's persistent state (its two channel states,
///     coupling data and SBR payload),
///     and `Sce` is one channel's state (side information,
///     spectrum,
///     overlap history,
///     output and LTP history).
/// Why:
///     `spectral_to_sample` takes an element out of the element table and borrows its `Sce` channels
///     for LTP,
///     TNS and synthesis;
///     `apply_coupling` and `couple` write into a target `Sce`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { Element, Sce } from './element.ts';
/// ```
use super::element::{
    Element,
    Sce,
};
/// What:
///     `TYPE_CCE`,
///     `TYPE_CPE` and `TYPE_SCE` are the element type codes for a coupling channel,
///     a channel pair and a single channel.
/// Why:
///     The loop compares the table row number with these to decide coupling stages,
///     to count channels (`CPE` has two) and to recognise a CCE that may skip synthesis.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { TYPE_CCE, TYPE_CPE, TYPE_SCE } from './layout.ts';
/// ```
use super::layout::{
    TYPE_CCE,
    TYPE_CPE,
    TYPE_SCE,
};
/// What:
///     `synth` is the synthesis module:
///     `imdct_and_window` for general-audio frames,
///     `imdct_and_window_ld`/`_eld` for low-delay profiles,
///     `ltp_analysis` and `ltp_update` for long-term prediction,
///     and the shared `Windows` table.
/// Why:
///     `synthesize` calls the filterbank matching the profile and keeps LTP history current.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as synth from './synth.ts';
/// ```
use super::synth;
/// What:
///     `tools` is the spectral tools module:
///     its three coupling-point constants
///     (`BEFORE_TNS`,
///     `BETWEEN_TNS_AND_IMDCT`,
///     `AFTER_IMDCT`),
///     the TNS synthesis/analysis filter `apply_tns` and the dependent coupling `apply_dependent_coupling`.
/// Why:
///     `spectral_to_sample` schedules coupling at the matching point,
///     and `couple` and `apply_ltp` call the shared filter functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import * as tools from './tools.ts';
/// ```
use super::tools;
/// What:
///     `aot` is the Audio Object Type constant module,
///     read here for `AAC_LTP`,
///     `ER_AAC_LD` and `ER_AAC_ELD`.
/// Why:
///     Only AAC-LTP predicts with LTP and updates LTP history,
///     and the low-delay profiles pick their own filterbank branch in `synthesize`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { aot } from '../config.ts';
/// ```
use crate::config::aot;
/// What:
///     `WindowSequence` is the enum of AAC window shapes:
///     long only,
///     long start,
///     eight short,
///     long stop and the low-delay long window.
/// Why:
///     `apply_ltp` skips LTP for the eight-short sequence,
///     and `synthesize` passes the current sequence to the filterbank.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { WindowSequence } from '../ics.ts';
/// ```
use crate::ics::WindowSequence;

/// What:
///     `impl super::Decoder` adds the per-frame synthesis walk and its helper stages
///     to the decoder type from `mod.rs`.
/// Why:
///     The element table,
///     windows,
///     scratch buffer and syntax copy live on `Decoder`,
///     so the methods that read them belong here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // class Decoder { /* synthesis methods */ }
/// ```
impl super::Decoder {
    /// What:
    ///     `frame_samples()` returns the number of core samples per channel in one frame:
    ///     1024 or 960 for general audio and 512 or 480 for low-delay profiles.
    /// Why:
    ///     The filterbank and SBR hand-off need the core block length,
    ///     and `output_len` doubles it when SBR expands the output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // frameSamples(): number { return this.syntax.frame_len; }
    /// ```
    pub(super) fn frame_samples(&self) -> usize {
        // What: `return self.syntax.frame_len;` reads the copied frame length
        // (the `Syntax` field is a `usize`).
        // Why: The length was fixed at construction from the stream configuration and does not change.
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.syntax.frame_len;
        // ```
        return self.syntax.frame_len;
    }

    /// `spectral_to_sample`:
    /// tools + synthesis for every element,
    /// in the reference's order (LFE,
    /// CCE,
    /// CPE,
    /// SCE;
    /// coupling interleaved).
    /// What:
    ///     `spectral_to_sample()` processes every allocated element of the current frame.
    ///     The outer loop walks element types in reverse numeric order (LFE 3,
    /// CCE 2,
    /// CPE 1,
    /// SCE 0),
    ///     the inner loop walks tags 0 to 15.
    ///     For each present element it zeroes absent elements' output instead,
    ///     applies coupling around TNS and the transform,
    ///     runs LTP,
    /// TNS and synthesis,
    /// hands SBR its payload,
    /// applies time-domain coupling,
    ///     and clears the element's `present` flag so the next frame starts empty.
    /// Why:
    ///     `decode_ga_frame` and `decode_er_frame` mark which elements this packet carried and then call this
    ///     single function to turn their spectra into PCM.
    ///     Processing CCE before its CPE/SCE targets lets a CCE's spectrum or time output exist
    ///     when a target asks for it.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // spectralToSample(): void {
    /// //   const n = this.frameSamples(); const sbrOn = this.sbrActive();
    /// //   for (let ty = 3; ty >= 0; ty--) for (let id = 0; id < 16; id++) {
    /// //     const slot = this.elements[ty][id]; if (!slot) continue;
    /// //     if (!slot.present) { zeroEachChannelOutput(slot); continue; }
    /// //     if (ty <= TYPE_CPE) this.applyCoupling(ty, id, BEFORE_TNS);
    /// //     if (this.syntax.aot === AAC_LTP && slot.ch[0].ics.predictor_present) applyLtpToActiveChannels(slot);
    /// //     for (const c of slot.ch) if (c.data.tns.present) applyTns(c);
    /// //     if (ty <= TYPE_CPE) this.applyCoupling(ty, id, BETWEEN_TNS_AND_IMDCT);
    /// //     if (ty !== TYPE_CCE || slot.coup.point === AFTER_IMDCT) { synthesizeChannels(slot); if (sbrOn) applySbr(slot, ty, n); }
    /// //     if (ty <= TYPE_CCE) this.applyCoupling(ty, id, AFTER_IMDCT);
    /// //     slot.present = false;
    /// //   }
    /// // }
    /// ```
    pub(super) fn spectral_to_sample(&mut self) {
        // What: `sx` copies the small `Syntax` (object type, frequency index, frame length),
        // `n` is the core frame length, and `sbr_on` says whether this stream reconstructs SBR.
        // Why: The loop reads these values many times without borrowing `self` again.
        // In TS you'd write (pseudocode):
        // ```ts
        // const sx = this.syntax; const n = this.frameSamples(); const sbrOn = this.sbrActive();
        // ```
        let sx = self.syntax;
        let n = self.frame_samples();
        let sbr_on = self.sbr_active();
        // What: `for ty in (0..4usize).rev()` walks element type rows 3, 2, 1, 0:
        // LFE, CCE, CPE, SCE.
        // Why: FFmpeg processes elements in this reverse type order so coupling channels
        // are transformed before their target channels need their output.
        // Gotcha: `(0..4usize).rev()` is a reversed range iterator; the `usize` cast keeps
        // the range type unsigned for indexing.
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let ty = 3; ty >= 0; ty--) { ... }
        // ```
        for ty in (0..4usize).rev() {
            // What: `for id in 0..16usize` walks every 4-bit tag column of this type row.
            // Why: Only slots holding an element are processed; `id` is the dense instance index
            // stored when the layout or discovery allocated the element.
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let id = 0; id < 16; id++) { ... }
            // ```
            for id in 0..16usize {
                // What: `let Some(existing) = self.elements[ty][id].as_ref() else { continue; };`
                // borrows the optional element read-only; the `else` skips an empty table slot.
                // Why: Only allocated slots can hold a decoded element; skipping absent tags
                // avoids touching the whole 4x16 table as if it were full.
                // Gotcha: `let ... else` requires the block to diverge (`continue` here).
                // In TS you'd write (pseudocode):
                // ```ts
                // const existing = this.elements[ty][id]; if (!existing) continue;
                // ```
                let Some(existing) = self.elements[ty][id].as_ref() else {
                    continue;
                };
                // What: `if !existing.present` handles an element that exists from an earlier frame
                // but was not parsed in this frame:
                // it takes the slot mutably and sets every sample in each channel's `output` to 0.0,
                // then skips the rest of the element.
                // Why: The output configuration still names this element and `collect_output`
                // will copy its `output` buffer; without zeroing it, samples from the previous frame
                // would play again in a frame that carried no such element.
                // In TS you'd write (pseudocode):
                // ```ts
                // if (!existing.present) { for (const c of existing.ch) c.output.fill(0); continue; }
                // ```
                if !existing.present {
                    // Cannot fail: the `let Some(existing) = ... else { continue }` above checked this slot.
                    // What: `let el = self.elements[ty][id].as_mut().unwrap();` turns the read-only
                    // check above into a mutable borrow of the boxed element; the unwrap cannot fail
                    // because the slot was just seen as `Some`.
                    // Why: Zeroing output needs mutable access to the channels' vectors.
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const el = this.elements[ty][id];
                    // ```
                    let el = self.elements[ty][id].as_mut().unwrap();
                    // What: `for c in &mut el.ch` iterates both channel states mutably,
                    // and for each `v in c.output.iter_mut()` writes `*v = 0.0`.
                    // Why: The whole interleaved output slice of this element must be silent.
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // for (const c of el.ch) c.output.fill(0);
                    // ```
                    for c in &mut el.ch {
                        for v in c.output.iter_mut() {
                            *v = 0.0;
                        }
                    }
                    continue;
                }
                // What: `is_cce` records whether this row is a coupling channel element.
                // Why: A dependent CCE does not need its own time-domain synthesis; only an
                // independent (after-IMDCT) CCE does.
                let is_cce = ty == TYPE_CCE as usize;
                // What: `if ty <= TYPE_CPE as usize` tests SCE (0) and CPE (1) rows,
                // the element types that can be coupling targets; it calls
                // `self.apply_coupling(ty, id, tools::BEFORE_TNS)`.
                // Why: Dependent coupling at the before-TNS point adds scaled CCE spectra
                // into the target's spectrum before TNS filtering.
                // In TS you'd write (pseudocode):
                // ```ts
                // if (ty <= TYPE_CPE) this.applyCoupling(ty, id, BEFORE_TNS);
                // ```
                if ty <= TYPE_CPE as usize {
                    self.apply_coupling(ty, id, tools::BEFORE_TNS);
                }
                // Cannot fail: the slot was checked above and every take is restored before the next.
                // What: `let mut el = self.elements[ty][id].take().unwrap();` removes the
                // boxed element from its table slot, leaving `None`, and binds it as a local.
                // Why: LTP and TNS helpers borrow `self` while also needing `&mut` access to this
                // element's channels; moving the element out keeps those two borrows separate.
                // Every path restores it before the next iteration.
                // Gotcha: `take()` leaves `None` in the slot; `unwrap()` assumes the `Some` checked above.
                // In TS you'd write (pseudocode):
                // ```ts
                // const el = this.elements[ty][id]!; this.elements[ty][id] = undefined;
                // ```
                let mut el = self.elements[ty][id].take().unwrap();
                // What: `if sx.aot == aot::AAC_LTP && el.ch[0].ics.predictor_present` runs LTP
                // only for AAC-LTP when the first channel signalled predictor_data_present;
                // `nch` is 2 for a CPE (both channels) or 1 for all other elements.
                // For each active channel with `c.ics.ltp.present`, `self.apply_ltp(c)` adds
                // the predicted spectrum.
                // Why: LTP is a profile-specific prediction tool; checking `predictor_present`
                // avoids touching channels that did not carry LTP side information.
                // In TS you'd write (pseudocode):
                // ```ts
                // if (sx.aot === AAC_LTP && el.ch[0].ics.predictor_present) {
                //   const nch = ty === TYPE_CPE ? 2 : 1;
                //   for (const c of el.ch.slice(0, nch)) if (c.ics.ltp.present) this.applyLtp(c);
                // }
                // ```
                if sx.aot == aot::AAC_LTP && el.ch[0].ics.predictor_present {
                    let nch = if ty == TYPE_CPE as usize { 2 } else { 1 };
                    // What: `for c in &mut el.ch[..nch]` borrows only the element's active channels.
                    // Why: Mono/SCE/LFE/CCE use only `ch[0]`; a CPE uses both.
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // for (const c of el.ch.slice(0, nch)) { ... }
                    // ```
                    for c in &mut el.ch[..nch] {
                        // What: `if c.ics.ltp.present` calls `self.apply_ltp(c)` for channels
                        // whose LTP side info is present.
                        // Why: A channel may signal predictor_present without LTP on this channel.
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // if (c.ics.ltp.present) this.applyLtp(c);
                        // ```
                        if c.ics.ltp.present {
                            self.apply_ltp(c);
                        }
                    }
                }
                // What: `for c in &mut el.ch` walks both channel states;
                // `if c.data.tns.present` runs the all-pole TNS synthesis filter
                // on `c.data.coeffs` through a split borrow `(data, ics)`.
                // Why: TNS shaping is applied in the spectral domain before the IMDCT;
                // the split borrow lets the filter read `ics` and mutate `data` without copying.
                // In TS you'd write (pseudocode):
                // ```ts
                // for (const c of el.ch) if (c.data.tns.present) applyTns(c.data.coeffs, c.data.tns, c.ics, true);
                // ```
                for c in &mut el.ch {
                    if c.data.tns.present {
                        // What: `let (data, ics) = (&mut c.data, &c.ics);` borrows the two fields
                        // of `c` separately: `data` mutably and `ics` immutably.
                        // Why: `tools::apply_tns` needs to read filter parameters from `ics`
                        // while writing the filtered coefficients in `data`.
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // applyTns(c.data.coeffs, c.data.tns, c.ics, true);
                        // ```
                        let (data, ics) = (&mut c.data, &c.ics);
                        tools::apply_tns(&mut data.coeffs, &data.tns, ics, true);
                    }
                }
                // What: `self.elements[ty][id] = Some(el);` puts the element back into its table slot.
                // Why: `apply_coupling` below looks up elements by table slot and may target this one.
                self.elements[ty][id] = Some(el);
                // What: `if ty <= TYPE_CPE as usize` now applies coupling at the
                // between-TNS-and-IMDCT point for SCE and CPE targets.
                // Why: Dependent coupling at this point adds scaled CCE spectra after TNS
                // but before the transform, as the coupling point field selects.
                // In TS you'd write (pseudocode):
                // ```ts
                // if (ty <= TYPE_CPE) this.applyCoupling(ty, id, BETWEEN_TNS_AND_IMDCT);
                // ```
                if ty <= TYPE_CPE as usize {
                    self.apply_coupling(ty, id, tools::BETWEEN_TNS_AND_IMDCT);
                }
                // Cannot fail: the slot was checked above and every take is restored before the next.
                // What: `let mut synth_el = self.elements[ty][id].take().unwrap();` takes the
                // element out again for the synthesis and SBR stage, leaving `None` in the slot.
                // Why: `self.synthesize(c)` reads `self.windows`/`self.buf` while writing the
                // channel, and the SBR hand-off takes `&mut self`; moving the element out keeps
                // those borrows legal.
                // In TS you'd write (pseudocode):
                // ```ts
                // const synthEl = this.elements[ty][id]!; this.elements[ty][id] = undefined;
                // ```
                let mut synth_el = self.elements[ty][id].take().unwrap();
                // What: `if !is_cce || synth_el.coup.point == tools::AFTER_IMDCT` synthesizes
                // the element unless it is a CCE whose coupling is dependent (before or between TNS);
                // only an independent CCE (AFTER_IMDCT) needs its own time-domain output.
                // Why: A dependent CCE is consumed as spectrum by its targets;
                // skipping its IMDCT saves work and avoids an unused output.
                // In TS you'd write (pseudocode):
                // ```ts
                // if (!is_cce || synthEl.coup.point === AFTER_IMDCT) { ... }
                // ```
                if !is_cce || synth_el.coup.point == tools::AFTER_IMDCT {
                    // What: `nch` is 2 for a CPE row and 1 otherwise;
                    // `for c in &mut synth_el.ch[..nch] { self.synthesize(c); }` turns each
                    // active channel's spectrum into time-domain output inside its `Sce`.
                    // Why: Each channel of a pair has its own spectrum and overlap history.
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const nch = ty === TYPE_CPE ? 2 : 1;
                    // for (const c of synthEl.ch.slice(0, nch)) this.synthesize(c);
                    // ```
                    let nch = if ty == TYPE_CPE as usize { 2 } else { 1 };
                    for c in &mut synth_el.ch[..nch] {
                        self.synthesize(c);
                    }
                    // What: `if sbr_on` runs the spectral band replication stage for this element:
                    // `single` is true for the usual mono SCE or stereo CPE layout
                    // (`(1, TYPE_SCE)` or `(2, TYPE_CPE)`);
                    // `saved` takes `self.restore_sbr` only on such a single-element stream;
                    // `crate::sbr::dec::apply(...)` rebuilds the element's output at the SBR rate
                    // and returns an `Option<SbrPhase>` observation;
                    // for a single-element stream `self.observed_sbr` stores that observation.
                    // Why: Only ordinary mono/stereo streams record and replay the SBR noise/sinusoid
                    // positions across seeks; multichannel layouts share one phase field here and are
                    // left alone. `apply` takes the element mutably and the decoder read-only.
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (sbrOn) {
                    //   const single = (this.chanConfig === 1 && ty === TYPE_SCE) || (this.chanConfig === 2 && ty === TYPE_CPE);
                    //   const saved = single ? this.restoreSbr : undefined; if (single) this.restoreSbr = undefined;
                    //   const header = applySbr(this, synthEl, ty, n, saved); if (single) this.observedSbr = header;
                    // }
                    // ```
                    if sbr_on {
                        let single =
                            matches!((self.chan_config, ty as u8), (1, TYPE_SCE) | (2, TYPE_CPE));
                        let saved = if single {
                            self.restore_sbr.take()
                        } else {
                            None
                        };
                        let header =
                            crate::sbr::dec::apply(self, &mut synth_el, ty as u8, n, saved);
                        if single {
                            self.observed_sbr = header;
                        }
                    }
                }
                // What: `self.elements[ty][id] = Some(synth_el);` restores the element to its slot
                // before time-domain coupling and flag clearing.
                // Why: `apply_coupling(..., AFTER_IMDCT)` reads CCE outputs from the table and
                // writes target outputs there.
                self.elements[ty][id] = Some(synth_el);
                // What: `if ty <= TYPE_CCE as usize` applies independent (after-IMDCT) coupling
                // for SCE, CPE and CCE rows.
                // Why: Time-domain coupling adds a CCE's windowed PCM output into its targets
                // after the transform; LFE (row 3) is never a coupling target.
                // In TS you'd write (pseudocode):
                // ```ts
                // if (ty <= TYPE_CCE) this.applyCoupling(ty, id, AFTER_IMDCT);
                // ```
                if ty <= TYPE_CCE as usize {
                    self.apply_coupling(ty, id, tools::AFTER_IMDCT);
                }
                // Cannot fail: the element was restored to its slot just above.
                // What: `self.elements[ty][id].as_mut().unwrap().present = false;` clears the
                // present flag after the element has been rendered for this frame.
                // Why: The next frame must mark each element present again as it parses it;
                // an unparsed element then follows the zero-output branch above.
                // In TS you'd write (pseudocode):
                // ```ts
                // this.elements[ty][id]!.present = false;
                // ```
                self.elements[ty][id].as_mut().unwrap().present = false;
            }
        }
    }

    /// What:
    ///     `apply_coupling(ty, id, point)` looks through all sixteen CCE slots for coupling
    ///     channels whose coupling point equals `point` and whose target list is non-empty,
    ///     and for each target entry matching the current `(ty, id)` element,
    ///     adds the CCE's contribution into that target element's channels.
    ///     The `index` counter walks the CCE's gain rows in target order,
    ///     skipping rows for other targets so the right gain reaches this target.
    /// Why:
    ///     A coupling channel can feed several elements and both channels of a pair,
    ///     at one of three points around TNS and the transform.
    ///     Matching the target list order to the gains list is what gives each target channel its correct scale;
    ///     getting `index` wrong would apply another channel's gain.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // applyCoupling(ty: number, id: number, point: number): void {
    /// //   for (let i = 0; i < 16; i++) {
    /// //     const cce = this.elements[TYPE_CCE][i]; if (!cce || cce.coup.point !== point || cce.coup.targets.length === 0) continue;
    /// //     let index = 0;
    /// //     for (const [t, eid, sel] of cce.coup.targets) {
    /// //       if (t === ty && eid === id) {
    /// //         const target = this.elements[ty][id]!;
    /// //         if (sel !== 1) { this.couple(cce, index, point, target.ch[0]); if (sel !== 0) index += 1; }
    /// //         if (sel !== 2) { this.couple(cce, index, point, target.ch[1]); index += 1; }
    /// //       } else index += 1 + (sel === 3 ? 1 : 0);
    /// //     }
    /// //   }
    /// // }
    /// ```
    fn apply_coupling(
        &mut self,
        ty: usize,
        id: usize,
        point: u8,
    ) {
        // What: `for i in 0..16` visits every possible CCE tag/instance slot.
        // Why: A frame may contain more than one coupling element;
        // each target must receive contributions from every CCE whose target list names it
        // at this point.
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < 16; i++) { ... }
        // ```
        for i in 0..16 {
            // What: `let Some(existing_cce) = self.elements[TYPE_CCE as usize][i].as_ref() else { continue; };`
            // borrows a present CCE read-only; an empty CCE slot is skipped.
            // Why: Only an allocated CCE can carry coupling data.
            // In TS you'd write (pseudocode):
            // ```ts
            // const existingCce = this.elements[TYPE_CCE][i]; if (!existingCce) continue;
            // ```
            let Some(existing_cce) = self.elements[TYPE_CCE as usize][i].as_ref() else {
                continue;
            };
            // What: `if existing_cce.coup.point != point || existing_cce.coup.targets.is_empty()`
            // filters out CCEs coupling at another point or coupling nobody.
            // Why: Only CCEs at this stage with targets should run, otherwise the index walk
            // below would do useless work.
            // In TS you'd write (pseudocode):
            // ```ts
            // if (existingCce.coup.point !== point || existingCce.coup.targets.length === 0) continue;
            // ```
            if existing_cce.coup.point != point || existing_cce.coup.targets.is_empty() {
                continue;
            }
            // What: `let cce = existing_cce.clone();` duplicates the whole CCE element
            // (its channel buffers, coupling data and targets) into an owned local.
            // Why: The loop then mutably borrows `self.elements[ty][id]` for the target;
            // Rust cannot hold that mutable borrow while also borrowing the CCE slot from the same table.
            // The clone is freed at the end of each CCE iteration and is a small number of frames.
            // Gotcha: `.clone()` copies heap vectors; it is correctness-oriented, not zero-cost.
            // In TS you'd write (pseudocode):
            // ```ts
            // const cce = structuredClone(existingCce);
            // ```
            let cce = existing_cce.clone();
            // What: `index` tracks which row of `cce.coup.gains` belongs to the next target channel,
            // starting at 0 for the first target.
            // Why: Gains are stored one row per target channel (two rows for a CPE with `sel == 3`),
            // in the same order as the target list.
            // In TS you'd write (pseudocode):
            // ```ts
            // let index = 0;
            // ```
            let mut index = 0usize;
            // What: `for &(t, eid, sel) in &cce.coup.targets` walks each target tuple by reference
            // and copies its three small fields: element type, element tag and `ch_select`.
            // Why: Every target advances `index` even when it is not this element, so the gain
            // row for this element is found correctly.
            // Gotcha: `&(t, eid, sel)` pattern destructures and copies the fields out of the borrowed tuple.
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const [t, eid, sel] of cce.coup.targets) { ... }
            // ```
            for &(t, eid, sel) in &cce.coup.targets {
                // What: `if t as usize == ty && eid as usize == id` checks whether this target
                // tuple names the element currently being processed.
                // Why: Only matching targets get coupled; other targets just consume gain rows.
                // In TS you'd write (pseudocode):
                // ```ts
                // if (t === ty && eid === id) { ... } else { ... }
                // ```
                if t as usize == ty && eid as usize == id {
                    // Cannot fail: coupling runs only on a present element, which occupies this slot.
                    // What: `let target = self.elements[ty][id].as_mut().unwrap();` mutably borrows
                    // the target element from the table; the unwrap is guaranteed because
                    // `apply_coupling` is called on a present element.
                    // Why: `couple` needs to write into the target's channel spectrum or output.
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const target = this.elements[ty][id]!;
                    // ```
                    let target = self.elements[ty][id].as_mut().unwrap();
                    // What: `if sel != 1` couples the CCE into target channel 0 unless
                    // `ch_select` is 1 (right only); then `if sel != 0 { index += 1; }`
                    // advances the gain row unless both channels shared one row (`sel == 0`).
                    // `Self::couple(&cce, index, point, &mut target.ch[0])` lends the target's
                    // first channel mutably and the CCE immutably.
                    // Why: `sel` values encode: 0 both channels with one gain,
                    // 1 right only, 2 left only, 3 both with separate gains.
                    // Channel 0 is the left/single channel of the element.
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (sel !== 1) { this.couple(cce, index, point, target.ch[0]); if (sel !== 0) index += 1; }
                    // ```
                    if sel != 1 {
                        Self::couple(&cce, index, point, &mut target.ch[0]);
                        if sel != 0 {
                            index += 1;
                        }
                    }
                    // What: `if sel != 2` couples into target channel 1 unless `ch_select` is 2
                    // (left only); then `index += 1` consumes that channel's gain row.
                    // Why: A CPE's right channel is target channel 1; an SCE sets `sel = 2` so it
                    // skips this branch and never writes its unused second channel.
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (sel !== 2) { this.couple(cce, index, point, target.ch[1]); index += 1; }
                    // ```
                    if sel != 2 {
                        Self::couple(&cce, index, point, &mut target.ch[1]);
                        index += 1;
                    }
                } else {
                    // What: `index += 1 + usize::from(sel == 3)` advances past the gain rows
                    // consumed by a target that is not this element: one row normally,
                    // two when `sel == 3` gives its two channels separate gains.
                    // Why: Skipping the right number of rows keeps later targets' indices aligned.
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // index += 1 + (sel === 3 ? 1 : 0);
                    // ```
                    index += 1 + usize::from(sel == 3);
                }
            }
        }
    }

    /// What:
    ///     `couple(cce, index, point, target)` adds one gain row of coupling channel `cce`
    ///     into one target channel `target`:
    ///     at the independent `AFTER_IMDCT` point it adds `gain * cce_output` to the target's time samples;
    ///     at dependent points it calls `tools::apply_dependent_coupling`
    ///     to add per-band scaled CCE spectrum into the target's coefficients.
    ///     If the CCE has no gain row at `index`,
    ///     it returns without changing the target.
    /// Why:
    ///     This is the one place that applies one CCE contribution to one target channel,
    ///     so the gain lookup and the two domain choices live together.
    ///     The gain `0.5` on a CCE sample `0.2` adds `0.1` to the target sample;
    ///     a dependent gain row scales each scalefactor band's spectrum by its own factor.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // couple(cce: Element, index: number, point: number, target: Sce): void {
    /// //   const gains = cce.coup.gains[index]; if (!gains) return;
    /// //   if (point === AFTER_IMDCT) { const g = gains[0]; for (let i = 0; i < target.output.length; i++) target.output[i] += g * cce.ch[0].output[i]; }
    /// //   else applyDependentCoupling(cce.ch[0].ics, cce.ch[0].data, gains, target.data.coeffs);
    /// // }
    /// ```
    fn couple(
        cce: &Element,
        index: usize,
        point: u8,
        target: &mut Sce,
    ) {
        // What: `let Some(gains) = cce.coup.gains.get(index) else { return; };` looks up
        // the gain row for this target channel; `gains` is a borrowed `&Vec<f32>` slice,
        // and if no row exists the function returns silently.
        // Why: A malformed or mismatched target list must not panic or couple with a wrong row;
        // a missing row means this target has no gain to apply.
        // Gotcha: `.get(index)` returns `Option<&Vec<f32>>`, so `let ... else` unwraps it
        // without indexing out of bounds.
        // In TS you'd write (pseudocode):
        // ```ts
        // const gains = cce.coup.gains[index]; if (gains === undefined) return;
        // ```
        let Some(gains) = cce.coup.gains.get(index) else {
            return;
        };
        // What: `if point == tools::AFTER_IMDCT` chooses independent coupling in the time domain.
        // Why: `AFTER_IMDCT` is the independent coupling point; its gain is a single value
        // (`gains[0]`) for the whole band, while dependent coupling has per-band gains.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (point === AFTER_IMDCT) { ... } else { ... }
        // ```
        if point == tools::AFTER_IMDCT {
            // What: `let g = gains[0]` copies the single time-domain coupling gain.
            // Why: An independent CCE uses one gain for all frequencies.
            // In TS you'd write (pseudocode):
            // ```ts
            // const g = gains[0];
            // ```
            let g = gains[0];
            // What: `for (d, s) in target.output.iter_mut().zip(cce.ch[0].output.iter())`
            // pairs each mutable target time sample `d` with the CCE's matching sample `s`;
            // `*d += g * s` adds `gain * cce_sample` to the target.
            // Why: Independent coupling mixes the CCE's time-domain waveform into the target
            // after both spectra have been transformed; `zip` stops at the shorter buffer.
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let i = 0; i < Math.min(target.output.length, cce.ch[0].output.length); i++) target.output[i] += g * cce.ch[0].output[i];
            // ```
            for (d, s) in target.output.iter_mut().zip(cce.ch[0].output.iter()) {
                *d += g * s;
            }
        } else {
            // What: `tools::apply_dependent_coupling(&cce.ch[0].ics, &cce.ch[0].data, gains, &mut target.data.coeffs)`
            // adds the CCE's per-band scaled spectrum into the target's spectrum before the IMDCT.
            // Why: Dependent coupling is applied in the spectral domain, once per band whose
            // CCE band is coded (band_type != 0); it needs the CCE's band layout (`ics`),
            // its spectrum (`data`) and the target's coefficient buffer.
            // In TS you'd write (pseudocode):
            // ```ts
            // applyDependentCoupling(cce.ch[0].ics, cce.ch[0].data, gains, target.data.coeffs);
            // ```
            tools::apply_dependent_coupling(
                &cce.ch[0].ics,
                &cce.ch[0].data,
                gains,
                &mut target.data.coeffs,
            );
        }
    }

    /// What:
    ///     `apply_ltp(sce)` adds AAC-LTP prediction to one channel's spectrum:
    ///     it builds a 2048-sample predicted time signal from the channel's 3072-sample history
    ///     (shifted by `ltp.lag` and scaled by `ltp.coef`),
    ///     transforms that predicted signal with the current and previous window shapes through
    ///     forward MDCT (`synth::ltp_analysis`),
    ///     runs TNS analysis on the predicted spectrum when TNS is present,
    ///     and then adds the predicted coefficients into the channel's spectrum only for bands marked in `ltp.used`.
    /// Why:
    ///     Long-term prediction copies waveform detail from earlier frames into harmonic bands.
    ///     Predicting in the time domain and transforming back keeps the spectral coefficients
    ///     in the same domain and scale as the decoded spectrum.
    ///     The eight-short window sequence does not use LTP,
    ///     so it returns immediately.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // applyLtp(sce: Sce): void {
    /// //   if (sce.ics.info.window_sequence === EightShort) return;
    /// //   const ltp = sce.ics.ltp;
    /// //   const predTime = new Float32Array(2048);
    /// //   const num = ltp.lag < 1024 ? ltp.lag + 1024 : 2048;
    /// //   for (let i = 0; i < num; i++) predTime[i] = (sce.ltpState[i + 2048 - ltp.lag] ?? 0) * ltp.coef;
    /// //   const predFreq = ltpAnalysis(this.windows, currentWindowInfo(sce), predTime);
    /// //   if (sce.data.tns.present) applyTns(predFreq, sce.data.tns, sce.ics, false);
    /// //   for (let sfb = 0; sfb < Math.min(sce.ics.info.max_sfb, MAX_LTP_LONG_SFB); sfb++)
    /// //     if (ltp.used[sfb]) for (let i = sce.ics.swb[sfb]; i < sce.ics.swb[sfb + 1]; i++) sce.data.coeffs[i] += predFreq[i];
    /// // }
    /// ```
    fn apply_ltp(
        &self,
        sce: &mut Sce,
    ) {
        // What: `if sce.ics.info.window_sequence == WindowSequence::EightShort { return; }`
        // skips LTP for the eight-short window sequence.
        // Why: AAC-LTP defines prediction only for long window shapes; short blocks have no
        // LTP history relationship.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (sce.ics.info.window_sequence === WindowSequence.EightShort) return;
        // ```
        if sce.ics.info.window_sequence == WindowSequence::EightShort {
            return;
        }
        // What: `let ltp = sce.ics.ltp;` copies the small `Ltp` side information:
        // its lag (11-bit delay), coefficient and per-band `used` flags.
        // Why: The function reads these fields repeatedly while mutating other parts of `sce`;
        // copying the side info avoids borrowing `sce.ics` across the mutable writes.
        // In TS you'd write (pseudocode):
        // ```ts
        // const ltp = sce.ics.ltp;
        // ```
        let ltp = sce.ics.ltp;
        // What: `pred_time` is a zeroed 2048-sample heap buffer for the predicted time signal.
        // Why: `ltp_analysis` windows a full 2048-sample block (two halves of 1024) and
        // takes a forward MDCT of it; samples past `num` stay zero.
        // In TS you'd write (pseudocode):
        // ```ts
        // const predTime = new Float32Array(2048);
        // ```
        let mut pred_time = vec![0f32; 2048];
        // What: `num` is how many leading samples of `pred_time` get history:
        // `ltp.lag + 1024` when the lag is under 1024, otherwise all 2048.
        // Why: The history has three 1024-sample blocks; a short lag needs one extra
        // 1024-sample block plus the lag offset, while a long lag reaches back into the
        // earliest history block and fills the whole block.
        // In TS you'd write (pseudocode):
        // ```ts
        // const num = ltp.lag < 1024 ? ltp.lag + 1024 : 2048;
        // ```
        let num = if ltp.lag < 1024 { ltp.lag + 1024 } else { 2048 };
        // What: `for (i, p) in pred_time.iter_mut().enumerate().take(num)` walks the first
        // `num` slots of `pred_time`; for each, `src = i + 2048 - ltp.lag` indexes the
        // history backwards by the lag, and `*p = sce.ltp_state.get(src).copied().unwrap_or(0.0) * ltp.coef`
        // stores history sample times the LTP coefficient.
        // Why: Multiplying by `ltp.coef` scales the copied waveform; the `unwrap_or(0.0)`
        // keeps an out-of-range index silent instead of panicking.
        // Gotcha: `.get(src)` returns `Option<&f32>`, `.copied()` turns it into `Option<f32>`
        // because `f32` is `Copy`, and `unwrap_or(0.0)` supplies zero for a missing index.
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < num; i++) predTime[i] = (sce.ltpState[i + 2048 - ltp.lag] ?? 0) * ltp.coef;
        // ```
        for (i, p) in pred_time.iter_mut().enumerate().take(num) {
            let src = i + 2048 - ltp.lag;
            *p = sce.ltp_state.get(src).copied().unwrap_or(0.0) * ltp.coef;
        }
        // What: `si` builds a `SynthIn` describing the channel's current and previous
        // window sequence and shape (`coeffs: &[]` is an empty slice because `ltp_analysis`
        // only reads window fields, not coefficients).
        // Why: Forward MDCT must window the predicted time signal with the same window
        // transitions the synthesis filterbank used for the real frame.
        // Gotcha: `&[]` is an empty borrowed slice; `curr`/`prev` values are copied into the struct.
        // In TS you'd write (pseudocode):
        // ```ts
        // const si = { coeffs: [], seq: sce.ics.info.window_sequence, prevSeq: sce.ics.prev_seq, kbd: sce.ics.info.window_shape_kbd, prevKbd: sce.ics.prev_kbd };
        // ```
        let si = synth::SynthIn {
            coeffs: &[],
            seq: sce.ics.info.window_sequence,
            prev_seq: sce.ics.prev_seq,
            kbd: sce.ics.info.window_shape_kbd,
            prev_kbd: sce.ics.prev_kbd,
        };
        // What: `pred_freq` receives the forward MDCT of the windowed predicted time signal
        // through `synth::ltp_analysis(self.windows, &si, &mut pred_time)`;
        // the function reads the windows and mutates `pred_time` in place, returning 1024
        // spectral coefficients in the decoder's coefficient scale.
        // Why: The predictor must add spectral values, so the time-domain history is converted
        // into the same frequency domain and scale as `sce.data.coeffs`.
        // Gotcha: `&mut pred_time` lends the time buffer so the analysis function can apply
        // the window in place before its MDCT.
        // In TS you'd write (pseudocode):
        // ```ts
        // let predFreq = ltpAnalysis(this.windows, si, predTime);
        // ```
        let mut pred_freq = synth::ltp_analysis(self.windows, &si, &mut pred_time);
        // What: `if sce.data.tns.present` applies TNS with `decode = false` to `pred_freq`:
        // `tools::apply_tns(&mut pred_freq, &sce.data.tns, &sce.ics, false)`.
        // Why: The decoded spectrum receives TNS synthesis filtering; for the predicted spectrum
        // to add correctly in that domain, it first gets the matching TNS analysis filter.
        // `false` selects the moving-average analysis direction instead of the all-pole synthesis.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (sce.data.tns.present) applyTns(predFreq, sce.data.tns, sce.ics, false);
        // ```
        if sce.data.tns.present {
            tools::apply_tns(&mut pred_freq, &sce.data.tns, &sce.ics, false);
        }
        // What: `for sfb in 0..(sce.ics.info.max_sfb as usize).min(MAX_LTP_LONG_SFB)` walks
        // scalefactor bands from 0 up to the smaller of the stream's `max_sfb` and the 40-band
        // LTP limit; for each band whose `ltp.used[sfb]` is true, it adds `pred_freq[i]`
        // into `sce.data.coeffs[i]` for every coefficient `i` in that band's offset range
        // `swb[sfb]..swb[sfb + 1]`.
        // Why: The encoder marks which bands carry a prediction; untouched bands keep their
        // decoded spectrum. The band boundaries come from the scalefactor-band table (`swb`).
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let sfb = 0; sfb < Math.min(sce.ics.info.max_sfb, MAX_LTP_LONG_SFB); sfb++)
        //   if (ltp.used[sfb]) for (let i = sce.ics.swb[sfb]; i < sce.ics.swb[sfb + 1]; i++) sce.data.coeffs[i] += predFreq[i];
        // ```
        for sfb in 0..(sce.ics.info.max_sfb as usize).min(MAX_LTP_LONG_SFB) {
            if ltp.used[sfb] {
                for i in sce.ics.swb[sfb] as usize..sce.ics.swb[sfb + 1] as usize {
                    sce.data.coeffs[i] += pred_freq[i];
                }
            }
        }
    }

    /// What:
    ///     `synthesize(sce)` turns one channel's spectrum in `sce.data.coeffs` into this frame's
    ///     time-domain samples in `sce.output`,
    ///     using and updating the channel's overlap history `sce.saved` and the decoder's scratch buffer `self.buf`.
    ///     The mathematics is a 1024-coefficient inverse MDCT that produces 2048 time samples;
    ///     a window tapers both halves,
    ///     the first half is added to the second half saved from the previous frame to produce 1024 output samples,
    ///     and the second half is saved for the next frame.
    ///     For an example,
    ///     a pure coefficient at index 0 produces a slowly varying cosine in the time domain;
    ///     the window makes the end of one frame and the start of the next sum to a flat
    ///     overlap so no click appears at the boundary.
    ///     The branch chooses the filterbank for ER AAC-LD and ER AAC-ELD,
    ///     and for general audio also updates AAC-LTP history after synthesis.
    /// Why:
    ///     This is the actual sound-making step:
    ///     quantised spectral lines become PCM samples.
    ///     Low-delay profiles use sine windows with a quarter-frame overlap (or ELD's longer window)
    ///     instead of the general Kaiser-Bessel derived windows,
    ///     and AAC-LTP needs the synthesized samples stored in its history for the next frame's prediction.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // synthesize(sce: Sce): void {
    /// //   const sx = this.syntax, n = sx.frame_len;
    /// //   if (sx.aot === ER_AAC_LD) imdctAndWindowLd(this.ldSine, this.ldLowOverlap, n, sce.data.coeffs, sce.ics.prev_kbd, this.buf, sce.saved, sce.output);
    /// //   else if (sx.aot === ER_AAC_ELD) imdctAndWindowEld(n === 480 ? ELD_WINDOW_480 : ELD_WINDOW_512, n, sce.data.coeffs, this.buf, sce.saved, sce.output);
    /// //   else { imdctAndWindow(this.windows, n, synthIn(sce), this.buf, sce.saved, sce.output);
    /// //          if (sx.aot === AAC_LTP) ltpUpdate(this.windows, seq, kbd, this.buf, sce.saved, sce.output, sce.ltpState); }
    /// // }
    /// ```
    fn synthesize(
        &mut self,
        sce: &mut Sce,
    ) {
        // What: `sx` copies the small syntax (object type and frame length) and `n`
        // is the core frame length used by the filterbank.
        // Why: Matching the profile selects which filterbank branch runs;
        // `n` sizes the scratch and output slices.
        // In TS you'd write (pseudocode):
        // ```ts
        // const sx = this.syntax; const n = sx.frame_len;
        // ```
        let sx = self.syntax;
        let n = sx.frame_len;
        // What: `match sx.aot` chooses the synthesis path by Audio Object Type:
        // ER AAC-LD calls the low-delay long/low-overlap filterbank,
        // ER AAC-ELD calls the enhanced low-delay filterbank,
        // and every other supported profile uses the general-audio IMDCT and window path.
        // Why: Low-delay profiles use different window lengths and overlap shapes than
        // the general 1024/960 KBD-window stream; using the wrong filterbank misaligns samples.
        // Gotcha: `match` arms here are not fall-through; each branch handles one profile family.
        // In TS you'd write (pseudocode):
        // ```ts
        // if (sx.aot === ER_AAC_LD) { ... } else if (sx.aot === ER_AAC_ELD) { ... } else { ... }
        // ```
        match sx.aot {
            aot::ER_AAC_LD => {
                // Disjoint field borrows: cloning both windows (two Vec copies
                // per channel per frame) only dodged borrowing `self.buf`.
                // What: `(ld_sine, lo)` borrows the two owned LD windows immutably while
                // `&mut self.buf` borrows the scratch buffer mutably; these are different fields
                // of `self`, so Rust allows the split borrow.
                // Why: `synth::imdct_and_window_ld` needs the two window tables and writes
                // the raw time samples into `self.buf` before overlap-adding into `sce.saved`
                // and `sce.output`; copying the windows every frame would waste work.
                // In TS you'd write (pseudocode):
                // ```ts
                // const ldSine = this.ldSine, lo = this.ldLowOverlap;
                // ```
                let (ld_sine, lo) = (&self.ld_sine, &self.ld_low_overlap);
                // What: `synth::imdct_and_window_ld(ld_sine, lo, n, &sce.data.coeffs, sce.ics.prev_kbd, &mut self.buf, &mut sce.saved, &mut sce.output)`
                // runs the low-delay IMDCT and overlap:
                // `prev_kbd` selects the low-overlap transition,
                // `&sce.data.coeffs` lends the spectrum read-only,
                // and the three `&mut` arguments lend the scratch, saved overlap and output buffers
                // for writing.
                // Why: ER AAC-LD uses 512/480-sample frames with a long sine window or a
                // quarter-frame low-overlap transition, handled by this specialised function.
                // In TS you'd write (pseudocode):
                // ```ts
                // imdctAndWindowLd(ldSine, lo, n, sce.data.coeffs, sce.ics.prev_kbd, this.buf, sce.saved, sce.output);
                // ```
                synth::imdct_and_window_ld(
                    ld_sine,
                    lo,
                    n,
                    &sce.data.coeffs,
                    sce.ics.prev_kbd,
                    &mut self.buf,
                    &mut sce.saved,
                    &mut sce.output,
                );
            }
            aot::ER_AAC_ELD => {
                // What: `window` borrows the static ELD window table matching the frame length:
                // `ELD_WINDOW_480` when `n == 480`, otherwise `ELD_WINDOW_512`.
                // Why: Enhanced low-delay synthesis overlays a 4n-tap window over three frames,
                // and there are two tables for the two legal ELD lengths.
                // Gotcha: `let window: &[f32] = ...` explicitly types the borrowed slice
                // so both `&[f32; N]` arrays coerce to one slice type.
                // In TS you'd write (pseudocode):
                // ```ts
                // const window = n === 480 ? ELD_WINDOW_480 : ELD_WINDOW_512;
                // ```
                let window: &[f32] = if n == 480 {
                    &crate::tables_ext::ELD_WINDOW_480
                } else {
                    &crate::tables_ext::ELD_WINDOW_512
                };
                // What: `synth::imdct_and_window_eld(window, n, &mut sce.data.coeffs, &mut self.buf, &mut sce.saved, &mut sce.output)`
                // runs ELD synthesis: it shuffles `coeffs` in place (hence `&mut`),
                // takes the half IMDCT into `self.buf`, applies the 4n window over the
                // three-frame history in `sce.saved`, and writes `sce.output`.
                // Why: ELD needs its own coefficient permutation and window layout;
                // the general filterbank would not produce ELD's low-delay overlap.
                // In TS you'd write (pseudocode):
                // ```ts
                // imdctAndWindowEld(window, n, sce.data.coeffs, this.buf, sce.saved, sce.output);
                // ```
                synth::imdct_and_window_eld(
                    window,
                    n,
                    &mut sce.data.coeffs,
                    &mut self.buf,
                    &mut sce.saved,
                    &mut sce.output,
                );
            }
            _ => {
                // What: `si` is a `SynthIn` bundling the channel's spectrum and current/previous
                // window sequence and shape for the general filterbank.
                // Why: `imdct_and_window` needs all five values together to choose its
                // long/short or transition overlap path.
                // In TS you'd write (pseudocode):
                // ```ts
                // const si = { coeffs: sce.data.coeffs, seq: sce.ics.info.window_sequence, prevSeq: sce.ics.prev_seq, kbd: sce.ics.info.window_shape_kbd, prevKbd: sce.ics.prev_kbd };
                // ```
                let si = synth::SynthIn {
                    coeffs: &sce.data.coeffs,
                    seq: sce.ics.info.window_sequence,
                    prev_seq: sce.ics.prev_seq,
                    kbd: sce.ics.info.window_shape_kbd,
                    prev_kbd: sce.ics.prev_kbd,
                };
                // What: `synth::imdct_and_window(self.windows, n, &si, &mut self.buf, &mut sce.saved, &mut sce.output)`
                // performs the general IMDCT, windows the 2048 time samples with the
                // current/previous windows, adds the first half to `sce.saved`, writes 1024
                // output samples and saves the second half for the next frame.
                // Why: This is the standard AAC-LC/Main/SSR/LTP synthesis path.
                // In TS you'd write (pseudocode):
                // ```ts
                // imdctAndWindow(this.windows, n, si, this.buf, sce.saved, sce.output);
                // ```
                synth::imdct_and_window(
                    self.windows,
                    n,
                    &si,
                    &mut self.buf,
                    &mut sce.saved,
                    &mut sce.output,
                );
                // What: `if sx.aot == aot::AAC_LTP` updates the channel's LTP history
                // after synthesis: `seq` and `kbd` are copied out, and
                // `synth::ltp_update(...)` shifts the three 1024-sample history blocks,
                // stores the new output as the latest block and computes the saved windowed block.
                // Why: The next frame's `apply_ltp` reads this history at `ltp.lag`; only AAC-LTP
                // allocates and uses it.
                // In TS you'd write (pseudocode):
                // ```ts
                // if (sx.aot === AAC_LTP) {
                //   const seq = sce.ics.info.window_sequence, kbd = sce.ics.info.window_shape_kbd;
                //   ltpUpdate(this.windows, seq, kbd, this.buf, sce.saved, sce.output, sce.ltpState);
                // }
                // ```
                if sx.aot == aot::AAC_LTP {
                    let (seq, kbd) = (sce.ics.info.window_sequence, sce.ics.info.window_shape_kbd);
                    synth::ltp_update(
                        self.windows,
                        seq,
                        kbd,
                        &self.buf,
                        &sce.saved,
                        &sce.output,
                        &mut sce.ltp_state,
                    );
                }
            }
        }
    }
}
