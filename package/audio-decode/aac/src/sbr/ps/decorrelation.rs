use super::PsState;
use super::derived_tables::tables;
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

impl PsState {
    pub(super) fn decorrelation(
        &mut self,
        out: &mut [[Cpx; 32]],
        s: &[[Cpx; 32]],
        is34: bool,
    ) {
        const TRANSIENT_IMPACT: f32 = 1.5;
        const A_SMOOTH: f32 = 0.25;
        const PEAK_DECAY: f32 = 0.765_928_3;
        const AP_A: [f32; 3] = [0.651_439, 0.564_718_1, 0.489_541_66];
        let t = tables();
        let len = self.slots;
        let i34 = usize::from(is34);
        let k_to_i: &[u8] = if is34 { &K_TO_I_34 } else { &K_TO_I_20 };
        if is34 != self.is34bands_old {
            self.peak_decay_nrg = [0.0; 34];
            self.power_smooth = [0.0; 34];
            self.peak_decay_diff_smooth = [0.0; 34];
            self.delay
                .iter_mut()
                .for_each(|d| *d = [[0.0; 2]; QMF_SLOTS + MAX_DELAY]);
            self.ap_delay
                .iter_mut()
                .for_each(|d| *d = [[[0.0; 2]; QMF_SLOTS + MAX_AP_DELAY]; AP_LINKS]);
        }
        let mut power = [[0f32; 32]; 34];
        for k in 0..NR_BANDS[i34] {
            let p = &mut power[k_to_i[k] as usize];
            for n in 0..len {
                p[n] += s[k][n][0] * s[k][n][0] + s[k][n][1] * s[k][n][1];
            }
        }
        // Persistent, not a zeroed stack array per call: every cell read below
        // (rows < NR_PAR_BANDS, slots < len) is written first.
        let mut gain = std::mem::take(&mut self.gain);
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
        for k in 0..NR_BANDS[i34] {
            let d = &mut self.delay[k];
            d.copy_within(len..len + MAX_DELAY, 0);
            d[MAX_DELAY..MAX_DELAY + len].copy_from_slice(&s[k][..len]);
        }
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
        for k in NR_ALLPASS_BANDS[i34]..NR_BANDS[i34] {
            let g = &gain[k_to_i[k] as usize];
            // Fixed delay: 14 slots below the short-delay band, 1 above it.
            let lag = if k < SHORT_DELAY_BAND[i34] { 14 } else { 1 };
            for n in 0..len {
                let x = self.delay[k][MAX_DELAY - lag + n];
                out[k][n] = [x[0] * g[n], x[1] * g[n]];
            }
        }
        self.gain = gain;
    }
}
