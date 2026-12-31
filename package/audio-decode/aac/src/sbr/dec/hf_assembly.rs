//! What:
//!     Assembling the adjusted high band into the synthesis frame and building the 38-slot synthesis input:
//!     `hf_assemble` writes each time slot of the adjusted high band `y` by scaling the copied
//!     high band with a smoothed gain and adding either a sinusoid or table noise;
//!     `x_gen` assembles `X[38][64]`,
//!     taking low bands from `x_low` and high bands from the adjusted `y` of this and the previous frame.
//!     A worked example in numbers:
//!     the smoothing weights `H_SMOOTH = [0.33333333, 0.30150283, 0.2181695, 0.11516383,
//!     0.0318305]` sum to 1.0 and average a gain with its four previous slots,
//!     so a gain that
//!     jumps from 0.5 to 1.0 becomes `0.3333*1 + 0.3015*0.5 + ... ≈ 0.667` in its first slot instead of 1.0;
//!     with `kx = 16`,
//!     `m = 16`,
//!     `ts = 16` (so `i_f = 32`) and no carry-over (`i_temp = 0`),
//!     synthesis slots 0 to 31 get low bands 0 to 15 from `x_low[k][i + 2]` and high bands 16 to 31 from `y[i][k]`,
//!     slots 32 to 37 get only low bands and zero high bands.
//! Why:
//!     The synthesis filter bank reads 64 subbands per slot;
//!     this is the last SBR stage before it,
//!     where the copied high band receives its final gain,
//!     sinusoid and noise and is placed beside the low bands in one array.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function hfAssemble(self: SbrChannelState, wk: Work, ch: number): void;
//! function xGen(self: SbrChannelState, wk: Work, ch: number, nts: number, x: Cpx[][]): void;
//! ```

/// What:
///     `NOISE_TABLE` is the 1024-entry table from `../tables/noise_pairs.rs`:
///     for each of 512 noise steps it stores a pair `(real, imaginary)` of pseudo-random values in the range -1 to 1.
///     Its siblings are a generated pseudo-random function computed per slot (slower) and a
///     recurrence like the LCG used elsewhere in the decoder (a different noise sequence).
/// Why:
///     SBR noise must be the exact same pseudo-random sequence the encoder's reference decoder expects;
///     the standard fixes the table and this import makes the two channels read one copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NOISE_TABLE } from '../tables/noise_pairs.ts';
/// ```
use super::super::tables::NOISE_TABLE;

/// What:
///     `Cpx` is the parent module's complex-number type `[f32; 2]`,
///     used by the synthesis input rows and the adjusted high-band slots.
/// Why:
///     The synthesis bank reads complex subband values and writes them as `x[i][k]`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Cpx } from '../dec.ts';
/// ```
use super::Cpx;

/// What:
///     `ENV_ADJ` is the parent module's `t_HFAdj` delay of 2 slots:
///     `hf_assemble` reads the copied high band at slot `i + ENV_ADJ`,
///     and `x_gen` reads `x_low` at `i + ENV_ADJ`.
/// Why:
///     High bands are generated two slots early,
///     so the synthesis input and adjustment read the slot two positions later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ENV_ADJ } from '../dec.ts';
/// ```
use super::ENV_ADJ;

/// What:
///     `SbrChannelState` is the element state from `state.rs` whose `hf_assemble` and `x_gen` methods live here.
/// Why:
///     Both read band tables and write the channel's `y` or the synthesis input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SbrChannelState } from './state.ts';
/// ```
use super::state::SbrChannelState;

/// What:
///     `Work` is the scratch struct from `work_scratch.rs` holding the gains,
///     noise scales,
///     sinusoid amplitudes,
///     the copied high band `x_high` and the low-band window `x_low`.
/// Why:
///     `hf_assemble` reads its gain tables and `x_gen` reads its `x_low`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Work } from './work_scratch.ts';
/// ```
use super::work_scratch::Work;

