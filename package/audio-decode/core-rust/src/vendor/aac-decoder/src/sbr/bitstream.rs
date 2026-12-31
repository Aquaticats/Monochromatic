// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! The syntax of `sbr_extension_data()` (ISO/IEC 14496-3,
//! 4.4.2.8,
//! Tables
//! 4.67 to 4.79) for AAC that is not scalable:
//! its `sbr_header()`,
//! and the
//! `sbr_data()` of a single channel element or a channel pair element,
//! with
//! the time/frequency grid that `sbr_grid()` describes (4.6.18.3.3).

use std::ops::Range;

use super::frequency::{BandParameters, BandTables};
use super::tables::{
    Codebook, F_ENV_1_5DB, F_ENV_3_0DB, F_ENV_BAL_1_5DB, F_ENV_BAL_3_0DB, F_NOISE_3_0DB,
    F_NOISE_BAL_3_0DB, T_ENV_1_5DB, T_ENV_3_0DB, T_ENV_BAL_1_5DB, T_ENV_BAL_3_0DB, T_NOISE_3_0DB,
    T_NOISE_BAL_3_0DB,
};
use crate::Error;
use crate::bitstream::BitReader;

/// `numTimeSlots` of a frame of 1024 samples (4.6.18.2.6).
pub const TIME_SLOTS: usize = 16;

/// The most envelopes of a frame,
/// `LE` (4.6.18.3.6).
pub const MAX_ENVELOPES: usize = 5;

/// The most noise floors of a frame,
/// `LQ` (Table 4.74).
pub const MAX_NOISE_FLOORS: usize = 2;

/// The most noise floor bands,
/// `NQ` (4.6.18.3.6).
pub const MAX_NOISE_BANDS: usize = 5;

/// The most bands of an envelope,
/// `NHigh`:
/// no more than the subbands that
/// the master table may span (4.6.18.3.6).
pub const MAX_ENVELOPE_BANDS: usize = 48;

/// `bs_extension_id` of parametric stereo (Table 4.118).
pub const EXTENSION_ID_PS: u32 = 2;

/// `bs_extension_id` of the SBR enhancements,
/// eSBR (Table 4.118).
pub const EXTENSION_ID_ESBR: u32 = 3;

/// The fields of an `sbr_header()` (Table 4.68),
/// those of
/// `bs_header_extra_1` and `bs_header_extra_2` at their defaults where it
/// does not send them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Header {
    /// `bs_amp_res`:
    /// envelopes in steps of 3.0 dB where set,
    /// 1.5 dB where
    /// not (Table 4.110).
    pub amp_res: bool,
    pub bands: BandParameters,
    pub limiter_bands: u8,
    pub limiter_gains: u8,
    pub interpol_freq: bool,
    pub smoothing_mode: bool,
}

impl Header {
    /// Reads `sbr_header()`.
    pub fn read(r: &mut BitReader<'_>) -> Result<Self, Error> {
        let amp_res = r.read_bool()?;
        let start_freq = r.read(4)? as u8;
        let stop_freq = r.read(4)? as u8;
        let xover_band = r.read(3)? as u8;
        r.skip(2)?; // bs_reserved
        let extra_1 = r.read_bool()?;
        let extra_2 = r.read_bool()?;
        // "If this bit is not set the default values for the underlying
        // data elements shall be used disregarded any previous value."
        let mut bands = BandParameters {
            start_freq,
            stop_freq,
            freq_scale: BandParameters::DEFAULT_FREQ_SCALE,
            alter_scale: BandParameters::DEFAULT_ALTER_SCALE,
            xover_band,
            noise_bands: BandParameters::DEFAULT_NOISE_BANDS,
        };
        if extra_1 {
            bands.freq_scale = r.read(2)? as u8;
            bands.alter_scale = r.read_bool()?;
            bands.noise_bands = r.read(2)? as u8;
        }
        // The defaults of Tables 4.114 to 4.117.
        let mut header = Self {
            amp_res,
            bands,
            limiter_bands: 2,
            limiter_gains: 2,
            interpol_freq: true,
            smoothing_mode: true,
        };
        if extra_2 {
            header.limiter_bands = r.read(2)? as u8;
            header.limiter_gains = r.read(2)? as u8;
            header.interpol_freq = r.read_bool()?;
            header.smoothing_mode = r.read_bool()?;
        }
        Ok(header)
    }
}

