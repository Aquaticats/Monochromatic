//! What:
//!     The three steps that make the raw high band before gain adjustment:
//!     `chirp` smooths each noise band's inverse-filter bandwidth,
//!     `lf_gen` assembles the 40-slot low-band window `x_low` from the current and previous frame,
//!     and `hf_gen` copies each low-band patch up into the high band and adds the inverse-filter prediction.
//!     A worked example in numbers:
//!     with a frame of 16 SBR time slots (`nts = 16`),
//!     `i_f = 32` quarter-slots,
//!     and crossover `kx = 16`,
//!     a low band below 16 gets 8 slots from the previous frame plus 32 from this frame,
//!     40 slots in total;
//!     high bands 16 and above are zeroed.
//!     When a patch copies high band 20 from low band 4 and the band's smoothed bandwidth is 0.5,
//!     the lag-2 coefficient `alpha1` is multiplied by `0.5² = 0.25` and the lag-1 coefficient `alpha0` by `0.5`,
//!     so a strongly filtered band's copy leans more on the unfiltered slot `x_low[i]` than on its prediction.
//! Why:
//!     Copying a low band straight to a high frequency would copy its spectral tilt;
//!     the inverse-filter prediction flattens it,
//!     and the bandwidth smoothing keeps the amount of
//!     filtering from jumping between frames and causing audible high-frequency flicker.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function chirp(self: SbrChannelState, ch: number): void;
//! function lfGen(self: SbrChannelState, wk: Work, ch: number, bufIdx: number, nts: number): void;
//! function hfGen(self: SbrChannelState, wk: Work, ch: number): boolean;
//! ```

/// What:
///     `ENV_ADJ` is the parent module's `t_HFAdj` delay,
///     2 slots:
///     the high band is generated at slot `i` and its envelope is adjusted at slot `i + 2`.
/// Why:
///     The copy reads the future two slots of the low band,
///     so its output is written two slots ahead of where it is adjusted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ENV_ADJ } from '../dec.ts';
/// ```
use super::ENV_ADJ;

/// What:
///     `SbrChannelState` is the element state from `state.rs` whose `chirp`,
///     `lf_gen` and `hf_gen` methods live here.
/// Why:
///     All three read the channel fields and band tables stored on that state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SbrChannelState } from './state.ts';
/// ```
use super::state::SbrChannelState;

/// What:
///     `Work` is the scratch struct from `work_scratch.rs` holding `x_low`,
///     `x_high`,
///     `alpha0`,
///     `alpha1` and `x_low_rows`.
/// Why:
///     `lf_gen` writes the low window and `hf_gen` reads it and writes the high copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Work } from './work_scratch.ts';
/// ```
use super::work_scratch::Work;

/// What:
///     `HF_GEN` is the standard's `t_HFGen`,
///     the 8 slot history of the low-band window `x_low`
///     that comes from the previous frame.
///     It is a `usize` (unsigned machine-width index,
///     siblings `u32`,
///     `u64`,
///     `i32`) because it is a length and an offset into arrays.
/// Why:
///     The 40-entry rows are 8 previous slots plus at most 32 current slots
///     (`2 * 16` time slots of a full frame),
///     so the window starts 8 slots early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HF_GEN = 8;
/// ```
const HF_GEN: usize = 8;

