// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! The decoding of the envelope scalefactors and noise floor scalefactors
//! of a frame (ISO/IEC 14496-3,
//! 4.6.18.3.4),
//! from their deltas in time or
//! frequency,
//! and their dequantization,
//! of a single channel or of the two
//! channels of a coupled pair (4.6.18.3.5).

use super::bitstream::{
    ChannelData, MAX_ENVELOPE_BANDS, MAX_ENVELOPES, MAX_NOISE_BANDS, MAX_NOISE_FLOORS,
};
use super::frequency::BandTables;

/// `NOISE_FLOOR_OFFSET` (4.6.18.2.5).
const NOISE_FLOOR_OFFSET: f64 = 6.0;

/// The values of a channel's last envelope and noise floor,
/// which the next
/// frame's first may be delta coded in time from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Previous {
    /// `E'(k, L'E - 1)`,
    /// of `high` resolution.
    pub env: [i32; MAX_ENVELOPE_BANDS],
    /// `r'(L'E - 1)`.
    pub high: bool,
    /// `Q'(k, L'Q - 1)`.
    pub noise: [i32; MAX_NOISE_BANDS],
}

impl Default for Previous {
    /// "Variables used below that originate from the processing of the
    /// previous SBR frame,
    /// are assumed to be zero for the first SBR frame"
    /// (4.6.18.7.1).
    fn default() -> Self {
        Self {
            env: [0; MAX_ENVELOPE_BANDS],
            high: false,
            noise: [0; MAX_NOISE_BANDS],
        }
    }
}

/// The scalefactors of a channel's frame:
/// `E(k, l)` and `Q(k, l)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scalefactors {
    pub env: [[i32; MAX_ENVELOPE_BANDS]; MAX_ENVELOPES],
    pub noise: [[i32; MAX_NOISE_BANDS]; MAX_NOISE_FLOORS],
}

impl Scalefactors {
    /// Decodes the deltas of `data` (4.6.18.3.4),
    /// each step `delta`:
    /// 2 for
    /// the balance of a coupled pair,
    /// 1 otherwise;
    /// from `previous` where
    /// the first envelope or noise floor is coded in time.
    pub fn decode(
        data: &ChannelData,
        tables: &BandTables,
        previous: &Previous,
        delta: i32,
    ) -> Self {
        let grid = &data.grid;
        let mut env = [[0; MAX_ENVELOPE_BANDS]; MAX_ENVELOPES];
        for l in 0..grid.envelopes {
            let high = grid.high(l);
            let bands = tables.envelope(high).len() - 1;
            let sent = &data.env[l][..bands];
            if !data.df_env[l] {
                let mut sum = 0;
                for (e, &d) in env[l].iter_mut().zip(sent) {
                    sum += delta * d;
                    *e = sum;
                }
                continue;
            }
            // gE(k, l) and g(l): the envelope before, and its resolution.
            let (before, before_high) = match l {
                0 => (previous.env, previous.high),
                _ => (env[l - 1], grid.high(l - 1)),
            };
            for (k, &sent) in sent.iter().enumerate() {
                // The band of the envelope before at band k's frequency.
                let i = if high == before_high {
                    k
                } else if high {
                    // fTableLow(i(k)) <= fTableHigh(k) < fTableLow(i(k) + 1).
                    let border = tables.high[k];
                    tables.low.iter().rposition(|&f| f <= border).unwrap_or(0)
                } else {
                    // fTableHigh(i(k)) = fTableLow(k).
                    let border = tables.low[k];
                    tables.high.iter().position(|&f| f == border).unwrap_or(k)
                };
                // Spec gap: the standard does not say what a first envelope
                // coded in time is coded from where a header has changed
                // the tables since the frame before. It is coded from the
                // band of the same index, by the frame before's resolution,
                // and from 0 beyond its bands, as before the first frame.
                let before = before.get(i).copied().unwrap_or(0);
                env[l][k] = before.saturating_add(delta * sent);
            }
        }
        let mut noise = [[0; MAX_NOISE_BANDS]; MAX_NOISE_FLOORS];
        let n_q = tables.n_q();
        for l in 0..grid.noise_floors {
            let sent = &data.noise[l][..n_q];
            if data.df_noise[l] {
                let before = if l == 0 { previous.noise } else { noise[l - 1] };
                for (k, &d) in sent.iter().enumerate() {
                    noise[l][k] = before[k].saturating_add(delta * d);
                }
            } else {
                let mut sum = 0;
                for (q, &d) in noise[l].iter_mut().zip(sent) {
                    sum += delta * d;
                    *q = sum;
                }
            }
        }
        Self { env, noise }
    }