/// `bs_frame_class` (Table 4.120).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FrameClass {
    #[default]
    FixFix,
    FixVar,
    VarFix,
    VarVar,
}

/// The time/frequency grid of a channel's frame (4.6.18.3.3),
/// in time
/// slots.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Grid {
    pub class: FrameClass,
    /// `LE`,
    /// `bs_num_env`.
    pub envelopes: usize,
    /// `tE`,
    /// the borders of the envelopes:
    /// `envelopes + 1` of them.
    pub t_e: [usize; MAX_ENVELOPES + 1],
    /// `r`,
    /// `bs_freq_res`:
    /// each envelope's frequency resolution,
    /// high where
    /// set.
    pub freq_res: [bool; MAX_ENVELOPES],
    /// `LQ`,
    /// `bs_num_noise`.
    pub noise_floors: usize,
    /// `tQ`,
    /// the borders of the noise floors:
    /// `noise_floors + 1` of them.
    pub t_q: [usize; MAX_NOISE_FLOORS + 1],
    /// `lA` (Table 4.195): the envelope at which a transient starts, from
    /// -1, none, to `envelopes`.
    pub l_a: i32,
}

impl Grid {
    /// Reads `sbr_grid()`,
    /// and gives the grid and whether it is of one
    /// envelope of class FIXFIX,
    /// which sets `bs_amp_res` to 0.
    fn read(r: &mut BitReader<'_>) -> Result<(Self, bool), Error> {
        let mut grid = Self::default();
        let mut rel_0 = [0; 3];
        let mut rel_1 = [0; 3];
        let (mut num_rel_0, mut num_rel_1) = (0, 0);
        let (mut var_bord_0, mut var_bord_1) = (0, 0);
        let rel = |r: &mut BitReader<'_>, rel: &mut [usize], n: usize| -> Result<(), Error> {
            for rel in &mut rel[..n] {
                *rel = 2 * r.read(2)? as usize + 2; // bs_rel_bord
            }
            Ok(())
        };
        let ptr_bits = |envelopes: usize| usize::BITS - envelopes.leading_zeros();
        let pointer;
        grid.class = match r.read(2)? {
            0 => FrameClass::FixFix,
            1 => FrameClass::FixVar,
            2 => FrameClass::VarFix,
            _ => FrameClass::VarVar,
        };
        match grid.class {
            FrameClass::FixFix => {
                grid.envelopes = 1 << r.read(2)?;
                if grid.envelopes > 4 {
                    return Err(Error::invalid(
                        "an sbr_grid() of FIXFIX of more than 4 envelopes",
                    ));
                }
                let freq_res = r.read_bool()?;
                grid.freq_res = [freq_res; MAX_ENVELOPES];
                pointer = 0;
            }
            FrameClass::FixVar | FrameClass::VarFix => {
                let var_bord = r.read(2)? as usize;
                let num_rel = r.read(2)? as usize;
                grid.envelopes = num_rel + 1;
                if grid.class == FrameClass::FixVar {
                    (var_bord_1, num_rel_1) = (var_bord, num_rel);
                    rel(r, &mut rel_1, num_rel)?;
                } else {
                    (var_bord_0, num_rel_0) = (var_bord, num_rel);
                    rel(r, &mut rel_0, num_rel)?;
                }
                pointer = r.read(ptr_bits(grid.envelopes))? as usize;
                for env in 0..grid.envelopes {
                    // FIXVAR sends the resolutions from the last envelope.
                    let env = match grid.class {
                        FrameClass::FixVar => grid.envelopes - 1 - env,
                        _ => env,
                    };
                    grid.freq_res[env] = r.read_bool()?;
                }
            }
            FrameClass::VarVar => {
                var_bord_0 = r.read(2)? as usize;
                var_bord_1 = r.read(2)? as usize;
                num_rel_0 = r.read(2)? as usize;
                num_rel_1 = r.read(2)? as usize;
                grid.envelopes = num_rel_0 + num_rel_1 + 1;
                if grid.envelopes > MAX_ENVELOPES {
                    return Err(Error::invalid(
                        "an sbr_grid() of VARVAR of more than 5 envelopes",
                    ));
                }
                rel(r, &mut rel_0, num_rel_0)?;
                rel(r, &mut rel_1, num_rel_1)?;
                pointer = r.read(ptr_bits(grid.envelopes))? as usize;
                for freq_res in &mut grid.freq_res[..grid.envelopes] {
                    *freq_res = r.read_bool()?;
                }
            }
        }
        let le = grid.envelopes;
        // absBordLead, absBordTrail, and the relative borders of each.
        let (lead, trail, rel_lead, n_rel_lead, rel_trail, n_rel_trail) = match grid.class {
            FrameClass::FixFix => {
                let rel = TIME_SLOTS / le; // NINT(numTimeSlots / LE), exact
                (0, TIME_SLOTS, [rel; 3], le - 1, rel_1, 0)
            }
            FrameClass::FixVar => (0, var_bord_1 + TIME_SLOTS, rel_0, 0, rel_1, num_rel_1),
            FrameClass::VarFix => (var_bord_0, TIME_SLOTS, rel_0, num_rel_0, rel_1, 0),
            FrameClass::VarVar => (
                var_bord_0,
                var_bord_1 + TIME_SLOTS,
                rel_0,
                num_rel_0,
                rel_1,
                num_rel_1,
            ),
        };
        grid.t_e[0] = lead;
        grid.t_e[le] = trail;
        for l in 1..le {
            grid.t_e[l] = if l <= n_rel_lead {
                lead + rel_lead[..l].iter().sum::<usize>()
            } else {
                // absBordTrail less relBordTrail(0) to relBordTrail(LE - l - 1),
                // with none below zero, which the check below refuses.
                let back: usize = rel_trail[..(le - l).min(n_rel_trail)].iter().sum();
                trail.saturating_sub(back)
            };
        }
        // Spec gap: the standard does not require the borders to increase,
        // but an envelope of no time slots has no energy to estimate
        // (4.6.18.7.3), and a grid whose borders do not increase is taken
        // as invalid.
        if grid.t_e[..=le].windows(2).any(|w| w[0] >= w[1]) {
            return Err(Error::invalid(
                "an sbr_grid() whose borders do not increase",
            ));
        }
        grid.noise_floors = if le > 1 { 2 } else { 1 };
        grid.t_q[0] = grid.t_e[0];
        if le == 1 {
            grid.t_q[1] = grid.t_e[1];
        } else {
            // middleBorder (Table 4.193).
            let middle = match (grid.class, pointer) {
                (FrameClass::FixFix, _) => Some(le / 2),
                (FrameClass::VarFix, 0) => Some(1),
                (FrameClass::VarFix, 1) => Some(le - 1),
                (FrameClass::VarFix, p) => Some(p - 1),
                (_, 0 | 1) => Some(le - 1),
                (_, p) => (le + 1).checked_sub(p),
            };
            // Spec gap: a bs_pointer that ptr_bits can send may give a
            // middle border beyond the frame's borders, which the standard
            // does not exclude; such a grid is taken as invalid. One at the
            // frame's first or last border leaves a noise floor of no time
            // slots, which holds no envelope.
            let Some(middle) = middle.filter(|&m| m <= le) else {
                return Err(Error::invalid(
                    "an sbr_grid() whose bs_pointer is beyond its envelopes",
                ));
            };
            grid.t_q[1] = grid.t_e[middle];
            grid.t_q[2] = grid.t_e[le];
        }
        // lA (Table 4.195).
        grid.l_a = match (grid.class, pointer) {
            (FrameClass::FixVar | FrameClass::VarVar, 1..) => le as i32 + 1 - pointer as i32,
            (FrameClass::VarFix, 2..) => pointer as i32 - 1,
            _ => -1,
        };
        Ok((grid, grid.class == FrameClass::FixFix && le == 1))
    }

    /// The frequency resolution of envelope `l`,
    /// `r(l)`.
    pub fn high(&self, l: usize) -> bool {
        self.freq_res[l]
    }
}

