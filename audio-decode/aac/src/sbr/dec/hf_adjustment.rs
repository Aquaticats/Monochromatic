//! What:
//!     The gain-adjustment stages of SBR:
//!     `mapping` spreads the coded per-band envelope,
//!     noise and sinusoid parameters from the payload's band numbers onto the QMF high bands,
//!     `env_estimate` measures the copied high band's current energy,
//!     and `gain_calc` turns target energy,
//!     noise,
//!     measured energy and limiter limits into linear gains,
//!     noise scales and sinusoid amplitudes.
//!     A worked example in numbers:
//!     an envelope with target energy `eo = 100`,
//!     measured energy `ec = 99`,
//!     noise target `qm = 0`
//!     and no transient gives gain `sqrt(100 / ((1 + 99) * 1)) = 1.0`;
//!     with `qm = 1` the noise is split off first (`temp = 100 / 2 = 50`,
//!     noise scale `sqrt(50) ≈ 7.07`) and the gain becomes `sqrt(100 / (100 * 2)) ≈ 0.707`,
//!     so the copied band plus noise reach the target energy.
//!     If the limiter band's sums then give `s0 = 100` target over `s1 = 50` achieved,
//!     the final correction multiplies every gain by `sqrt(100 / 50) = 1.414`,
//!     below the standard's cap of `1.5848932`.
//! Why:
//!     Copying a low band into a high band gives the right waveform shape but the wrong loudness;
//!     the listener hears the band at the loudness the encoder coded only after this stage,
//!     and the limiter keeps one very loud band from making its neighbours sound quiet.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function mapping(self: SbrChannelState, wk: Work, ch: number): boolean;
//! function envEstimate(self: SbrChannelState, wk: Work, ch: number): void;
//! function gainCalc(self: SbrChannelState, wk: Work, ch: number): void;
//! ```

/// What:
///     `ENV_ADJ` is the parent module's `t_HFAdj` delay of 2 slots:
///     `env_estimate` reads the high band starting two slots after each envelope border.
/// Why:
///     High bands are generated two slots early,
///     so the energy measurement and the adjustment line up with the slot they belong to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ENV_ADJ } from '../dec.ts';
/// ```
use super::ENV_ADJ;

/// What:
///     `sum_square` is the energy helper from `inverse_filter.rs`:
///     it sums the squared magnitudes of one complex band row over a slot range.
/// Why:
///     `env_estimate` measures each high band's energy over one envelope's slots with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sumSquare } from './inverse_filter.ts';
/// ```
use super::inverse_filter::sum_square;

/// What:
///     `SbrChannelState` is the element state from `state.rs` whose `mapping`,
///     `env_estimate`
///     and `gain_calc` methods live here.
/// Why:
///     All three read the band tables and channel parameters stored on that state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SbrChannelState } from './state.ts';
/// ```
use super::state::SbrChannelState;

/// What:
///     `Work` is the scratch struct from `work_scratch.rs` holding `e_origmapped`,
///     `q_mapped`,
///     `s_mapped`,
///     `e_curr`,
///     `q_m`,
///     `s_m` and `gain`,
///     plus `x_high`.
/// Why:
///     `mapping` and `env_estimate` write into it,
///     and `gain_calc` reads and updates it in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Work } from './work_scratch.ts';
/// ```
use super::work_scratch::Work;

