// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! The `individual_channel_stream()` (Table 16) and the parts it is read
//! from:
//! `ics_info()`,
//! `section_data()`,
//! `scale_factor_data()`,
//! `pulse_data()`,
//! `tns_data()` and `spectral_data()` (Tables 15 and 17 to
//! 21),
//! with the perceptual noise substitution of ISO/IEC 14496-3 (Table
//! 4.55).

use std::ops::Range;

use crate::Error;
use crate::bitstream::BitReader;
use crate::huffman::{self, SpectrumCodebook};
use crate::sampling_frequency::SamplingFrequency;
use crate::scalefactor_bands::{MAX_BANDS, swb_offsets};

/// The most windows of a window sequence:
/// the eight of an
/// `EIGHT_SHORT_SEQUENCE`.
pub const MAX_WINDOWS: usize = 8;

/// The spectral coefficients of a channel in a `raw_data_block()`:
/// those of
/// one long window,
/// or 128 of each of eight short ones.
pub const COEFFICIENTS: usize = 1024;

/// The coefficients of a short window.
const SHORT_COEFFICIENTS: usize = 128;

/// The largest magnitude of a quantized coefficient (clause 10.3).
const MAX_QUANT: i32 = 8191;

/// `NOISE_OFFSET` (ISO/IEC 14496-3,
/// clause 4.6.13.3).
const NOISE_OFFSET: i32 = 90;

/// The most TNS filters of a long window,
/// by the 2 bits of `n_filt`.
pub const MAX_TNS_FILTERS: usize = 3;

/// The most coefficients of a TNS filter,
/// by the 5 bits of `order`.
pub const MAX_TNS_ORDER: usize = 31;

/// The `window_sequence` (Table 44).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WindowSequence {
    #[default]
    OnlyLong,
    LongStart,
    EightShort,
    LongStop,
}

/// The `window_shape` of the trailing part of a window (clause 15.3.2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WindowShape {
    #[default]
    Sine,
    KaiserBessel,
}

/// An `ics_info()`:
/// the windows of a channel,
/// and the scalefactor bands it
/// codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IcsInfo {
    pub window_sequence: WindowSequence,
    pub window_shape: WindowShape,
    /// `max_sfb`:
    /// the scalefactor bands of each group that the channel
    /// codes,
    /// at most `num_swb`.
    pub max_sfb: usize,
    /// `window_group_length[g]` of each group,
    /// `num_window_groups` of them.
    group_lengths: [u8; MAX_WINDOWS],
    num_window_groups: usize,
}

impl Default for IcsInfo {
    /// An `ONLY_LONG_SEQUENCE` of the sine window,
    /// coding no band.
    fn default() -> Self {
        Self {
            window_sequence: WindowSequence::OnlyLong,
            window_shape: WindowShape::Sine,
            max_sfb: 0,
            group_lengths: [1, 0, 0, 0, 0, 0, 0, 0],
            num_window_groups: 1,
        }
    }
}

