//! Assembling the adjusted high band and building the synthesis input.
use super::super::tables::NOISE_TABLE;
use super::Cpx;
use super::ENV_ADJ;
use super::state::SbrChannelState;
use super::work_scratch::Work;

impl SbrChannelState {
    pub(super) fn hf_assemble(
        &mut self,
        wk: &Work,
        ch: usize,
    ) {
        const H_SMOOTH: [f32; 5] = [
            0.333_333_33,
            0.301_502_83,
            0.218_169_5,
            0.115_163_83,
            0.031_830_5,
        ];
        let h_sl = if self.bs_smoothing_mode { 0 } else { 4 };
        let kx = self.kx[1];
        let m_max = self.m[1];
        let reset = self.reset;
        let d = &mut self.data[ch];
        let e_a = d.e_a;
        let mut indexnoise = d.f_indexnoise;
        let mut indexsine = d.f_indexsine;
        let t0 = 2 * d.t_env[0];
        if reset {
            for i in 0..h_sl {
                d.g_temp[i + t0][..m_max].copy_from_slice(&wk.gain[0][..m_max]);
                d.q_temp[i + t0][..m_max].copy_from_slice(&wk.q_m[0][..m_max]);
            }
        } else if h_sl > 0 {
            let old = 2 * d.t_env_num_env_old;
            for i in 0..4 {
                d.g_temp[i + t0] = d.g_temp[i + old];
                d.q_temp[i + t0] = d.q_temp[i + old];
            }
        }
        for e in 0..d.bs_num_env {
            for i in 2 * d.t_env[e]..2 * d.t_env[e + 1] {
                d.g_temp[h_sl + i][..m_max].copy_from_slice(&wk.gain[e][..m_max]);
                d.q_temp[h_sl + i][..m_max].copy_from_slice(&wk.q_m[e][..m_max]);
            }
        }
        let ypos = d.ypos;
        for e in 0..d.bs_num_env {
            let transient = e as i32 == e_a[0] || e as i32 == e_a[1];
            let s_m = &wk.s_m[e];
            for i in 2 * d.t_env[e]..2 * d.t_env[e + 1] {
                let (mut g_sm, mut q_sm) = ([0f32; 48], [0f32; 48]);
                // Unsmoothed, the filtered gains ARE history rows: borrow them
                // rather than copy them out (two memcpy calls per slot).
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
                let y = &mut d.y[ypos][i];
                for m in 0..m_max {
                    let xh = wk.x_high[kx + m][i + ENV_ADJ];
                    y[kx + m] = [xh[0] * g_filt[m], xh[1] * g_filt[m]];
                }
                if !transient {
                    // Sinusoid phase φ_sin[indexsine]; the imaginary part
                    // alternates sign per band, starting from (-1)^kx.
                    let alt = 1.0 - 2.0 * (kx & 1) as f32;
                    let (p0, mut p1): (f32, f32) = match indexsine {
                        0 => (1.0, 0.0),
                        1 => (0.0, alt),
                        2 => (-1.0, 0.0),
                        _ => (0.0, -alt),
                    };
                    let mut noise = indexnoise;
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
                    // Transient envelope: sinusoids only, on one component.
                    let idx = indexsine & 1;
                    let a: f32 = 1.0 - ((indexsine + (kx & 1)) & 2) as f32;
                    let b = if idx == 1 { -a } else { a };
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
                indexnoise = (indexnoise + m_max) & 0x1ff;
                indexsine = (indexsine + 1) & 3;
            }
        }
        d.f_indexnoise = indexnoise;
        d.f_indexsine = indexsine;
    }

    /// The synthesis input X[38][64]:
    /// low band from `X_low`,
    /// high band from the
    /// adjusted Y of this frame and (for the first slots) the previous one.
    pub(super) fn x_gen(
        &self,
        wk: &Work,
        ch: usize,
        nts: usize,
        x: &mut [[Cpx; 64]],
    ) {
        let d = &self.data[ch];
        let i_f = 2 * nts;
        let i_temp = (2 * d.t_env_num_env_old).saturating_sub(i_f);
        // Zero exactly the entries the copies below leave alone (every element
        // gets one value, data or zero): above kx0+m0 in the carried-over
        // slots, above kx1+m1 in this frame's slots, above kx1 in the lookahead.
        let hi0 = (self.kx[0] + self.m[0]).min(64);
        let hi1 = (self.kx[1] + self.m[1]).min(64);
        let i_f_c = i_f.min(38);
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
        let (y0, y1) = (&d.y[1 - d.ypos], &d.y[d.ypos]);
        for k in 0..self.kx[0] {
            for i in 0..i_temp {
                x[i][k] = wk.x_low[k][i + ENV_ADJ];
            }
        }
        for k in self.kx[0]..(self.kx[0] + self.m[0]).min(64) {
            for i in 0..i_temp {
                x[i][k] = y0[i + i_f][k];
            }
        }
        for k in 0..self.kx[1] {
            for i in i_temp..38 {
                x[i][k] = wk.x_low[k][i + ENV_ADJ];
            }
        }
        for k in self.kx[1]..(self.kx[1] + self.m[1]).min(64) {
            for i in i_temp..i_f {
                x[i][k] = y1[i][k];
            }
        }
    }
}