/// What:
///     `SbrChannelState` has two methods here:
///     `hf_assemble`,
///     which turns the gains,
///     sinusoids and noise into the adjusted high-band slots `y`,
///     and `x_gen`,
///     which builds the synthesis input `X` from low and high bands.
/// Why:
///     They are the last two SBR stages before synthesis and share the same band layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // impl block with hfAssemble, xGen
/// ```
impl SbrChannelState {
    /// What:
    ///     `hf_assemble` fills this frame's adjusted high band `d.y[ypos]` for channel `ch`:
    ///     it maintains gain and noise-scale history rows in `g_temp` and `q_temp` with a history
    ///     delay `h_sl` (0 when `bs_smoothing_mode` is true,
    ///     4 when false),
    ///     fills them with each envelope's gain and noise scale,
    ///     smooths the gains over five slots by `H_SMOOTH` when `h_sl > 0` and the envelope is not transient,
    ///     scales the copied high band `wk.x_high[kx + m][i + ENV_ADJ]` by the gain,
    ///     and adds either a sinusoid at a four-step phase (`s_m` nonzero) or noise from `NOISE_TABLE` (otherwise),
    ///     advancing the noise and sinusoid indices across slots and frames.
    ///     On a transient envelope only sinusoids are added,
    ///     on one of the two components (real or imaginary) in alternating signs per band.
    ///     `&mut self` updates the channel's `y`,
    ///     history rows and indices;
    ///     `wk` is borrowed shared.
    /// Why:
    ///     The high band has the right shape from `hf_gen` and the right loudness from `gain_calc`;
    ///     this stage applies that loudness slot by slot and adds the coded noise and sinusoids
    ///     that make a copied band sound like the missing original.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hfAssemble(wk: Work, ch: number): void
    /// ```
    pub(super) fn hf_assemble(
        &mut self,
        wk: &Work,
        ch: usize,
    ) {
        /// What:
        ///     `H_SMOOTH` is the five-tap smoothing filter's weights as a fixed array of five
        ///     `f32` values; they sum to 1 (0.33333333 + 0.30150283 + 0.2181695 + 0.11516383
        ///     + 0.0318305 ≈ 1.0), so a steady gain passes through unchanged.
        ///     `const` makes it a compile-time constant.
        /// Why:
        ///     Smoothing averages a gain with four earlier slots;
        ///     weights summing to one mean it averages rather than scales the loudness.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const H_SMOOTH = [0.33333333, 0.30150283, 0.2181695, 0.11516383, 0.0318305];
        /// ```
        const H_SMOOTH: [f32; 5] = [
            0.333_333_33,
            0.301_502_83,
            0.218_169_5,
            0.115_163_83,
            0.031_830_5,
        ];
        // What:     `h_sl` is the history delay: 0 when `bs_smoothing_mode` is true, 4 when false.
        //           It is a `usize` used as a row offset in `g_temp` and `q_temp`.
        // Why:      With the delay 4 the smoothing sum can look back four slots into the stored
        //           history; with 0 the code uses the row directly, unsmoothed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hSl = self.bsSmoothingMode ? 0 : 4;
        // ```
        let h_sl = if self.bs_smoothing_mode { 0 } else { 4 };
        // What:     `kx` is the crossover band and `m_max` the number of high bands, both current
        //           frame values; `reset` says whether the spectrum changed this frame.
        // Why:      High-band loops start at `kx` and run `m_max` bands; a reset fills the history
        //           rows differently from a continuing frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const kx = self.kx[1];
        // const mMax = self.m[1];
        // const reset = self.reset;
        // ```
        let kx = self.kx[1];
        let m_max = self.m[1];
        let reset = self.reset;
        // What:     `d` mutably borrows channel `ch`; `e_a` copies the transient markers;
        //           `indexnoise` and `indexsine` copy the channel's running table indices into
        //           locals so the loops update them fast and write them back at the end;
        //           `t0` is the first slot's row in the history tables (twice the first envelope
        //           border).
        // Why:      The loops need local mutable copies of the two indices and direct access to the
        //           channel's history rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const d = self.data[ch];
        // const eA = d.eA;
        // let indexnoise = d.fIndexNoise;
        // let indexsine = d.fIndexSine;
        // const t0 = 2 * d.tEnv[0];
        // ```
        let d = &mut self.data[ch];
        let e_a = d.e_a;
        let mut indexnoise = d.f_indexnoise;
        let mut indexsine = d.f_indexsine;
        let t0 = 2 * d.t_env[0];
        // What:     When `reset` is true, the loop `for i in 0..h_sl` copies the first envelope's
        //           gains and noise scales `wk.gain[0][..m_max]` and `wk.q_m[0][..m_max]` into
        //           history rows `t0 + i` (the rows before the first slot).
        //           `copy_from_slice` copies a range of equal length; `..m_max` slices the first
        //           `m_max` entries.
        // Why:      A changed spectrum starts a fresh smoothing history from the current gain
        //           instead of old bands' values, so the first slots do not blend in a previous
        //           spectrum's loudness.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (reset) {
        //   for (let i = 0; i < hSl; i++) {
        //     d.gTemp[t0 + i].set(wk.gain[0].slice(0, mMax));
        //     d.qTemp[t0 + i].set(wk.qM[0].slice(0, mMax));
        //   }
        // }
        // ```
        if reset {
            for i in 0..h_sl {
                d.g_temp[i + t0][..m_max].copy_from_slice(&wk.gain[0][..m_max]);
                d.q_temp[i + t0][..m_max].copy_from_slice(&wk.q_m[0][..m_max]);
            }
        } else if h_sl > 0 {
            // What:     When not reset and `h_sl > 0` (four-slot history), the loop copies four
            //           previous-frame rows from `2 * t_env_num_env_old` into rows `t0..t0 + 4`:
            //           `d.g_temp[i + t0] = d.g_temp[i + old]` moves one fixed row array per turn
            //           (`[f32; 48]` is `Copy`), and `q_temp` likewise.
            // Why:      The five-tap smoothing filter needs the last four slots of the previous
            //           frame; its last border `t_env_num_env_old` tells where those slots ended.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // } else if (hSl > 0) {
            //   const old = 2 * d.tEnvNumEnvOld;
            //   for (let i = 0; i < 4; i++) {
            //     d.gTemp[t0 + i] = d.gTemp[old + i];
            //     d.qTemp[t0 + i] = d.qTemp[old + i];
            //   }
            // }
            // ```
            let old = 2 * d.t_env_num_env_old;
            for i in 0..4 {
                d.g_temp[i + t0] = d.g_temp[i + old];
                d.q_temp[i + t0] = d.q_temp[i + old];
            }
        }
        // What:     For every envelope `e`, the nested loops copy envelope `e`'s gains and noise
        //           scales for the first `m_max` bands into each QMF slot row `h_sl + i` where `i`
        //           runs over the doubled envelope borders `2*t_env[e]..2*t_env[e+1]`.
        // Why:      The per-slot smoothing below reads the gains from these history rows; filling
        //           them once per envelope avoids reading the per-envelope arrays in the slot loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let e = 0; e < d.bsNumEnv; e++) {
        //   for (let i = 2 * d.tEnv[e]; i < 2 * d.tEnv[e + 1]; i++) {
        //     d.gTemp[hSl + i].set(wk.gain[e].slice(0, mMax));
        //     d.qTemp[hSl + i].set(wk.qM[e].slice(0, mMax));
        //   }
        // }
        // ```
        for e in 0..d.bs_num_env {
            for i in 2 * d.t_env[e]..2 * d.t_env[e + 1] {
                d.g_temp[h_sl + i][..m_max].copy_from_slice(&wk.gain[e][..m_max]);
                d.q_temp[h_sl + i][..m_max].copy_from_slice(&wk.q_m[e][..m_max]);
            }
        }
        // What:     `ypos` copies the channel's current synthesis frame slot (0 or 1), selecting
        //           which of the two frame arrays in `d.y` receives this frame's output.
        // Why:      `x_gen` later reads this frame and the previous frame by `ypos`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ypos = d.ypos;
        // ```
        let ypos = d.ypos;
        // What:     The outer loop walks every envelope `e`; `transient` is true when `e` equals
        //           either transient marker `e_a[0]` or `e_a[1]`;
        //           `s_m` borrows envelope `e`'s sinusoid amplitude row.
        // Why:      Transient envelopes add sinusoids differently (no noise, one component only).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let e = 0; e < d.bsNumEnv; e++) {
        //   const transient = e === eA[0] || e === eA[1];
        //   const sM = wk.sM[e];
        // ```
        for e in 0..d.bs_num_env {
            let transient = e as i32 == e_a[0] || e as i32 == e_a[1];
            let s_m = &wk.s_m[e];
            // What:     The inner loop walks each QMF slot `i` of the envelope (its doubled borders).
            // Why:      Gains, sinusoids and noise are applied per QMF slot.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let i = 2 * d.tEnv[e]; i < 2 * d.tEnv[e + 1]; i++) {
            // ```
            for i in 2 * d.t_env[e]..2 * d.t_env[e + 1] {
                // What:     `(mut g_sm, mut q_sm)` are two 48-band zero arrays used as smoothing
                //           accumulators when the filter runs; `[0f32; 48]` is two fixed arrays.
                // Why:      Each slot may need a smoothed copy of gain and noise scale per band;
                //           the arrays are reused every slot.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // let gSm = new Array(48).fill(0), qSm = new Array(48).fill(0);
                // ```
                let (mut g_sm, mut q_sm) = ([0f32; 48], [0f32; 48]);
                // What:     The comment explains the borrow in the else branch:
                //           unsmoothed, `g_temp` and `q_temp` rows already are the final per-slot
                //           values, so borrowing them avoids two 48-element copies per slot.
                // Why:      Copying 48 floats twice per slot was a measurable memcpy cost.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // // Unsmoothed, the filtered gains ARE history rows: borrow them.
                // ```
                // What:     `(g_filt, q_filt)` are shared slices `&[f32; 48]` of the gains and noise
                //           scales to use for this slot, chosen by the `if ... else` expression:
                //           when `h_sl > 0 && !transient` the nested loops compute the five-tap
                //           weighted sums into `g_sm` and `q_sm` for the first `m_max` bands, using
                //           `H_SMOOTH.iter().enumerate()` to walk weights `h` with index `j` over
                //           `d.g_temp[i + h_sl - j][m]` and `d.q_temp[i + h_sl - j][m]`;
                //           otherwise the expression borrows `&d.g_temp[i + h_sl]` and `&d.q_temp[i]`.
                // Why:      Smoothing turns an abrupt gain change into a short ramp; borrowing the
                //           history rows when no smoothing is needed saves copying.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // let gFilt: number[], qFilt: number[];
                // if (hSl > 0 && !transient) {
                //   for (let m = 0; m < mMax; m++)
                //     for (let j = 0; j < 5; j++) {
                //       gSm[m] += d.gTemp[i + hSl - j][m] * H_SMOOTH[j];
                //       qSm[m] += d.qTemp[i + hSl - j][m] * H_SMOOTH[j];
                //     }
                //   gFilt = gSm; qFilt = qSm;
                // } else {
                //   gFilt = d.gTemp[i + hSl]; qFilt = d.qTemp[i];
                // }
                // ```
                let (g_filt, q_filt): (&[f32; 48], &[f32; 48]) = if h_sl > 0 && !transient {
                    for m in 0..m_max {
                        for (j, h) in H_SMOOTH.iter().enumerate() {
                            g_sm[m] += d.g_temp[i + h_sl - j][m] * h;
                            q_sm[m] += d.q_temp[i + h_sl - j][m] * h;
                        }
                    }
                    (&g_sm, &q_sm)
                } else {
                    (&d.g_temp[i + h_sl], &d.q_temp[i])
                };
                // What:     `y` mutably borrows the current frame's 64-band slot `d.y[ypos][i]`.
                //           The inner loop scales each high band: for `m` in `0..m_max`,
                //           `xh` is the copied high-band slot `wk.x_high[kx + m][i + ENV_ADJ]`, and
                //           `y[kx + m] = [xh[0] * g_filt[m], xh[1] * g_filt[m]]` multiplies both
                //           components by the band's gain.
                // Why:      This applies the computed loudness to the copied band; low bands in `y`
                //           stay zero and are filled from `x_low` in `x_gen`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const y = d.y[ypos][i];
                // for (let m = 0; m < mMax; m++) {
                //   const xh = wk.xHigh[kx + m][i + ENV_ADJ];
                //   y[kx + m] = [xh[0] * gFilt[m], xh[1] * gFilt[m]];
                // }
                // ```
                let y = &mut d.y[ypos][i];
                for m in 0..m_max {
                    let xh = wk.x_high[kx + m][i + ENV_ADJ];
                    y[kx + m] = [xh[0] * g_filt[m], xh[1] * g_filt[m]];
                }
                // What:     `if !transient` selects the normal-envelope path: sinusoids or noise
                //           per band; `else` is the transient path: sinusoids only on one component.
                // Why:      A transient in the original sound smears noise across all bands, so the
                //           standard suppresses noise and uses a one-component sinusoid there.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (!transient) {
                // ```
                if !transient {
                    // What:     The comment names the sinusoid phase variable
                    //           `φ_sin[indexsine]`; its imaginary part alternates sign per band,
                    //           starting from `(-1)^kx`.
                    // Why:      The phase pattern is a four-step cycle with a band-dependent sign.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // // Sinusoid phase; imaginary part alternates sign per band, starting from (-1)^kx.
                    // ```
                    // What:     `alt` is `1.0 - 2.0 * (kx & 1) as f32`: +1.0 when `kx` is even, -1.0
                    //           when odd (the `as f32` converts the parity bit before multiplying).
                    //           `(p0, mut p1)` are the phase pair chosen by `match indexsine` over four
                    //           cases: 0 gives (1.0, 0.0), 1 gives (0.0, alt), 2 gives (-1.0, 0.0),
                    //           and `_` (any other, i.e. 3) gives (0.0, -alt);
                    //           `p0` is fixed for the slot and `p1` is mutable because it flips sign
                    //           per band in the loop. The annotations `: (f32, f32)` fix the tuple
                    //           type and `mut p1` marks only the second element assignable.
                    // Why:      The four phases rotate through real +1, imaginary ±1, real -1 and
                    //           imaginary ∓1 from slot to slot, which is how SBR adds a moving
                    //           sinusoid without recomputing sines and cosines.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const alt = 1.0 - 2.0 * (kx & 1);
                    // let [p0, p1]: [number, number] =
                    //   indexsine === 0 ? [1, 0] : indexsine === 1 ? [0, alt] :
                    //   indexsine === 2 ? [-1, 0] : [0, -alt];
                    // ```
                    let alt = 1.0 - 2.0 * (kx & 1) as f32;
                    let (p0, mut p1): (f32, f32) = match indexsine {
                        0 => (1.0, 0.0),
                        1 => (0.0, alt),
                        2 => (-1.0, 0.0),
                        _ => (0.0, -alt),
                    };
                    // What:     `noise` is a local copy of `indexnoise` for this slot; the band loop
                    //           advances it by one before each use, wrapped to 512 entries by
                    //           `& 0x1ff` (mask with 9 one-bits, same as modulo 512).
                    // Why:      Each band reads its own noise pair, and the running index is masked
                    //           so it stays inside the 512-entry table.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // let noise = indexnoise;
                    // ```
                    let mut noise = indexnoise;
                    // What:     The loop walks the high bands `m` in `0..m_max`:
                    //           `noise = (noise + 1) & 0x1ff` advances the noise index;
                    //           `yy = &mut y[kx + m]` borrows the band's complex pair;
                    //           if `s_m[m] != 0.0` it adds the sinusoid `s_m[m] * p0` to the real part
                    //           and `s_m[m] * p1` to the imaginary part;
                    //           else it adds `q_filt[m] * NOISE_TABLE[2 * noise]` to the real and
                    //           `q_filt[m] * NOISE_TABLE[2 * noise + 1]` to the imaginary part.
                    //           Then `p1 = -p1` flips the sinusoid's imaginary sign for the next band.
                    // Why:      Every high band gets either its coded sinusoid or its coded noise,
                    //           with the alternating sign producing the standard's band-phase pattern.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // for (let m = 0; m < mMax; m++) {
                    //   noise = (noise + 1) & 0x1ff;
                    //   const yy = y[kx + m];
                    //   if (sM[m] !== 0.0) { yy[0] += sM[m] * p0; yy[1] += sM[m] * p1; }
                    //   else { yy[0] += qFilt[m] * NOISE_TABLE[2 * noise];
                    //          yy[1] += qFilt[m] * NOISE_TABLE[2 * noise + 1]; }
                    //   p1 = -p1;
                    // }
                    // ```
                    for m in 0..m_max {
                        noise = (noise + 1) & 0x1ff;
                        let yy = &mut y[kx + m];
                        if s_m[m] != 0.0 {
                            yy[0] += s_m[m] * p0;
                            yy[1] += s_m[m] * p1;
                        } else {
                            yy[0] += q_filt[m] * NOISE_TABLE[2 * noise];
                            yy[1] += q_filt[m] * NOISE_TABLE[2 * noise + 1];
                        }
                        p1 = -p1;
                    }
                } else {
                    // What:     The transient path's comment says: sinusoids only, on one component.
                    // Why:      Noise is omitted on transient envelopes, and only one component
                    //           (real or imaginary) carries the sinusoids.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // // Transient envelope: sinusoids only, on one component.
                    // ```
                    // What:     `idx` is the component `indexsine & 1` (0 real, 1 imaginary);
                    //           `a` is `1.0 - ((indexsine + (kx & 1)) & 2) as f32`, +1.0 when that
                    //           bit is 0 and -1.0 when it is 2 (`bit & 2` gives 0 or 2);
                    //           `b` is `-a` when `idx == 1`, otherwise `a`.
                    // Why:      The transient sinusoid uses one component and alternates sign every
                    //           second band (`a`, `b`, `a`, `b`).
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const idx = indexsine & 1;
                    // const a = 1.0 - ((indexsine + (kx & 1)) & 2);
                    // const b = idx === 1 ? -a : a;
                    // ```
                    let idx = indexsine & 1;
                    let a: f32 = 1.0 - ((indexsine + (kx & 1)) & 2) as f32;
                    let b = if idx == 1 { -a } else { a };
                    // What:     `m` starts at 0; the `while m + 1 < m_max` loop handles two bands per
                    //           turn: it adds `s_m[m] * a` to band `m`'s `idx` component and
                    //           `s_m[m + 1] * b` to band `m + 1`'s, then advances `m += 2`.
                    //           If `m_max` is odd after the loop, the final band `m` gets `s_m[m] * a`.
                    // Why:      Handling pairs keeps the alternating signs simple, and the tail branch
                    //           covers the odd last band of a high band with odd width.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // let m = 0;
                    // while (m + 1 < mMax) {
                    //   y[kx + m][idx] += sM[m] * a;
                    //   y[kx + m + 1][idx] += sM[m + 1] * b;
                    //   m += 2;
                    // }
                    // if (mMax & 1) y[kx + m][idx] += sM[m] * a;
                    // ```
                    let mut m = 0;
                    while m + 1 < m_max {
                        y[kx + m][idx] += s_m[m] * a;
                        y[kx + m + 1][idx] += s_m[m + 1] * b;
                        m += 2;
                    }
                    if m_max & 1 == 1 {
                        y[kx + m][idx] += s_m[m] * a;
                    }
                }
                // What:     `indexnoise = (indexnoise + m_max) & 0x1ff` advances the table index by the
                //           high-band count (the noise loop used one entry per band from `noise`),
                //           and `indexsine = (indexsine + 1) & 3` advances the four-step phase by one
                //           slot; both mask to wrap around (512 entries and 4 phases).
                // Why:      The sequences must continue across slots and frames so the noise and
                //           sinusoid phase do not restart at every boundary.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // indexnoise = (indexnoise + mMax) & 0x1ff;
                // indexsine = (indexsine + 1) & 3;
                // ```
                indexnoise = (indexnoise + m_max) & 0x1ff;
                indexsine = (indexsine + 1) & 3;
            }
        }
        // What:     Stores the advanced indices back into the channel fields.
        // Why:      The next frame and the seek-phase snapshot read them from the channel state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // d.fIndexNoise = indexnoise;
        // d.fIndexSine = indexsine;
        // ```
        d.f_indexnoise = indexnoise;
        d.f_indexsine = indexsine;
    }