impl IcsInfo {
    /// Reads an `ics_info()` (Table 15) at the scalefactor bands of
    /// `frequency`.
    pub fn read(r: &mut BitReader<'_>, frequency: SamplingFrequency) -> Result<Self, Error> {
        if r.read_bool()? {
            // "Shall be '0'" (clause 8.3.1.1).
            return Err(Error::invalid("ics_reserved_bit"));
        }
        let window_sequence = match r.read(2)? {
            0 => WindowSequence::OnlyLong,
            1 => WindowSequence::LongStart,
            2 => WindowSequence::EightShort,
            _ => WindowSequence::LongStop,
        };
        let window_shape = match r.read_bool()? {
            false => WindowShape::Sine,
            true => WindowShape::KaiserBessel,
        };
        let mut info = Self {
            window_sequence,
            window_shape,
            ..Self::default()
        };
        if window_sequence == WindowSequence::EightShort {
            info.max_sfb = r.read(4)? as usize;
            let scale_factor_grouping = r.read(7)?;
            // Clause 8.3.4: each window after the first joins the group
            // before it where its bit, from bit 6 down, is set.
            for i in 0..MAX_WINDOWS - 1 {
                if scale_factor_grouping & (1 << (6 - i)) == 0 {
                    info.num_window_groups += 1;
                    info.group_lengths[info.num_window_groups - 1] = 1;
                } else {
                    info.group_lengths[info.num_window_groups - 1] += 1;
                }
            }
        } else {
            info.max_sfb = r.read(6)? as usize;
            if r.read_bool()? {
                // predictor_data_present: "In the low complexity profile,
                // prediction, and gain control tool are not permitted"
                // (clause 7.1.2); in ISO/IEC 14496-3 it would start the
                // long term prediction of AAC LTP (Table 4.7).
                return Err(Error::invalid("predictor_data_present in AAC LC"));
            }
        }
        // Spec reading: the standard bounds max_sfb only by the width of
        // its field, 6 bits for a long window and 4 for short ones (Table
        // 15), which would let it pass num_swb. But a decoder reads
        // swb_offset[max_sfb] (clause 8.3.4), which the tables give only up
        // to num_swb, so max_sfb is taken to be at most num_swb.
        if info.max_sfb > info.swb_offsets(frequency).len() - 1 {
            return Err(Error::invalid("a max_sfb above num_swb"));
        }
        Ok(info)
    }

    /// Whether the window sequence is an `EIGHT_SHORT_SEQUENCE`.
    pub fn is_short(&self) -> bool {
        self.window_sequence == WindowSequence::EightShort
    }

    /// `num_windows`:
    /// 8 short windows,
    /// or 1 long one.
    pub fn num_windows(&self) -> usize {
        if self.is_short() { MAX_WINDOWS } else { 1 }
    }

    /// `window_group_length[g]` of each window group,
    /// in order.
    pub fn group_lengths(&self) -> &[u8] {
        &self.group_lengths[..self.num_window_groups]
    }

    /// `swb_offset[]` of the windows at `frequency`,
    /// up to `num_swb`
    /// inclusive.
    pub fn swb_offsets(&self, frequency: SamplingFrequency) -> &'static [u16] {
        swb_offsets(frequency, self.is_short())
    }

    /// Each scalefactor band below `max_sfb` of each window,
    /// at the bands
    /// of `frequency`:
    /// its window group `g`,
    /// its band `sfb`,
    /// and its lines
    /// among the coefficients of all the windows,
    /// in window order.
    pub fn window_bands(
        &self,
        frequency: SamplingFrequency,
    ) -> impl Iterator<Item = (usize, usize, Range<usize>)> + use<> {
        let swb_offset = self.swb_offsets(frequency);
        let window_coefficients = self.window_coefficients();
        let (max_sfb, lengths) = (self.max_sfb, self.group_lengths);
        (0..self.num_window_groups).flat_map(move |g| {
            let first: usize = lengths[..g].iter().map(|&l| usize::from(l)).sum();
            (first..first + usize::from(lengths[g])).flat_map(move |window| {
                let start = window * window_coefficients;
                (0..max_sfb).map(move |sfb| {
                    let band = usize::from(swb_offset[sfb])..usize::from(swb_offset[sfb + 1]);
                    (g, sfb, start + band.start..start + band.end)
                })
            })
        })
    }

    /// The coefficients of each window:
    /// 1024 or 128.
    pub fn window_coefficients(&self) -> usize {
        if self.is_short() {
            SHORT_COEFFICIENTS
        } else {
            COEFFICIENTS
        }
    }
}

/// A section's codebook,
/// `sect_cb` (Table 17):
/// `ZERO_HCB`,
/// a spectrum
/// Huffman codebook from 1 to `ESC_HCB` (Table 59),
/// `NOISE_HCB` (ISO/IEC
/// 14496-3,
/// clause 4.6.13.3),
/// or `INTENSITY_HCB2` or `INTENSITY_HCB`
/// (clause 12.2.3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Codebook(pub(crate) u8);

