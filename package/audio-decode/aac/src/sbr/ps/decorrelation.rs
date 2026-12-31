//! What:
//!     Decorrelation of the mono hybrid rows into a diffuse side signal (ISO/IEC 14496-3 section 8.6.4.5,
//!     the section the original file cites),
//!     with a transient ducking gain.
//!     The mono rows `s` arrive as 64-band QMF values split by hybrid analysis;
//!     for the low rows this stage runs the signal through three all-pass filter links in series,
//!     each link delaying and phase-rotating the signal by a frequency-dependent amount so the result
//!     has similar loudness to the mono but different phase at each frequency.
//!     Rows above the all-pass range skip the chain and use a fixed delay:
//!     14 slots below the short-delay band and one slot above it.
//!     A worked example of the sound:
//!     if the mono band carries a pure tone of amplitude 1,
//!     the three-link chain outputs a tone of the same amplitude at a shifted phase (no frequency band loses power).
//!     For the transient gain,
//!     if a steady band of power 1.0 falls to 0,
//!     the decaying peak stays above the smoothed power:
//!     on the drop slot and the next the gain is still 1.0,
//!     the following slot 0.80,
//!     and two slots after that about 0.47,
//!     so the side copy briefly quietens after the drop rather than smearing it.
//!     Another numeric example of the slope:
//!     in 20-band mode `DECAY_CUTOFF` is 10;
//!     at band k = 10 the slope is 1.0,
//!     at k = 20 it is `1 - 0.05 * 10 = 0.5`,
//!     and by k = 30 it clamps to 0,
//!     leaving only the fixed-delay path above.
//! Why:
//!     IID/ICC/phase mixing needs a second input that is related to the mono signal but not identical to it;
//!     a filter that changes phase without changing magnitude provides exactly
//!     that diffuse version.
//!     The per-band gains keep the stereo image from smearing on quick transients,
//!     and the mode switch clears history so a 20-band to 34-band change cannot click.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // method of PsState
//! decorrelation(out: Cpx[][], s: Cpx[][], is34: boolean): void;
//! ```

/// What:
///     `PsState` is the parent PS state whose `decorrelation` method this file adds;
///     the method reads and updates `delay`,
///     `ap_delay`,
///     the three smoothed band energies and the persistent `gain` buffer.
/// Why:
///     The all-pass and delay histories live per stream so consecutive frames continue their
///     filters without restarting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PsState } from '../ps.ts';
/// ```
use super::PsState;

/// What:
///     `tables` from the sibling `derived_tables` file supplies the fractional-delay twiddles
///     `phi_fract` and `q_fract_allpass` for the all-pass chain.
/// Why:
///     The band-dependent phase angles are precomputed once;
///     this stage only reads them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tables } from './derived_tables.ts';
/// ```
use super::derived_tables::tables;

/// What:
///     From the parent module this file imports the chain and history limits (`AP_LINKS`,
///     `MAX_AP_DELAY`,
///     `MAX_DELAY`,
///     `QMF_SLOTS`),
///     the band-mode counts and maps (`DECAY_CUTOFF`,
///     `K_TO_I_20`,
///     `K_TO_I_34`,
///     `NR_ALLPASS_BANDS`,
///     `NR_BANDS`,
///     `NR_PAR_BANDS`,
///     `SHORT_DELAY_BAND`),
///     and the complex sample type `Cpx`.
/// Why:
///     The loops below are bounded by the same standard constants the root module documents,
///     and the band maps turn hybrid row indices into parameter band indices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AP_LINKS, Cpx, DECAY_CUTOFF, K_TO_I_20, K_TO_I_34, MAX_AP_DELAY, MAX_DELAY,
///   NR_ALLPASS_BANDS, NR_BANDS, NR_PAR_BANDS, QMF_SLOTS, SHORT_DELAY_BAND } from '../ps.ts';
/// ```
use super::{
    AP_LINKS,
    Cpx,
    DECAY_CUTOFF,
    K_TO_I_20,
    K_TO_I_34,
    MAX_AP_DELAY,
    MAX_DELAY,
    NR_ALLPASS_BANDS,
    NR_BANDS,
    NR_PAR_BANDS,
    QMF_SLOTS,
    SHORT_DELAY_BAND,
};