/// What:
///     `SbrChannelState` has three methods here,
///     in the order the frame calls them:
///     `mapping` (the payload-to-QMF-band spread),
///     `env_estimate` (the energy measurement),
///     and `gain_calc` (the gains,
///     limiter and final energy correction).
/// Why:
///     They form the adjustment stage between high-band generation and assembly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // impl block with mapping, envEstimate, gainCalc
/// ```
impl SbrChannelState {
    /// What:
    ///     `mapping` fills `wk.e_origmapped`,
    ///     `wk.q_mapped`,
    ///     `wk.s_mapped` and updates `d.s_indexmapped` for every envelope of channel `ch`:
    ///     each envelope's band table spreads its coded envelope values over the QMF high bands
    ///     (`table[i]..table[i+1]` maps to `e_origmapped[e][m - kx]`),
    ///     each noise band spreads its noise value over `f_tablenoise[i]..f_tablenoise[i + 1]`
    ///     from the noise floor selected for that envelope,
    ///     and sinusoid flags mark one QMF band per high-resolution band and then mark every QMF
    ///     band of that resolution band as carrying a sinusoid.
    ///     It returns `false` when the band table's first border is not the crossover `kx`,
    ///     which means the header's tables and the stored crossover disagree.
    ///     `&mut self` is needed because `s_indexmapped` is updated and its last row is copied to
    ///     row 0 for the next frame.
    ///     A worked example:
    ///     with high-resolution borders `[16, 20, 24]` and `kx = 16`,
    ///     a sinusoid flag on band 0 marks the QMF band `(16 + 20) >> 1 = 18`,
    ///     index `2` above `kx`;
    ///     then band 0's range `16..20` contains 18,
    ///     so all four QMF bands 16 to 19 get `s_mapped = true`.
    /// Why:
    ///     The gain computation works per QMF band `0..m`,
    ///     while the payload coded values per its own band tables;
    ///     this method is the translation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mapping(wk: Work, ch: number): boolean
    /// ```
    pub(super) fn mapping(
        &mut self,
        wk: &mut Work,
        ch: usize,
    ) -> bool {
        // What:     `kx` copies the current crossover band; `d` mutably borrows channel `ch`;
        //           `e_a` copies the two transient-envelope markers (`[i32; 2]` is `Copy`).
        // Why:      `self.data[ch]` is borrowed mutably while other `self` fields are read below,
        //           so the borrowed fields are copied into locals first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const kx = self.kx[1];
        // const d = self.data[ch];
        // const eA = d.eA;
        // ```
        let kx = self.kx[1];
        let d = &mut self.data[ch];
        let e_a = d.e_a;
        // What:     `d.s_indexmapped.iter_mut().skip(1)` walks the sinusoid-flag rows except row 0
        //           (the previous frame's last envelope) and sets each row to `[false; 48]`.
        //           `skip(1)` on the mutable iterator yields every row from index 1 on.
        // Why:      This frame's envelopes rebuild the marks, and clearing all rows first makes the
        //           "any sinusoid in this band" test below correct; row 0 stays as history.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let r = 1; r < d.sIndexmapped.length; r++) d.sIndexmapped[r] = new Array(48).fill(false);
        // ```
        for mapped in d.s_indexmapped.iter_mut().skip(1) {
            *mapped = [false; 48];
        }
        // What:     `for e in 0..d.bs_num_env` walks this frame's envelopes.
        // Why:      Each envelope has its own resolution, noise floor and target values.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let e = 0; e < d.bsNumEnv; e++) {
        // ```
        for e in 0..d.bs_num_env {
            // What:     `res` is envelope `e`'s frequency resolution as an index (0 or 1):
            //           `d.bs_freq_res[e + 1]` shifts past the previous-frame slot and `as usize`
            //           narrows the `u8` for indexing.
            //           `ilim` is the band count `self.n[res]` for that resolution.
            //           `table` is a shared slice `&[usize]` borrowed from `self.f_tablehigh` when
            //           `res == 1`, else from `self.f_tablelow`; both are fixed arrays that coerce to
            //           slices via the `if ... else` expression.
            // Why:      Both the envelope and the noise spreading use the band borders of the
            //           envelope's resolution; borrowing one slice keeps the loops uniform.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const res = d.bsFreqRes[e + 1];
            // const ilim = self.n[res];
            // const table = res === 1 ? self.fTablehigh : self.fTablelow;
            // ```
            let res = d.bs_freq_res[e + 1] as usize;
            let ilim = self.n[res];
            let table: &[usize] = if res == 1 {
                &self.f_tablehigh
            } else {
                &self.f_tablelow
            };
            // What:     The check requires the envelope band table to start at `kx`;
            //           otherwise it returns `false` (invalid header).
            // Why:      The high-band indices written below are `m - kx`, so `table[0]` must equal
            //           `kx` for the first band to map to index 0.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (kx !== table[0]) return false;
            // ```
            if kx != table[0] {
                return false;
            }
            // What:     The nested loops spread envelope row `e`:
            //           for each payload band `i` in `0..ilim` and each QMF band `m` in
            //           `table[i]..table[i + 1]`, store `d.env_facs[e + 1][i]` into
            //           `wk.e_origmapped[e][m - kx]`.
            // Why:      One coded value per band becomes one target energy per QMF high band.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let i = 0; i < ilim; i++)
            //   for (let m = table[i]; m < table[i + 1]; m++)
            //     wk.eOrigmapped[e][m - kx] = d.envFacs[e + 1][i];
            // ```
            for i in 0..ilim {
                for m in table[i]..table[i + 1] {
                    wk.e_origmapped[e][m - kx] = d.env_facs[e + 1][i];
                }
            }
            // What:     `k` is the noise-floor row selector: 1 when there are two noise floors and
            //           this envelope's start border `d.t_env[e]` is at or after the split border
            //           `d.t_q[1]`, else 0.
            //           `usize::from(bool)` converts the boolean to 0 or 1 for the row offset `k + 1`
            //           into `noise_facs` (row 0 is the previous frame's floor).
            // Why:      A frame with two noise floors changes its noise level at the split slot, and
            //           this picks the floor that applies where the envelope starts.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const k = d.bsNumNoise > 1 && d.tEnv[e] >= d.tQ[1] ? 1 : 0;
            // ```
            let k = usize::from(d.bs_num_noise > 1 && d.t_env[e] >= d.t_q[1]);
            // What:     The noise loops spread noise row `k`:
            //           for each noise band `i` in `0..self.n_q` and each QMF band `m` in its range
            //           `f_tablenoise[i]..f_tablenoise[i + 1]`, store `d.noise_facs[k + 1][i]` into
            //           `wk.q_mapped[e][m - kx]`.
            // Why:      The gain stage reads `q_mapped` per QMF band to scale the noise it adds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let i = 0; i < self.nQ; i++)
            //   for (let m = self.fTablenoise[i]; m < self.fTablenoise[i + 1]; m++)
            //     wk.qMapped[e][m - kx] = d.noiseFacs[k + 1][i];
            // ```
            for i in 0..self.n_q {
                for m in self.f_tablenoise[i]..self.f_tablenoise[i + 1] {
                    wk.q_mapped[e][m - kx] = d.noise_facs[k + 1][i];
                }
            }
            // What:     When `d.bs_add_harmonic_flag` is set, the payload carried a sinusoid flag for
            //           each high-resolution band `i` in `0..self.n[1]`.
            //           For each, `mid` is the center QMF band `(f_tablehigh[i] + f_tablehigh[i + 1]) >> 1`
            //           (`>> 1` is an arithmetic right shift by one, the floor of the average),
            //           and `s_indexmapped[e + 1][mid - kx]` is set to the flag AND either
            //           `e as i32 >= e_a[1]` (the sinusoid starts at or after the transient marker)
            //           or the previous frame's row 0 had it at that band (it carries over).
            // Why:
            //           A sinusoid is placed at the center of its resolution band;
            //           keeping it from before a transient matches the standard's rule that a
            //           transient clears older sinusoids until the marker envelope.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (d.bsAddHarmonicFlag) {
            //   for (let i = 0; i < self.n[1]; i++) {
            //     const mid = (self.fTablehigh[i] + self.fTablehigh[i + 1]) >> 1;
            //     d.sIndexmapped[e + 1][mid - kx] =
            //       d.bsAddHarmonic[i] && (e >= eA[1] || d.sIndexmapped[0][mid - kx]);
            //   }
            // }
            // ```
            if d.bs_add_harmonic_flag {
                for i in 0..self.n[1] {
                    let mid = (self.f_tablehigh[i] + self.f_tablehigh[i + 1]) >> 1;
                    d.s_indexmapped[e + 1][mid - kx] = d.bs_add_harmonic[i]
                        && (e as i32 >= e_a[1] || d.s_indexmapped[0][mid - kx]);
                }
            }
            // What:     For each resolution band `i` in `0..ilim`, `present` says whether any QMF
            //           band in `table[i]..table[i + 1]` has its `s_indexmapped[e + 1]` mark set:
            //           the slice `s_indexmapped[e + 1][table[i] - kx..table[i + 1] - kx]` borrows
            //           exactly that band's QMF marks, and `.contains(&true)` searches it for a true
            //           entry without a closure.
            //           Then every QMF band in the same range gets `wk.s_mapped[e][m - kx] = present`.
            // Why:      The gain stage treats the whole resolution band as carrying a sinusoid if
            //           any of its QMF bands does, because a sinusoid's energy is spread across the
            //           band's QMF bands rather than added as a single band.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let i = 0; i < ilim; i++) {
            //   const present = d.sIndexmapped[e + 1]
            //     .slice(table[i] - kx, table[i + 1] - kx)
            //     .includes(true);
            //   for (let m = table[i]; m < table[i + 1]; m++) wk.sMapped[e][m - kx] = present;
            // }
            // ```
            for i in 0..ilim {
                let present =
                    d.s_indexmapped[e + 1][(table[i] - kx)..(table[i + 1] - kx)].contains(&true);
                for m in table[i]..table[i + 1] {
                    wk.s_mapped[e][m - kx] = present;
                }
            }
        }
        // What:     Copies the last envelope's sinusoid map into row 0 so the next frame's carry-over
        //           check reads it as the previous frame's last envelope.
        // Why:      Row 0 is the history slot for `s_indexmapped`, matching the shifted indexing of
        //           the payload tables.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // d.sIndexmapped[0] = d.sIndexmapped[d.bsNumEnv];
        // ```
        d.s_indexmapped[0] = d.s_indexmapped[d.bs_num_env];
        // What:     `return true` reports the mapping succeeded.
        // Why:      `apply` proceeds to the energy estimate only on a valid mapping.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return true;
        // ```
        return true;
    }