/// What:
///     `SbrChannelState` has three methods here,
///     in the order the frame uses them:
///     `chirp` updates the inverse-filter bandwidths,
///     `lf_gen` fills the low-band window,
///     and `hf_gen` produces the raw high band.
///     `self` is borrowed shared by `lf_gen` and `hf_gen` because they only read the state and
///     mutate the borrowed `Work`;
///     `chirp` borrows it mutably because it updates `bw_array`.
/// Why:
///     They form the generation stage between dequantisation and gain adjustment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // impl block with chirp, lfGen, hfGen
/// ```
impl SbrChannelState {
    /// What:
    ///     `chirp` updates each noise band's smoothed inverse-filter bandwidth `bw_array[i]`
    ///     for channel `ch`:
    ///     it starts from the mode table `BW_TAB = [0.0, 0.75, 0.9, 0.98]` indexed by this frame's mode code,
    ///     except that modes `0` and `1` together (`current + previous == 1`) use 0.6;
    ///     then it mixes that target with the old bandwidth,
    ///     weighting the new value 0.75 when it is lower and 0.90625 when it is higher;
    ///     finally a value below `0.015625` (1/64) snaps to 0.0.
    ///     A worked example:
    ///     old bandwidth 0.9 and new target 0 gives `0.75*0 + 0.25*0.9 = 0.225`;
    ///     old 0.5 and new target 0.98 gives `0.90625*0.98 + 0.09375*0.5 = 0.935`.
    /// Why:
    ///     The two mix weights make the bandwidth fall faster than it rises,
    ///     smoothing frame-to-frame changes so the copied high band does not flicker;
    ///     `chirp` is the standard's name for this smoothing step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// chirp(ch: number): void
    /// ```
    pub(super) fn chirp(
        &mut self,
        ch: usize,
    ) {
        /// What:
        ///     `BW_TAB` is a fixed inline array of four `f32` target bandwidths for the four
        ///     inverse-filter mode codes 0 to 3:
        ///     0 (off),
        ///     0.75,
        ///     0.9 and 0.98.
        ///     `const` inside a function is a compile-time constant.
        /// Why:
        ///     The payload codes name four filter strengths;
        ///     this table maps a code to the strength it means.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const BW_TAB = [0.0, 0.75, 0.9, 0.98];
        /// ```
        const BW_TAB: [f32; 4] = [0.0, 0.75, 0.9, 0.98];
        // What:     `n_q` copies the noise band count and `d` mutably borrows channel `ch` of
        //           `self.data`.
        // Why:      The loop below reads and writes only that channel's mode and bandwidth arrays.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const nQ = self.nQ;
        // const d = self.data[ch];
        // ```
        let n_q = self.n_q;
        let d = &mut self.data[ch];
        // What:     `for i in 0..n_q` walks each noise band.
        // Why:      Each band has its own bandwidth and mode history.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < nQ; i++) {
        // ```
        for i in 0..n_q {
            // What:     `nb` is the target bandwidth: 0.6 when the current and previous mode codes
            //           add to 1 (one is 0 and the other 1), otherwise `BW_TAB` at this frame's
            //           mode code `d.bs_invf_mode[0][i]`, narrowed to `usize` with `as usize`.
            // Why:      Switching between off and the lightest filter is softened to 0.6 so the
            //           bandwidth does not jump between two far-apart targets.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let nb = d.bsInvfMode[0][i] + d.bsInvfMode[1][i] === 1 ? 0.6 : BW_TAB[d.bsInvfMode[0][i]];
            // ```
            let mut nb = if d.bs_invf_mode[0][i] + d.bs_invf_mode[1][i] == 1 {
                0.6
            } else {
                BW_TAB[d.bs_invf_mode[0][i] as usize]
            };
            // What:     The `if` mixes `nb` with the previous bandwidth `d.bw_array[i]`:
            //           when the target is lower (`nb < old`) the new value is 75% target plus 25%
            //           old; otherwise 90.625% target plus 9.375% old.
            // Why:      The heavier weight on a falling target lets the filter release faster than
            //           it engages, which the standard chose to avoid lingering filtering.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (nb < d.bwArray[i]) nb = 0.75 * nb + 0.25 * d.bwArray[i];
            // else nb = 0.90625 * nb + 0.09375 * d.bwArray[i];
            // ```
            if nb < d.bw_array[i] {
                nb = 0.75 * nb + 0.25 * d.bw_array[i];
            } else {
                nb = 0.90625 * nb + 0.09375 * d.bw_array[i];
            }
            // What:     The final assignment snaps values below 0.015625 to 0.0, otherwise stores
            //           `nb` into `d.bw_array[i]`. `0.015625` is exactly `1/64`.
            // Why:      The standard's threshold stops the filter from staying slightly on forever
            //           after its target reaches zero.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // d.bwArray[i] = nb < 0.015625 ? 0.0 : nb;
            // ```
            d.bw_array[i] = if nb < 0.015625 { 0.0 } else { nb };
        }
    }