/// The data of one channel of an `sbr_data()`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelData {
    pub grid: Grid,
    /// `bs_amp_res` of the channel's envelopes:
    /// the header's,
    /// or 0 where
    /// its grid is of one envelope of class FIXFIX.
    pub amp_res: bool,
    /// `bs_df_env`:
    /// whether each envelope is delta coded in time.
    pub df_env: [bool; MAX_ENVELOPES],
    /// `bs_df_noise`:
    /// whether each noise floor is delta coded in time.
    pub df_noise: [bool; MAX_NOISE_FLOORS],
    /// `bs_invf_mode` of each noise floor band.
    pub invf_mode: [u8; MAX_NOISE_BANDS],
    /// `bs_data_env`,
    /// `EDelta`,
    /// of each band of each envelope.
    pub env: [[i32; MAX_ENVELOPE_BANDS]; MAX_ENVELOPES],
    /// `bs_data_noise`,
    /// `QDelta`,
    /// of each band of each noise floor.
    pub noise: [[i32; MAX_NOISE_BANDS]; MAX_NOISE_FLOORS],
    /// `bs_add_harmonic` of each band of high frequency resolution,
    /// all
    /// clear where `bs_add_harmonic_flag` is.
    pub add_harmonic: [bool; MAX_ENVELOPE_BANDS],
}

