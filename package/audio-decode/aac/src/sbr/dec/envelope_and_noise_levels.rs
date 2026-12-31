//! Reading envelope levels,
//! noise levels,
//! inverse-filter modes and sinusoid flags.
use super::huffman::books;
use super::state::SbrChannelState;
use crate::Result;
use crate::bits::BitReader;

impl SbrChannelState {
    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    pub(super) fn read_dtdf(
        &mut self,
        r: &mut BitReader,
        ch: usize,
    ) -> Result<()> {
        let d = &mut self.data[ch];
        for i in 0..d.bs_num_env {
            d.bs_df_env[i] = r.read_bool()?;
        }
        for i in 0..d.bs_num_noise {
            d.bs_df_noise[i] = r.read_bool()?;
        }
        return Ok(());
    }

    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    pub(super) fn read_invf(
        &mut self,
        r: &mut BitReader,
        ch: usize,
    ) -> Result<()> {
        let n_q = self.n_q;
        let d = &mut self.data[ch];
        d.bs_invf_mode[1] = d.bs_invf_mode[0];
        for mode in d.bs_invf_mode[0].iter_mut().take(n_q) {
            *mode = r.read_u8(2)?;
        }
        return Ok(());
    }

    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    pub(super) fn read_envelope(
        &mut self,
        r: &mut BitReader,
        ch: usize,
    ) -> Result<bool> {
        let b = books();
        let coupled = self.bs_coupling && ch == 1;
        let delta = if coupled { 2 } else { 1 };
        let odd = self.n[1] & 1;
        let n = self.n;
        let d = &mut self.data[ch];
        let (bits, t_huff, f_huff) = match (coupled, d.bs_amp_res) {
            (true, true) => (5, &b.bal_3_0_t, &b.bal_3_0_f),
            (true, false) => (6, &b.bal_1_5_t, &b.bal_1_5_f),
            (false, true) => (6, &b.env_3_0_t, &b.env_3_0_f),
            (false, false) => (7, &b.env_1_5_t, &b.env_1_5_f),
        };
        for i in 0..d.bs_num_env {
            let res = d.bs_freq_res[i + 1] as usize;
            if d.bs_df_env[i] {
                for j in 0..n[res] {
                    // Map to the previous envelope's resolution.
                    let k = if d.bs_freq_res[i + 1] == d.bs_freq_res[i] {
                        j
                    } else if res == 1 {
                        (j + odd) >> 1
                    } else if j == 0 {
                        0
                    } else {
                        2 * j - odd
                    };
                    let v = d.env_facs_q[i][k] + delta * t_huff.decode(r)?;
                    if !(0..=127).contains(&v) {
                        return Ok(false);
                    }
                    d.env_facs_q[i + 1][j] = v;
                }
            } else {
                d.env_facs_q[i + 1][0] = delta * r.read_i32(bits)?;
                for j in 1..n[res] {
                    let v = d.env_facs_q[i + 1][j - 1] + delta * f_huff.decode(r)?;
                    if !(0..=127).contains(&v) {
                        return Ok(false);
                    }
                    d.env_facs_q[i + 1][j] = v;
                }
            }
        }
        d.env_facs_q[0] = d.env_facs_q[d.bs_num_env];
        return Ok(true);
    }

    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    pub(super) fn read_noise(
        &mut self,
        r: &mut BitReader,
        ch: usize,
    ) -> Result<bool> {
        let b = books();
        let coupled = self.bs_coupling && ch == 1;
        let delta = if coupled { 2 } else { 1 };
        let n_q = self.n_q;
        let d = &mut self.data[ch];
        let (t_huff, f_huff) = if coupled {
            (&b.noise_bal_t, &b.bal_3_0_f)
        } else {
            (&b.noise_t, &b.env_3_0_f)
        };
        for i in 0..d.bs_num_noise {
            if d.bs_df_noise[i] {
                for j in 0..n_q {
                    let v = d.noise_facs_q[i][j] + delta * t_huff.decode(r)?;
                    if !(0..=30).contains(&v) {
                        return Ok(false);
                    }
                    d.noise_facs_q[i + 1][j] = v;
                }
            } else {
                d.noise_facs_q[i + 1][0] = delta * r.read_i32(5)?;
                for j in 1..n_q {
                    let v = d.noise_facs_q[i + 1][j - 1] + delta * f_huff.decode(r)?;
                    if !(0..=30).contains(&v) {
                        return Ok(false);
                    }
                    d.noise_facs_q[i + 1][j] = v;
                }
            }
        }
        d.noise_facs_q[0] = d.noise_facs_q[d.bs_num_noise];
        return Ok(true);
    }

    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    pub(super) fn read_harmonics(
        &mut self,
        r: &mut BitReader,
        ch: usize,
    ) -> Result<()> {
        let n1 = self.n[1];
        let d = &mut self.data[ch];
        d.bs_add_harmonic_flag = r.read_bool()?;
        if d.bs_add_harmonic_flag {
            for harmonic in d.bs_add_harmonic.iter_mut().take(n1) {
                *harmonic = r.read_bool()?;
            }
        }
        return Ok(());
    }
}
