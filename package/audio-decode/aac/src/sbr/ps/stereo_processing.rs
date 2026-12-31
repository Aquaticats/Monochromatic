//! What:
//!     Stereo processing (ISO/IEC 14496-3 section 8.6.4.6,
//!     the section the original file cites):
//!     turn each hybrid row's mono value and diffuse side value into left and right hybrid
//!     rows by applying a 2x2 mixing matrix per parameter band that is interpolated linearly
//!     across each envelope's slots,
//!     optionally rotating the side by smoothed IPD/OPD phase.
//!     A worked example of the mixer with no phase:
//!     for one band,
//!     `h0[0]` and `h0[1]` are left and right mono gains and `h0[2]` and `h0[3]`
//!     are left and right side gains,
//!     so `left = h0[0] * mono + h0[2] * side` and
//!     `right = h0[1] * mono + h0[3] * side`.
//!     With equal loudness and coherence 0.36764 the gains are `[0.827, 0.827, 0.562, -0.562]`:
//!     a mono sample 1 and side sample 0 produce left 0.827 and right 0.827 (centered vocal),
//!     while mono 0 and side 1 produce left +0.562 and right -0.562 (anti-phase widening).
//!     With phase on,
//!     the matrix carries real and imaginary parts on each complex sample and
//!     the same matrix formula runs with complex products,
//!     so left and right can arrive with a
//!     phase offset a listener hears as direction and depth.
//! Why:
//!     This is the stage that actually produces two distinct channels from one mono signal and
//!     its decorrelated copy;
//!     interpolation across envelopes avoids clicks at boundary slots,
//!     and the mode-change path converts persisted matrices so a resolution switch stays smooth.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // method of PsState
//! stereoProcessing(l: Cpx[][], r: Cpx[][], is34: boolean): void;
//! ```

/// What:
///     `PsState` is the parent PS state whose `stereo_processing` method this file adds;
///     the
///     method reads the parsed parameter rows and matrices and rewrites `h`,
///     the phase
///     histories and both hybrid grids.
/// Why:
///     The matrices and phase histories persist per stream across frames,
///     so the mixing runs
///     on the state it is updating.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PsState } from '../ps.ts';
/// ```
use super::PsState;

/// What:
///     `tables` from the sibling `derived_tables` file supplies the cached mixing matrices
///     `ha`/`hb` and the smoothed phase table `pd_re_smooth`/`pd_im_smooth`.
/// Why:
///     The mixer looks up one 4-gain matrix per band and one unit phase factor per smoothed
///     angle from those shared tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tables } from './derived_tables.ts';
/// ```
use super::derived_tables::tables;

/// What:
///     From the sibling `parameter_mapping` file this file imports the three maps it needs:
///     `remap` maps coded parameter rows onto the processing band count,
///     and
///     `map_val_20_to_34` / `map_val_34_to_20` convert the persisted mixing matrices when the
///     band mode switches.
/// Why:
///     A stream can code parameters at 10,
///     20 or 34 bands and switch modes between frames;
///     the mixer always reads the 20 or 34 band processing grid.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mapVal20To34, mapVal34To20, remap } from './parameter_mapping.ts';
/// ```
use super::parameter_mapping::{
    map_val_20_to_34,
    map_val_34_to_20,
    remap,
};

/// What:
///     From the parent module this file imports the complex sample type `Cpx`,
///     the row-to-band
///     maps `K_TO_I_20`/`K_TO_I_34`,
///     the band limit `MAX_PAR`,
///     the total row count `NR_BANDS`,
///     the phase band count `NR_IPDOPD_BANDS` and the processing band count `NR_PAR_BANDS`.
/// Why:
///     Every loop in the mixer is bounded by these standard counts and indexes the band maps
///     to find which parameter band a hybrid row belongs to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Cpx, K_TO_I_20, K_TO_I_34, MAX_PAR, NR_BANDS, NR_IPDOPD_BANDS,
///   NR_PAR_BANDS } from '../ps.ts';
/// ```
use super::{
    Cpx,
    K_TO_I_20,
    K_TO_I_34,
    MAX_PAR,
    NR_BANDS,
    NR_IPDOPD_BANDS,
    NR_PAR_BANDS,
};