impl Codebook {
    /// `ZERO_HCB`:
    /// the band's coefficients are zero.
    pub const ZERO: Self = Self(0);
    /// `ESC_HCB`.
    pub const ESC: Self = Self(11);
    /// `NOISE_HCB`:
    /// noise takes the place of the band's coefficients.
    pub const NOISE: Self = Self(13);
    /// `INTENSITY_HCB2`:
    /// the band is coded by intensity stereo,
    /// out of
    /// phase.
    pub const INTENSITY_OUT_OF_PHASE: Self = Self(14);
    /// `INTENSITY_HCB`:
    /// the band is coded by intensity stereo,
    /// in phase.
    pub const INTENSITY: Self = Self(15);

    /// The number sent as `sect_cb`.
    pub fn number(self) -> u8 {
        self.0
    }

    /// The spectrum Huffman codebook,
    /// of codebooks 1 to `ESC_HCB`.
    pub fn spectrum(self) -> Option<&'static SpectrumCodebook> {
        huffman::spectrum(self.0)
    }

    pub fn is_intensity(self) -> bool {
        self == Self::INTENSITY || self == Self::INTENSITY_OUT_OF_PHASE
    }

    pub fn is_noise(self) -> bool {
        self == Self::NOISE
    }
}

/// The TNS filters of a window (Table 19).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TnsWindow {
    /// `n_filt`.
    pub n_filt: usize,
    /// `coef_res`:
    /// 3 bits of resolution (0) or 4 (1).
    pub coef_res: u8,
    pub filters: [TnsFilter; MAX_TNS_FILTERS],
}

/// A TNS filter of a window (Table 19).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TnsFilter {
    /// `length`:
    /// the scalefactor bands the filter covers.
    pub length: u8,
    /// `order`:
    /// the coefficients of the filter.
    pub order: usize,
    /// `direction`:
    /// whether the filter runs downward.
    pub direction: bool,
    /// `coef_compress`:
    /// whether the coefficients are sent without their
    /// most significant bit.
    pub coef_compress: bool,
    /// `coef[]`,
    /// `order` of them,
    /// as sent.
    pub coef: [u8; MAX_TNS_ORDER],
}

/// `tns_data()` (Table 19):
/// the filters of each window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tns {
    /// The filters of each of `num_windows` windows.
    pub windows: [TnsWindow; MAX_WINDOWS],
}

impl Tns {
    fn read(r: &mut BitReader<'_>, info: &IcsInfo) -> Result<Self, Error> {
        // The widths of n_filt, length and order (clause 14.2.1).
        let (n_filt_bits, length_bits, order_bits) = match info.is_short() {
            true => (1, 4, 3),
            false => (2, 6, 5),
        };
        let mut tns = Self::default();
        for window in &mut tns.windows[..info.num_windows()] {
            window.n_filt = r.read(n_filt_bits)? as usize;
            if window.n_filt > 0 {
                window.coef_res = r.read(1)? as u8;
            }
            for filter in &mut window.filters[..window.n_filt] {
                filter.length = r.read(length_bits)? as u8;
                filter.order = r.read(order_bits)? as usize;
                if filter.order > 0 {
                    filter.direction = r.read_bool()?;
                    filter.coef_compress = r.read_bool()?;
                    // coef_res_bits less coef_compress (clause 14.3): 2 to
                    // 4 bits.
                    let bits = 3 + u32::from(window.coef_res) - u32::from(filter.coef_compress);
                    for coef in &mut filter.coef[..filter.order] {
                        *coef = r.read(bits)? as u8;
                    }
                }
            }
        }
        Ok(tns)
    }
}

/// What an `individual_channel_stream()` may hold,
/// by where it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Allowed {
    /// The intensity codebooks:
    /// in the right channel of a
    /// `channel_pair_element()` with a common `ics_info()` (clause 12.2.3).
    pub intensity: bool,
}