    /// The values of the last envelope and noise floor of `data`'s grid,
    /// for the next frame.
    pub fn last(&self, data: &ChannelData) -> Previous {
        let grid = &data.grid;
        Previous {
            env: self.env[grid.envelopes - 1],
            high: grid.high(grid.envelopes - 1),
            noise: self.noise[grid.noise_floors - 1],
        }
    }
}

/// The dequantized scalefactors of a channel's frame:
/// `EOrig(k, l)` and
/// `QOrig(k, l)`.
#[derive(Clone, Debug, PartialEq)]
pub struct Dequantized {
    pub env: [[f64; MAX_ENVELOPE_BANDS]; MAX_ENVELOPES],
    pub noise: [[f64; MAX_NOISE_BANDS]; MAX_NOISE_FLOORS],
}

/// `a` of 4.6.18.3.5:
/// 2 for steps of 1.5 dB,
/// 1 for 3.0 dB.
fn steps(amp_res: bool) -> f64 {
    if amp_res { 1.0 } else { 2.0 }
}

/// `panOffset` of `bs_amp_res` (4.6.18.2.6):
/// 24 for steps of 1.5 dB,
/// 12 for
/// 3.0 dB.
fn pan_offset(amp_res: bool) -> f64 {
    if amp_res { 12.0 } else { 24.0 }
}

impl Dequantized {
    /// Dequantizes the scalefactors of a single channel,
    /// or of a channel
    /// of a pair that is not coupled.
    //
    // Spec reading: 4.6.18.3.6 requires the noise floor scalefactors to be
    // within 0 to 30, or to 2 panOffset(1) for a coupled pair's balance.
    // That binds the encoder; the decoder dequantizes them as sent, as the
    // reference waveforms of ISO/IEC 14496-26's al_sbr_i_*_new sequences
    // need: their first frames send 31. The test is
    // `sbr_sequences_decode_to_their_reference_waveforms`.
    pub fn single(values: &Scalefactors, data: &ChannelData) -> Self {
        let grid = &data.grid;
        let a = steps(data.amp_res);
        let mut env = [[0.0; MAX_ENVELOPE_BANDS]; MAX_ENVELOPES];
        for (orig, e) in env.iter_mut().zip(&values.env).take(grid.envelopes) {
            for (orig, &e) in orig.iter_mut().zip(e) {
                *orig = 64.0 * (f64::from(e) / a).exp2();
            }
        }
        let mut noise = [[0.0; MAX_NOISE_BANDS]; MAX_NOISE_FLOORS];
        for (orig, q) in noise.iter_mut().zip(&values.noise).take(grid.noise_floors) {
            for (orig, &q) in orig.iter_mut().zip(q) {
                *orig = (NOISE_FLOOR_OFFSET - f64::from(q)).exp2();
            }
        }
        Self { env, noise }
    }

