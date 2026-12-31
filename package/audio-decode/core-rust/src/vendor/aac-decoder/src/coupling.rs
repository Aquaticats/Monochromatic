// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! Coupling channels (clause 12.3.3):
//! the channel of a
//! `coupling_channel_element()`,
//! scaled by its gain elements and added to
//! the channels it targets,
//! in the frequency domain where it is
//! dependently switched,
//! and in the time domain where it is independently
//! switched.

use crate::raw_data_block::ics::{COEFFICIENTS, Codebook, MAX_WINDOWS};
use crate::raw_data_block::{CouplingChannel, GainList};
use crate::sampling_frequency::SamplingFrequency;
use crate::scalefactor_bands::MAX_BANDS;

/// A channel that a coupling channel is added to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Coupled {
    /// Whether the target is a `channel_pair_element()`,
    /// rather than a
    /// `single_channel_element()`.
    pub is_cpe: bool,
    /// The target's `element_instance_tag`.
    pub tag: u8,
    /// The channel of the target:
    /// 0,
    /// or 1 for a pair's right channel.
    pub channel: usize,
    /// The index of its list of gain elements,
    /// `list_index`.
    list: usize,
}

/// The channels that `coupling` is added to,
/// in the order of
/// `decode_coupling_channel()` (clause 12.3.3):
/// those of each target,
/// a
/// pair's channels sharing a list of gain elements where neither `cc_l`
/// nor `cc_r` is set (Table 60).
pub fn coupled(coupling: &CouplingChannel) -> Vec<Coupled> {
    let mut coupled = Vec::new();
    let mut list = 0;
    for target in &coupling.targets {
        let mut add = |channel: usize, list: usize| {
            coupled.push(Coupled {
                is_cpe: target.is_cpe,
                tag: target.tag,
                channel,
                list,
            });
        };
        if !target.is_cpe {
            add(0, list);
            list += 1;
            continue;
        }
        if !target.cc_l && !target.cc_r {
            add(0, list);
            add(1, list);
            list += 1;
        }
        if target.cc_l {
            add(0, list);
            list += 1;
        }
        if target.cc_r {
            add(1, list);
            list += 1;
        }
    }
    coupled
}

/// `cc_gain` of `gain_element` (clause 12.3.3):
/// `cc_sign *
/// cc_scale^-gain`,
/// with `cc_scale` of Table 61,
/// `2^(2^gain_element_scale /
/// 8)`,
/// and,
/// where `gain_element_sign`,
/// the sign in the element's lowest
/// bit,
/// `gain` the bits above it.
fn cc_gain(coupling: &CouplingChannel, gain_element: i32) -> f64 {
    // Spec reading: ISO/IEC 13818-7 takes the sign from each
    // dpcm_gain_element, its gain from the bits above, `a += (dpcm >> 1)`;
    // ISO/IEC 14496-3 (clause 4.6.8.3.3) from the gain_element they sum to,
    // `cc_sign = 1 - 2*(gain_element & 0x1); gain = gain_element >> 1`,
    // common gain elements as well. The second is taken, with `>>` an
    // arithmetic shift, as the reference waveforms of ISO/IEC 14496-26's
    // al07 sequences need it; the test is
    // `al_sequences_decode_to_their_reference_waveforms`.
    //
    // Spec reading: the standards scale by `cc_scale^gain` (ISO/IEC
    // 13818-7: `cc_scale^gain_element`), which makes a gain above 0 raise
    // the channel; the gain is taken as `cc_scale^-gain`, which lowers it,
    // as the al07 sequences' reference waveforms need: with the standards'
    // sign, they differ by up to 1.03 of full scale, in the same test.
    let (cc_sign, gain) = match coupling.gain_element_sign {
        true if gain_element & 1 == 1 => (-1.0, gain_element >> 1),
        true => (1.0, gain_element >> 1),
        false => (1.0, gain_element),
    };
    let steps = f64::from(1u8 << coupling.gain_element_scale) / 8.0;
    cc_sign * (-f64::from(gain) * steps).exp2()
}

/// `cc_gain[idx][g][sfb]` of the list of gain elements `list` (clause
/// 12.3.3),
/// of each band of each window group of the coupling channel.
fn gains(coupling: &CouplingChannel, list: usize) -> [[f64; MAX_BANDS]; MAX_WINDOWS] {
    // "Since the gain elements for the first coupled target (list_index
    // == 0) are not transmitted, all gain_element values associated with
    // this target are assumed to be 0": a gain of 1.
    let mut gains = [[1.0; MAX_BANDS]; MAX_WINDOWS];
    match list.checked_sub(1).and_then(|i| coupling.gain_lists.get(i)) {
        None => {}
        Some(&GainList::Common(common_gain_element)) => {
            for gains in &mut gains {
                gains.fill(cc_gain(coupling, common_gain_element));
            }
        }
        Some(GainList::Bands(dpcm_gain_element)) => {
            let channel = &coupling.channel;
            let info = &channel.info;
            // gain_element[idx][g][sfb] = a += dpcm_gain_element[idx][g][sfb],
            // over the bands that are not of ZERO_HCB.
            let mut a = 0;
            for g in 0..info.group_lengths().len() {
                for sfb in 0..info.max_sfb {
                    if channel.band_types[g][sfb] != Codebook::ZERO {
                        a += dpcm_gain_element[g][sfb];
                        gains[g][sfb] = cc_gain(coupling, a);
                    }
                }
            }
        }
    }
    gains
}

