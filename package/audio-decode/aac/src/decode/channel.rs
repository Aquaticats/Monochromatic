//! One `individual_channel_stream` (ISO 14496-3 §4.4.2.7):
//! `ics_info` (with Main
//! prediction / LTP side info and SSR gain control),
//! section data,
//! scalefactors,
//! pulse data,
//! TNS,
//! spectral data — and its dequantisation,
//! including PNS noise from the reference decoder's generator so noise bands are
//! sample-identical across decoders rather than merely energy-equal.

// Untrusted input: narrowing casts are lint-enforced here (H-17).
#![warn(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]

use crate::bits::BitReader;
use crate::config::aot;
use crate::ics::{
    IcsInfo,
    WindowSequence,
};
use crate::swb::swb_offsets;
use crate::tables_ext::{
    AAC_PRED_SFB_MAX,
    SWB_OFFSET_120,
    SWB_OFFSET_480,
    SWB_OFFSET_512,
    SWB_OFFSET_960,
    TNS_MAX_BANDS_480,
    TNS_MAX_BANDS_512,
};
use crate::{
    Error,
    Result,
};

/// Max TNS-affected band per sampling-frequency index (ISO Table 4.A.45/46).
pub const TNS_MAX_LONG: [u8; 13] = [31, 31, 34, 40, 42, 51, 46, 46, 42, 42, 42, 39, 39];
pub const TNS_MAX_SHORT: [u8; 13] = [9, 9, 10, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14];

pub const MAX_LTP_LONG_SFB: usize = 40;
pub const MAX_PREDICTORS: usize = 672;

/// What the stream is,
/// as far as one channel's syntax is concerned.
#[derive(Clone, Copy)]
pub struct Syntax {
    pub aot: u8,
    pub sf_index: u8,
    /// 1024 / 960 / 512 / 480.
    pub frame_len: usize,
}

impl Syntax {
    pub fn eld(&self) -> bool {
        return self.aot == aot::ER_AAC_ELD;
    }
    pub fn er(&self) -> bool {
        return matches!(
            self.aot,
            aot::ER_AAC_LC | aot::ER_AAC_LTP | aot::ER_AAC_LD | aot::ER_AAC_ELD
        );
    }
    pub fn low_delay(&self) -> bool {
        return matches!(self.aot, aot::ER_AAC_LD | aot::ER_AAC_ELD);
    }
    fn long_swb(&self) -> Result<&'static [u16]> {
        let i = self.sf_index as usize;
        let t = match (self.low_delay(), self.frame_len) {
            (true, 480) => SWB_OFFSET_480[i],
            (true, _) => SWB_OFFSET_512[i],
            (false, 960) => SWB_OFFSET_960[i],
            (false, _) => Some(swb_offsets(true, self.sf_index)),
        };
        return t.ok_or_else(|| {
            return Error::unsupported("aac: no scalefactor-band table for this low-delay rate");
        });
    }
    fn short_swb(&self) -> &'static [u16] {
        if self.frame_len == 960 {
            return SWB_OFFSET_120[self.sf_index as usize]
                .unwrap_or_else(|| return swb_offsets(false, self.sf_index));
        } else {
            return swb_offsets(false, self.sf_index);
        }
    }
}

#[derive(Clone, Copy)]
pub struct Ltp {
    pub present: bool,
    pub lag: usize,
    pub coef: f32,
    pub used: [bool; MAX_LTP_LONG_SFB],
}

impl Default for Ltp {
    fn default() -> Self {
        return Self {
            present: false,
            lag: 0,
            coef: 0.0,
            used: [false; MAX_LTP_LONG_SFB],
        };
    }
}

/// Persistent + per-frame ICS state (FFmpeg's `IndividualChannelStream`).
#[derive(Clone)]
pub struct Ics {
    pub info: IcsInfo,
    pub prev_seq: WindowSequence,
    pub prev_kbd: bool,
    pub swb: &'static [u16],
    pub tns_max_bands: u8,
    pub predictor_present: bool,
    pub predictor_reset_group: u8,
    pub prediction_used: [bool; 41],
    pub ltp: Ltp,
}