/// An `individual_channel_stream()` (Table 16),
/// with its scalefactors and
/// spectral coefficients decoded from their Huffman codewords (clause 9).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelStream {
    pub global_gain: u8,
    pub info: IcsInfo,
    /// `sfb_cb[g][sfb]`:
    /// the codebook of each scalefactor band of each
    /// window group,
    /// `ZERO_HCB` from `max_sfb` on.
    pub band_types: [[Codebook; MAX_BANDS]; MAX_WINDOWS],
    /// Of each scalefactor band of each window group,
    /// by its codebook:
    /// the
    /// scalefactor `sf[g][sfb]` (clause 11.3.2),
    /// from 0 to 255,
    /// of a
    /// spectrum codebook;
    /// the intensity stereo position
    /// `is_position[g][sfb]` (clause 12.2.3) of an intensity codebook;
    /// the
    /// noise energy `noise_nrg[g][sfb]` (ISO/IEC 14496-3,
    /// clause 4.6.13.3)
    /// of `NOISE_HCB`;
    /// and 0 for `ZERO_HCB`.
    pub scalefactors: [[i32; MAX_BANDS]; MAX_WINDOWS],
    pub tns: Option<Tns>,
    /// `spec[w][k]` (clause 9.3):
    /// the quantized coefficients of each
    /// window,
    /// 128 of each short window in turn or the 1024 of a long one,
    /// in ascending frequency,
    /// with the pulses of `pulse_data()` restored.
    pub spectrum: [i32; COEFFICIENTS],
}

impl Default for ChannelStream {
    fn default() -> Self {
        Self {
            global_gain: 0,
            info: IcsInfo::default(),
            band_types: [[Codebook::ZERO; MAX_BANDS]; MAX_WINDOWS],
            scalefactors: [[0; MAX_BANDS]; MAX_WINDOWS],
            tns: None,
            spectrum: [0; COEFFICIENTS],
        }
    }
}

/// The pulses of `pulse_data()` (Table 21),
/// by where they are among a long
/// window's coefficients.
struct Pulses {
    count: usize,
    /// The coefficient of each pulse,
    /// and its `pulse_amp`.
    pulses: [(usize, i32); 4],
}

impl Pulses {
    fn read(r: &mut BitReader<'_>, swb_offset: &[u16]) -> Result<Self, Error> {
        let count = r.read(2)? as usize + 1; // number_pulse
        let pulse_start_sfb = r.read(6)? as usize;
        let num_swb = swb_offset.len() - 1;
        // Spec gap: clause 9.3 finds the band of each pulse among those
        // from pulse_start_sfb to num_swb, and leaves undefined a pulse
        // that none holds: one from a pulse_start_sfb of num_swb or more,
        // which has no swb_offset, or one whose offsets carry it past the
        // last band. Such a pulse restores no coefficient, and is taken as
        // invalid.
        if pulse_start_sfb >= num_swb {
            return Err(Error::invalid("a pulse_start_sfb from num_swb on"));
        }
        // Clause 9.3: each pulse_offset counts from the pulse before.
        let mut k = usize::from(swb_offset[pulse_start_sfb]);
        let mut pulses = [(0, 0); 4];
        for pulse in &mut pulses[..count] {
            k += r.read(5)? as usize; // pulse_offset
            let amp = r.read(4)? as i32; // pulse_amp
            if k >= usize::from(swb_offset[num_swb]) {
                return Err(Error::invalid("a pulse_offset past the last band"));
            }
            *pulse = (k, amp);
        }
        Ok(Self { count, pulses })
    }
}