    /// What:
    ///     `env_estimate` measures the copied high band's current energy `wk.e_curr[e][m]`
    ///     for every envelope `e` and high band `m` of channel `ch`:
    ///     when `bs_interpol_freq` is true it computes each high band's average squared magnitude
    ///     over the envelope's slots (times one half for the standard's two-slots-per-time-slot average);
    ///     otherwise it sums energy over each resolution band's QMF rows and divides by the number
    ///     of slots times the number of bands,
    ///     writing the same average into every band of the range.
    ///     Slot bounds are `ilb = 2 * t_env[e] + ENV_ADJ` and `iub = min(2 * t_env[e + 1] + ENV_ADJ, 40)`;
    ///     the min caps at the 40-slot row end.
    ///     A worked example:
    ///     an envelope spanning 4 SBR time slots (8 QMF slots) with energy sum
    ///     800 gives `800 * 0.5 / 4 = 100` in the interpolated path;
    ///     in the bandwise path,
    ///     4 QMF rows of 8 slots with total sum 3200 give `3200 / (8 * 4) = 100` for each of the 4 bands.
    ///     `&self` only reads the element state;
    ///     the measurements go into `wk`.
    /// Why:
    ///     `gain_calc` compares this measured energy with the target `e_origmapped`;
    ///     a wrong measurement would make the high band too loud or too quiet.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// envEstimate(wk: Work, ch: number): void
    /// ```
    pub(super) fn env_estimate(
        &self,
        wk: &mut Work,
        ch: usize,
    ) {
        // What:     `d` shared-borrows channel `ch` and `kx` copies the current crossover band,
        //           which shifts band rows `m + kx` of `x_high` into the high-band index `m`.
        // Why:      All loops below index `x_high` rows as `m + kx` and store results at `m` or
        //           `k - kx`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const d = self.data[ch];
        // const kx = self.kx[1];
        // ```
        let d = &self.data[ch];
        let kx = self.kx[1];
        // What:     The outer loop walks every envelope `e`.
        // Why:      Each envelope has its own slot range and resolution.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let e = 0; e < d.bsNumEnv; e++) {
        // ```
        for e in 0..d.bs_num_env {
            // What:     `ilb` is the first slot of the envelope plus `ENV_ADJ`: twice the start
            //           border plus 2.
            //           `iub` is twice the end border plus 2, capped at 40 by `.min(40)` because a
            //           row has 40 slots (the extra 2 would otherwise reach 42 at the frame end).
            // Why:      The energy is measured over exactly the slots the envelope adjusts, with
            //           the high band generated two slots early.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const ilb = d.tEnv[e] * 2 + ENV_ADJ;
            // const iub = Math.min(d.tEnv[e + 1] * 2 + ENV_ADJ, 40);
            // ```
            let ilb = d.t_env[e] * 2 + ENV_ADJ;
            let iub = (d.t_env[e + 1] * 2 + ENV_ADJ).min(40);
            // What:     `if self.bs_interpol_freq` chooses the per-high-band interpolated estimate
            //           (true) or the per-resolution-band estimate (false).
            // Why:      The payload header selects which estimate the encoder used when it computed
            //           the envelope it coded.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (self.bsInterpolFreq) {
            // ```
            if self.bs_interpol_freq {
                // What:     `recip` is the averaging factor `0.5 / (t_env[e + 1] - t_env[e])` as `f32`:
                //           half of one over the envelope's SBR time-slot count.
                //           `as f32` converts the `usize` difference to float for the division.
                // Why:      Each SBR time slot holds two QMF slots, so summing over `2 * count`
                //           slots and multiplying by `0.5 / count` gives the standard's mean energy.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const recip = 0.5 / (d.tEnv[e + 1] - d.tEnv[e]);
                // ```
                let recip = 0.5f32 / (d.t_env[e + 1] - d.t_env[e]) as f32;
                // What:     For each high band `m` in `0..self.m[1]`, store into `e_curr[e][m]`
                //           the energy `sum_square(&wk.x_high[m + kx], ilb, iub) * recip`:
                //           `sum_square` sums squared magnitudes over slots `ilb..iub` of row `m + kx`.
                // Why:      The interpolated path gives each high band its own measured energy,
                //           which the gain stage compares with its own target.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let m = 0; m < self.m[1]; m++)
                //   wk.eCurr[e][m] = sumSquare(wk.xHigh[m + kx], ilb, iub) * recip;
                // ```
                for m in 0..self.m[1] {
                    wk.e_curr[e][m] = sum_square(&wk.x_high[m + kx], ilb, iub) * recip;
                }
            } else {
                // What:     `env_size` is the number of QMF slots in the envelope:
                //           2 times the border difference. `res` is the envelope resolution index and
                //           `table` the matching border slice (high or low, chosen by `res == 1`).
                // Why:      The bandwise path divides a band's total energy by slots times bands, so
                //           both counts are needed.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const envSize = 2 * (d.tEnv[e + 1] - d.tEnv[e]);
                // const res = d.bsFreqRes[e + 1];
                // const table = res === 1 ? self.fTablehigh : self.fTablelow;
                // ```
                let env_size = 2 * (d.t_env[e + 1] - d.t_env[e]);
                let res = d.bs_freq_res[e + 1] as usize;
                let table: &[usize] = if res == 1 {
                    &self.f_tablehigh
                } else {
                    &self.f_tablelow
                };
                // What:     The loop walks each resolution band `p` in `0..self.n[res]`:
                //           `den` is `env_size * (table[p + 1] - table[p])`, the number of slot-band
                //           cells in the band, as `f32`.
                //           `sum` accumulates `sum_square(row, ilb, iub)` over the band's QMF rows in
                //           `table[p]..table[p + 1]` (via `iter().take(...).skip(...)`).
                //           `sum /= den` divides in place, then the same average is stored into
                //           `e_curr[e][k - kx]` for every band `k` of the range.
                // Why:      The non-interpolated estimate gives one average energy per resolution
                //           band, so all QMF bands inside it share the same measured value.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let p = 0; p < self.n[res]; p++) {
                //   const den = envSize * (table[p + 1] - table[p]);
                //   let sum = 0;
                //   for (let row = table[p]; row < table[p + 1]; row++) sum += sumSquare(wk.xHigh[row], ilb, iub);
                //   sum /= den;
                //   for (let k = table[p]; k < table[p + 1]; k++) wk.eCurr[e][k - kx] = sum;
                // }
                // ```
                for p in 0..self.n[res] {
                    let den = (env_size * (table[p + 1] - table[p])) as f32;
                    let mut sum = 0f32;
                    for row in wk.x_high.iter().take(table[p + 1]).skip(table[p]) {
                        sum += sum_square(row, ilb, iub);
                    }
                    sum /= den;
                    for k in table[p]..table[p + 1] {
                        wk.e_curr[e][k - kx] = sum;
                    }
                }
            }
        }
    }

