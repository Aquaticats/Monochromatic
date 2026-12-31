//! The high-band patch layout and the limiter band borders.
use super::state::SbrChannelState;

impl SbrChannelState {
    pub(super) fn calc_patches(&mut self) -> bool {
        let (mut last_k, mut last_msb) = (-1i64, -1i64);
        let mut sb: i32;
        let k0 = self.k[0] as i32;
        let mut msb = k0;
        let mut usb = self.kx[1] as i32;
        let goal_sb = (((1000u32 << 11) + (self.sample_rate >> 1)) / self.sample_rate) as i32;
        let top = (self.kx[1] + self.m[1]) as i32;
        self.num_patches = 0;
        let mut k = if goal_sb < top {
            let mut k = 0;
            while self.f_master[k] < goal_sb {
                k += 1;
            }
            k
        } else {
            self.n_master
        };
        loop {
            let mut odd;
            if k as i64 == last_k && i64::from(msb) == last_msb {
                return false;
            }
            last_k = k as i64;
            last_msb = i64::from(msb);
            let mut i = k as i64;
            loop {
                sb = self.f_master[i as usize];
                odd = (sb + k0) & 1;
                i -= 1;
                if (sb <= k0 - 1 + msb - odd) || i < 0 {
                    break;
                }
            }
            if self.num_patches > 5 {
                return false;
            }
            let nsub = (sb - usb).max(0);
            self.patch_num_subbands[self.num_patches] = nsub as usize;
            self.patch_start_subband[self.num_patches] = (k0 - odd - nsub).max(0) as usize;
            if nsub > 0 {
                usb = sb;
                msb = sb;
                self.num_patches += 1;
            } else {
                msb = self.kx[1] as i32;
            }
            if self.f_master[k] - sb < 3 {
                k = self.n_master;
            }
            if sb == top {
                break;
            }
        }
        if self.num_patches > 1 && self.patch_num_subbands[self.num_patches - 1] < 3 {
            self.num_patches -= 1;
        }
        return true;
    }

    pub(super) fn make_f_tablelim(&mut self) {
        if self.bs_limiter_bands > 0 {
            let warped =
                [1.327_151_8f32, 1.185_092_8, 1.119_871_6][self.bs_limiter_bands as usize - 1];
            let np = self.num_patches;
            let mut borders = [0usize; 7];
            borders[0] = self.kx[1];
            for k in 1..=np {
                borders[k] = borders[k - 1] + self.patch_num_subbands[k - 1];
            }
            let mut lim: Vec<usize> = self.f_tablelow[..=self.n[0]].to_vec();
            if np > 1 {
                lim.extend_from_slice(&borders[1..np]);
            }
            lim.sort_unstable();
            let is_border = |v: usize| return borders[..=np].contains(&v);
            // Merge bands narrower than the limiter resolution, keeping patch
            // borders where possible.
            let mut n_lim = (self.n[0] + np).saturating_sub(1);
            let (mut out, mut inp) = (0usize, 1usize);
            while out < n_lim {
                if lim[inp] as f32 >= lim[out] as f32 * warped {
                    out += 1;
                    lim[out] = lim[inp];
                    inp += 1;
                } else if lim[inp] == lim[out] || !is_border(lim[inp]) {
                    inp += 1;
                    n_lim -= 1;
                } else if !is_border(lim[out]) {
                    lim[out] = lim[inp];
                    inp += 1;
                    n_lim -= 1;
                } else {
                    out += 1;
                    lim[out] = lim[inp];
                    inp += 1;
                }
            }
            self.f_tablelim[..=n_lim].copy_from_slice(&lim[..=n_lim]);
            self.n_lim = n_lim;
        } else {
            self.f_tablelim[0] = self.f_tablelow[0];
            self.f_tablelim[1] = self.f_tablelow[self.n[0]];
            self.n_lim = 1;
        }
    }
}