/// What:
///     This `impl PsState` block adds `stereo_processing` to the PS state.
///     The method walks each envelope,
///     builds the matrix coefficients for its bands (with phase
///     if enabled),
///     then interpolates those coefficients slot by slot and mixes the mono and
///     side rows in `l` and `r` in place.
/// Why:
///     Both grids already hold the mono rows in `l` and side rows in `r`;
///     mixing in place into
///     left and right avoids two more full-grid buffers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // PsState.stereoProcessing(l, r, is34) as declared above
/// ```
impl PsState {
    /// What:
    ///     `stereo_processing` mixes the mono hybrid rows `l` and decorrelated rows `r` into
    ///     left (`l`) and right (`r`) rows for every envelope and slot in the frame.
    ///     For each envelope it copies the previous frame's last matrix into matrix slot 0,
    ///     remaps the parameter rows to the processing band count,
    ///     converts persisted matrices
    ///     on a band-mode change,
    ///     then for each band interpolates from the previous envelope's
    ///     matrix to this envelope's matrix across the envelope's slots.
    /// Why:
    ///     This is the step that turns one channel into stereo according to IID,
    ///     ICC and phase;
    ///     the interpolation makes each envelope transition gradual and the copied slot 0 keeps
    ///     the first envelope continuous with the previous frame.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stereoProcessing(l: Cpx[][], r: Cpx[][], is34: boolean): void {
    ///   /* setup, matrix build per envelope/band, slot interpolation and mix */
    /// }
    /// ```
    pub(super) fn stereo_processing(
        &mut self,
        l: &mut [[Cpx; 32]],
        r: &mut [[Cpx; 32]],
        is34: bool,
    ) {
        // What:     `t` borrows the cached derived tables; `i34` converts the mode bool to 0/1
        //           for table indexing; `k_to_i` borrows the row-to-band map for this mode;
        //           `lut` borrows `t.ha` when `icc_mode < 3` and `t.hb` otherwise, selecting the
        //           R_A or R_B mixing matrix family.
        // Why:      Every band's four gains come from the chosen mode's lookup table, and the
        //           row-to-band map says which parameter band each hybrid row uses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const t = tables();
        // const i34 = is34 ? 1 : 0;
        // const kToI = is34 ? K_TO_I_34 : K_TO_I_20;
        // const lut = this.iccMode < 3 ? t.ha : t.hb;
        // ```
        let t = tables();
        let i34 = usize::from(is34);
        let k_to_i: &[u8] = if is34 { &K_TO_I_34 } else { &K_TO_I_20 };
        let lut = if self.icc_mode < 3 { &t.ha } else { &t.hb };
        // What:     `ne_old` copies the previous frame's envelope count; `if ne_old != 0` copies
        //           each coefficient's previous-last envelope row (`part[ne_old]`) into row 0
        //           (`part[0]`) of the four-by-two-by-six-by-34 matrix `h`.
        // Why:      Envelope 0 of this frame interpolates from the previous frame's final matrix
        //           rather than jumping from zero, keeping the stereo image continuous across
        //           frames; an empty previous frame has nothing to copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const neOld = this.numEnvOld;
        // if (neOld !== 0) {
        //   for (const h of this.h) for (const part of h) part[0] = part[neOld];
        // }
        // ```
        let ne_old = self.num_env_old;
        if ne_old != 0 {
            for h in &mut self.h {
                for part in h.iter_mut() {
                    part[0] = part[ne_old];
                }
            }
        }
        // What:     `iid` and `icc` are the parameter tables remapped to the processing grid with
        //           `full = true` (every band); `ipd` and `opd` are remapped with `full = false`
        //           (phase range only) when phase is enabled, otherwise they borrow the state's
        //           own rows unchanged. The `(ipd, opd)` tuple holds both borrowed/owned row
        //           tables; `remap` returns a copied table the temporary binds.
        // Why:      The mixer indexes the matrices by parameter bands of the processing grid;
        //           phase parameters cover only their own low bands, so they use the phase-only
        //           remap path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const iid = remap(this.iidPar, this.nrIidPar, this.numEnv, true, is34);
        // const icc = remap(this.iccPar, this.nrIccPar, this.numEnv, true, is34);
        // const [ipd, opd] = this.enableIpdopd
        //   ? [remap(this.ipdPar, this.nrIpdopdPar, this.numEnv, false, is34),
        //      remap(this.opdPar, this.nrIpdopdPar, this.numEnv, false, is34)]
        //   : [this.ipdPar, this.opdPar];
        // ```
        let iid = remap(&self.iid_par, self.nr_iid_par, self.num_env, true, is34);
        let icc = remap(&self.icc_par, self.nr_icc_par, self.num_env, true, is34);
        let (ipd, opd) = if self.enable_ipdopd {
            (
                remap(&self.ipd_par, self.nr_ipdopd_par, self.num_env, false, is34),
                remap(&self.opd_par, self.nr_ipdopd_par, self.num_env, false, is34),
            )
        } else {
            (self.ipd_par, self.opd_par)
        };
        // What:     `if is34 != self.is34bands_old` handles a band-mode change: for every
        //           matrix coefficient row it calls `map_val_20_to_34(&mut part[0])` when the new
        //           mode is 34 bands or `map_val_34_to_20(&mut part[0])` when it is 20 bands, and
        //           then clears the per-band IPD and OPD histories to zeros.
        // Why:      The persisted matrix from the previous frame is in the old resolution; this
        //           converts it to the new one before interpolation, and the phase smoothing
        //           history restarts because its band indexing changed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (is34 !== this.is34bandsOld) {
        //   for (const h of this.h) for (const part of h) {
        //     if (is34) mapVal20To34(part[0]); else mapVal34To20(part[0]);
        //   }
        //   this.ipdHist.fill(0); this.opdHist.fill(0);
        // }
        // ```
        if is34 != self.is34bands_old {
            for h in &mut self.h {
                for part in h.iter_mut() {
                    if is34 {
                        map_val_20_to_34(&mut part[0]);
                    } else {
                        map_val_34_to_20(&mut part[0]);
                    }
                }
            }
            self.ipd_hist = [0; MAX_PAR];
            self.opd_hist = [0; MAX_PAR];
        }

        // What:     `ipdopd` copies `self.enable_ipdopd` (whether phase smoothing runs); then
        //           `for e in 0..self.num_env` walks each envelope of this frame.
        // Why:      Phase rotation applies only when the extension enabled it, and every envelope
        //           has its own parameter bands and slot span.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ipdopd = this.enableIpdopd;
        // for (let e = 0; e < this.numEnv; e++) {
        // ```
        let ipdopd = self.enable_ipdopd;
        for e in 0..self.num_env {
            // What:     `for b in 0..NR_PAR_BANDS[i34]` walks every processing parameter band of
            //           this envelope. `row` computes the mixing table's IID row as
            //           `(i32::from(iid[e][b]) + 7 + 23 * self.iid_quant as i32) as usize`: the
            //           coarse quantization adds 7 (rows 0 to 14 for values -7 to 7) and fine
            //           adds 30 (23 more, rows 15 to 45 for values -15 to 15). `hh` is a copy
            //           of the four gains `lut[row][icc[e][b] as usize]` selected by IID row,
            //           ICC column and the chosen R_A/R_B table.
            // Why:      This lookup produces the envelope's target matrix for each band: four
            //           gains whose ratios give the requested loudness difference and coherence.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let b = 0; b < NR_PAR_BANDS[i34]; b++) {
            //   const row = iid[e][b] + 7 + 23 * this.iidQuant;
            //   let hh = lut[row][icc[e][b]];
            // ```
            for b in 0..NR_PAR_BANDS[i34] {
                let row = (i32::from(iid[e][b]) + 7 + 23 * self.iid_quant as i32) as usize;
                let mut hh = lut[row][icc[e][b] as usize];
                // What:     `if ipdopd && b < NR_IPDOPD_BANDS[i34] { ... }` adds phase to the low
                //           bands that carry phase parameters when phase is enabled. `opd_idx`
                //           is `self.opd_hist[b] as usize * 8 + opd[e][b] as usize`, combining the
                //           stored history (lower six bits) with this envelope's new OPD index
                //           into a 9-bit index; `ipd_idx` does the same for IPD. `(opd_re, opd_im)`
                //           and `(ipd_re, ipd_im)` are the smoothed unit complex factors read from
                //           `t.pd_re_smooth`/`pd_im_smooth`; the histories are updated to
                //           `(index & 0x3f) as i8` (the low six bits). `adj_re` and `adj_im`
                //           multiply OPD by the conjugate of IPD (`adj_re = opd_re*ipd_re +
                //           opd_im*ipd_im`, `adj_im = opd_im*ipd_re - opd_re*ipd_im`); the `im`
                //           array holds `hh[0]*opd_im`, `hh[1]*adj_im`, `hh[2]*opd_im`, `hh[3]*adj_im`
                //           and `hh` is replaced by `[hh[0]*opd_re, hh[1]*adj_re, hh[2]*opd_re,
                //           hh[3]*adj_re]`; then both `im` and `hh` are written into the real and
                //           imaginary planes of `self.h[..][e + 1][b]`.
                // Why:      Smoothing over the last three angle indices turns sudden phase changes
                //           into gradual rotations; rotating the left gains by OPD and the right
                //           gains by OPD times conjugated IPD makes the phase difference between
                //           the ears match the coded IPD while the overall phase follows OPD.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (ipdopd && b < NR_IPDOPD_BANDS[i34]) {
                //   const opdIdx = this.opdHist[b] * 8 + opd[e][b];
                //   const ipdIdx = this.ipdHist[b] * 8 + ipd[e][b];
                //   const [opdRe, opdIm] = [t.pdReSmooth[opdIdx], t.pdImSmooth[opdIdx]];
                //   const [ipdRe, ipdIm] = [t.pdReSmooth[ipdIdx], t.pdImSmooth[ipdIdx]];
                //   this.opdHist[b] = opdIdx & 0x3f; this.ipdHist[b] = ipdIdx & 0x3f;
                //   const adjRe = opdRe * ipdRe + opdIm * ipdIm;
                //   const adjIm = opdIm * ipdRe - opdRe * ipdIm;
                //   const im = [hh[0]*opdIm, hh[1]*adjIm, hh[2]*opdIm, hh[3]*adjIm];
                //   hh = [hh[0]*opdRe, hh[1]*adjRe, hh[2]*opdRe, hh[3]*adjRe];
                //   for (let j = 0; j < 4; j++) this.h[j][1][e + 1][b] = im[j];
                // }
                // for (let j = 0; j < 4; j++) this.h[j][0][e + 1][b] = hh[j];
                // ```
                if ipdopd && b < NR_IPDOPD_BANDS[i34] {
                    // Phase parameters are smoothed over the last three values.
                    let opd_idx = self.opd_hist[b] as usize * 8 + opd[e][b] as usize;
                    let ipd_idx = self.ipd_hist[b] as usize * 8 + ipd[e][b] as usize;
                    let (opd_re, opd_im) = (t.pd_re_smooth[opd_idx], t.pd_im_smooth[opd_idx]);
                    let (ipd_re, ipd_im) = (t.pd_re_smooth[ipd_idx], t.pd_im_smooth[ipd_idx]);
                    self.opd_hist[b] = (opd_idx & 0x3f) as i8;
                    self.ipd_hist[b] = (ipd_idx & 0x3f) as i8;
                    let adj_re = opd_re * ipd_re + opd_im * ipd_im;
                    let adj_im = opd_im * ipd_re - opd_re * ipd_im;
                    let im = [
                        hh[0] * opd_im,
                        hh[1] * adj_im,
                        hh[2] * opd_im,
                        hh[3] * adj_im,
                    ];
                    hh = [
                        hh[0] * opd_re,
                        hh[1] * adj_re,
                        hh[2] * opd_re,
                        hh[3] * adj_re,
                    ];
                    for (j, v) in im.into_iter().enumerate() {
                        self.h[j][1][e + 1][b] = v;
                    }
                }
                // What:     `for (j, v) in hh.into_iter().enumerate()` writes each of the four
                //           real gains `v` into `self.h[j][0][e + 1][b]`; `into_iter()` consumes
                //           the copied four-element array by value and `enumerate()` gives its
                //           index `j`.
                // Why:      Matrix slot `e + 1` holds this envelope's target gains; the imaginary
                //           plane stays zero when phase is off and holds the rotated parts when on.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let j = 0; j < 4; j++) this.h[j][0][e + 1][b] = hh[j];
                // ```
                for (j, v) in hh.into_iter().enumerate() {
                    self.h[j][0][e + 1][b] = v;
                }
            }
            // What:     `start` and `stop` are this envelope's border positions (slot indices
            //           before the first slot and at the last slot); `len` is
            //           `(stop - start).max(0) as usize`, the number of slots, clamped at zero so
            //           an empty span becomes 0; `width` is `1.0 / (stop - start)` in `f32`
            //           when the span is nonzero, otherwise `1.0`, the per-slot interpolation
            //           fraction.
            // Why:      An envelope spans slots `(start + 1)..=(stop)`, and `width` divides the
            //           matrix change across those `len` slots so it reaches the target exactly
            //           at the end.
            //     A worked example:
            //     if start = -1 and stop = 15, the envelope covers slots 0 through 15 (len 16),
            //     width = 1/16 = 0.0625, and a gain changing from 0.2 to 1.0 advances by
            //     (1.0 - 0.2) * 0.0625 = 0.05 per slot.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const start = this.borderPosition[e];
            // const stop = this.borderPosition[e + 1];
            // const len = Math.max(0, stop - start);
            // const width = 1.0 / (stop - start !== 0 ? stop - start : 1.0);
            // ```
            let start = self.border_position[e];
            let stop = self.border_position[e + 1];
            let len = (stop - start).max(0) as usize;
            let width = 1.0f32
                / if stop - start != 0 {
                    (stop - start) as f32
                } else {
                    1.0
                };
            // What:     `for k in 0..NR_BANDS[i34]` walks every hybrid row `k`; `b = k_to_i[k] as
            //           usize` is its parameter band. `h0` starts as the previous envelope's four
            //           real gains `self.h[0..4][0][e][b]`; `h1` is a zeroed four-element array
            //           for the imaginary gains; `step0` is built by looping `j in 0..4` with
            //           `step0[j] = (self.h[j][0][e + 1][b] - h0[j]) * width` (the real gain step
            //           per slot); `step1` starts zeroed.
            // Why:      The mixer interpolates from the previous envelope's matrix to this
            //           envelope's target at slot resolution; separate real and imaginary step
            //           arrays let the per-slot loop add them without recomputing differences.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let k = 0; k < NR_BANDS[i34]; k++) {
            //   const b = kToI[k];
            //   const h0 = [this.h[0][0][e][b], this.h[1][0][e][b],
            //     this.h[2][0][e][b], this.h[3][0][e][b]];
            //   const h1 = [0, 0, 0, 0];
            //   const step0 = h0.map((v, j) => (this.h[j][0][e + 1][b] - v) * width);
            //   let step1 = [0, 0, 0, 0];
            // ```
            for k in 0..NR_BANDS[i34] {
                let b = k_to_i[k] as usize;
                let mut h0 = [
                    self.h[0][0][e][b],
                    self.h[1][0][e][b],
                    self.h[2][0][e][b],
                    self.h[3][0][e][b],
                ];
                let mut h1 = [0f32; 4];
                let mut step0 = [0f32; 4];
                for j in 0..4 {
                    step0[j] = (self.h[j][0][e + 1][b] - h0[j]) * width;
                }
                let mut step1 = [0f32; 4];
                // What:     `if ipdopd { ... }` prepares the imaginary matrix gains when phase
                //           is enabled: `neg` is true for certain hybrid rows (`(is34 &&
                //           (9..=13).contains(&k)) || (!is34 && k <= 1)`), and the first loop sets
                //           `h1[j]` to `-self.h[j][1][e][b]` when `neg` else
                //           `self.h[j][1][e][b]`; the second loop sets `step1[j] =
                //           (self.h[j][1][e + 1][b] - h1[j]) * width`.
                // Why:      Some low hybrid rows use the opposite imaginary sign in the standard's
                //           phase layout, and the imaginary gain steps are prepared the same way as
                //           the real ones.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (ipdopd) {
                //   const neg = (is34 && k >= 9 && k <= 13) || (!is34 && k <= 1);
                //   for (let j = 0; j < 4; j++) h1[j] = neg ? -this.h[j][1][e][b] : this.h[j][1][e][b];
                //   for (let j = 0; j < 4; j++) step1[j] = (this.h[j][1][e + 1][b] - h1[j]) * width;
                // }
                // ```
                if ipdopd {
                    let neg = (is34 && (9..=13).contains(&k)) || (!is34 && k <= 1);
                    for j in 0..4 {
                        h1[j] = if neg {
                            -self.h[j][1][e][b]
                        } else {
                            self.h[j][1][e][b]
                        };
                    }
                    for j in 0..4 {
                        step1[j] = (self.h[j][1][e + 1][b] - h1[j]) * width;
                    }
                }
                // What:     `if len == 0 { continue; }` skips an empty envelope span, moving to
                //           the next hybrid row; `continue` jumps to the next loop iteration.
                // Why:      An envelope with no slots has no samples to mix and must not enter
                //           the slot loop.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (len === 0) continue;
                // ```
                if len == 0 {
                    continue;
                }
                // What:     `s0` is `(start + 1) as usize`, the first slot index of the envelope;
                //           `for n in s0..s0 + len` visits every slot in the envelope's span.
                // Why:      Border positions use -1 as the before-zero sentinel, so the first
                //           real slot is `start + 1`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const s0 = start + 1;
                // for (let n = s0; n < s0 + len; n++) {
                // ```
                let s0 = (start + 1) as usize;
                for n in s0..s0 + len {
                    // What:     `lr`, `li`, `rr`, `ri` are the real and imaginary parts copied
                    //           from the left/mono row `l[k][n]` and side row `r[k][n]` into
                    //           local `f32`s by tuple destructuring.
                    // Why:      Both rows are overwritten with left and right results below, so
                    //           the inputs must be saved first.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const [lr, li] = l[k][n];
                    // const [rr, ri] = r[k][n];
                    // ```
                    let (lr, li) = (l[k][n][0], l[k][n][1]);
                    let (rr, ri) = (r[k][n][0], r[k][n][1]);
                    // What:     `for j in 0..4 { h0[j] += step0[j]; }` advances all four real
                    //           interpolated gains by one slot's step before mixing.
                    // Why:      The first slot uses previous + one step, and after `len` slots the
                    //           gains reach the envelope's target matrix.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // for (let j = 0; j < 4; j++) h0[j] += step0[j];
                    // ```
                    for j in 0..4 {
                        h0[j] += step0[j];
                    }
                    // What:     when `ipdopd` is true, the code first advances the imaginary gains
                    //           `h1[j] += step1[j]`, then writes the complex matrix products:
                    //           `l[k][n]` gets real `h0[0]*lr + h0[2]*rr - h1[0]*li - h1[2]*ri` and
                    //           imaginary `h0[0]*li + h0[2]*ri + h1[0]*lr + h1[2]*rr`; `r[k][n]`
                    //           gets the same formula with `h0[1], h0[3], h1[1], h1[3]`. Without
                    //           phase, the else branch writes the real-only formulas
                    //           `l = [h0[0]*lr + h0[2]*rr, h0[0]*li + h0[2]*ri]` and the matching
                    //           right expression.
                    // Why:      Each row's mono and side complex values are multiplied by complex
                    //           matrix coefficients `(h0 + i*h1)`; the real part uses the usual
                    //           `(a+ib)(x+iy)` expansion, producing left and right rows with the
                    //           envelope's loudness, coherence and phase.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (ipdopd) {
                    //   for (let j = 0; j < 4; j++) h1[j] += step1[j];
                    //   l[k][n] = [h0[0]*lr + h0[2]*rr - h1[0]*li - h1[2]*ri,
                    //              h0[0]*li + h0[2]*ri + h1[0]*lr + h1[2]*rr];
                    //   r[k][n] = [h0[1]*lr + h0[3]*rr - h1[1]*li - h1[3]*ri,
                    //              h0[1]*li + h0[3]*ri + h1[1]*lr + h1[3]*rr];
                    // } else {
                    //   l[k][n] = [h0[0]*lr + h0[2]*rr, h0[0]*li + h0[2]*ri];
                    //   r[k][n] = [h0[1]*lr + h0[3]*rr, h0[1]*li + h0[3]*ri];
                    // }
                    // ```
                    if ipdopd {
                        for j in 0..4 {
                            h1[j] += step1[j];
                        }
                        l[k][n] = [
                            h0[0] * lr + h0[2] * rr - h1[0] * li - h1[2] * ri,
                            h0[0] * li + h0[2] * ri + h1[0] * lr + h1[2] * rr,
                        ];
                        r[k][n] = [
                            h0[1] * lr + h0[3] * rr - h1[1] * li - h1[3] * ri,
                            h0[1] * li + h0[3] * ri + h1[1] * lr + h1[3] * rr,
                        ];
                    } else {
                        l[k][n] = [h0[0] * lr + h0[2] * rr, h0[0] * li + h0[2] * ri];
                        r[k][n] = [h0[1] * lr + h0[3] * rr, h0[1] * li + h0[3] * ri];
                    }
                }
            }
        }
    }
}