impl Default for Ics {
    fn default() -> Self {
        return Self {
            info: IcsInfo {
                window_sequence: WindowSequence::OnlyLong,
                window_shape_kbd: false,
                max_sfb: 0,
                num_windows: 1,
                num_window_groups: 1,
                window_group_length: vec![1],
                num_swb: 0,
            },
            prev_seq: WindowSequence::OnlyLong,
            prev_kbd: false,
            swb: &[0],
            tns_max_bands: 0,
            predictor_present: false,
            predictor_reset_group: 0,
            prediction_used: [false; 41],
            ltp: Ltp::default(),
        };
    }
}

fn seq_from_bits(v: u32) -> WindowSequence {
    match v {
        0 => return WindowSequence::OnlyLong,
        1 => return WindowSequence::LongStart,
        2 => return WindowSequence::EightShort,
        _ => return WindowSequence::LongStop,
    }
}

pub fn decode_ltp(
    r: &mut BitReader,
    ltp: &mut Ltp,
    max_sfb: usize,
) -> Result<()> {
    ltp.lag = r.read_bits(11)? as usize;
    ltp.coef = crate::tables_ext::LTP_COEF[r.read_bits(3)? as usize];
    for used in ltp.used.iter_mut().take(max_sfb.min(MAX_LTP_LONG_SFB)) {
        *used = r.read_bool()?;
    }
    return Ok(());
}

/// `ics_info()` — updates the window history exactly as the reference does.
pub fn parse_ics_info(
    r: &mut BitReader,
    sx: &Syntax,
    ics: &mut Ics,
) -> Result<()> {
    if !sx.eld() {
        let _reserved = r.read_bit()?;
        ics.prev_seq = ics.info.window_sequence;
        ics.info.window_sequence = seq_from_bits(r.read_bits(2)?);
        if sx.aot == aot::ER_AAC_LD && ics.info.window_sequence != WindowSequence::OnlyLong {
            ics.info.window_sequence = WindowSequence::OnlyLong;
            return Err(Error::invalid(
                "aac: AAC-LD is only defined for ONLY_LONG_SEQUENCE",
            ));
        }
        ics.prev_kbd = ics.info.window_shape_kbd;
        ics.info.window_shape_kbd = r.read_bool()?;
    }
    // The grouping is rebuilt in the Vec the ICS already owns (capacity <= 8
    // after the first short block): a fresh `vec!` per channel per frame was
    // an allocation plus a free.
    ics.info.num_window_groups = 1;
    let groups = &mut ics.info.window_group_length;
    groups.clear();
    groups.push(1);
    ics.predictor_present = false;
    if ics.info.window_sequence == WindowSequence::EightShort {
        ics.info.max_sfb = r.read_u8(4)?;
        let group_lengths = &mut ics.info.window_group_length;
        for _ in 0..7 {
            if r.read_bool()? {
                // Cannot fail: `group_lengths` was given its first entry just above.
                *group_lengths.last_mut().unwrap() += 1;
            } else {
                group_lengths.push(1);
            }
        }
        ics.info.num_window_groups = ics.info.window_group_length.len();
        ics.info.num_windows = 8;
        ics.swb = sx.short_swb();
        ics.tns_max_bands = TNS_MAX_SHORT[sx.sf_index as usize];
    } else {
        ics.info.max_sfb = r.read_u8(6)?;
        ics.info.num_windows = 1;
        ics.swb = sx.long_swb()?;
        let i = sx.sf_index as usize;
        ics.tns_max_bands = match (sx.low_delay(), sx.frame_len) {
            (true, 480) => TNS_MAX_BANDS_480[i],
            (true, _) => TNS_MAX_BANDS_512[i],
            _ => TNS_MAX_LONG[i],
        };
        if !sx.eld() {
            ics.predictor_present = r.read_bool()?;
            ics.predictor_reset_group = 0;
        }
        if ics.predictor_present {
            if sx.aot == aot::AAC_MAIN {
                if r.read_bool()? {
                    ics.predictor_reset_group = r.read_u8(5)?;
                    if ics.predictor_reset_group == 0 || ics.predictor_reset_group > 30 {
                        return Err(Error::invalid("aac: invalid predictor reset group"));
                    }
                }
                let pred_count = (ics.info.max_sfb as usize).min(AAC_PRED_SFB_MAX[i] as usize);
                for used in ics.prediction_used.iter_mut().take(pred_count) {
                    *used = r.read_bool()?;
                }
            } else if sx.aot == aot::AAC_LC || sx.aot == aot::ER_AAC_LC {
                return Err(Error::invalid("aac: prediction is not allowed in AAC-LC"));
            } else {
                if sx.aot == aot::ER_AAC_LD {
                    return Err(Error::unsupported("aac: LTP in ER AAC-LD is not supported"));
                }
                ics.ltp.present = r.read_bool()?;
                if ics.ltp.present {
                    let m = ics.info.max_sfb as usize;
                    decode_ltp(r, &mut ics.ltp, m)?;
                }
            }
        }
    }
    ics.info.num_swb = ics.swb.len() - 1;
    if ics.info.max_sfb as usize > ics.info.num_swb {
        ics.info.max_sfb = 0;
        return Err(Error::invalid(
            "aac: max_sfb exceeds the number of scalefactor bands",
        ));
    }
    return Ok(());
}

