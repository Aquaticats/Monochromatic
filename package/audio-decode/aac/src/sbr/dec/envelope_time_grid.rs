//! Reading the envelope time grid and copying it to a coupled channel.
use super::state::SbrChannelState;
use super::syntax_bounded_numbers::{
    sx32,
    sx64,
    ux,
};
use crate::Result;
use crate::bits::BitReader;

const FIXFIX: u32 = 0;
const VARFIX: u32 = 2;

impl SbrChannelState {
    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    pub(super) fn read_grid(
        &mut self,
        r: &mut BitReader,
        ch: usize,
        num_time_slots: usize,
    ) -> Result<bool> {
        const CEIL_LOG2: [u32; 6] = [0, 1, 2, 2, 3, 3];
        let d = &mut self.data[ch];
        let mut bs_pointer = 0usize;
        let mut abs_bord_trail = num_time_slots;
        let bs_num_env_old = d.bs_num_env;
        d.bs_freq_res[0] = d.bs_freq_res[d.bs_num_env];
        d.bs_amp_res = self.bs_amp_res_header;
        d.t_env_num_env_old = d.t_env[bs_num_env_old];
        let class = r.read_bits(2)?;
        // Relative borders count back from the trailing border; an underflow
        // is caught by the monotonicity check below.
        let mut t_env = d.t_env.map(sx64);
        let n = match class {
            FIXFIX => {
                let n = 1usize << r.read_bits(2)?;
                if n > 5 {
                    return Ok(false);
                }
                if n == 1 {
                    d.bs_amp_res = false;
                }
                t_env[0] = 0;
                t_env[n] = sx64(abs_bord_trail);
                let step = sx64((abs_bord_trail + (n >> 1)) / n);
                for i in 0..n - 1 {
                    t_env[i + 1] = t_env[i] + step;
                }
                d.bs_freq_res[1] = r.read_u8(1)?;
                for i in 1..n {
                    d.bs_freq_res[i + 1] = d.bs_freq_res[1];
                }
                n
            }
            1 => {
                abs_bord_trail += r.read_bits(2)? as usize;
                let num_rel_trail = r.read_bits(2)? as usize;
                let n = num_rel_trail + 1;
                t_env[0] = 0;
                t_env[n] = sx64(abs_bord_trail);
                for i in 0..num_rel_trail {
                    t_env[n - 1 - i] = t_env[n - i] - 2 * i64::from(r.read_bits(2)?) - 2;
                }
                bs_pointer = r.read_bits(CEIL_LOG2[n])? as usize;
                for i in 0..n {
                    d.bs_freq_res[n - i] = r.read_u8(1)?;
                }
                n
            }
            VARFIX => {
                t_env[0] = i64::from(r.read_bits(2)?);
                let num_rel_lead = r.read_bits(2)? as usize;
                let n = num_rel_lead + 1;
                t_env[n] = sx64(abs_bord_trail);
                for i in 0..num_rel_lead {
                    t_env[i + 1] = t_env[i] + 2 * i64::from(r.read_bits(2)?) + 2;
                }
                bs_pointer = r.read_bits(CEIL_LOG2[n])? as usize;
                for i in 0..n {
                    d.bs_freq_res[i + 1] = r.read_u8(1)?;
                }
                n
            }
            _ => {
                t_env[0] = i64::from(r.read_bits(2)?);
                abs_bord_trail += r.read_bits(2)? as usize;
                let num_rel_lead = r.read_bits(2)? as usize;
                let num_rel_trail = r.read_bits(2)? as usize;
                let n = num_rel_lead + num_rel_trail + 1;
                if n > 5 {
                    return Ok(false);
                }
                t_env[n] = sx64(abs_bord_trail);
                for i in 0..num_rel_lead {
                    t_env[i + 1] = t_env[i] + 2 * i64::from(r.read_bits(2)?) + 2;
                }
                for i in 0..num_rel_trail {
                    t_env[n - 1 - i] = t_env[n - i] - 2 * i64::from(r.read_bits(2)?) - 2;
                }
                bs_pointer = r.read_bits(CEIL_LOG2[n])? as usize;
                for i in 0..n {
                    d.bs_freq_res[i + 1] = r.read_u8(1)?;
                }
                n
            }
        };
        if bs_pointer > n + 1 {
            return Ok(false);
        }
        for i in 1..=n {
            if t_env[i - 1] >= t_env[i] || t_env[i - 1] < 0 {
                return Ok(false);
            }
        }
        for (dst, &src) in d.t_env.iter_mut().zip(&t_env) {
            *dst = ux(src.max(0));
        }
        d.bs_num_env = n;
        d.bs_num_noise = usize::from(n > 1) + 1;
        d.t_q[0] = d.t_env[0];
        d.t_q[d.bs_num_noise] = d.t_env[n];
        if d.bs_num_noise > 1 {
            let idx = if class == FIXFIX {
                n >> 1
            } else if class & 1 == 1 {
                n - bs_pointer.saturating_sub(1).max(1)
            } else if bs_pointer == 0 {
                1
            } else if bs_pointer == 1 {
                n - 1
            } else {
                bs_pointer - 1
            };
            d.t_q[1] = d.t_env[idx];
        }
        d.e_a[0] = -i32::from(d.e_a[1] != sx32(bs_num_env_old));
        d.e_a[1] = -1;
        if class & 1 == 1 && bs_pointer != 0 {
            d.e_a[1] = sx32(n + 1 - bs_pointer);
        } else if class == VARFIX && bs_pointer > 1 {
            d.e_a[1] = sx32(bs_pointer) - 1;
        }
        return Ok(true);
    }

    pub(super) fn copy_grid(&mut self) {
        let [src, dst] = &mut self.data;
        dst.bs_freq_res[0] = dst.bs_freq_res[dst.bs_num_env];
        dst.t_env_num_env_old = dst.t_env[dst.bs_num_env];
        dst.e_a[0] = -i32::from(dst.e_a[1] != dst.bs_num_env as i32);
        dst.bs_freq_res[1..].copy_from_slice(&src.bs_freq_res[1..]);
        dst.t_env = src.t_env;
        dst.t_q = src.t_q;
        dst.bs_num_env = src.bs_num_env;
        dst.bs_amp_res = src.bs_amp_res;
        dst.bs_num_noise = src.bs_num_noise;
        dst.e_a[1] = src.e_a[1];
    }
}