    /// What:
    ///     `lf_gen` fills `wk.x_low`,
    ///     the 40-slot low-band window for channel `ch`:
    ///     slots `0..8` come from the previous frame's `w[1 - buf_idx]` for bands below the previous
    ///     crossover `kx[0]`,
    ///     slots `8..8 + 2*nts` come from this frame's `w[buf_idx]` for bands below the current crossover `kx[1]`,
    ///     and every remaining slot of every row that could hold data is zeroed so each element is
    ///     written exactly once per call.
    ///     `buf_idx` is the channel's current frame slot `yp` (0 or 1) in the two-frame `w`;
    ///     `1 - buf_idx` selects the other frame;
    ///     `nts` is the number of SBR time slots in the frame.
    ///     The parameters are borrowed (`&self`,
    ///     `&mut Work`) because the method reads the channel
    ///     and writes only the scratch.
    /// Why:
    ///     The patch copy and inverse filter read a low band's 8 previous slots and this frame's slots together;
    ///     one function builds that window without a blanket memset of all 32 rows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lfGen(wk: Work, ch: number, bufIdx: number, nts: number): void
    /// ```
    pub(super) fn lf_gen(
        &self,
        wk: &mut Work,
        ch: usize,
        buf_idx: usize,
        nts: usize,
    ) {
        // What:     `d` shared-borrows channel `ch`; `i_f` is twice the SBR time slot count:
        //           a 16-slot frame spans 32 entries of the QMF analysis array `w`.
        // Why:      The slots in `w` are 32 samples long while `t_env` time slots are 64 samples,
        //           so the time count doubles for indexing `w` and `x_low`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const d = self.data[ch];
        // const iF = 2 * nts;
        // ```
        let d = &self.data[ch];
        let i_f = 2 * nts;
        // What:     The comment explains the zeroing policy: every element gets exactly one write,
        //           either copied data or a zero; the zero loops below cover only the spans the
        //           copies leave alone, and rows past both crossovers only when an earlier frame
        //           wrote data there (`x_low_rows`).
        //           A blanket zero fill of 32x40 complex slots (about 10 KB) per channel per frame
        //           was most of a memset that the copies overwrite immediately; this avoids it.
        // Why:      The optimisation keeps the frame cheap on small phones while preserving the rule
        //           that nothing stale from an earlier frame can be read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // every element gets one write, data or zero; skip the blanket memset
        // ```
        // What:     `(kx0, kx1)` are the previous and current crossover bands (`kx[0]`, `kx[1]`).
        //           `live` is the higher of the two;
        //           `rows` is the larger of `live` and the previous call's `wk.x_low_rows`, capped at
        //           `wk.x_low.len()` (32), the number of rows to visit for zeroing.
        //           `.max` and `.min` are `Ord` methods returning the larger/smaller value.
        // Why:      Rows at or above `live` hold no data now, but rows up to `x_low_rows` from an
        //           earlier call may still hold old data, so both ranges must be cleared.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [kx0, kx1] = [self.kx[0], self.kx[1]];
        // const live = Math.max(kx0, kx1);
        // const rows = Math.min(Math.max(live, wk.xLowRows), wk.xLow.length);
        // ```
        let (kx0, kx1) = (self.kx[0], self.kx[1]);
        let live = kx0.max(kx1);
        let rows = live.max(wk.x_low_rows).min(wk.x_low.len());
        // What:     `wk.x_low[..rows].iter_mut().enumerate()` walks the rows to clear with their
        //           index `k`; `row` is a mutable reference to one 40-slot row.
        //           Three `.fill([0.0; 2])` calls zero spans:
        //           for rows `k >= kx0`, the first `HF_GEN` (8) slots (previous-frame part);
        //           for rows `k >= kx1`, slots `HF_GEN..i_f + HF_GEN` (this-frame part);
        //           and for every row, slots `i_f + HF_GEN..` (tail beyond this frame when `nts` is
        //           below 16, or empty when `i_f + 8 == 40`).
        //           `.fill` writes the complex zero `[0.0; 2]` into each slot of the range.
        // Why:      These three spans are exactly the slots the copy loops below do not write;
        //           zeroing them leaves every row holding either copied or zero data.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = 0; k < rows; k++) {
        //   const row = wk.xLow[k];
        //   if (k >= kx0) row.fill([0, 0], 0, HF_GEN);
        //   if (k >= kx1) row.fill([0, 0], HF_GEN, iF + HF_GEN);
        //   row.fill([0, 0], iF + HF_GEN);
        // }
        // ```
        for (k, row) in wk.x_low[..rows].iter_mut().enumerate() {
            if k >= kx0 {
                row[..HF_GEN].fill([0.0; 2]);
            }
            if k >= kx1 {
                row[HF_GEN..i_f + HF_GEN].fill([0.0; 2]);
            }
            row[i_f + HF_GEN..].fill([0.0; 2]);
        }
        // What:     Stores `live` as the new `x_low_rows`, so the next call knows up to which row
        //           data may exist.
        // Why:      If the crossover drops in a later frame, the rows between the old and new live
        //           counts must still be cleared.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // wk.xLowRows = live;
        // ```
        wk.x_low_rows = live;
        // What:     The first copy loop walks `k` over low bands below the current crossover
        //           `self.kx[1]` and `i` over slots `HF_GEN..i_f + HF_GEN`;
        //           it copies `d.w[buf_idx][i - HF_GEN][k]` into `wk.x_low[k][i]`.
        //           `d.w[buf_idx]` is this frame's 32 slots of 32 subbands; `i - HF_GEN` is the slot
        //           index in `w` (0 to `i_f - 1`).
        // Why:      The middle of the window is this frame's analysis output for the bands below
        //           the current crossover.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = 0; k < self.kx[1]; k++)
        //   for (let i = HF_GEN; i < iF + HF_GEN; i++)
        //     wk.xLow[k][i] = d.w[bufIdx][i - HF_GEN][k];
        // ```
        for k in 0..self.kx[1] {
            for i in HF_GEN..i_f + HF_GEN {
                wk.x_low[k][i] = d.w[buf_idx][i - HF_GEN][k];
            }
        }
        // What:     The second copy loop walks low bands below the previous crossover `self.kx[0]`
        //           and slots `0..HF_GEN`; it takes the previous frame's analysis slots
        //           `d.w[1 - buf_idx][i + i_f - HF_GEN][k]`, the last 8 slots of the other frame.
        // Why:      The first 8 slots of the window carry the sound just before this frame,
        //           which lives at the end of the previous frame's `w` array.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = 0; k < self.kx[0]; k++)
        //   for (let i = 0; i < HF_GEN; i++)
        //     wk.xLow[k][i] = d.w[1 - bufIdx][i + iF - HF_GEN][k];
        // ```
        for k in 0..self.kx[0] {
            for i in 0..HF_GEN {
                wk.x_low[k][i] = d.w[1 - buf_idx][i + i_f - HF_GEN][k];
            }
        }
    }