impl Default for ChannelData {
    fn default() -> Self {
        Self {
            grid: Grid::default(),
            amp_res: false,
            df_env: [false; MAX_ENVELOPES],
            df_noise: [false; MAX_NOISE_FLOORS],
            invf_mode: [0; MAX_NOISE_BANDS],
            env: [[0; MAX_ENVELOPE_BANDS]; MAX_ENVELOPES],
            noise: [[0; MAX_NOISE_BANDS]; MAX_NOISE_FLOORS],
            add_harmonic: [false; MAX_ENVELOPE_BANDS],
        }
    }
}

impl ChannelData {
    /// Reads `sbr_dtdf()`.
    fn read_dtdf(&mut self, r: &mut BitReader<'_>) -> Result<(), Error> {
        for df in &mut self.df_env[..self.grid.envelopes] {
            *df = r.read_bool()?;
        }
        for df in &mut self.df_noise[..self.grid.noise_floors] {
            *df = r.read_bool()?;
        }
        Ok(())
    }

    /// Reads `sbr_invf()`.
    fn read_invf(&mut self, r: &mut BitReader<'_>, tables: &BandTables) -> Result<(), Error> {
        for mode in &mut self.invf_mode[..tables.n_q()] {
            *mode = r.read(2)? as u8;
        }
        Ok(())
    }

    /// Reads `sbr_envelope()`,
    /// of the balance of a coupled pair where
    /// `balance`.
    fn read_envelope(
        &mut self,
        r: &mut BitReader<'_>,
        tables: &BandTables,
        balance: bool,
    ) -> Result<(), Error> {
        let (t_huff, f_huff, start_bits): (&Codebook, &Codebook, u32) =
            match (balance, self.amp_res) {
                (true, true) => (&T_ENV_BAL_3_0DB, &F_ENV_BAL_3_0DB, 5),
                (true, false) => (&T_ENV_BAL_1_5DB, &F_ENV_BAL_1_5DB, 6),
                (false, true) => (&T_ENV_3_0DB, &F_ENV_3_0DB, 6),
                (false, false) => (&T_ENV_1_5DB, &F_ENV_1_5DB, 7),
            };
        for env in 0..self.grid.envelopes {
            let bands = tables.envelope(self.grid.high(env)).len() - 1;
            let values = &mut self.env[env][..bands];
            if self.df_env[env] {
                for value in values {
                    *value = t_huff.read(r)?;
                }
            } else {
                // bs_env_start_value_balance or bs_env_start_value_level.
                values[0] = r.read(start_bits)? as i32;
                for value in &mut values[1..] {
                    *value = f_huff.read(r)?;
                }
            }
        }
        Ok(())
    }

    /// Reads `sbr_noise()`,
    /// of the balance of a coupled pair where
    /// `balance`.
    fn read_noise(
        &mut self,
        r: &mut BitReader<'_>,
        tables: &BandTables,
        balance: bool,
    ) -> Result<(), Error> {
        let (t_huff, f_huff): (&Codebook, &Codebook) = match balance {
            true => (&T_NOISE_BAL_3_0DB, F_NOISE_BAL_3_0DB),
            false => (&T_NOISE_3_0DB, F_NOISE_3_0DB),
        };
        for noise in 0..self.grid.noise_floors {
            let values = &mut self.noise[noise][..tables.n_q()];
            if self.df_noise[noise] {
                for value in values {
                    *value = t_huff.read(r)?;
                }
            } else {
                // bs_noise_start_value_balance or bs_noise_start_value_level.
                values[0] = r.read(5)? as i32;
                for value in &mut values[1..] {
                    *value = f_huff.read(r)?;
                }
            }
        }
        Ok(())
    }

    /// Reads `sbr_sinusoidal_coding()` after its `bs_add_harmonic_flag`.
    fn read_sinusoids(&mut self, r: &mut BitReader<'_>, tables: &BandTables) -> Result<(), Error> {
        if r.read_bool()? {
            for add in &mut self.add_harmonic[..tables.n_high()] {
                *add = r.read_bool()?;
            }
        }
        Ok(())
    }
}