    /// Dequantizes the scalefactors of a coupled pair,
    /// `levels` those of
    /// the first channel and `balances` the second's,
    /// on the first's grid,
    /// into those of the left and the right channel.
    pub fn coupled(
        levels: &Scalefactors,
        balances: &Scalefactors,
        data: &ChannelData,
    ) -> [Self; 2] {
        let grid = &data.grid;
        let amp_res = data.amp_res;
        let a = steps(amp_res);
        let pan = pan_offset(amp_res);
        let mut left = [[0.0; MAX_ENVELOPE_BANDS]; MAX_ENVELOPES];
        let mut right = left;
        for l in 0..grid.envelopes {
            for k in 0..MAX_ENVELOPE_BANDS {
                let (e0, e1) = (f64::from(levels.env[l][k]), f64::from(balances.env[l][k]));
                let level = 64.0 * (e0 / a + 1.0).exp2();
                left[l][k] = level / (1.0 + ((pan - e1) / a).exp2());
                right[l][k] = level / (1.0 + ((e1 - pan) / a).exp2());
            }
        }
        let pan = pan_offset(true);
        let mut noise_left = [[0.0; MAX_NOISE_BANDS]; MAX_NOISE_FLOORS];
        let mut noise_right = noise_left;
        for l in 0..grid.noise_floors {
            for k in 0..MAX_NOISE_BANDS {
                let (q0, q1) = (
                    f64::from(levels.noise[l][k]),
                    f64::from(balances.noise[l][k]),
                );
                let level = (NOISE_FLOOR_OFFSET - q0 + 1.0).exp2();
                noise_left[l][k] = level / (1.0 + (pan - q1).exp2());
                noise_right[l][k] = level / (1.0 + (q1 - pan).exp2());
            }
        }
        [
            Self {
                env: left,
                noise: noise_left,
            },
            Self {
                env: right,
                noise: noise_right,
            },
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sbr::bitstream::Grid;
    use crate::sbr::frequency::BandParameters;

    fn tables() -> BandTables {
        let params = BandParameters {
            start_freq: 5,
            stop_freq: 9,
            freq_scale: 2,
            alter_scale: true,
            xover_band: 0,
            noise_bands: 2,
        };
        BandTables::new(44_100, params).unwrap()
    }

    /// Two envelopes,
    /// of low then high resolution,
    /// and one noise floor.
    fn data() -> ChannelData {
        let mut grid = Grid {
            envelopes: 2,
            noise_floors: 1,
            ..Grid::default()
        };
        grid.freq_res[1] = true;
        ChannelData {
            grid,
            ..ChannelData::default()
        }
    }

    #[test]
    fn deltas_sum_in_frequency_and_in_time_across_resolutions() {
        let t = tables();
        let (n_low, n_high) = (t.n_low(), t.n_high());
        let mut data = data();
        // In frequency from 10, by 1 a band; then in time, by 2 a band, from
        // the low band whose borders hold each high band.
        data.env[0][0] = 10;
        data.env[0][1..n_low].fill(1);
        data.df_env[1] = true;
        data.env[1][..n_high].fill(2);
        data.noise[0][..t.n_q()].fill(3);
        let v = Scalefactors::decode(&data, &t, &Previous::default(), 1);
        for k in 0..n_low {
            assert_eq!(v.env[0][k], 10 + k as i32);
        }
        for k in 0..n_high {
            let i = t.low.iter().rposition(|&f| f <= t.high[k]).unwrap();
            assert_eq!(v.env[1][k], 10 + i as i32 + 2, "{k}");
        }
        assert_eq!(v.noise[0][..t.n_q()], [3, 6, 9, 12, 15][..t.n_q()]);
        // The balance of a pair counts double; the first envelope in time
        // from the frame before, of high resolution, at the high band
        // starting where each low band does.
        let mut previous = Previous {
            high: true,
            ..Previous::default()
        };
        for (k, e) in previous.env.iter_mut().enumerate() {
            *e = 100 * k as i32;
        }
        data.df_env[0] = true;
        data.env[0][..n_low].fill(1);
        let v = Scalefactors::decode(&data, &t, &previous, 2);
        for k in 0..n_low {
            let i = t.high.iter().position(|&f| f == t.low[k]).unwrap();
            assert_eq!(v.env[0][k], 100 * i as i32 + 2);
        }
        assert_eq!(v.last(&data).env[..n_high], v.env[1][..n_high]);
        assert!(v.last(&data).high);
    }

    #[test]
    fn coupled_pairs_dequantize_into_left_and_right() {
        let mut data = data();
        data.grid.envelopes = 1;
        let mut levels = Scalefactors {
            env: [[0; MAX_ENVELOPE_BANDS]; MAX_ENVELOPES],
            noise: [[0; MAX_NOISE_BANDS]; MAX_NOISE_FLOORS],
        };
        levels.env[0][0] = 20;
        levels.noise[0][0] = 4;
        let mut balances = levels.clone();
        // A balance at panOffset: the level in both channels, halved.
        balances.env[0][0] = 24;
        balances.noise[0][0] = 12;
        let [l, r] = Dequantized::coupled(&levels, &balances, &data);
        let single = Dequantized::single(&levels, &data);
        assert!((l.env[0][0] - single.env[0][0]).abs() < 1e-9);
        assert_eq!(l.env[0][0], r.env[0][0]);
        assert_eq!((l.noise[0][0], r.noise[0][0]), (4.0, 4.0));
        // Fully to the left at a balance of 0: 2^(10 + 1) of 64 on the
        // left, 2^-12 of it on the right.
        balances.env[0][0] = 0;
        let [l, r] = Dequantized::coupled(&levels, &balances, &data);
        assert!((l.env[0][0] / (64.0 * 2048.0) - 1.0 / (1.0 + 2f64.powi(12))).abs() < 1e-12);
        assert!((r.env[0][0] / (64.0 * 2048.0) - 1.0 / (1.0 + 2f64.powi(-12))).abs() < 1e-12);
    }
}
