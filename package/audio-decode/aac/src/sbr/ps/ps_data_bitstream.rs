use super::super::dec::SbrBook;
use super::cached_codebooks::books;
use super::{
    MAX_ENV,
    MAX_PAR,
    NR_IIDICC_PAR,
    NR_IPDOPD_PAR,
    NUM_ENV_TAB,
    PsState,
    sx32,
    sx64,
    ux,
};
use crate::Result;
use crate::bits::BitReader;

#[derive(Clone, Copy)]
pub(super) enum Par {
    Iid,
    Icc,
    Ipd,
    Opd,
}

impl PsState {
    fn par(
        &mut self,
        p: Par,
    ) -> &mut [[i8; MAX_PAR]; MAX_ENV] {
        match p {
            Par::Iid => return &mut self.iid_par,
            Par::Icc => return &mut self.icc_par,
            Par::Ipd => return &mut self.ipd_par,
            Par::Opd => return &mut self.opd_par,
        }
    }

    /// Delta-decode one envelope of a parameter;
    /// Ok(false) on an illegal value.
    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    pub(super) fn read_par(
        &mut self,
        r: &mut BitReader,
        p: Par,
        book: &SbrBook,
        e: usize,
        dt: bool,
    ) -> Result<bool> {
        let (num, mask) = match p {
            Par::Iid => (self.nr_iid_par, 0),
            Par::Icc => (self.nr_icc_par, 0),
            Par::Ipd | Par::Opd => (self.nr_ipdopd_par, 7),
        };
        let limit = 7 + 8 * sx32(self.iid_quant);
        let e_prev = if e > 0 {
            e - 1
        } else {
            self.num_env_old.saturating_sub(1)
        };
        let mut acc = 0i32;
        for b in 0..num {
            let delta = book.decode(r)?;
            let mut val = if dt {
                i32::from(self.par(p)[e_prev][b]) + delta
            } else {
                acc + delta
            };
            if mask != 0 {
                val &= mask;
            }
            acc = val;
            let bad = match p {
                Par::Iid => val.abs() > limit,
                Par::Icc => !(0..=7).contains(&val),
                _ => false,
            };
            // The stored value is an int8 in the reference decoder, so an
            // out-of-range value wraps exactly as it does there.
            #[allow(
                clippy::cast_possible_truncation,
                reason = "matches the reference decoder's int8 storage"
            )]
            let stored = val as i8;
            self.par(p)[e][b] = stored;
            if bad {
                return Ok(false);
            }
        }
        return Ok(true);
    }

    /// Parse `ps_data()` within `bits_left` bits;
    /// returns the bits consumed
    /// (all of `bits_left` on error,
    /// which also disables PS until the next header).
    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    pub(crate) fn read_data(
        &mut self,
        r: &mut BitReader,
        bits_left: usize,
        slots: usize,
    ) -> usize {
        self.slots = slots;
        let start = r.position();
        match self.read_data_inner(r) {
            Ok(true) if r.position() - start <= bits_left => return r.position() - start,
            _ => {
                self.start = false;
                self.iid_par = [[0; MAX_PAR]; MAX_ENV];
                self.icc_par = [[0; MAX_PAR]; MAX_ENV];
                self.ipd_par = [[0; MAX_PAR]; MAX_ENV];
                self.opd_par = [[0; MAX_PAR]; MAX_ENV];
                r.set_position(start + bits_left);
                return bits_left;
            }
        }
    }

    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    fn read_data_inner(
        &mut self,
        r: &mut BitReader,
    ) -> Result<bool> {
        let bk = books();
        let header = r.read_bool()?;
        if header {
            self.enable_iid = r.read_bool()?;
            if self.enable_iid {
                let mode = r.read_bits(3)? as usize;
                if mode > 5 {
                    return Ok(false);
                }
                self.nr_iid_par = NR_IIDICC_PAR[mode];
                self.iid_quant = usize::from(mode > 2);
                self.nr_ipdopd_par = NR_IPDOPD_PAR[mode];
            }
            self.enable_icc = r.read_bool()?;
            if self.enable_icc {
                self.icc_mode = r.read_bits(3)? as usize;
                if self.icc_mode > 5 {
                    return Ok(false);
                }
                self.nr_icc_par = NR_IIDICC_PAR[self.icc_mode];
            }
            self.enable_ext = r.read_bool()?;
        }
        let frame_class = r.read_bool()?;
        self.num_env_old = self.num_env;
        self.num_env = NUM_ENV_TAB[usize::from(frame_class)][r.read_bits(2)? as usize];
        self.border_position[0] = -1;
        if frame_class {
            for e in 1..=self.num_env {
                self.border_position[e] = r.read_i32(5)?;
                if self.border_position[e] < self.border_position[e - 1] {
                    return Ok(false);
                }
            }
        } else {
            let log2 = [0, 0, 1, 1, 2][self.num_env];
            for e in 1..=self.num_env {
                self.border_position[e] = sx32((e * self.slots) >> log2) - 1;
            }
        }
        if self.enable_iid {
            for e in 0..self.num_env {
                let dt = r.read_bool()?;
                let q = self.iid_quant;
                let book = if dt { &bk.iid_dt[q] } else { &bk.iid_df[q] };
                if !self.read_par(r, Par::Iid, book, e, dt)? {
                    return Ok(false);
                }
            }
        } else {
            self.iid_par = [[0; MAX_PAR]; MAX_ENV];
        }
        if self.enable_icc {
            for e in 0..self.num_env {
                let dt = r.read_bool()?;
                let book = if dt { &bk.icc_dt } else { &bk.icc_df };
                if !self.read_par(r, Par::Icc, book, e, dt)? {
                    return Ok(false);
                }
            }
        } else {
            self.icc_par = [[0; MAX_PAR]; MAX_ENV];
        }
        if self.enable_ext {
            let mut cnt = i64::from(r.read_bits(4)?);
            if cnt == 15 {
                cnt += i64::from(r.read_bits(8)?);
            }
            cnt *= 8;
            while cnt > 7 {
                let id = r.read_bits(2)?;
                cnt -= 2 + sx64(self.read_extension(r, id)?);
            }
            if cnt < 0 {
                return Ok(false);
            }
            r.skip(ux(cnt))?;
        }

        // A last border before the frame end gets a repeated envelope.
        let n = self.num_env;
        if n == 0 || self.border_position[n] < sx32(self.slots) - 1 {
            let source = if n > 0 {
                sx64(n) - 1
            } else {
                sx64(self.num_env_old) - 1
            };
            if source >= 0 && ux(source) != n {
                let s = ux(source);
                if self.enable_iid {
                    self.iid_par[n] = self.iid_par[s];
                }
                if self.enable_icc {
                    self.icc_par[n] = self.icc_par[s];
                }
                if self.enable_ipdopd {
                    self.ipd_par[n] = self.ipd_par[s];
                    self.opd_par[n] = self.opd_par[s];
                }
            }
            let limit = 7 + 8 * sx32(self.iid_quant);
            if self.enable_iid {
                for &v in &self.iid_par[n][..self.nr_iid_par] {
                    if i32::from(v).abs() > limit {
                        return Ok(false);
                    }
                }
            }
            // (The reference bounds this check by the IID band count.)
            if self.enable_icc {
                for &v in &self.icc_par[n][..self.nr_iid_par] {
                    if !(0..=7).contains(&v) {
                        return Ok(false);
                    }
                }
            }
            self.num_env += 1;
            self.border_position[self.num_env] = sx32(self.slots) - 1;
        }

        self.is34bands_old = self.is34bands;
        if self.enable_iid || self.enable_icc {
            self.is34bands = (self.enable_iid && self.nr_iid_par == 34)
                || (self.enable_icc && self.nr_icc_par == 34);
        }
        if !self.enable_ipdopd {
            self.ipd_par = [[0; MAX_PAR]; MAX_ENV];
            self.opd_par = [[0; MAX_PAR]; MAX_ENV];
        }
        if header {
            self.start = true;
        }
        return Ok(true);
    }
}
