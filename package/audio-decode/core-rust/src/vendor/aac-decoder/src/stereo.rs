// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! The joint coding of a `channel_pair_element()`'s channels:
//! M/S stereo
//! (clause 12.1.3),
//! intensity stereo (clause 12.2.3),
//! and the noise that
//! perceptual noise substitution gives both channels alike (ISO/IEC
//! 14496-3,
//! clause 4.6.13.3).

use crate::noise::energy_scale;
use crate::raw_data_block::ics::{COEFFICIENTS, Codebook};
use crate::raw_data_block::{ChannelPair, MsMask};
use crate::sampling_frequency::SamplingFrequency;

impl MsMask {
    /// Whether `ms_used[g][sfb]` is set,
    /// or `ms_mask_present` is 2.
    fn used(&self, g: usize, sfb: usize) -> bool {
        match self {
            Self::None => false,
            Self::Used(ms_used) => ms_used[g][sfb],
            Self::All => true,
        }
    }
}

/// Decodes the joint coding of `pair`,
/// whose channels' coefficients are
/// `left` and `right`,
/// in window order at the scalefactor bands of
/// `frequency`,
/// each with its own noise substituted:
/// in each band,
/// the
/// noise of both channels made one,
/// or M/S stereo,
/// or intensity stereo,
/// as the pair says.
pub fn decode(
    pair: &ChannelPair,
    frequency: SamplingFrequency,
    left: &mut [f64; COEFFICIENTS],
    right: &mut [f64; COEFFICIENTS],
) {
    if !pair.common_window {
        // M/S and intensity stereo need the channels' windows alike
        // (clauses 12.1.1 and 12.2.3), and so does `ms_used`, which only
        // the common ics_info() sends.
        return;
    }
    let [l, r] = &pair.channels;
    let mask = &pair.ms_mask;
    for (g, sfb, lines) in l.info.window_bands(frequency) {
        let (l_type, r_type) = (l.band_types[g][sfb], r.band_types[g][sfb]);
        if l_type.is_noise() && r_type.is_noise() {
            // "the same random vector is used for both channels if
            // ms_used[] is set for a particular scalefactor band and
            // group or ms_mask_present is set to '10'".
            //
            // Spec reading: the vector is taken as the one before its
            // scaling to the band's energy, each channel scaled to its own
            // noise_nrg as clause 4.6.13.3 scales a channel's noise: the
            // left channel's noise, scaled to the right's energy.
            if mask.used(g, sfb) {
                let ratio =
                    energy_scale(r.scalefactors[g][sfb]) / energy_scale(l.scalefactors[g][sfb]);
                for (r, &l) in right[lines.clone()].iter_mut().zip(&left[lines]) {
                    *r = l * ratio;
                }
            }
        } else if r_type.is_intensity() {
            // scale = is_intensity(g,sfb) * invert_intensity(g,sfb) *
            // 0.5^(0.25*is_position[g][sfb]).
            let is_intensity = match r_type {
                Codebook::INTENSITY => 1.0,
                _ => -1.0,
            };
            let invert_intensity = match mask {
                MsMask::Used(ms_used) if ms_used[g][sfb] => -1.0,
                _ => 1.0,
            };
            let is_position = r.scalefactors[g][sfb];
            let scale = is_intensity * invert_intensity * (-0.25 * f64::from(is_position)).exp2();
            for (r, &l) in right[lines.clone()].iter_mut().zip(&left[lines]) {
                *r = scale * l;
            }
        } else if mask.used(g, sfb) && !l_type.is_noise() && !r_type.is_noise() {
            // Spec reading: ISO/IEC 14496-3 decodes M/S where
            // `!is_intensity(g,sfb) && !is_noise(g,sfb)`, of a pair whose
            // bands are each a channel's, as "If intensity stereo coding
            // or noise substitution is on for a particular scalefactor
            // band, no M/S stereo decoding is carried out" (clause
            // 4.6.8.1.3). A band of noise in either channel is taken to
            // have none: where only one channel has noise, "the setting of
            // ms_used[] is not evaluated" (clause 4.6.13.3).
            for (l, r) in left[lines.clone()].iter_mut().zip(&mut right[lines]) {
                (*l, *r) = (*l + *r, *l - *r);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raw_data_block::ics::{ChannelStream, MAX_WINDOWS};
    use crate::scalefactor_bands::MAX_BANDS;

    const FS: SamplingFrequency = SamplingFrequency::Hz48000;

    /// A pair whose channels share a long window of the bands of
    /// `left` and `right`,
    /// each a codebook and its value.
    fn pair(left: &[(Codebook, i32)], right: &[(Codebook, i32)], ms_mask: MsMask) -> ChannelPair {
        let channel = |bands: &[(Codebook, i32)]| {
            let mut channel = ChannelStream::default();
            channel.info.max_sfb = bands.len();
            for (sfb, &(codebook, value)) in bands.iter().enumerate() {
                channel.band_types[0][sfb] = codebook;
                channel.scalefactors[0][sfb] = value;
            }
            channel
        };
        ChannelPair {
            tag: 0,
            common_window: true,
            ms_mask,
            channels: [channel(left), channel(right)],
        }
    }

    /// `ms_used` of the bands `used` of the first group.
    fn used(used: &[usize]) -> MsMask {
        let mut ms_used = [[false; MAX_BANDS]; MAX_WINDOWS];
        for &sfb in used {
            ms_used[0][sfb] = true;
        }
        MsMask::Used(ms_used)
    }

    /// Channels of 4 coefficients a band:
    /// band b's are b + 1 on the left
    /// and 10 (b + 1) on the right.
    fn spectra(bands: usize) -> ([f64; COEFFICIENTS], [f64; COEFFICIENTS]) {
        let mut left = [0.0; COEFFICIENTS];
        let mut right = [0.0; COEFFICIENTS];
        for b in 0..bands {
            left[4 * b..4 * b + 4].fill(b as f64 + 1.0);
            right[4 * b..4 * b + 4].fill(10.0 * (b as f64 + 1.0));
        }
        (left, right)
    }

    #[test]
    fn m_s_is_decoded_where_it_is_used() {
        let book1 = (Codebook(1), 100);
        let pair = pair(&[book1; 3], &[book1; 3], used(&[0, 2]));
        let (mut left, mut right) = spectra(3);
        decode(&pair, FS, &mut left, &mut right);
        assert_eq!(
            left[..12],
            [
                11.0, 11.0, 11.0, 11.0, 2.0, 2.0, 2.0, 2.0, 33.0, 33.0, 33.0, 33.0
            ]
        );
        assert_eq!(
            right[..12],
            [
                -9.0, -9.0, -9.0, -9.0, 20.0, 20.0, 20.0, 20.0, -27.0, -27.0, -27.0, -27.0
            ]
        );
    }

    #[test]
    fn intensity_scales_the_left_channel_with_its_phase() {
        let book1 = (Codebook(1), 100);
        // In phase at is_position 4, a gain of 1/2, inverted by ms_used;
        // out of phase at -8, a gain of 4; out of phase, inverted.
        let right = [
            (Codebook::INTENSITY, 4),
            (Codebook::INTENSITY_OUT_OF_PHASE, -8),
            (Codebook::INTENSITY_OUT_OF_PHASE, 0),
            (Codebook::INTENSITY, 0),
        ];
        let (l0, r0) = spectra(4);
        let (mut left, mut r) = (l0, r0);
        decode(
            &pair(&[book1; 4], &right, used(&[0, 2])),
            FS,
            &mut left,
            &mut r,
        );
        assert_eq!(left, l0);
        assert_eq!(
            r[..16],
            [[-0.5; 4], [-8.0; 4], [3.0; 4], [4.0; 4]].concat()[..]
        );
        // ms_mask_present 2 inverts none.
        let (mut left, mut r) = (l0, r0);
        decode(
            &pair(&[book1; 4], &right, MsMask::All),
            FS,
            &mut left,
            &mut r,
        );
        assert_eq!(
            r[..16],
            [[0.5; 4], [-8.0; 4], [-3.0; 4], [4.0; 4]].concat()[..]
        );
    }

    #[test]
    fn noise_is_shared_where_ms_is_used_and_never_m_s_decoded() {
        let book1 = (Codebook(1), 100);
        let noise = |nrg| (Codebook::NOISE, nrg);
        // Both noise, used: the right takes the left's, scaled by
        // 2^((12 - 4) / 4). Both noise, unused: each its own. Noise in one
        // channel, used: neither M/S decoded.
        let pair = pair(
            &[noise(4), noise(4), noise(4)],
            &[noise(12), noise(12), book1],
            used(&[0, 2]),
        );
        let (l0, r0) = spectra(3);
        let (mut left, mut right) = (l0, r0);
        decode(&pair, FS, &mut left, &mut right);
        assert_eq!(left, l0);
        assert_eq!(right[..4], [4.0; 4]);
        assert_eq!(right[4..], r0[4..]);
    }

    #[test]
    fn channels_of_their_own_windows_are_left_alone() {
        let book1 = (Codebook(1), 100);
        let mut pair = pair(&[book1], &[book1], MsMask::All);
        pair.common_window = false;
        let (l0, r0) = spectra(1);
        let (mut left, mut right) = (l0, r0);
        decode(&pair, FS, &mut left, &mut right);
        assert_eq!((left, right), (l0, r0));
    }
}
