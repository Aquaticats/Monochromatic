//! Mapping the parameters onto bands and computing the noise,
//! sinusoid and band gains.
use super::ENV_ADJ;
use super::inverse_filter::sum_square;
use super::state::SbrChannelState;
use super::work_scratch::Work;

impl SbrChannelState {
    pub(super) fn mapping(
        &mut self,
        wk: &mut Work,
        ch: usize,
    ) -> bool {
        let kx = self.kx[1];
        let d = &mut self.data[ch];
        let e_a = d.e_a;
        for mapped in d.s_indexmapped.iter_mut().skip(1) {
            *mapped = [false; 48];
        }
        for e in 0..d.bs_num_env {
            let res = d.bs_freq_res[e + 1] as usize;
            let ilim = self.n[res];
            let table: &[usize] = if res == 1 {
                &self.f_tablehigh
            } else {
                &self.f_tablelow
            };
            if kx != table[0] {
                return false;
            }
            for i in 0..ilim {
                for m in table[i]..table[i + 1] {
                    wk.e_origmapped[e][m - kx] = d.env_facs[e + 1][i];
                }
            }
            let k = usize::from(d.bs_num_noise > 1 && d.t_env[e] >= d.t_q[1]);
            for i in 0..self.n_q {
                for m in self.f_tablenoise[i]..self.f_tablenoise[i + 1] {
                    wk.q_mapped[e][m - kx] = d.noise_facs[k + 1][i];
                }
            }
            if d.bs_add_harmonic_flag {
                for i in 0..self.n[1] {
                    let mid = (self.f_tablehigh[i] + self.f_tablehigh[i + 1]) >> 1;
                    d.s_indexmapped[e + 1][mid - kx] = d.bs_add_harmonic[i]
                        && (e as i32 >= e_a[1] || d.s_indexmapped[0][mid - kx]);
                }
            }
            for i in 0..ilim {
                let present =
                    (table[i]..table[i + 1]).any(|m| return d.s_indexmapped[e + 1][m - kx]);
                for m in table[i]..table[i + 1] {
                    wk.s_mapped[e][m - kx] = present;
                }
            }
        }
        d.s_indexmapped[0] = d.s_indexmapped[d.bs_num_env];
        return true;
    }

    pub(super) fn env_estimate(
        &self,
        wk: &mut Work,
        ch: usize,
    ) {
        let d = &self.data[ch];
        let kx = self.kx[1];
        for e in 0..d.bs_num_env {
            let ilb = d.t_env[e] * 2 + ENV_ADJ;
            let iub = (d.t_env[e + 1] * 2 + ENV_ADJ).min(40);
            if self.bs_interpol_freq {
                let recip = 0.5f32 / (d.t_env[e + 1] - d.t_env[e]) as f32;
                for m in 0..self.m[1] {
                    wk.e_curr[e][m] = sum_square(&wk.x_high[m + kx], ilb, iub) * recip;
                }
            } else {
                let env_size = 2 * (d.t_env[e + 1] - d.t_env[e]);
                let res = d.bs_freq_res[e + 1] as usize;
                let table: &[usize] = if res == 1 {
                    &self.f_tablehigh
                } else {
                    &self.f_tablelow
                };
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

    pub(super) fn gain_calc(
        &self,
        wk: &mut Work,
        ch: usize,
    ) {
        // Limiter: -3 dB, 0 dB, +3 dB, off.
        const LIMGAIN: [f32; 4] = [0.70795, 1.0, 1.41254, 10_000_000_000.0];
        let d = &self.data[ch];
        let kx = self.kx[1];
        for e in 0..d.bs_num_env {
            let delta = !(e as i32 == d.e_a[1] || e as i32 == d.e_a[0]);
            let deltaf = f32::from(u8::from(delta));
            for k in 0..self.n_lim {
                let (lo, hi) = (self.f_tablelim[k] - kx, self.f_tablelim[k + 1] - kx);
                for m in lo..hi {
                    let (eo, qm, ec) = (wk.e_origmapped[e][m], wk.q_mapped[e][m], wk.e_curr[e][m]);
                    let temp = eo / (1.0 + qm);
                    wk.q_m[e][m] = (temp * qm).sqrt();
                    wk.s_m[e][m] = (temp * f32::from(u8::from(d.s_indexmapped[e + 1][m]))).sqrt();
                    let g = if !wk.s_mapped[e][m] {
                        (eo / ((1.0 + ec) * (1.0 + qm * deltaf))).sqrt()
                    } else {
                        (eo * qm / ((1.0 + ec) * (1.0 + qm))).sqrt()
                    };
                    wk.gain[e][m] = g + f32::MIN_POSITIVE;
                }
                let (mut s0, mut s1) = (0f32, 0f32);
                for m in lo..hi {
                    s0 += wk.e_origmapped[e][m];
                    s1 += wk.e_curr[e][m];
                }
                let gain_max = (LIMGAIN[self.bs_limiter_gains]
                    * ((f32::EPSILON + s0) / (f32::EPSILON + s1)).sqrt())
                .min(100_000.0);
                for m in lo..hi {
                    let q_m_max = wk.q_m[e][m] * gain_max / wk.gain[e][m];
                    wk.q_m[e][m] = wk.q_m[e][m].min(q_m_max);
                    wk.gain[e][m] = wk.gain[e][m].min(gain_max);
                }
                let (mut s0_final, mut s1_final) = (0f32, 0f32);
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
                let boost = ((f32::EPSILON + s0_final) / (f32::EPSILON + s1_final))
                    .sqrt()
                    .min(1.584_893_2);
                for m in lo..hi {
                    wk.gain[e][m] *= boost;
                    wk.q_m[e][m] *= boost;
                    wk.s_m[e][m] *= boost;
                }
            }
        }
    }
}