/// The `sbr_data()` of an element.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ElementData {
    /// `bs_coupling` of a pair:
    /// the first channel's envelopes and noise
    /// floors are the pair's levels,
    /// the second's their balance.
    pub coupling: bool,
    /// The data of each channel:
    /// one,
    /// or two of a pair.
    pub channels: Vec<ChannelData>,
    /// The bits of the `ps_data()` of an `sbr_extension()` of parametric
    /// stereo,
    /// to the end of the extended data,
    /// if one is sent.
    pub ps: Option<Range<usize>>,
}

impl ElementData {
    /// Reads `sbr_data()` of a single channel element,
    /// or of a channel
    /// pair element where `pair`,
    /// with the tables and `bs_amp_res` of the
    /// header in force.
    pub fn read(
        r: &mut BitReader<'_>,
        tables: &BandTables,
        amp_res: bool,
        pair: bool,
    ) -> Result<Self, Error> {
        // bs_data_extra, and bs_reserved.
        if r.read_bool()? {
            r.skip(if pair { 8 } else { 4 })?;
        }
        let coupling = pair && r.read_bool()?;
        let channels = if pair { 2 } else { 1 };
        let mut data = vec![ChannelData::default(); channels];
        // Spec reading: sbr_grid(ch) sets bs_amp_res, the argument of the
        // sbr_envelope()s, to 0 for a grid of one envelope of class FIXFIX.
        // It is taken to hold for the envelopes of that grid's channel
        // alone, and for one frame: a pair whose grids are not coupled
        // reads both before either's envelopes, and the second channel's,
        // of more envelopes, keeps the header's bs_amp_res. Settled by
        // decoding with the reference waveforms of ISO/IEC 14496-26: the
        // al_sbr_sr sequences send such pairs, which read as the rest of
        // their payloads only so; the test is
        // `sbr_sequences_decode_to_their_reference_waveforms`.
        if coupling {
            let (grid, one) = Grid::read(r)?;
            // "If coupling mode is used ... the time-grids tE and tQ are the
            // same for both channels" (4.6.18.3.5).
            for channel in &mut data {
                channel.grid = grid;
                channel.amp_res = amp_res && !one;
            }
            data[0].read_dtdf(r)?;
            data[1].read_dtdf(r)?;
            data[0].read_invf(r, tables)?;
            // Spec gap: a coupled pair sends one sbr_invf(), and the
            // standard does not say which inverse filtering the second
            // channel takes. It takes the first's.
            data[1].invf_mode = data[0].invf_mode;
            data[0].read_envelope(r, tables, false)?;
            data[0].read_noise(r, tables, false)?;
            data[1].read_envelope(r, tables, true)?;
            data[1].read_noise(r, tables, true)?;
        } else {
            for channel in &mut data {
                let (grid, one) = Grid::read(r)?;
                channel.grid = grid;
                channel.amp_res = amp_res && !one;
            }
            for channel in &mut data {
                channel.read_dtdf(r)?;
            }
            for channel in &mut data {
                channel.read_invf(r, tables)?;
            }
            for channel in &mut data {
                channel.read_envelope(r, tables, false)?;
            }
            for channel in &mut data {
                channel.read_noise(r, tables, false)?;
            }
        }
        for channel in &mut data {
            channel.read_sinusoids(r, tables)?;
        }
        let mut ps = None;
        if r.read_bool()? {
            // bs_extended_data
            let mut cnt = r.read(4)? as usize; // bs_extension_size
            if cnt == 15 {
                cnt += r.read(8)? as usize; // bs_esc_count
            }
            let end = r.position() + 8 * cnt;
            if 8 * cnt > r.remaining() {
                return Err(Error::Truncated);
            }
            // Spec reading: each sbr_extension() but those of parametric
            // stereo and of eSBR (Table 8.A.1) is bs_fill_bits to the end of
            // the extended data. That of parametric stereo is read where it
            // is decoded, and only the first, as "only one SBR bitstream
            // element of type EXTENSION_ID_PS may be present" (ISO/IEC
            // 14496-26, 7.18.1.3); what follows it is left alone. eSBR,
            // which this decoder does not decode, is read past, so that the
            // frame decodes as the SBR of 4.6.18 alone, as with no
            // esbr_data() (ISO/IEC 14496-26, 7.17.2.1).
            while end.saturating_sub(r.position()) > 7 {
                match r.read(2)? {
                    EXTENSION_ID_PS if !pair => {
                        ps = Some(r.position()..end);
                        break;
                    }
                    EXTENSION_ID_ESBR if !pair => skip_esbr(r)?,
                    _ => break,
                }
            }
            if r.position() > end {
                return Err(Error::invalid(
                    "an esbr_data() longer than its sbr_extension()",
                ));
            }
            r.skip(end - r.position())?;
        }
        Ok(Self {
            coupling,
            channels: data,
            ps,
        })
    }
}

