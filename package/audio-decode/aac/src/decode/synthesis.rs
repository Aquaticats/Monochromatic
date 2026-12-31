//! Applying the filterbank and coupling order for every element of one frame.
//!
//! What:
//!     Per element the AAC pipeline runs:
//!     coupling before TNS,
//!     LTP prediction,
//!     TNS filtering,
//!     coupling between TNS and the inverse MDCT,
//!     the inverse MDCT plus window and overlap-add,
//!     optional SBR expansion,
//!     and coupling after the IMDCT when the coupling point is independent.
//!     `spectral_to_sample` walks elements in FFmpeg's order (LFE,
//!     CCE,
//!     CPE,
//!     SCE) and calls each stage.
//! Why:
//!     The order of stereo and coupling operations relative to the transform is part of the standard;
//!     keeping the loop in one place makes the frame pipeline readable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // function spectralToSample(decoder): void { for (const element of elementsInOrder) { applyTools(element); synthesize(element); applySbr(element); } }
//! ```

/// What:
///     the channel constants and decoder state the synthesis walk reads.
/// Why:
///     the module is split by role,
///     so each sibling lists the names it uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import from ./channel.ts
/// ```
use super::channel::MAX_LTP_LONG_SFB;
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
use super::element::{
    Element,
    Sce,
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
use super::layout::{
    TYPE_CCE,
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
use super::synth;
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
use super::tools;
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
use crate::ics::WindowSequence;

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
    /// What:
    ///     a function of this module.
    /// Why:
    ///     another function here calls it for its step of decoding.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function name(...) { /* ... */ }
    /// ```
    pub(super) fn frame_samples(&self) -> usize {
        return self.syntax.frame_len;
    }

    /// `spectral_to_sample`:
    /// tools + synthesis for every element,
    /// in the reference's order (LFE,
    /// CCE,
    /// CPE,
    /// SCE;
    /// coupling interleaved).
    pub(super) fn spectral_to_sample(&mut self) {
        let sx = self.syntax;
        let n = self.frame_samples();
        let sbr_on = self.sbr_active();
        for ty in (0..4usize).rev() {
            for id in 0..16usize {
                let Some(existing) = self.elements[ty][id].as_ref() else {
                    continue;
                };
                if !existing.present {
                    // Cannot fail: the `let Some(existing) = ... else { continue }` above checked this slot.
                    let el = self.elements[ty][id].as_mut().unwrap();
                    for c in &mut el.ch {
                        for v in c.output.iter_mut() {
                            *v = 0.0;
                        }
                    }
                    continue;
                }
                let is_cce = ty == TYPE_CCE as usize;
                if ty <= TYPE_CPE as usize {
                    self.apply_coupling(ty, id, tools::BEFORE_TNS);
                }
                // Cannot fail: the slot was checked above and every take is restored before the next.
                let mut el = self.elements[ty][id].take().unwrap();
                if sx.aot == aot::AAC_LTP && el.ch[0].ics.predictor_present {
                    let nch = if ty == TYPE_CPE as usize { 2 } else { 1 };
                    for c in &mut el.ch[..nch] {
                        if c.ics.ltp.present {
                            self.apply_ltp(c);
                        }
                    }
                }
                for c in &mut el.ch {
                    if c.data.tns.present {
                        let (data, ics) = (&mut c.data, &c.ics);
                        tools::apply_tns(&mut data.coeffs, &data.tns, ics, true);
                    }
                }
                self.elements[ty][id] = Some(el);
                if ty <= TYPE_CPE as usize {
                    self.apply_coupling(ty, id, tools::BETWEEN_TNS_AND_IMDCT);
                }
                // Cannot fail: the slot was checked above and every take is restored before the next.
                let mut synth_el = self.elements[ty][id].take().unwrap();
                if !is_cce || synth_el.coup.point == tools::AFTER_IMDCT {
                    let nch = if ty == TYPE_CPE as usize { 2 } else { 1 };
                    for c in &mut synth_el.ch[..nch] {
                        self.synthesize(c);
                    }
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
                self.elements[ty][id] = Some(synth_el);
                if ty <= TYPE_CCE as usize {
                    self.apply_coupling(ty, id, tools::AFTER_IMDCT);
                }
                // Cannot fail: the element was restored to its slot just above.
                self.elements[ty][id].as_mut().unwrap().present = false;
            }
        }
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
    fn apply_coupling(
        &mut self,
        ty: usize,
        id: usize,
        point: u8,
    ) {
        for i in 0..16 {
            let Some(existing_cce) = self.elements[TYPE_CCE as usize][i].as_ref() else {
                continue;
            };
            if existing_cce.coup.point != point || existing_cce.coup.targets.is_empty() {
                continue;
            }
            let cce = existing_cce.clone();
            let mut index = 0usize;
            for &(t, eid, sel) in &cce.coup.targets {
                if t as usize == ty && eid as usize == id {
                    // Cannot fail: coupling runs only on a present element, which occupies this slot.
                    let target = self.elements[ty][id].as_mut().unwrap();
                    if sel != 1 {
                        Self::couple(&cce, index, point, &mut target.ch[0]);
                        if sel != 0 {
                            index += 1;
                        }
                    }
                    if sel != 2 {
                        Self::couple(&cce, index, point, &mut target.ch[1]);
                        index += 1;
                    }
                } else {
                    index += 1 + usize::from(sel == 3);
                }
            }
        }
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
    fn couple(
        cce: &Element,
        index: usize,
        point: u8,
        target: &mut Sce,
    ) {
        let Some(gains) = cce.coup.gains.get(index) else {
            return;
        };
        if point == tools::AFTER_IMDCT {
            let g = gains[0];
            for (d, s) in target.output.iter_mut().zip(cce.ch[0].output.iter()) {
                *d += g * s;
            }
        } else {
            tools::apply_dependent_coupling(
                &cce.ch[0].ics,
                &cce.ch[0].data,
                gains,
                &mut target.data.coeffs,
            );
        }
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
    fn apply_ltp(
        &self,
        sce: &mut Sce,
    ) {
        if sce.ics.info.window_sequence == WindowSequence::EightShort {
            return;
        }
        let ltp = sce.ics.ltp;
        let mut pred_time = vec![0f32; 2048];
        let num = if ltp.lag < 1024 { ltp.lag + 1024 } else { 2048 };
        for (i, p) in pred_time.iter_mut().enumerate().take(num) {
            let src = i + 2048 - ltp.lag;
            *p = sce.ltp_state.get(src).copied().unwrap_or(0.0) * ltp.coef;
        }
        let si = synth::SynthIn {
            coeffs: &[],
            seq: sce.ics.info.window_sequence,
            prev_seq: sce.ics.prev_seq,
            kbd: sce.ics.info.window_shape_kbd,
            prev_kbd: sce.ics.prev_kbd,
        };
        let mut pred_freq = synth::ltp_analysis(self.windows, &si, &mut pred_time);
        if sce.data.tns.present {
            tools::apply_tns(&mut pred_freq, &sce.data.tns, &sce.ics, false);
        }
        for sfb in 0..(sce.ics.info.max_sfb as usize).min(MAX_LTP_LONG_SFB) {
            if ltp.used[sfb] {
                for i in sce.ics.swb[sfb] as usize..sce.ics.swb[sfb + 1] as usize {
                    sce.data.coeffs[i] += pred_freq[i];
                }
            }
        }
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
    fn synthesize(
        &mut self,
        sce: &mut Sce,
    ) {
        let _prof = crate::prof::scope(crate::prof::Stage::DecImdct);
        let sx = self.syntax;
        let n = sx.frame_len;
        match sx.aot {
            aot::ER_AAC_LD => {
                // Disjoint field borrows: cloning both windows (two Vec copies
                // per channel per frame) only dodged borrowing `self.buf`.
                let (ld_sine, lo) = (&self.ld_sine, &self.ld_low_overlap);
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
                let window: &[f32] = if n == 480 {
                    &crate::tables_ext::ELD_WINDOW_480
                } else {
                    &crate::tables_ext::ELD_WINDOW_512
                };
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
                let si = synth::SynthIn {
                    coeffs: &sce.data.coeffs,
                    seq: sce.ics.info.window_sequence,
                    prev_seq: sce.ics.prev_seq,
                    kbd: sce.ics.info.window_shape_kbd,
                    prev_kbd: sce.ics.prev_kbd,
                };
                synth::imdct_and_window(
                    self.windows,
                    n,
                    &si,
                    &mut self.buf,
                    &mut sce.saved,
                    &mut sce.output,
                );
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
