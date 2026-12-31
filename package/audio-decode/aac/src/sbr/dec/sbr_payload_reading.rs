//! Reading the SBR extension payload:
//! header,
//! data elements and the PS hook.
use super::state::{
    SbrChannelState,
    Spectrum,
};
use super::syntax_bounded_numbers::{
    sx64,
    ux,
};
use crate::Result;
use crate::bits::BitReader;
use crate::decode::layout::{
    TYPE_CCE,
    TYPE_CPE,
    TYPE_SCE,
};

impl SbrChannelState {
    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    fn read_header(
        &mut self,
        r: &mut BitReader,
    ) -> Result<()> {
        self.start = true;
        self.ready_for_dequant = false;
        let old = self.spectrum;
        let old_lim = self.bs_limiter_bands;
        self.bs_amp_res_header = r.read_bool()?;
        let mut sp = Spectrum {
            start_freq: r.read_i32(4)?,
            stop_freq: r.read_i32(4)?,
            xover_band: r.read_i32(3)?,
            ..old
        };
        r.skip(2)?;
        let extra1 = r.read_bool()?;
        let extra2 = r.read_bool()?;
        if extra1 {
            sp.freq_scale = r.read_i32(2)?;
            sp.alter_scale = r.read_i32(1)?;
            sp.noise_bands = r.read_i32(2)?;
        } else {
            sp.freq_scale = 2;
            sp.alter_scale = 1;
            sp.noise_bands = 2;
        }
        self.spectrum = sp;
        if sp != old {
            self.reset = true;
        }
        if extra2 {
            self.bs_limiter_bands = r.read_i32(2)?;
            self.bs_limiter_gains = r.read_bits(2)? as usize;
            self.bs_interpol_freq = r.read_bool()?;
            self.bs_smoothing_mode = r.read_bool()?;
        } else {
            self.bs_limiter_bands = 2;
            self.bs_limiter_gains = 2;
            self.bs_interpol_freq = true;
            self.bs_smoothing_mode = true;
        }
        if self.bs_limiter_bands != old_lim && !self.reset {
            self.make_f_tablelim();
        }
        return Ok(());
    }
    /// `sbr_data()`;
    /// Ok(false) = invalid data (SBR turns off).
    #[warn(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        clippy::cast_possible_wrap
    )]
    fn read_data(
        &mut self,
        r: &mut BitReader,
        id_aac: u8,
        nts: usize,
        ps_allowed: bool,
    ) -> Result<bool> {
        self.id_aac = id_aac;
        self.ready_for_dequant = true;
        if id_aac == TYPE_SCE || id_aac == TYPE_CCE {
            if r.read_bool()? {
                r.skip(4)?; // bs_reserved
            }
            if !self.read_grid(r, 0, nts)? {
                return Ok(false);
            }
            self.read_dtdf(r, 0)?;
            self.read_invf(r, 0)?;
            if !self.read_envelope(r, 0)? || !self.read_noise(r, 0)? {
                return Ok(false);
            }
            self.read_harmonics(r, 0)?;
        } else if id_aac == TYPE_CPE {
            if r.read_bool()? {
                r.skip(8)?; // bs_reserved
            }
            self.bs_coupling = r.read_bool()?;
            if self.bs_coupling {
                if !self.read_grid(r, 0, nts)? {
                    return Ok(false);
                }
                self.copy_grid();
                self.read_dtdf(r, 0)?;
                self.read_dtdf(r, 1)?;
                self.read_invf(r, 0)?;
                self.data[1].bs_invf_mode[1] = self.data[1].bs_invf_mode[0];
                self.data[1].bs_invf_mode[0] = self.data[0].bs_invf_mode[0];
                for ch in 0..2 {
                    if !self.read_envelope(r, ch)? || !self.read_noise(r, ch)? {
                        return Ok(false);
                    }
                }
            } else {
                if !self.read_grid(r, 0, nts)? || !self.read_grid(r, 1, nts)? {
                    return Ok(false);
                }
                self.read_dtdf(r, 0)?;
                self.read_dtdf(r, 1)?;
                self.read_invf(r, 0)?;
                self.read_invf(r, 1)?;
                if !self.read_envelope(r, 0)? || !self.read_envelope(r, 1)? {
                    return Ok(false);
                }
                if !self.read_noise(r, 0)? || !self.read_noise(r, 1)? {
                    return Ok(false);
                }
            }
            self.read_harmonics(r, 0)?;
            self.read_harmonics(r, 1)?;
        } else {
            return Ok(false);
        }
        if r.read_bool()? {
            // bs_extended_data: sbr_extension() elements (PS is id 2).
            let mut cnt = i64::from(r.read_bits(4)?);
            if cnt == 15 {
                cnt += i64::from(r.read_bits(8)?);
            }
            let mut bits_left = cnt * 8;
            while bits_left > 7 {
                bits_left -= 2;
                let id = r.read_bits(2)?;
                if id == 2 && ps_allowed {
                    let ps = self
                        .ps
                        .get_or_insert_with(|| return Box::new(super::super::ps::PsState::new()));
                    bits_left -= sx64(ps.read_data(r, ux(bits_left), 2 * nts));
                } else {
                    r.skip(ux(bits_left))?;
                    bits_left = 0;
                }
            }
            if bits_left > 0 {
                r.skip(ux(bits_left))?;
            }
        }
        return Ok(true);
    }

    /// `sbr_extension_data()` from a fill element payload (after its 4-bit
    /// extension type):
    /// `bits` payload bits,
    /// `crc` = `EXT_SBR_DATA_CRC`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn decode_extension(
        &mut self,
        payload: &[u8],
        bits: usize,
        crc: bool,
        id_aac: u8,
        nts: usize,
        ps_allowed: bool,
        rate: u32,
    ) -> bool {
        if self.sample_rate == 0 {
            self.sample_rate = rate;
        }
        let mut r = BitReader::new(payload);
        self.reset = false;
        let mut header = false;
        let res = (|| -> Result<bool> {
            if crc {
                r.skip(10)?; // bs_sbr_crc_bits
            }
            self.kx[0] = self.kx[1];
            self.m[0] = self.m[1];
            self.kx_and_m_pushed = true;
            header = r.read_bool()?;
            if header {
                self.read_header(&mut r)?;
            }
            if self.reset {
                self.sbr_reset();
            }
            if self.start {
                return self.read_data(&mut r, id_aac, nts, ps_allowed);
            }
            return Ok(true);
        })();
        match res {
            Ok(true) if r.position() <= bits => return header,
            _ => {
                self.turnoff();
                return false;
            }
        }
    }
}