pub(crate) use super::channel_spectral::decode_ics;
pub(crate) use super::channel_tns::Tns;

/// SSR `gain_control_data` — parsed and discarded (the reference decoders do the
/// same:
/// the SSR filterbank is not implemented anywhere in practice).
pub(crate) fn skip_gain_control(
    r: &mut BitReader,
    seq: WindowSequence,
) -> Result<()> {
    let mode: [(usize, bool, u32); 4] = [(1, false, 5), (2, true, 2), (8, false, 2), (2, true, 5)];
    let (wd_num, wd_test, aloc) = mode[seq as usize];
    let max_band = r.read_bits(2)?;
    for _ in 0..max_band {
        for wd in 0..wd_num {
            let adjust_num = r.read_bits(3)?;
            for _ in 0..adjust_num {
                r.skip(4 + if wd == 0 && wd_test { 4 } else { aloc as usize })?;
            }
        }
    }
    return Ok(());
}

/// Decoded channel payload (FFmpeg's `SingleChannelElement`,
/// per-frame part).
#[derive(Clone)]
pub struct ChannelData {
    pub band_type: [u8; 128],
    /// Regular:
    /// scalefactor offset;
    /// intensity:
    /// position;
    /// noise:
    /// energy (each
    /// range-checked by `decode_ics`).
    pub sfo: [i32; 128],
    pub tns: Tns,
    /// Spectral coefficients,
    /// windows at a stride of 128.
    pub coeffs: Vec<f32>,
    /// Quantized-integer scratch,
    /// reused across frames.
    /// Never needs clearing:
    /// the dequantiser reads exactly the bands the spectral decode wrote.
    pub quant: Vec<i32>,
}

impl Default for ChannelData {
    fn default() -> Self {
        return Self {
            band_type: [0; 128],
            sfo: [0; 128],
            tns: Tns::default(),
            coeffs: vec![0.0; 1024],
            quant: vec![0; 1024],
        };
    }
}

/// `lcg_random`,
/// the reference decoder's PNS generator.
#[inline]
pub fn lcg_random(prev: u32) -> u32 {
    return prev.wrapping_mul(1664525).wrapping_add(1013904223);
}

pub(crate) struct Pulse {
    pub(crate) pos: [usize; 4],
    pub(crate) amp: [i32; 4],
    pub(crate) n: usize,
}

/// What:
///     Unit tests for the per-channel side information and TSN parsing in this file.
/// Why:
///     The rule `rust/tests-in-sidecars` keeps test code out of the shipped channel module.
#[cfg(test)]
#[path = "channel_tests.rs"]
mod tests;
