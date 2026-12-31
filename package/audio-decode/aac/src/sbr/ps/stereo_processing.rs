use super::PsState;
use super::derived_tables::tables;
use super::parameter_mapping::{
    map_val_20_to_34,
    map_val_34_to_20,
    remap,
};
use super::{
    Cpx,
    K_TO_I_20,
    K_TO_I_34,
    MAX_PAR,
    NR_BANDS,
    NR_IPDOPD_BANDS,
    NR_PAR_BANDS,
};

impl PsState {
    pub(super) fn stereo_processing(
        &mut self,
        l: &mut [[Cpx; 32]],
        r: &mut [[Cpx; 32]],
        is34: bool,
    ) {
        let t = tables();
        let i34 = usize::from(is34);
        let k_to_i: &[u8] = if is34 { &K_TO_I_34 } else { &K_TO_I_20 };
        let lut = if self.icc_mode < 3 { &t.ha } else { &t.hb };
        let ne_old = self.num_env_old;
        if ne_old != 0 {
            for h in &mut self.h {
                for part in h.iter_mut() {
                    part[0] = part[ne_old];
                }
            }
        }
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

        let ipdopd = self.enable_ipdopd;
        for e in 0..self.num_env {
            for b in 0..NR_PAR_BANDS[i34] {
                let row = (i32::from(iid[e][b]) + 7 + 23 * self.iid_quant as i32) as usize;
                let mut hh = lut[row][icc[e][b] as usize];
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
                for (j, v) in hh.into_iter().enumerate() {
                    self.h[j][0][e + 1][b] = v;
                }
            }
            let start = self.border_position[e];
            let stop = self.border_position[e + 1];
            let len = (stop - start).max(0) as usize;
            let width = 1.0f32
                / if stop - start != 0 {
                    (stop - start) as f32
                } else {
                    1.0
                };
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
                if len == 0 {
                    continue;
                }
                let s0 = (start + 1) as usize;
                for n in s0..s0 + len {
                    let (lr, li) = (l[k][n][0], l[k][n][1]);
                    let (rr, ri) = (r[k][n][0], r[k][n][1]);
                    for j in 0..4 {
                        h0[j] += step0[j];
                    }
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