    /// What:
    ///     `x_gen` fills the synthesis input `x[38][64]` for channel `ch`:
    ///     for each QMF slot `i` and band `k`,
    ///     low bands below the crossover come from `wk.x_low[k][i + ENV_ADJ]`,
    ///     high bands below the high top come from the adjusted `y` of this frame or,
    ///     in the carried-over slots `i < i_temp`,
    ///     from the previous frame's `y`,
    ///     and every remaining entry is zeroed.
    ///     `i_f = 2 * nts` is the number of slots this frame writes;
    ///     `i_temp` is the carry-over
    ///     count `max(2 * t_env_num_env_old - i_f, 0)` (using `saturating_sub` so it never underflows).
    ///     `x: &mut [[Cpx; 64]]` borrows the 38-slot synthesis input array written in place.
    ///     A worked example:
    ///     with `nts = 16` (`i_f = 32`),
    ///     previous last border 16 (`2 * 16 = 32`) gives `i_temp = 0`,
    ///     so slots 0..31 take current low and high bands,
    ///     slots 32..37 take low bands only and zeros for high bands above `kx[1]`.
    /// Why:
    ///     The QMF synthesis bank reads only this array;
    ///     putting low bands,
    ///     high bands and the carried-over lookahead slots in their standard
    ///     positions is what turns the SBR bands into a continuous output signal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// xGen(wk: Work, ch: number, nts: number, x: Cpx[][]): void
    /// ```
    pub(super) fn x_gen(
        &self,
        wk: &Work,
        ch: usize,
        nts: usize,
        x: &mut [[Cpx; 64]],
    ) {
        // What:     `d` shared-borrows channel `ch`; `i_f = 2 * nts` is this frame's slot count;
        //           `i_temp = (2 * t_env_num_env_old).saturating_sub(i_f)` is how many slots of the
        //           previous frame's lookahead carry into this frame's start.
        //           `.saturating_sub` subtracts and returns 0 instead of wrapping below zero, since
        //           these are unsigned `usize` values.
        // Why:      `t_env_num_env_old` can reach beyond this frame's end when the previous frame
        //           generated lookahead slots; those become the first slots of this frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const d = self.data[ch];
        // const iF = 2 * nts;
        // const iTemp = Math.max(2 * d.tEnvNumEnvOld - iF, 0);
        // ```
        let d = &self.data[ch];
        let i_f = 2 * nts;
        let i_temp = (2 * d.t_env_num_env_old).saturating_sub(i_f);
        // What:     The comment explains the zeroing rule: every entry gets one value, data or
        //           zero; above `kx0 + m0` in carried-over slots, above `kx1 + m1` in this frame's
        //           slots, and above `kx1` in the lookahead slots.
        // Why:      The copy loops below write only the active low and high bands; zeroing exactly
        //           the rest avoids a full 38-by-64 memset and leaves no stale band data.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // zero exactly the entries the copies leave alone
        // ```
        // What:     `hi0 = min(kx[0] + m[0], 64)` and `hi1 = min(kx[1] + m[1], 64)` are the previous
        //           and current high-band tops clamped to the 64-band row; `i_f_c = min(i_f, 38)`
        //           clamps this frame's slot count to the array height 38.
        // Why:      These bounds select where zeroing starts in each kind of slot: carried-over
        //           slots keep only the previous high width, current slots the current one, and
        //           lookahead slots only low bands.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hi0 = Math.min(self.kx[0] + self.m[0], 64);
        // const hi1 = Math.min(self.kx[1] + self.m[1], 64);
        // const iFC = Math.min(iF, 38);
        // ```
        let hi0 = (self.kx[0] + self.m[0]).min(64);
        let hi1 = (self.kx[1] + self.m[1]).min(64);
        let i_f_c = i_f.min(38);
        // What:     The loop walks the first 38 rows of `x` (`iter_mut().enumerate().take(38)`)
        //           with row index `i` and mutable row `row`.
        //           `from` is chosen per row: `hi0` when `i < i_temp` (carried-over slot), `hi1` when
        //           `i < i_f_c` (this frame's slot), else `kx[1]` (lookahead slot).
        //           `row[from..].fill([0.0; 2])` zeroes every band from `from` to 63.
        // Why:      Each slot keeps low bands and its kind's high bands; the rest must be zero for
        //           the synthesis bank.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < 38; i++) {
        //   const from = i < iTemp ? hi0 : i < iFC ? hi1 : self.kx[1];
        //   x[i].fill([0, 0], from);
        // }
        // ```
        for (i, row) in x.iter_mut().enumerate().take(38) {
            let from = if i < i_temp {
                hi0
            } else if i < i_f_c {
                hi1
            } else {
                self.kx[1]
            };
            row[from..].fill([0.0; 2]);
        }
        // What:     `(y0, y1)` borrow the previous and current adjusted high-band frames:
        //           `&d.y[1 - d.ypos]` is the frame not current, `&d.y[d.ypos]` the current one.
        // Why:      The carried-over slots take high bands from the previous frame's `y` (`y0`),
        //           and this frame's slots from `y1`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const y0 = d.y[1 - d.ypos], y1 = d.y[d.ypos];
        // ```
        let (y0, y1) = (&d.y[1 - d.ypos], &d.y[d.ypos]);
        // What:     First copy: low bands `k` in `0..kx[0]` for carried-over slots `i` in `0..i_temp`
        //           take `wk.x_low[k][i + ENV_ADJ]`; the nested loops write `x[i][k]`.
        // Why:      The low bands of the previous crossover's last slots are shifted by the
        //           adjustment delay 2 and placed at the start of this frame's synthesis input.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = 0; k < self.kx[0]; k++)
        //   for (let i = 0; i < iTemp; i++) x[i][k] = wk.xLow[k][i + ENV_ADJ];
        // ```
        for k in 0..self.kx[0] {
            for i in 0..i_temp {
                x[i][k] = wk.x_low[k][i + ENV_ADJ];
            }
        }
        // What:     Second copy: high bands `k` from `kx[0]` up to `min(kx[0] + m[0], 64)` for the
        //           same carried-over slots `0..i_temp` take `y0[i + i_f][k]`, the previous frame's
        //           adjusted high band at its lookahead slot `i + i_f`.
        // Why:      Those slots were generated ahead by the previous frame and complete the start of
        //           this frame's high band.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = self.kx[0]; k < Math.min(self.kx[0] + self.m[0], 64); k++)
        //   for (let i = 0; i < iTemp; i++) x[i][k] = y0[i + iF][k];
        // ```
        for k in self.kx[0]..(self.kx[0] + self.m[0]).min(64) {
            for i in 0..i_temp {
                x[i][k] = y0[i + i_f][k];
            }
        }
        // What:     Third copy: low bands `k` in `0..kx[1]` for slots `i` from `i_temp` to 37 take
        //           `wk.x_low[k][i + ENV_ADJ]`.
        // Why:      This covers the rest of the frame and the lookahead slots with the current low
        //           bands, so the synthesis filter has low data through slot 37.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = 0; k < self.kx[1]; k++)
        //   for (let i = iTemp; i < 38; i++) x[i][k] = wk.xLow[k][i + ENV_ADJ];
        // ```
        for k in 0..self.kx[1] {
            for i in i_temp..38 {
                x[i][k] = wk.x_low[k][i + ENV_ADJ];
            }
        }
        // What:     Fourth copy: high bands `k` from `kx[1]` up to `min(kx[1] + m[1], 64)` for slots
        //           `i` from `i_temp` up to but not including `i_f` take `y1[i][k]`, this frame's
        //           adjusted high band.
        // Why:      Current high bands fill this frame's slots; slots `i_f..38` keep their high bands
        //           zeroed because the high band there has not been generated yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = self.kx[1]; k < Math.min(self.kx[1] + self.m[1], 64); k++)
        //   for (let i = iTemp; i < iF; i++) x[i][k] = y1[i][k];
        // ```
        for k in self.kx[1]..(self.kx[1] + self.m[1]).min(64) {
            for i in i_temp..i_f {
                x[i][k] = y1[i][k];
            }
        }
    }
}
