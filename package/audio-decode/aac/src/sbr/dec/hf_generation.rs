//! Making the high band:
//! bandwidth chirp,
//! the low-band window and the patched copy.
use super::ENV_ADJ;
use super::state::SbrChannelState;
use super::work_scratch::Work;

const HF_GEN: usize = 8;

impl SbrChannelState {
    pub(super) fn chirp(
        &mut self,
        ch: usize,
    ) {
        const BW_TAB: [f32; 4] = [0.0, 0.75, 0.9, 0.98];
        let n_q = self.n_q;
        let d = &mut self.data[ch];
        for i in 0..n_q {
            let mut nb = if d.bs_invf_mode[0][i] + d.bs_invf_mode[1][i] == 1 {
                0.6
            } else {
                BW_TAB[d.bs_invf_mode[0][i] as usize]
            };
            if nb < d.bw_array[i] {
                nb = 0.75 * nb + 0.25 * d.bw_array[i];
            } else {
                nb = 0.90625 * nb + 0.09375 * d.bw_array[i];
            }
            d.bw_array[i] = if nb < 0.015625 { 0.0 } else { nb };
        }
    }

    /// `X_low`:
    /// this frame's slots for bands < kx',
    /// plus 8 slots of the previous
    /// frame for bands < kx (the previous frame's crossover).
    pub(super) fn lf_gen(
        &self,
        wk: &mut Work,
        ch: usize,
        buf_idx: usize,
        nts: usize,
    ) {
        let d = &self.data[ch];
        let i_f = 2 * nts;
        // Every element gets exactly one write, data or zero: in each row the
        // spans the copies below leave alone are zeroed, and rows past both
        // crossovers only if an earlier call left data there (`x_low_rows`).
        // A blanket zero fill of all 32x40 first was ~10 KB of memset per
        // channel per frame, most of it overwritten at once.
        let (kx0, kx1) = (self.kx[0], self.kx[1]);
        let live = kx0.max(kx1);
        let rows = live.max(wk.x_low_rows).min(wk.x_low.len());
        for (k, row) in wk.x_low[..rows].iter_mut().enumerate() {
            if k >= kx0 {
                row[..HF_GEN].fill([0.0; 2]);
            }
            if k >= kx1 {
                row[HF_GEN..i_f + HF_GEN].fill([0.0; 2]);
            }
            row[i_f + HF_GEN..].fill([0.0; 2]);
        }
        wk.x_low_rows = live;
        for k in 0..self.kx[1] {
            for i in HF_GEN..i_f + HF_GEN {
                wk.x_low[k][i] = d.w[buf_idx][i - HF_GEN][k];
            }
        }
        for k in 0..self.kx[0] {
            for i in 0..HF_GEN {
                wk.x_low[k][i] = d.w[1 - buf_idx][i + i_f - HF_GEN][k];
            }
        }
    }

    pub(super) fn hf_gen(
        &self,
        wk: &mut Work,
        ch: usize,
    ) -> bool {
        let d = &self.data[ch];
        let mut g = 0usize;
        let mut k = self.kx[1];
        let (start, end) = (2 * d.t_env[0], 2 * d.t_env[d.bs_num_env]);
        for j in 0..self.num_patches {
            for x in 0..self.patch_num_subbands[j] {
                let p = self.patch_start_subband[j] + x;
                while g <= self.n_q && k >= self.f_tablenoise[g] {
                    g += 1;
                }
                if g == 0 {
                    return false;
                }
                g -= 1;
                let bw = d.bw_array[g];
                let (a0, a1) = (wk.alpha0[p], wk.alpha1[p]);
                let al = [a1[0] * bw * bw, a1[1] * bw * bw, a0[0] * bw, a0[1] * bw];
                // Borrowed, not copied: `let xl = wk.x_low[p]` moved a 320-byte
                // row per patched band through memcpy just to read it.
                let (xl, xh) = (&wk.x_low[p], &mut wk.x_high[k]);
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
                k += 1;
            }
        }
        while k < self.m[1] + self.kx[1] {
            wk.x_high[k] = [[0.0; 2]; 40];
            k += 1;
        }
        return true;
    }
}