impl ChannelStream {
    /// Reads an `individual_channel_stream()` into `self`,
    /// at the
    /// scalefactor bands of `frequency`,
    /// with the `ics_info()` `common` that
    /// a `channel_pair_element()` gives both its channels,
    /// or its own.
    pub fn read(
        &mut self,
        r: &mut BitReader<'_>,
        frequency: SamplingFrequency,
        common: Option<&IcsInfo>,
        allowed: Allowed,
    ) -> Result<(), Error> {
        self.global_gain = r.read(8)? as u8;
        self.info = match common {
            Some(info) => *info,
            None => IcsInfo::read(r, frequency)?,
        };
        self.read_section_data(r, allowed)?;
        self.read_scale_factor_data(r)?;
        let swb_offset = self.info.swb_offsets(frequency);
        let pulses = match r.read_bool()? {
            // "pulse_data_present must be 0 for an EIGHT_SHORT_SEQUENCE"
            // (clause 9.2.1).
            true if self.info.is_short() => {
                return Err(Error::invalid("pulse_data_present in short windows"));
            }
            true => Some(Pulses::read(r, swb_offset)?),
            false => None,
        };
        self.tns = match r.read_bool()? {
            true => Some(Tns::read(r, &self.info)?),
            false => None,
        };
        if r.read_bool()? {
            // gain_control_data_present: the gain control tool is "not
            // permitted" in AAC LC (clause 7.1.2).
            return Err(Error::invalid("gain_control_data_present in AAC LC"));
        }
        self.read_spectral_data(r, swb_offset)?;
        if let Some(pulses) = pulses {
            // Clause 9.3: a long window's coefficients are spec[0][k] as
            // they are x_quant[0][0][sfb][bin].
            for &(k, amp) in &pulses.pulses[..pulses.count] {
                let coefficient = &mut self.spectrum[k];
                if *coefficient > 0 {
                    *coefficient += amp;
                } else {
                    *coefficient -= amp;
                }
                if coefficient.abs() > MAX_QUANT {
                    return Err(Error::invalid("a quantized coefficient above 8191"));
                }
            }
        }
        Ok(())
    }

    /// `section_data()` (Table 17).
    fn read_section_data(&mut self, r: &mut BitReader<'_>, allowed: Allowed) -> Result<(), Error> {
        let (bits, sect_esc_val) = match self.info.is_short() {
            true => (3, (1 << 3) - 1),
            false => (5, (1 << 5) - 1),
        };
        let max_sfb = self.info.max_sfb;
        let groups = self.info.num_window_groups;
        self.band_types[groups..].fill([Codebook::ZERO; MAX_BANDS]);
        for band_types in &mut self.band_types[..groups] {
            let mut k = 0;
            while k < max_sfb {
                let sect_cb = Codebook(r.read(4)? as u8);
                // Spec gap: ISO/IEC 13818-7 reserves codebooks 12 and 13
                // (clause 9.3), and ISO/IEC 14496-3 makes 13 NOISE_HCB, but
                // neither says what a decoder of an MPEG-2 stream, such as
                // ADTS of ID 1, does with 13. It is read as NOISE_HCB, the
                // only meaning that either standard gives it, in any stream.
                // Settled by decoding with ffmpeg and FAAD2 (black box): both
                // decode noise in ADTS frames of ID 1 as in those of ID 0;
                // the test is `ffmpeg_and_faad_decode_noise_in_mpeg2_streams`.
                if sect_cb.number() == 12 {
                    return Err(Error::invalid("a reserved sect_cb"));
                }
                if sect_cb.is_intensity() && !allowed.intensity {
                    return Err(Error::invalid(
                        "an intensity codebook outside the right channel of a common window",
                    ));
                }
                let mut sect_len = 0;
                loop {
                    let sect_len_incr = r.read(bits)?;
                    sect_len += sect_len_incr as usize;
                    // "Within each group the sections must delineate the
                    // scalefactor bands from zero to max_sfb" (clause
                    // 8.3.2.4).
                    if k + sect_len > max_sfb {
                        return Err(Error::invalid("a section past max_sfb"));
                    }
                    if sect_len_incr != sect_esc_val {
                        break;
                    }
                }
                band_types[k..k + sect_len].fill(sect_cb);
                k += sect_len;
            }
            band_types[max_sfb..].fill(Codebook::ZERO);
        }
        Ok(())
    }