/// Reads past the `esbr_data(ID_SCE, 0)` of a single channel element
/// (Annex 8.A.2,
/// Table 8.A.2).
fn skip_esbr(r: &mut BitReader<'_>) -> Result<(), Error> {
    r.read_bool()?; // bs_sbr_preprocessing
    let mut bits = 2;
    if !r.read_bool()? {
        // sbrPatchingMode[0] 0: sbrOversamplingFlag[0], and
        // sbrPitchInBinsFlag[0] with sbrPitchInBins[0].
        r.read_bool()?;
        bits += 2;
        if r.read_bool()? {
            r.skip(7)?;
            bits += 7;
        }
    }
    // esbr_fill_bits, to 6 bits.
    r.skip(6usize.saturating_sub(bits))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program_config::tests::bytes;

    /// Reads a grid of `digits`.
    fn grid(digits: &str) -> Result<(Grid, bool), Error> {
        Grid::read(&mut BitReader::new(&bytes(digits)))
    }

    #[test]
    fn fixfix_grids_divide_the_frame_evenly() {
        // Two envelopes of high resolution.
        let (g, one) = grid("00 01 1").unwrap();
        assert!(!one);
        assert_eq!((g.envelopes, &g.t_e[..3]), (2, &[0, 8, 16][..]));
        assert_eq!((g.noise_floors, &g.t_q[..3]), (2, &[0, 8, 16][..]));
        assert!(g.high(0) && g.high(1));
        assert_eq!(g.l_a, -1);
        // One envelope sets bs_amp_res to 0.
        let (g, one) = grid("00 00 0").unwrap();
        assert!(one);
        assert_eq!((&g.t_e[..2], &g.t_q[..2]), (&[0, 16][..], &[0, 16][..]));
        // Eight envelopes are more than allowed.
        assert!(grid("00 11 0").is_err());
    }

    #[test]
    fn variable_borders_count_from_their_ends() {
        // FIXVAR: bs_var_bord_1 2, two relative borders of 4 and 2 back
        // from 18, bs_pointer 1 of 2 bits, resolutions sent from the last.
        let (g, _) = grid("01 10 10 01 00 01 1 0 1").unwrap();
        assert_eq!(&g.t_e[..4], &[0, 12, 14, 18]);
        assert_eq!(&g.freq_res[..3], &[true, false, true]);
        // middleBorder LE - 1, lA LE + 1 - bs_pointer.
        assert_eq!(&g.t_q[..3], &[0, 14, 18]);
        assert_eq!(g.l_a, 3);
        // VARFIX: bs_var_bord_0 1, one relative border of 6 from 1,
        // bs_pointer 2: middleBorder and lA bs_pointer - 1.
        let (g, _) = grid("10 01 01 10 10 0 1").unwrap();
        assert_eq!(&g.t_e[..3], &[1, 7, 16]);
        assert_eq!(&g.t_q[..3], &[1, 7, 16]);
        assert_eq!(g.l_a, 1);
        // VARVAR: from 3 by 2, and back from 17 by 4.
        let (g, _) = grid("11 11 01 01 01 00 01 00 1 1 1").unwrap();
        assert_eq!(&g.t_e[..4], &[3, 5, 13, 17]);
        assert_eq!(g.l_a, -1);
        // A pointer to the last border leaves the second noise floor empty.
        let (g, _) = grid("10 01 01 10 11 0 1").unwrap();
        assert_eq!(&g.t_q[..3], &[1, 16, 16]);
        // Borders that do not increase, and a pointer beyond the envelopes:
        // VARFIX of 4 envelopes from 0 by 2, bs_pointer 7 of 3 bits.
        assert!(grid("11 11 01 10 00 11 11 01 1 1 1").is_err());
        assert!(grid("10 00 11 00 00 00 111 1111").is_err());
    }
}
