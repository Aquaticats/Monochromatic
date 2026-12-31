//! Frequency band tables built from the SBR header parameters.
use super::super::tables::SBR_OFFSET;
use super::state::SbrChannelState;

fn lrintf(x: f32) -> i32 {
    return x.round_ties_even() as i32;
}

fn make_bands(
    start: i32,
    stop: i32,
    num_bands: usize,
) -> Vec<i32> {
    let mut bands = vec![0i32; num_bands];
    let base = (stop as f32 / start as f32).powf(1.0 / num_bands as f32);
    let mut prod = start as f32;
    let mut previous = start;
    for b in bands.iter_mut().take(num_bands - 1) {
        prod *= base;
        let present = lrintf(prod);
        *b = present - previous;
        previous = present;
    }
    bands[num_bands - 1] = stop - previous;
    return bands;
}

impl SbrChannelState {
    fn make_f_master(&mut self) -> bool {
        let sp = self.spectrum;
        let sr = self.sample_rate;
        let row = match sr {
            16000 => 0,
            22050 => 1,
            24000 => 2,
            32000 => 3,
            44100 | 48000 | 64000 => 4,
            88200 | 96000 | 128000 | 176400 | 192000 => 5,
            _ => return false,
        };
        let temp: u32 = if sr < 32000 {
            3000
        } else if sr < 64000 {
            4000
        } else {
            5000
        };
        let start_min = (((temp << 7) + (sr >> 1)) / sr) as i32;
        let stop_min = (((temp << 8) + (sr >> 1)) / sr) as i32;
        let k0 = start_min + i32::from(SBR_OFFSET[row][sp.start_freq as usize]);
        let k2 = match sp.stop_freq {
            0..=13 => {
                let mut dk = make_bands(stop_min, 64, 13);
                dk.sort_unstable();
                stop_min + dk[..sp.stop_freq as usize].iter().sum::<i32>()
            }
            14 => 2 * k0,
            15 => 3 * k0,
            _ => return false,
        }
        .min(64);
        let max_qmf: i32 = if sr <= 32000 {
            48
        } else if sr == 44100 {
            35
        } else {
            32
        };
        if k2 - k0 > max_qmf || k0 <= 0 {
            return false;
        }
        self.k[0] = k0 as usize;
        self.k[2] = k2 as usize;

        if sp.freq_scale == 0 {
            let dk = sp.alter_scale + 1;
            let n_master = ((k2 - k0 + (dk & 2)) >> dk) << 1;
            if n_master <= 0 || sp.xover_band >= n_master || n_master > 48 {
                return false;
            }
            let n_master_usize = n_master as usize;
            for entry in self.f_master.iter_mut().take(n_master_usize + 1).skip(1) {
                *entry = dk;
            }
            let k2diff = k2 - k0 - n_master_usize as i32 * dk;
            if k2diff < 0 {
                self.f_master[1] -= 1;
                self.f_master[2] -= i32::from(k2diff < -1);
            } else if k2diff != 0 {
                self.f_master[n_master_usize] += 1;
            }
            self.f_master[0] = k0;
            for k in 1..=n_master_usize {
                self.f_master[k] += self.f_master[k - 1];
            }
            self.n_master = n_master_usize;
        } else {
            let half_bands = (7 - sp.freq_scale) as f32;
            let two_regions = 49 * k2 > 110 * k0;
            let k1 = if two_regions { 2 * k0 } else { k2 };
            self.k[1] = k1 as usize;
            let num_bands_0 = lrintf(half_bands * (k1 as f32 / k0 as f32).log2()) * 2;
            if num_bands_0 <= 0 || num_bands_0 > 48 {
                return false;
            }
            let nb0 = num_bands_0 as usize;
            let mut vk0 = make_bands(k0, k1, nb0);
            vk0.sort_unstable();
            let vdk0_max = vk0[nb0 - 1];
            let mut vk0c = vec![k0; nb0 + 1];
            for k in 1..=nb0 {
                if vk0[k - 1] <= 0 {
                    return false;
                }
                vk0c[k] = vk0c[k - 1] + vk0[k - 1];
            }
            if two_regions {
                let invwarp = if sp.alter_scale != 0 {
                    0.769_230_8_f32
                } else {
                    1.0
                };
                let num_bands_1 = lrintf(half_bands * invwarp * (k2 as f32 / k1 as f32).log2()) * 2;
                if num_bands_1 <= 0 {
                    return false;
                }
                let nb1 = num_bands_1 as usize;
                let mut vk1 = make_bands(k1, k2, nb1);
                // Cannot fail: `num_bands_1 > 0` was checked above, so `vk1` is non-empty.
                let vdk1_min = *vk1.iter().min().expect("vk1 has entries");
                if vdk1_min < vdk0_max {
                    vk1.sort_unstable();
                    let change = (vdk0_max - vk1[0]).min((vk1[nb1 - 1] - vk1[0]) >> 1);
                    vk1[0] += change;
                    vk1[nb1 - 1] -= change;
                }
                vk1.sort_unstable();
                let mut vk1c = vec![k1; nb1 + 1];
                for k in 1..=nb1 {
                    if vk1[k - 1] <= 0 {
                        return false;
                    }
                    vk1c[k] = vk1c[k - 1] + vk1[k - 1];
                }
                let n_master = nb0 + nb1;
                if n_master > 48 || sp.xover_band as usize >= n_master {
                    return false;
                }
                self.f_master[..=nb0].copy_from_slice(&vk0c);
                self.f_master[nb0 + 1..=n_master].copy_from_slice(&vk1c[1..]);
                self.n_master = n_master;
            } else {
                if sp.xover_band as usize >= nb0 {
                    return false;
                }
                self.f_master[..=nb0].copy_from_slice(&vk0c);
                self.n_master = nb0;
            }
        }
        return true;
    }
    fn make_f_derived(&mut self) -> bool {
        let xover = self.spectrum.xover_band as usize;
        self.n[1] = self.n_master - xover;
        self.n[0] = (self.n[1] + 1) >> 1;
        for k in 0..=self.n[1] {
            self.f_tablehigh[k] = self.f_master[xover + k] as usize;
        }
        self.m[1] = self.f_tablehigh[self.n[1]] - self.f_tablehigh[0];
        self.kx[1] = self.f_tablehigh[0];
        if self.kx[1] + self.m[1] > 64 || self.kx[1] > 32 || self.kx[1] == 0 {
            return false;
        }
        self.f_tablelow[0] = self.f_tablehigh[0];
        let odd = self.n[1] & 1;
        for k in 1..=self.n[0] {
            self.f_tablelow[k] = self.f_tablehigh[2 * k - odd];
        }
        let nq = lrintf(
            self.spectrum.noise_bands as f32 * (self.k[2] as f32 / self.kx[1] as f32).log2(),
        )
        .max(1);
        if nq > 5 {
            self.n_q = 1;
            return false;
        }
        self.n_q = nq as usize;
        self.f_tablenoise[0] = self.f_tablelow[0];
        let mut temp = 0usize;
        for k in 1..=self.n_q {
            temp += (self.n[0] - temp) / (self.n_q + 1 - k);
            self.f_tablenoise[k] = self.f_tablelow[temp];
        }
        if !self.calc_patches() {
            return false;
        }
        self.make_f_tablelim();
        self.data[0].f_indexnoise = 0;
        self.data[1].f_indexnoise = 0;
        return true;
    }

    pub(super) fn sbr_reset(&mut self) {
        if !(self.make_f_master() && self.make_f_derived()) {
            self.turnoff();
        }
    }
}