/// `couple_channel()` (clause 12.3.3):
/// adds `source`,
/// the coefficients of
/// `coupling`'s channel,
/// scaled by the gains of `coupled`,
/// to `dest`,
/// both
/// in window order at the scalefactor bands of `frequency`.
pub fn couple(
    coupling: &CouplingChannel,
    coupled: Coupled,
    frequency: SamplingFrequency,
    source: &[f64; COEFFICIENTS],
    dest: &mut [f64; COEFFICIENTS],
) {
    let gains = gains(coupling, coupled.list);
    let channel = &coupling.channel;
    // Spec reading: the clause's `for (b = 0; b < window_group_length[b];
    // b++)` is taken as `window_group_length[g]`, the windows of the group.
    for (g, sfb, lines) in channel.info.window_bands(frequency) {
        if channel.band_types[g][sfb] == Codebook::ZERO {
            continue;
        }
        let gain = gains[g][sfb];
        for (dest, &source) in dest[lines.clone()].iter_mut().zip(&source[lines]) {
            *dest += gain * source;
        }
    }
}

/// The gain of an independently switched `coupling` for `coupled`:
/// the
/// same in every band,
/// as such a channel sends only common gain elements
/// (clause 12.3.3).
pub fn common_gain(coupling: &CouplingChannel, coupled: Coupled) -> f64 {
    gains(coupling, coupled.list)[0][0]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raw_data_block::CouplingTarget;
    use crate::raw_data_block::ics::ChannelStream;

    fn target(is_cpe: bool, tag: u8, cc_l: bool, cc_r: bool) -> CouplingTarget {
        CouplingTarget {
            is_cpe,
            tag,
            cc_l,
            cc_r,
        }
    }

    /// A coupling channel of `targets`,
    /// its gain lists after the first
    /// `gain_lists`,
    /// of a long window of 3 bands of codebook 1,
    /// 0 and 1.
    fn coupling(targets: Vec<CouplingTarget>, gain_lists: Vec<GainList>) -> CouplingChannel {
        let mut channel = ChannelStream::default();
        channel.info.max_sfb = 3;
        channel.band_types[0][..3].copy_from_slice(&[Codebook(1), Codebook::ZERO, Codebook(1)]);
        CouplingChannel {
            tag: 0,
            independently_switched: false,
            targets,
            after_tns: false,
            gain_element_sign: false,
            gain_element_scale: 0,
            channel,
            gain_lists,
        }
    }

    #[test]
    fn targets_take_their_lists_as_table_60_shares_them() {
        let coupling = coupling(
            vec![
                target(false, 3, false, false),
                target(true, 1, false, false),
                target(true, 2, true, false),
                target(true, 4, true, true),
                target(true, 5, false, true),
            ],
            Vec::new(),
        );
        let coupled: Vec<_> = (coupled(&coupling).iter())
            .map(|c| (c.is_cpe, c.tag, c.channel, c.list))
            .collect();
        assert_eq!(
            coupled,
            [
                (false, 3, 0, 0),
                (true, 1, 0, 1),
                (true, 1, 1, 1),
                (true, 2, 0, 2),
                (true, 4, 0, 3),
                (true, 4, 1, 4),
                (true, 5, 1, 5),
            ]
        );
    }

    #[test]
    fn gains_are_decoded_from_their_sums_with_their_signs() {
        let mut dpcm = Box::new([[0; MAX_BANDS]; MAX_WINDOWS]);
        // Band 1 is of ZERO_HCB and sends none.
        dpcm[0][..3].copy_from_slice(&[5, 0, -3]);
        let mut coupling = coupling(
            vec![target(false, 0, false, false); 3],
            vec![GainList::Bands(dpcm), GainList::Common(-3)],
        );
        coupling.gain_element_scale = 1;
        // The first list: 1 everywhere.
        assert_eq!(gains(&coupling, 0)[0][..3], [1.0; 3]);
        // Without signs: 5, then 5 - 3, lower by 2^(1/4) a step; -3 higher.
        let g = gains(&coupling, 1);
        assert_eq!((g[0][0], g[0][2]), (2f64.powf(-1.25), 2f64.powf(-0.5)));
        let coupled = coupled(&coupling);
        assert_eq!(gains(&coupling, 2)[3][7], 2f64.powf(0.75));
        assert_eq!(common_gain(&coupling, coupled[2]), 2f64.powf(0.75));
        // With signs, of the sums: 5 is -1 and 2; 2 is +1 and 1; -3 is -1
        // and -2.
        coupling.gain_element_sign = true;
        let g = gains(&coupling, 1);
        assert_eq!((g[0][0], g[0][2]), (-2f64.powf(-0.5), 2f64.powf(-0.25)));
        assert_eq!(common_gain(&coupling, coupled[2]), -2f64.powf(0.5));
        assert_eq!(common_gain(&coupling, coupled[0]), 1.0);
    }

    #[test]
    fn coupling_adds_the_scaled_channel_in_its_coded_bands() {
        let coupling = coupling(
            vec![target(false, 0, false, false); 2],
            vec![GainList::Common(8)],
        );
        let coupled = coupled(&coupling);
        let source = [1.0; COEFFICIENTS];
        let mut dest = [0.5; COEFFICIENTS];
        couple(
            &coupling,
            coupled[1],
            SamplingFrequency::Hz48000,
            &source,
            &mut dest,
        );
        // Bands 0 and 2, coefficients 0 to 3 and 8 to 11, by 2^(-8/8).
        let mut expected = [0.5; COEFFICIENTS];
        expected[..4].fill(1.0);
        expected[8..12].fill(1.0);
        assert_eq!(dest, expected);
    }
}