    /// `scale_factor_data()` (Table 18,
    /// and Table 4.55 of ISO/IEC
    /// 14496-3),
    /// each value decoded from its difference to the last one of
    /// its kind (clauses 11.3.2 and 12.2.3,
    /// and clause 4.6.13.3 of ISO/IEC
    /// 14496-3).
    fn read_scale_factor_data(&mut self, r: &mut BitReader<'_>) -> Result<(), Error> {
        let global_gain = i32::from(self.global_gain);
        let mut sf = global_gain;
        let mut is_position = 0;
        let mut noise_nrg = global_gain - NOISE_OFFSET - 256;
        let mut noise_pcm_flag = true;
        let groups = self.info.num_window_groups;
        let max_sfb = self.info.max_sfb;
        self.scalefactors[groups..].fill([0; MAX_BANDS]);
        for (band_types, values) in self.band_types[..groups]
            .iter()
            .zip(&mut self.scalefactors[..groups])
        {
            for (&band_type, value) in band_types[..max_sfb].iter().zip(&mut values[..max_sfb]) {
                *value = if band_type == Codebook::ZERO {
                    0
                } else if band_type.is_intensity() {
                    is_position += huffman::scalefactor(r)?;
                    is_position
                } else if band_type.is_noise() {
                    noise_nrg += match noise_pcm_flag {
                        true => r.read(9)? as i32, // dpcm_noise_nrg
                        false => huffman::scalefactor(r)?,
                    };
                    noise_pcm_flag = false;
                    noise_nrg
                } else {
                    sf += huffman::scalefactor(r)?;
                    // "scalefactors, sf[g][sfb], must be within the range
                    // of zero to 255, both inclusive" (clause 11.3.2).
                    if !(0..=255).contains(&sf) {
                        return Err(Error::invalid("a scalefactor outside 0 to 255"));
                    }
                    sf
                };
            }
            values[max_sfb..].fill(0);
        }
        Ok(())
    }

