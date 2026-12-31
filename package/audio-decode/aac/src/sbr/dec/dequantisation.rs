//! Turning the coded envelope and noise levels into linear gains.
use super::state::SbrChannelState;
use crate::decode::layout::TYPE_CPE;

const NOISE_FLOOR_OFFSET: i32 = 6;

#[inline]
fn exp2i(x: i32) -> f32 {
    return 2f32.powi(x);
}

/// 2^(q/2) for the 1.5 dB resolution:
/// the odd half-step is √2,
/// applied in double.
#[inline]
fn exp2_half(
    q: i32,
    base: i32,
) -> f32 {
    let odd = if q & 1 == 1 {
        std::f64::consts::SQRT_2
    } else {
        1.0
    };
    return (f64::from(exp2i((q >> 1) + base)) * odd) as f32;
}

impl SbrChannelState {
    pub(super) fn dequant(
        &mut self,
        id_aac: u8,
    ) {
        let n = self.n;
        let n_q = self.n_q;
        if id_aac == TYPE_CPE && self.bs_coupling {
            let amp = self.data[0].bs_amp_res;
            let pan_offset = if amp { 12 } else { 24 };
            let [d0, d1] = &mut self.data;
            for e in 1..=d0.bs_num_env {
                for k in 0..n[d0.bs_freq_res[e] as usize] {
                    let (q0, q1) = (d0.env_facs_q[e][k], d1.env_facs_q[e][k]);
                    let (mut t1, t2) = if amp {
                        (exp2i(q0 + 7), exp2i(pan_offset - q1))
                    } else {
                        (exp2_half(q0, 7), exp2_half(pan_offset - q1, 0))
                    };
                    if t1 > 1e20 {
                        t1 = 1.0;
                    }
                    let fac = t1 / (1.0 + t2);
                    d0.env_facs[e][k] = fac;
                    d1.env_facs[e][k] = fac * t2;
                }
            }
            for e in 1..=d0.bs_num_noise {
                for k in 0..n_q {
                    let t1 = exp2i(NOISE_FLOOR_OFFSET - d0.noise_facs_q[e][k] + 1);
                    let t2 = exp2i(12 - d1.noise_facs_q[e][k]);
                    let fac = t1 / (1.0 + t2);
                    d0.noise_facs[e][k] = fac;
                    d1.noise_facs[e][k] = fac * t2;
                }
            }
        } else {
            let nch = usize::from(id_aac == TYPE_CPE) + 1;
            for d in self.data.iter_mut().take(nch) {
                for e in 1..=d.bs_num_env {
                    for k in 0..n[d.bs_freq_res[e] as usize] {
                        let q = d.env_facs_q[e][k];
                        let v = if d.bs_amp_res {
                            exp2i(q + 6)
                        } else {
                            exp2_half(q, 6)
                        };
                        d.env_facs[e][k] = if v > 1e20 { 1.0 } else { v };
                    }
                }
                for e in 1..=d.bs_num_noise {
                    for k in 0..n_q {
                        d.noise_facs[e][k] = exp2i(NOISE_FLOOR_OFFSET - d.noise_facs_q[e][k]);
                    }
                }
            }
        }
    }
}