    /// What:
    ///     `hf_gen` fills `wk.x_high`,
    ///     the raw high-band copy for channel `ch`:
    ///     for every patch `j` and every band `x` of its width,
    ///     it takes the source low band `p = patch_start_subband[j] + x`,
    ///     finds the noise band `g` whose table borders contain the target high band `k`,
    ///     scales the inverse-filter coefficients by that band's bandwidth (`alpha1` by `bw²`,
    ///     `alpha0` by `bw`),
    ///     and for slots `start + 2` to `end + 2` writes the slot
    ///     `x_low[p][i]` plus the complex prediction from slots `i - 2` and `i - 1`.
    ///     `start` and `end` are twice the first and last envelope borders of the frame,
    ///     so the copy covers the frame's slots with the `ENV_ADJ` lookahead.
    ///     Any high band left above the last patch is zeroed.
    ///     It returns `false` if the noise band search would run below band 0.
    /// Why:
    ///     This is the step the listener hears as the high half:
    ///     each high band is a low band's waveform spectrum-shaped by the inverse filter;
    ///     the gain stage then sets its loudness.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// hfGen(wk: Work, ch: number): boolean
    /// ```
    pub(super) fn hf_gen(
        &self,
        wk: &mut Work,
        ch: usize,
    ) -> bool {
        // What:     `d` shared-borrows channel `ch`; `g` is the noise band search cursor starting at
        //           0; `k` is the target high band starting at the crossover `kx[1]`.
        //           `start` and `end` are the first and last envelope borders multiplied by 2.
        // Why:      The patch loop writes consecutive high bands from `kx[1]` upward and needs the
        //           frame's slot range `start + ENV_ADJ..end + ENV_ADJ` for the lookahead copy.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const d = self.data[ch];
        // let g = 0;
        // let k = self.kx[1];
        // const [start, end] = [2 * d.tEnv[0], 2 * d.tEnv[d.bsNumEnv]];
        // ```
        let d = &self.data[ch];
        let mut g = 0usize;
        let mut k = self.kx[1];
        let (start, end) = (2 * d.t_env[0], 2 * d.t_env[d.bs_num_env]);
        // What:     `for j in 0..self.num_patches` walks the copy patches built by `calc_patches`.
        // Why:      Each patch fills one contiguous range of high bands from one starting low band.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let j = 0; j < self.numPatches; j++) {
        // ```
        for j in 0..self.num_patches {
            // What:     `for x in 0..self.patch_num_subbands[j]` walks the patch's bands,
            //           with source band `p = patch_start_subband[j] + x`.
            // Why:      A patch copies its low bands in order, one per high band `k`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let x = 0; x < self.patchNumSubbands[j]; x++) {
            //   const p = self.patchStartSubband[j] + x;
            // ```
            for x in 0..self.patch_num_subbands[j] {
                // What:     `p` is the source low band for target high band `k`: the patch start
                //           plus the in-patch offset `x`. `usize` is the index type of `x_low`.
                // Why:      The copy reads row `x_low[p]` and writes row `x_high[k]`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const p = self.patchStartSubband[j] + x;
                // ```
                let p = self.patch_start_subband[j] + x;
                // What:     The `while g <= self.n_q && k >= self.f_tablenoise[g]` loop advances the
                //           noise-band cursor `g` while the target high band `k` is at or above the
                //           next noise border; then `if g == 0 { return false; }` rejects a target
                //           below the first noise border, and `g -= 1` makes `g` the noise band
                //           index whose `[f_tablenoise[g], f_tablenoise[g + 1])` range contains `k`.
                // Why:      Each high band uses the smoothed bandwidth of the noise band it falls in;
                //           an out-of-range band means the header's tables do not cover the high band.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // while (g <= self.nQ && k >= self.fTablenoise[g]) g++;
                // if (g === 0) return false;
                // g--;
                // ```
                while g <= self.n_q && k >= self.f_tablenoise[g] {
                    g += 1;
                }
                if g == 0 {
                    return false;
                }
                g -= 1;
                // What:     `bw` is the smoothed inverse-filter bandwidth for noise band `g`.
                // Why:      Scaling the two filter coefficients by powers of the bandwidth lets the
                //           filter strength fade smoothly between off and full.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const bw = d.bwArray[g];
                // ```
                let bw = d.bw_array[g];
                // What:     `(a0, a1)` copy the source band's inverse-filter coefficients from the
                //           scratch; `al` is the scaled coefficient array:
                //           `[a1.re * bw², a1.im * bw², a0.re * bw, a0.im * bw]`.
                //           `bw * bw` is the square of the bandwidth applied to the lag-2 coefficient.
                // Why:      The standard weights the lag-2 tap by `bw²` and the lag-1 tap by `bw`,
                //           so the prediction weakens smoothly as the filter turns off.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const [a0, a1] = [wk.alpha0[p], wk.alpha1[p]];
                // const al = [a1[0] * bw * bw, a1[1] * bw * bw, a0[0] * bw, a0[1] * bw];
                // ```
                let (a0, a1) = (wk.alpha0[p], wk.alpha1[p]);
                let al = [a1[0] * bw * bw, a1[1] * bw * bw, a0[0] * bw, a0[1] * bw];
                // What:     `(xl, xh)` borrow the source row and the target row together:
                //           `&wk.x_low[p]` is a shared borrow of the low row,
                //           `&mut wk.x_high[k]` an exclusive borrow of the high row.
                //           The comment notes that binding `let xl = wk.x_low[p]` would copy a 320-byte
                //           row per patched band through `memcpy`; borrowing avoids that copy.
                // Why:      The copy loop reads 40 complex slots per band and writes 40, so a per-band
                //           row copy would be pure waste.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const xl = wk.xLow[p];
                // const xh = wk.xHigh[k];
                // ```
                let (xl, xh) = (&wk.x_low[p], &mut wk.x_high[k]);
                // What:     `for i in start + ENV_ADJ..end + ENV_ADJ` loops over the frame's slots
                //           shifted by the adjustment delay 2.
                //           The array assignment writes a complex pair computed as:
                //           `xh[i].re = xl[i-2].re * a1.re*bw² - xl[i-2].im * a1.im*bw²
                //                       + xl[i-1].re * a0.re*bw - xl[i-1].im * a0.im*bw
                //                       + xl[i].re`,
                //           `xh[i].im = xl[i-2].re * a1.im*bw² + xl[i-2].im * a1.re*bw²
                //                       + xl[i-1].re * a0.im*bw + xl[i-1].im * a0.re*bw
                //                       + xl[i].im`.
                //           Those are the standard's complex products `alpha1*bw² * x[i-2]` and
                //           `alpha0*bw * x[i-1]` plus the plain slot `x[i]`.
                // Why:      The listener gets the copied band with its spectral tilt flattened;
                //           adding the prediction to the unfiltered slot is the inverse filter.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let i = start + ENV_ADJ; i < end + ENV_ADJ; i++) {
                //   xh[i] = [
                //     xl[i-2][0]*al[0] - xl[i-2][1]*al[1] + xl[i-1][0]*al[2] - xl[i-1][1]*al[3] + xl[i][0],
                //     xl[i-2][1]*al[0] + xl[i-2][0]*al[1] + xl[i-1][1]*al[2] + xl[i-1][0]*al[3] + xl[i][1],
                //   ];
                // }
                // ```
                for i in start + ENV_ADJ..end + ENV_ADJ {
                    xh[i] = [
                        xl[i - 2][0] * al[0] - xl[i - 2][1] * al[1] + xl[i - 1][0] * al[2]
                            - xl[i - 1][1] * al[3]
                            + xl[i][0],
                        xl[i - 2][1] * al[0]
                            + xl[i - 2][0] * al[1]
                            + xl[i - 1][1] * al[2]
                            + xl[i - 1][0] * al[3]
                            + xl[i][1],
                    ];
                }
                // What:     `k += 1` advances to the next target high band after copying this one.
                // Why:      Patches fill consecutive high bands from the crossover upward.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // k++;
                // ```
                k += 1;
            }
        }
        // What:     The `while k < self.m[1] + self.kx[1]` loop zeroes any high band between the
        //           end of the patches and the top `kx + m`: it assigns a whole 40-slot row of
        //           `[0.0; 2]` pairs and advances `k`.
        // Why:      Bands not covered by a patch must be silent, not stale copies from an earlier frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (k < self.m[1] + self.kx[1]) { wk.xHigh[k] = zeros(40, 40); k++; }
        // ```
        while k < self.m[1] + self.kx[1] {
            wk.x_high[k] = [[0.0; 2]; 40];
            k += 1;
        }
        // What:     `return true` reports that the raw high band was generated for all patches.
        // Why:      The caller then runs mapping, envelope estimation and gain calculation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
        return true;
    }
}