    /// `spectral_data()` (Table 20),
    /// put in place by `quant_to_spec()`
    /// (clause 9.3).
    fn read_spectral_data(
        &mut self,
        r: &mut BitReader<'_>,
        swb_offset: &[u16],
    ) -> Result<(), Error> {
        self.spectrum.fill(0);
        let window_coefficients = self.info.window_coefficients();
        let mut first_window = 0;
        let mut tuple = [0; 4];
        for (&group_length, band_types) in self.info.group_lengths().iter().zip(&self.band_types) {
            let group_length = usize::from(group_length);
            for (sfb, &band_type) in band_types[..self.info.max_sfb].iter().enumerate() {
                let Some(codebook) = band_type.spectrum() else {
                    // ZERO_HCB, NOISE_HCB and the intensity codebooks send
                    // no coefficients.
                    continue;
                };
                let band = usize::from(swb_offset[sfb])..usize::from(swb_offset[sfb + 1]);
                // The band holds the band of each of the group's windows in
                // turn, each a multiple of 4 coefficients (clause 9.1), so
                // that no n-tuple straddles two windows.
                for window in first_window..first_window + group_length {
                    let start = window * window_coefficients;
                    let lines = &mut self.spectrum[start + band.start..start + band.end];
                    for chunk in lines.chunks_exact_mut(codebook.dimension()) {
                        codebook.read(r, &mut tuple)?;
                        chunk.copy_from_slice(&tuple[..chunk.len()]);
                    }
                }
            }
            first_window += group_length;
        }
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::program_config::tests::bytes;

    const FS: SamplingFrequency = SamplingFrequency::Hz48000;

    const WITHOUT_INTENSITY: Allowed = Allowed { intensity: false };

    fn ics_info(digits: &str) -> Result<IcsInfo, Error> {
        IcsInfo::read(&mut BitReader::new(&bytes(digits)), FS)
    }

    #[test]
    fn ics_info_reads_the_windows_and_their_groups() {
        // ics_reserved_bit, window_sequence 2, window_shape 1, max_sfb 14,
        // scale_factor_grouping 0b1011001: windows 0 to 1, 2 to 4, 5, 6 to
        // 7.
        let info = ics_info("0 10 1 1110 1011001").unwrap();
        assert_eq!(info.window_sequence, WindowSequence::EightShort);
        assert_eq!(info.window_shape, WindowShape::KaiserBessel);
        assert_eq!(info.max_sfb, 14);
        assert_eq!(info.group_lengths(), [2, 3, 1, 2]);
        assert_eq!(info.num_windows(), 8);
        assert_eq!(
            ics_info("0 10 0 0000 0000000").unwrap().group_lengths(),
            [1; 8]
        );
        assert_eq!(
            ics_info("0 10 0 0000 1111111").unwrap().group_lengths(),
            [8]
        );
        // A long window, max_sfb 49 and predictor_data_present 0.
        let info = ics_info("0 01 0 110001 0").unwrap();
        assert_eq!(info.window_sequence, WindowSequence::LongStart);
        assert_eq!((info.max_sfb, info.group_lengths()), (49, &[1][..]));
        assert_eq!(info.num_windows(), 1);
    }

    #[test]
    fn ics_info_rejects_what_lc_does_not_have() {
        assert_eq!(
            ics_info("1 00 0 000000 0"),
            Err(Error::invalid("ics_reserved_bit"))
        );
        assert_eq!(
            ics_info("0 00 0 000000 1"),
            Err(Error::invalid("predictor_data_present in AAC LC"))
        );
        // 48 kHz has 49 long bands and 14 short ones.
        let too_many = Err(Error::invalid("a max_sfb above num_swb"));
        assert_eq!(ics_info("0 11 0 110010 0"), too_many);
        assert_eq!(ics_info("0 10 0 1111 0000000"), too_many);
        assert_eq!(ics_info("0 10 0 1110"), Err(Error::Truncated));
    }

    /// Reads a channel stream with its own `ics_info()`.
    fn channel(digits: &str, allowed: Allowed) -> Result<ChannelStream, Error> {
        let data = bytes(digits);
        let mut r = BitReader::new(&data);
        let mut channel = ChannelStream::default();
        channel.read(&mut r, FS, None, allowed)?;
        assert!(r.remaining() < 8, "{} bits left", r.remaining());
        Ok(channel)
    }

    /// A long window of `max_sfb` bands.
    fn long(max_sfb: usize) -> String {
        format!("0 00 0 {max_sfb:06b} 0")
    }

    #[test]
    fn a_silent_channel_has_no_sections() {
        let silent = channel(&["01100100", &long(0), "0 0 0"].concat(), WITHOUT_INTENSITY).unwrap();
        assert_eq!(silent.global_gain, 100);
        assert_eq!(silent.spectrum, [0; 1024]);
        assert_eq!(silent.tns, None);
    }

    #[test]
    fn sections_run_to_max_sfb_through_escapes() {
        // Three bands of codebook 0, then 31 + 2, through the escape value.
        let digits = [
            "01100100",
            &long(36),
            "0000 00011",
            "0000 11111 00010",
            "0 0 0",
        ]
        .concat();
        let silent = channel(&digits, WITHOUT_INTENSITY).unwrap();
        assert_eq!(silent.band_types[0], [Codebook::ZERO; MAX_BANDS]);
        // A section past max_sfb.
        let digits = ["01100100", &long(2), "0000 00011"].concat();
        assert_eq!(
            channel(&digits, WITHOUT_INTENSITY),
            Err(Error::invalid("a section past max_sfb"))
        );
        for (codebook, error) in [
            ("1100", "a reserved sect_cb"),
            (
                "1110",
                "an intensity codebook outside the right channel of a common window",
            ),
            (
                "1111",
                "an intensity codebook outside the right channel of a common window",
            ),
        ] {
            let digits = ["01100100", &long(1), codebook, "00001"].concat();
            assert_eq!(
                channel(&digits, WITHOUT_INTENSITY),
                Err(Error::invalid(error))
            );
        }
    }

    #[test]
    fn scalefactors_noise_and_intensity_decode_apart() {
        // Bands: codebook 1, noise, intensity, 0, noise, 1. Table A.1: a
        // difference of +1 is "1010", -1 "100".
        let digits = [
            "01100100",
            &long(6),
            "0001 00001 1101 00001 1111 00001 0000 00001 1101 00001 0001 00001",
            "1010",      // sf 101
            "000000101", // noise: 100 - 90 - 256 + 5 = -241
            "100",       // is_position -1
            "1010",      // noise -240
            "100",       // sf 100
            "0 0 0",
            // Band 0, 4 coefficients, and band 5, from coefficient 20: index
            // 40 of codebook 1, zeros, "0".
            "0",
            "0",
        ]
        .concat();
        let allowed = Allowed { intensity: true };
        let channel = channel(&digits, allowed).unwrap();
        let types: Vec<u8> = channel.band_types[0][..7]
            .iter()
            .map(|c| c.number())
            .collect();
        assert_eq!(types, [1, 13, 15, 0, 13, 1, 0]);
        assert_eq!(
            channel.scalefactors[0][..7],
            [101, -241, -1, 0, -240, 100, 0]
        );
    }

    #[test]
    fn scalefactors_stay_within_0_to_255() {
        // global_gain 255, then +1.
        let digits = ["11111111", &long(1), "0001 00001", "1010"].concat();
        assert_eq!(
            channel(&digits, WITHOUT_INTENSITY),
            Err(Error::invalid("a scalefactor outside 0 to 255"))
        );
    }

    /// The codeword of the pair (y,
    /// z) in codebook 6 (Table A.7),
    /// as
    /// digits:
    /// the shortest string of bits that decodes to it.
    pub fn book6(y: i32, z: i32) -> String {
        let codebook = huffman::spectrum(6).unwrap();
        for len in 1..=16 {
            for bits in 0..1u32 << len {
                let digits = format!("{bits:0len$b}");
                let data = bytes(&digits);
                let mut r = BitReader::new(&data);
                let mut tuple = [0; 4];
                if codebook.read(&mut r, &mut tuple).is_ok()
                    && 8 * data.len() - r.remaining() == len
                    && tuple[..2] == [y, z]
                {
                    return digits;
                }
            }
        }
        unreachable!()
    }

    #[test]
    fn short_windows_are_deinterleaved_by_group() {
        // Two groups: windows 0 and 1, then 2 to 7. max_sfb 1: band 0 holds
        // coefficients 0 to 3 of each window (Table 46). The first group's
        // band is coded with codebook 6, 8 coefficients in 4 pairs, window
        // 0's then window 1's; the second's is zero.
        let mut digits = [
            "01100100",
            "0 10 0 0001 1011111",
            "0110 001",
            "0000 001",
            "0", // the first group's scalefactor, global_gain
            "0 0 0",
        ]
        .concat();
        for (y, z) in [(1, -1), (2, 0), (-3, 4), (0, 1)] {
            digits.push_str(&book6(y, z));
        }
        let channel = channel(&digits, WITHOUT_INTENSITY).unwrap();
        let mut expected = [0; 1024];
        expected[..4].copy_from_slice(&[1, -1, 2, 0]);
        expected[128..132].copy_from_slice(&[-3, 4, 0, 1]);
        assert_eq!(channel.spectrum, expected);
        assert_eq!(channel.info.group_lengths(), [2, 6]);
    }

    #[test]
    fn pulses_are_restored_in_long_windows() {
        // One band of codebook 6, (1, -1) and (0, 0); then pulses at
        // coefficient 0, of 3, which is above zero and grows, and 0 + 2,
        // of 5, which is not and falls.
        let pulse_data = "1 01 000000 00000 0011 00010 0101";
        let digits = |pulse_data: &str| {
            [
                "01100100",
                &long(1),
                "0110 00001",
                "0",
                pulse_data,
                "0 0",
                &book6(1, -1),
                &book6(0, 0),
            ]
            .concat()
        };
        let channel = channel(&digits(pulse_data), WITHOUT_INTENSITY).unwrap();
        assert_eq!(channel.spectrum[..4], [4, -1, -5, 0]);
        // A pulse_start_sfb of num_swb, 49.
        assert_eq!(
            super::tests::channel(&digits("1 00 110001 00000 0001"), WITHOUT_INTENSITY),
            Err(Error::invalid("a pulse_start_sfb from num_swb on"))
        );
        // From the last band, at 928, three offsets of 31 reach 1021, which
        // is zero and falls, and a fourth passes 1024.
        let last = |number_pulse: usize| {
            let offsets = "11111 0001 ".repeat(number_pulse + 1);
            digits(&format!("1 {number_pulse:02b} 110000 {offsets}"))
        };
        let channel = super::tests::channel(&last(2), WITHOUT_INTENSITY).unwrap();
        assert_eq!(channel.spectrum[1021], -1);
        assert_eq!(
            super::tests::channel(&last(3), WITHOUT_INTENSITY),
            Err(Error::invalid("a pulse_offset past the last band"))
        );
    }
}