    /// What:
    ///     `gain_calc` computes the gains for every envelope and limiter band of channel `ch`
    ///     from the mapped targets and measured energy:
    ///     for each band it splits the target energy into noise scale `q_m` and sinusoid amplitude
    ///     `s_m`, and computes the band gain as the square root of target over achievable energy;
    ///     for each limiter band it caps gains and noise scales at `gain_max`, then computes a
    ///     final `boost` for the band's total target over achieved energy and multiplies gains,
    ///     noise scales and sinusoid amplitudes by it.
    ///     The limiter gain table `LIMGAIN = [0.70795, 1.0, 1.41254, 10_000_000_000.0]` is
    ///     -3 dB, 0 dB, +3 dB and off; the off value is capped to `100_000.0` by `.min`.
    ///     `delta` is true unless this envelope is one of the two transient markers `e_a`:
    ///     a transient envelope adds no noise, so `deltaf` is 1.0 normally and 0.0 on transients.
    ///     A worked example: with `eo = 100`, `qm = 0`, `ec = 99` and `delta = true`,
    ///     the gain is `sqrt(100 / ((1 + 99) * 1)) = 1.0`, and with a limiter ratio `s0 = s1 = 100`
    ///     at 0 dB the ceiling is `1.0`; if the achieved energy were 50, the final `boost` would be
    ///     `min(sqrt(100 / 50), 1.5848932) = 1.414`.
    ///     `&self` reads parameters; all outputs go into `wk`.
    /// Why:
    ///     This is where the copied high band reaches the loudness the encoder coded;
    ///     the limiter keeps one band's gain from overpowering its neighbours, and the final boost
    ///     corrects the energy that the limiter and noise splitting left below target.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// gainCalc(wk: Work, ch: number): void
    /// ```
    pub(super) fn gain_calc(
        &self,
        wk: &mut Work,
        ch: usize,
    ) {
        /// What:
        ///     `LIMGAIN` names the limiter gain table's four entries:
        ///     -3 dB (0.70795), 0 dB (1.0), +3 dB (1.41254) and off (10_000_000_000.0).
        ///     It is a fixed inline array of four `f32` values (siblings `Vec<f32>` and a slice).
        /// Why:
        ///     The header's 2-bit code indexes this table, so the type carries the code's meaning
        ///     without opening the standard.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // Limiter: -3 dB, 0 dB, +3 dB, off.
        /// const LIMGAIN = [0.70795, 1.0, 1.41254, 10_000_000_000.0];
        /// ```
        const LIMGAIN: [f32; 4] = [0.70795, 1.0, 1.41254, 10_000_000_000.0];
        // What:     `d` shared-borrows channel `ch` and `kx` copies the current crossover band.
        // Why:      The limiter borders in `f_tablelim` are absolute QMF band indices, so `lo` and
        //           `hi` below subtract `kx` to index `e_origmapped`/`gain`/`q_m`/`s_m`, which start
        //           at the crossover.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const d = self.data[ch];
        // const kx = self.kx[1];
        // ```
        let d = &self.data[ch];
        let kx = self.kx[1];
        // What:     The outer loop walks each envelope `e`.
        // Why:      Each envelope has its own target, measured energy and limiter pass.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let e = 0; e < d.bsNumEnv; e++) {
        // ```
        for e in 0..d.bs_num_env {
            // What:     `delta` is true unless the envelope index equals either transient marker
            //           `d.e_a[1]` or `d.e_a[0]`; `deltaf` is `delta` converted to `f32` through
            //           `u8::from` (false to 0, true to 1) and `f32::from`.
            //           `!(...)` negates the boolean `||`.
            // Why:      `deltaf` multiplies the noise term in the gain denominator so transient
            //           envelopes (deltaf = 0) do not leave a gap where the noise would have been.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const delta = !(e === d.eA[1] || e === d.eA[0]);
            // const deltaf = delta ? 1.0 : 0.0;
            // ```
            let delta = !(e as i32 == d.e_a[1] || e as i32 == d.e_a[0]);
            let deltaf = f32::from(u8::from(delta));
            // What:     The loop walks limiter bands `k` in `0..self.n_lim`.
            // Why:      The gain ceiling and final boost are computed per limiter band.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let k = 0; k < self.nLim; k++) {
            // ```
            for k in 0..self.n_lim {
                // What:     `lo` and `hi` are the limiter band's first and exclusive last high-band
                //           index relative to the crossover: `f_tablelim[k] - kx` and
                //           `f_tablelim[k + 1] - kx`. The tuple pattern binds both.
                // Why:      All per-band arrays in `wk` are indexed from the crossover.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const [lo, hi] = [self.fTablelim[k] - kx, self.fTablelim[k + 1] - kx];
                // ```
                let (lo, hi) = (self.f_tablelim[k] - kx, self.f_tablelim[k + 1] - kx);
                // What:     First pass over the limiter band's bands `m`:
                //           `eo`, `qm`, `ec` read this band's target energy, noise target and measured
                //           energy; `temp = eo / (1.0 + qm)` splits target between noise and signal;
                //           `q_m` is `sqrt(temp * qm)`, `s_m` is
                //           `sqrt(temp * 1)` when `s_indexmapped` marks the band else `sqrt(0)`, and
                //           `gain` is:
                //           `sqrt(eo / ((1.0 + ec) * (1.0 + qm * deltaf)))` when `s_mapped` is false,
                //           `sqrt(eo * qm / ((1.0 + ec) * (1.0 + qm)))` when `s_mapped` is true.
                //           `f32::MIN_POSITIVE` is the smallest positive `f32`, added so a gain is never
                //           exactly zero (protecting the division below).
                //           `.sqrt()` is the square root method on `f32`.
                // Why:      The target energy is split into the noise floor and the tonal part;
                //           the gain scales the copied band so `ec * gain²` plus noise reaches `eo`,
                //           and adding `MIN_POSITIVE` keeps later ratios finite.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let m = lo; m < hi; m++) {
                //   const eo = wk.eOrigmapped[e][m], qm = wk.qMapped[e][m], ec = wk.eCurr[e][m];
                //   const temp = eo / (1 + qm);
                //   wk.qM[e][m] = Math.sqrt(temp * qm);
                //   wk.sM[e][m] = Math.sqrt(temp * (d.sIndexmapped[e + 1][m] ? 1 : 0));
                //   const g = !wk.sMapped[e][m]
                //     ? Math.sqrt(eo / ((1 + ec) * (1 + qm * deltaf)))
                //     : Math.sqrt(eo * qm / ((1 + ec) * (1 + qm)));
                //   wk.gain[e][m] = g + f32.MIN_POSITIVE;
                // }
                // ```
                for m in lo..hi {
                    // What:     `eo`, `qm`, `ec` are copies of this band's three scratch values.
                    // Why:      Naming them keeps the formulas below readable.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const eo = wk.eOrigmapped[e][m], qm = wk.qMapped[e][m], ec = wk.eCurr[e][m];
                    // ```
                    let (eo, qm, ec) = (wk.e_origmapped[e][m], wk.q_mapped[e][m], wk.e_curr[e][m]);
                    // What:     `temp` is `eo / (1.0 + qm)`, the tonal part of the target after the
                    //           noise share is removed.
                    // Why:      It is the common factor of the noise scale and sinusoid amplitude.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const temp = eo / (1.0 + qm);
                    // ```
                    let temp = eo / (1.0 + qm);
                    // What:     `wk.q_m[e][m] = (temp * qm).sqrt()` stores the square root as the noise
                    //           scale; `wk.s_m[e][m]` stores the square root of `temp` times 1 or 0
                    //           depending on `d.s_indexmapped[e + 1][m]`, converted with
                    //           `f32::from(u8::from(bool))`.
                    // Why:      The assembly stage adds noise with amplitude `q_m` and a sinusoid with
                    //           amplitude `s_m`; their squares contribute the energies used below.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // wk.qM[e][m] = Math.sqrt(temp * qm);
                    // wk.sM[e][m] = Math.sqrt(temp * (d.sIndexmapped[e + 1][m] ? 1 : 0));
                    // ```
                    wk.q_m[e][m] = (temp * qm).sqrt();
                    wk.s_m[e][m] = (temp * f32::from(u8::from(d.s_indexmapped[e + 1][m]))).sqrt();
                    // What:     `g` is the band gain: for a non-sinusoid band (`!wk.s_mapped[e][m]`)
                    //           `sqrt(eo / ((1 + ec) * (1 + qm * deltaf)))`;
                    //           for a sinusoid band `sqrt(eo * qm / ((1 + ec) * (1 + qm)))`.
                    //           The two branches are the standard's noise/sinusoid gain formulas.
                    // Why:      The first formula lets noise fill the energy gap; the second uses only
                    //           the sinusoid's share.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const g = !wk.sMapped[e][m]
                    //   ? Math.sqrt(eo / ((1 + ec) * (1 + qm * deltaf)))
                    //   : Math.sqrt(eo * qm / ((1 + ec) * (1 + qm)));
                    // ```
                    let g = if !wk.s_mapped[e][m] {
                        (eo / ((1.0 + ec) * (1.0 + qm * deltaf))).sqrt()
                    } else {
                        (eo * qm / ((1.0 + ec) * (1.0 + qm))).sqrt()
                    };
                    // What:     Stores `g + f32::MIN_POSITIVE` into `wk.gain[e][m]`.
                    // Why:      The tiny positive constant keeps the later division
                    //           `q_m * gain_max / gain` finite.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // wk.gain[e][m] = g + f32.MIN_POSITIVE;
                    // ```
                    wk.gain[e][m] = g + f32::MIN_POSITIVE;
                }
                // What:     `(mut s0, mut s1)` are the summed target energy and summed measured energy
                //           of the limiter band, starting at 0 and accumulated by the loop below.
                // Why:      Their ratio gives the limiter band's gain ceiling.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // let s0 = 0, s1 = 0;
                // ```
                let (mut s0, mut s1) = (0f32, 0f32);
                // What:     The loop adds `e_origmapped[e][m]` to `s0` and `e_curr[e][m]` to `s1`
                //           for every band `m` of the limiter band.
                // Why:      These sums are the band's total target and measured energy.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let m = lo; m < hi; m++) { s0 += wk.eOrigmapped[e][m]; s1 += wk.eCurr[e][m]; }
                // ```
                for m in lo..hi {
                    s0 += wk.e_origmapped[e][m];
                    s1 += wk.e_curr[e][m];
                }
                // What:     `gain_max` is the limiter ceiling:
                //           `LIMGAIN[bs_limiter_gains] * sqrt((f32::EPSILON + s0) / (f32::EPSILON + s1))`,
                //           then capped at `100_000.0` by `.min`.
                //           `f32::EPSILON` is the machine epsilon added to both sums so a zero
                //           denominator stays finite and a zero numerator does not force zero gain.
                // Why:      The ceiling stops a low-energy band from being boosted past its neighbours'
                //           energy ratio; the `100_000.0` cap keeps the "off" table value finite.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const gainMax = Math.min(
                //   LIMGAIN[self.bsLimiterGains] * Math.sqrt((EPSILON + s0) / (EPSILON + s1)),
                //   100000.0,
                // );
                // ```
                let gain_max = (LIMGAIN[self.bs_limiter_gains]
                    * ((f32::EPSILON + s0) / (f32::EPSILON + s1)).sqrt())
                .min(100_000.0);
                // What:     The loop clamps each band's noise scale and gain under `gain_max`:
                //           `q_m_max = q_m * gain_max / gain` is the noise scale that would match the
                //           ceiling; both `q_m` and `gain` take `.min` with their ceilings.
                // Why:      Lowering the gain must lower the noise scale proportionally, or noise would
                //           become too loud relative to the copied band.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let m = lo; m < hi; m++) {
                //   const qMMax = wk.qM[e][m] * gainMax / wk.gain[e][m];
                //   wk.qM[e][m] = Math.min(wk.qM[e][m], qMMax);
                //   wk.gain[e][m] = Math.min(wk.gain[e][m], gainMax);
                // }
                // ```
                for m in lo..hi {
                    let q_m_max = wk.q_m[e][m] * gain_max / wk.gain[e][m];
                    wk.q_m[e][m] = wk.q_m[e][m].min(q_m_max);
                    wk.gain[e][m] = wk.gain[e][m].min(gain_max);
                }
                // What:     `(mut s0_final, mut s1_final)` are the final target and achieved energy sums
                //           for the limiter band; they start at 0 and accumulate in the loop below.
                // Why:      After clamping, the achieved energy differs from target; the boost computed
                //           from these sums corrects it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // let s0Final = 0, s1Final = 0;
                // ```
                let (mut s0_final, mut s1_final) = (0f32, 0f32);
                // What:     The loop accumulates the achieved energy:
                //           `s0_final += e_origmapped[e][m]`,
                //           `noise = q_m²` if `delta` is true and `s_m == 0.0`, else `0.0`,
                //           and `s1_final += e_curr * gain² + s_m² + noise`.
                // Why:      Achieved energy is the copied band's measured energy times gain squared, plus
                //           sinusoid energy and (on non-transient envelopes with no sinusoid) noise energy.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let m = lo; m < hi; m++) {
                //   s0Final += wk.eOrigmapped[e][m];
                //   const noise = delta && wk.sM[e][m] === 0 ? wk.qM[e][m] * wk.qM[e][m] : 0;
                //   s1Final += wk.eCurr[e][m] * wk.gain[e][m] * wk.gain[e][m]
                //            + wk.sM[e][m] * wk.sM[e][m] + noise;
                // }
                // ```
                for m in lo..hi {
                    s0_final += wk.e_origmapped[e][m];
                    let noise = if delta && wk.s_m[e][m] == 0.0 {
                        wk.q_m[e][m] * wk.q_m[e][m]
                    } else {
                        0.0
                    };
                    s1_final += wk.e_curr[e][m] * wk.gain[e][m] * wk.gain[e][m]
                        + wk.s_m[e][m] * wk.s_m[e][m]
                        + noise;
                }
                // What:     `boost` is `min(sqrt((f32::EPSILON + s0_final) / (f32::EPSILON + s1_final)),
                //           1.5848932)`: the energy correction capped at `1.5848932` (about +4 dB).
                // Why:      The limiter and noise splitting can leave the achieved energy below the
                //           target; boosting all three values by this factor restores the target
                //           loudness within the cap, keeping the high band at a sane level.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const boost = Math.min(Math.sqrt((EPSILON + s0Final) / (EPSILON + s1Final)), 1.5848932);
                // ```
                let boost = ((f32::EPSILON + s0_final) / (f32::EPSILON + s1_final))
                    .sqrt()
                    .min(1.584_893_2);
                // What:     The final loop multiplies `gain`, `q_m` and `s_m` of every band by `boost`.
                //           `*=` multiplies in place (`a *= b` is `a = a * b`).
                // Why:      Scaling all three by the same factor keeps their energy split while closing
                //           the loudness gap.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // for (let m = lo; m < hi; m++) {
                //   wk.gain[e][m] *= boost; wk.qM[e][m] *= boost; wk.sM[e][m] *= boost;
                // }
                // ```
                for m in lo..hi {
                    wk.gain[e][m] *= boost;
                    wk.q_m[e][m] *= boost;
                    wk.s_m[e][m] *= boost;
                }
            }
        }
    }
}