/// What:
///     This `impl PsState` block adds `decorrelation` to the PS state.
///     The method writes one diffuse side row per hybrid row into `out` from the mono rows `s`,
///     using the current frame's `slots` count and `is34` band mode.
/// Why:
///     The stereo mixer uses `out` as its side input;
///     keeping the whole filter and transient detector in one method preserves their shared state in the right order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // PsState.decorrelation(out, s, is34) as declared above
/// ```
impl PsState {
    /// What:
    ///     `decorrelation` fills `out` (same row/slot shape as `s`) with the diffuse side signal:
    ///     low rows through the three all-pass links with a transient gain,
    ///     high rows through a fixed 14-slot or 1-slot delay with the same gain.
    ///     It first computes per-parameter-band power and the smoothed transient gain,
    ///     then updates each row's delay history,
    ///     then filters.
    /// Why:
    ///     The side signal is what lets the mixer create width and coherence differences;
    ///     the per-band gain and mode-reset keep that width natural and continuous.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// decorrelation(out: Cpx[][], s: Cpx[][], is34: boolean): void {
    ///   /* constants, mode reset, power, gains, delays, all-pass chain, fixed delays */
    /// }
    /// ```
    pub(super) fn decorrelation(
        &mut self,
        out: &mut [[Cpx; 32]],
        s: &[[Cpx; 32]],
        is34: bool,
    ) {
        /// What:
        ///     `TRANSIENT_IMPACT` is the `f32` constant 1.5 that multiplies
        ///     `peak_decay_diff_smooth` to form the transient gain's denominator.
        ///     `f32` matches the sample arithmetic (siblings `f64` and integers would convert or change rounding).
        /// Why:
        ///     The gain compares `power_smooth` with `1.5 * peak_decay_diff_smooth`;
        ///     a larger impact lowers the gain for more of the decaying tail.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const TRANSIENT_IMPACT = 1.5;
        /// ```
        const TRANSIENT_IMPACT: f32 = 1.5;
        /// What:
        ///     `A_SMOOTH` is the `f32` running-average weight 0.25 each slot applies to
        ///     `power_smooth` and `peak_decay_diff_smooth`.
        /// Why:
        ///     A quarter-step smoothing turns single-slot power jumps into a gradual envelope.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const A_SMOOTH = 0.25;
        /// ```
        const A_SMOOTH: f32 = 0.25;
        /// What:
        ///     `PEAK_DECAY` is the `f32` factor 0.7659283 by which `peak_decay_nrg` falls per
        ///     slot when the current power is lower than the peak.
        /// Why:
        ///     The slow decay keeps the peak above a falling signal for several slots,
        ///     which is what makes the difference term positive after a loud-to-quiet change.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const PEAK_DECAY = 0.7659283;
        /// ```
        const PEAK_DECAY: f32 = 0.765_928_3;
        /// What:
        ///     `AP_A` is a three-element `f32` array of all-pass link gains `[0.651439, 0.5647181, 0.48954166]`,
        ///     one per link;
        ///     `[f32; 3]` is fixed because
        ///     `AP_LINKS` is three (siblings `Vec<f32>` would allocate and `[f32; 4]` wastes a slot).
        /// Why:
        ///     Each of the three all-pass links uses its own gain,
        ///     scaled by the per-band slope.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const AP_A = [0.651439, 0.5647181, 0.48954166];
        /// ```
        const AP_A: [f32; 3] = [0.651_439, 0.564_718_1, 0.489_541_66];
        // What:     `t` borrows the cached derived tables; `len` copies the frame slot count;
        //           `i34` converts the mode bool to a 0/1 usize for indexing the two-entry tables;
        //           `k_to_i` borrows the row-to-parameter-band map for the selected mode.
        // Why:      Every per-band loop needs the matching mode row and twiddles.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const t = tables();
        // const len = this.slots;
        // const i34 = is34 ? 1 : 0;
        // const kToI = is34 ? K_TO_I_34 : K_TO_I_20;
        // ```
        let t = tables();
        let len = self.slots;
        let i34 = usize::from(is34);
        let k_to_i: &[u8] = if is34 { &K_TO_I_34 } else { &K_TO_I_20 };
        // What:     `if is34 != self.is34bands_old { ... }` detects a band-mode change and
        //           resets the three 34-element band energy arrays to zeros and fills every
        //           delay row of `self.delay` and `self.ap_delay` with a zeroed array via
        //           `slice::fill` (one call replaces a loop over each row).
        // Why:      The 20-band and 34-band modes use rows and parameter bands differently;
        //           clearing avoids carrying filter echoes or gains across the switch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (is34 !== this.is34bandsOld) {
        //   this.peakDecayNrg.fill(0); this.powerSmooth.fill(0); this.peakDecayDiffSmooth.fill(0);
        //   this.delay.fill(new Array(QMF_SLOTS + MAX_DELAY).fill([0, 0]));
        //   this.apDelay.fill(/* zeroed links */);
        // }
        // ```
        if is34 != self.is34bands_old {
            self.peak_decay_nrg = [0.0; 34];
            self.power_smooth = [0.0; 34];
            self.peak_decay_diff_smooth = [0.0; 34];
            self.delay.fill([[0.0; 2]; QMF_SLOTS + MAX_DELAY]);
            self.ap_delay
                .fill([[[0.0; 2]; QMF_SLOTS + MAX_AP_DELAY]; AP_LINKS]);
        }
        // What:     `power` is a zeroed 34-by-32 array of `f32` summed energy per parameter band
        //           and slot; the loops over hybrid rows `k` and slots `n` add the squared
        //           magnitude `s[k][n][0]^2 + s[k][n][1]^2` into the row's parameter band
        //           `power[k_to_i[k]][n]` through the mutable reference `p`.
        // Why:      The transient detector works per parameter band (several hybrid rows make
        //           one band), so power is accumulated into the parameter band index.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const power = zero2D(34, 32);
        // for (let k = 0; k < NR_BANDS[i34]; k++) {
        //   const p = power[kToI[k]];
        //   for (let n = 0; n < len; n++) p[n] += s[k][n][0] ** 2 + s[k][n][1] ** 2;
        // }
        // ```
        let mut power = [[0f32; 32]; 34];
        for k in 0..NR_BANDS[i34] {
            let p = &mut power[k_to_i[k] as usize];
            for n in 0..len {
                p[n] += s[k][n][0] * s[k][n][0] + s[k][n][1] * s[k][n][1];
            }
        }
        // What:     the comment records why `gain` is taken out of `self` rather than allocated:
        //           it is the persistent 34-by-32 gain buffer, every cell read below (rows below
        //           NR_PAR_BANDS, slots below len) is written first, and `std::mem::take` moves it
        //           out leaving an empty `Vec` in the state, later restored at the end.
        // Why:      Taking it out avoids borrowing `self.gain` mutably while also reading other
        //           `self` fields in the loop, and avoids a fresh zeroed allocation each frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let gain = this.gain; this.gain = [];
        // ```
        // Persistent, not a zeroed stack array per call: every cell read below
        // (rows < NR_PAR_BANDS, slots < len) is written first.
        let mut gain = std::mem::take(&mut self.gain);
        // What:     this loop walks each parameter band `i` and slot `n` to update the transient
        //           detector: `decayed = PEAK_DECAY * peak_decay_nrg[i]`, then `peak_decay_nrg[i]
        //           = decayed.max(power[i][n])` (the `f32` maximum of decayed peak and current
        //           power); `power_smooth` and `peak_decay_diff_smooth` move 25% toward
        //           `power` and toward `peak - power` respectively; `denom = TRANSIENT_IMPACT *
        //           peak_decay_diff_smooth[i]`; and `gain[i][n]` is `power_smooth / denom` when
        //           `denom > power_smooth`, otherwise 1.0.
        // Why:      A loud band that suddenly drops in level leaves the decaying peak above
        //           the current smoothed power, so the difference term grows and lowers the gain
        //           (ducking the side signal); steady signals leave the difference near zero and
        //           the gain at 1.0.
        //     A worked example:
        //     on a steady band with power 1.0 the peak settles at 1.0 and the smoothed difference
        //     approaches 0, so `denom` is not above `power_smooth` and the gain stays 1.0; after
        //     that band drops to power 0, on the drop slot and the next the gain is still 1.0,
        //     the following slot 0.80, and two slots after that about 0.47.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < NR_PAR_BANDS[i34]; i++) {
        //   for (let n = 0; n < len; n++) {
        //     const decayed = PEAK_DECAY * this.peakDecayNrg[i];
        //     this.peakDecayNrg[i] = Math.max(decayed, power[i][n]);
        //     this.powerSmooth[i] += A_SMOOTH * (power[i][n] - this.powerSmooth[i]);
        //     this.peakDecayDiffSmooth[i] += A_SMOOTH
        //       * (this.peakDecayNrg[i] - power[i][n] - this.peakDecayDiffSmooth[i]);
        //     const denom = TRANSIENT_IMPACT * this.peakDecayDiffSmooth[i];
        //     gain[i][n] = denom > this.powerSmooth[i] ? this.powerSmooth[i] / denom : 1.0;
        //   }
        // }
        // ```
        for i in 0..NR_PAR_BANDS[i34] {
            for n in 0..len {
                let decayed = PEAK_DECAY * self.peak_decay_nrg[i];
                self.peak_decay_nrg[i] = decayed.max(power[i][n]);
                self.power_smooth[i] += A_SMOOTH * (power[i][n] - self.power_smooth[i]);
                self.peak_decay_diff_smooth[i] += A_SMOOTH
                    * (self.peak_decay_nrg[i] - power[i][n] - self.peak_decay_diff_smooth[i]);
                let denom = TRANSIENT_IMPACT * self.peak_decay_diff_smooth[i];
                gain[i][n] = if denom > self.power_smooth[i] {
                    self.power_smooth[i] / denom
                } else {
                    1.0
                };
            }
        }
        // What:     this loop updates every hybrid row's input delay line `self.delay[k]`:
        //           `d.copy_within(len..len + MAX_DELAY, 0)` moves the fourteen slots at the end
        //           of the previous frame's span to the front, and
        //           `d[MAX_DELAY..MAX_DELAY + len].copy_from_slice(&s[k][..len])` writes this
        //           frame's `len` mono values after that fourteen-slot history.
        // Why:      The all-pass and fixed-delay reads below look up to 14 slots back, so the
        //           delay line must keep the previous frame's tail plus the current frame input.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = 0; k < NR_BANDS[i34]; k++) {
        //   const d = this.delay[k];
        //   d.copyWithin(0, len, len + MAX_DELAY);
        //   d.set(s[k].slice(0, len), MAX_DELAY);
        // }
        // ```
        for k in 0..NR_BANDS[i34] {
            let d = &mut self.delay[k];
            d.copy_within(len..len + MAX_DELAY, 0);
            d[MAX_DELAY..MAX_DELAY + len].copy_from_slice(&s[k][..len]);
        }
        // What:     `for k in 0..NR_ALLPASS_BANDS[i34]` runs the three-link all-pass chain for
        //           each low hybrid row. `g` borrows that parameter band's gain rows; `slope`
        //           computes `(1.0f32 - 0.05 * (k as i32 - DECAY_CUTOFF[i34]) as f32).clamp(0.0,
        //           1.0)`, a `f32` gain that is 1 at and below the cutoff band and falls by 0.05
        //           per band above it until clamped to 0; `ap` mutably borrows the row's three
        //           link delay lines; each link's history is shifted by `len` leaving the last
        //           `MAX_AP_DELAY` (5) slots at the front; `ag` scales the three `AP_A` link
        //           coefficients by `slope`; `phi` and `q` copy the pre-twiddle and the
        //           three-link twiddle arrays from the tables; `dl` borrows the row's input
        //           delay line.
        // Why:      The three cascaded all-pass links give the frequency-dependent delay that
        //           decorrelates the side; scaling their gains by `slope` fades the all-pass
        //           effect out at high frequencies so it does not sound harsh.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = 0; k < NR_ALLPASS_BANDS[i34]; k++) {
        //   const g = gain[kToI[k]];
        //   const slope = clamp(1.0 - 0.05 * (k - DECAY_CUTOFF[i34]), 0.0, 1.0);
        //   const ap = this.apDelay[k];
        //   for (const link of ap) link.copyWithin(0, len, len + MAX_AP_DELAY);
        //   const ag = [AP_A[0] * slope, AP_A[1] * slope, AP_A[2] * slope];
        //   const phi = t.phiFract[i34][k];
        //   const q = t.qFractAllpass[i34][k];
        //   const dl = this.delay[k];
        // ```
        for k in 0..NR_ALLPASS_BANDS[i34] {
            let g = &gain[k_to_i[k] as usize];
            let slope = (1.0f32 - 0.05 * (k as i32 - DECAY_CUTOFF[i34]) as f32).clamp(0.0, 1.0);
            let ap = &mut self.ap_delay[k];
            for link in ap.iter_mut() {
                link.copy_within(len..len + MAX_AP_DELAY, 0);
            }
            let ag = [AP_A[0] * slope, AP_A[1] * slope, AP_A[2] * slope];
            let phi = t.phi_fract[i34][k];
            let q = &t.q_fract_allpass[i34][k];
            let dl = &self.delay[k];
            // What:     `for n in 0..len` processes each slot: `x` is the mono input two slots
            //           back (`dl[MAX_DELAY - 2 + n]`); `in_re` and `in_im` are the complex
            //           product of `x` with the pre-twiddle `phi`; the inner loop over
            //           `m in 0..AP_LINKS` computes `a_re = ag[m] * in_re` and `a_im = ag[m] *
            //           in_im`; `link` reads the link's delayed feedback `ap[m][n + 2 - m]`;
            //           `(apd_re, apd_im)` saves the input before overwriting `in_re`/`in_im` with
            //           `link * q[m] - a` (the rotated link output minus the scaled input); then
            //           `ap[m][n + 5]` stores the link's new state `apd + ag[m] * in`; after all
            //           three links `out[k][n]` is `in` scaled by the transient gain `g[n]`.
            // Why:      Each link is a first-order all-pass: it feeds back a phase-rotated delayed
            //           version and mixes the input, so magnitude stays flat while phase varies
            //           with frequency; the cascade of three makes the diffuse side signal, and
            //           the final gain ducks it during transients.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let n = 0; n < len; n++) {
            //   const x = dl[MAX_DELAY - 2 + n];
            //   let inRe = x[0] * phi[0] - x[1] * phi[1];
            //   let inIm = x[0] * phi[1] + x[1] * phi[0];
            //   for (let m = 0; m < AP_LINKS; m++) {
            //     const aRe = ag[m] * inRe, aIm = ag[m] * inIm;
            //     const link = ap[m][n + 2 - m];
            //     const apdRe = inRe, apdIm = inIm;
            //     inRe = link[0] * q[m][0] - link[1] * q[m][1] - aRe;
            //     inIm = link[0] * q[m][1] + link[1] * q[m][0] - aIm;
            //     ap[m][n + 5] = [apdRe + ag[m] * inRe, apdIm + ag[m] * inIm];
            //   }
            //   out[k][n] = [g[n] * inRe, g[n] * inIm];
            // }
            // ```
            for n in 0..len {
                let x = dl[MAX_DELAY - 2 + n];
                let mut in_re = x[0] * phi[0] - x[1] * phi[1];
                let mut in_im = x[0] * phi[1] + x[1] * phi[0];
                for m in 0..AP_LINKS {
                    let a_re = ag[m] * in_re;
                    let a_im = ag[m] * in_im;
                    let link = ap[m][n + 2 - m];
                    let (apd_re, apd_im) = (in_re, in_im);
                    in_re = link[0] * q[m][0] - link[1] * q[m][1];
                    in_re -= a_re;
                    in_im = link[0] * q[m][1] + link[1] * q[m][0];
                    in_im -= a_im;
                    ap[m][n + 5] = [apd_re + ag[m] * in_re, apd_im + ag[m] * in_im];
                }
                out[k][n] = [g[n] * in_re, g[n] * in_im];
            }
        }
        // What:     `for k in NR_ALLPASS_BANDS[i34]..NR_BANDS[i34]` walks the remaining higher
        //           rows; `g` is the parameter band's gain rows; `lag` is the fixed delay 14 when
        //           `k < SHORT_DELAY_BAND[i34]` and 1 otherwise; for each slot `n`, `x =
        //           self.delay[k][MAX_DELAY - lag + n]` reads the mono row delayed by `lag` slots
        //           and `out[k][n] = [x[0] * g[n], x[1] * g[n]]` scales it by the transient gain.
        // Why:      High bands need only a small time offset between the ears to sound wide; 14
        //           slots below the short-delay band gives a wider offset where it helps, and one
        //           slot above it avoids an audible high-frequency echo.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = NR_ALLPASS_BANDS[i34]; k < NR_BANDS[i34]; k++) {
        //   const g = gain[kToI[k]];
        //   const lag = k < SHORT_DELAY_BAND[i34] ? 14 : 1;
        //   for (let n = 0; n < len; n++) {
        //     const x = this.delay[k][MAX_DELAY - lag + n];
        //     out[k][n] = [x[0] * g[n], x[1] * g[n]];
        //   }
        // }
        // ```
        for k in NR_ALLPASS_BANDS[i34]..NR_BANDS[i34] {
            let g = &gain[k_to_i[k] as usize];
            // Fixed delay: 14 slots below the short-delay band, 1 above it.
            let lag = if k < SHORT_DELAY_BAND[i34] { 14 } else { 1 };
            for n in 0..len {
                let x = self.delay[k][MAX_DELAY - lag + n];
                out[k][n] = [x[0] * g[n], x[1] * g[n]];
            }
        }
        // What:     `self.gain = gain;` puts the persistent gain buffer back into the state for
        //           the next frame.
        // Why:      Its allocation stays warm and the state fields are restored after being
        //           moved out with `std::mem::take`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.gain = gain;
        // ```
        self.gain = gain;
    }
}
