// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! The decorrelator (ISO/IEC 14496-3,
//! 8.6.5.5):
//! the sub subband samples
//! `s_k(n)` all-pass filtered or delayed into `d_k(n)`,
//! attenuated where
//! transients are.

use std::f64::consts::PI;

use crate::sbr::qmf::Complex;

use super::hybrid::{MAX_SUBBANDS, Resolution};
use super::tables::{
    ALLPASS_COEFFICIENTS, ALLPASS_DELAYS, Band, CENTER_20, CENTER_34, FRACTIONAL_DELAYS, PEAK_DECAY,
};

/// `DECAY_SLOPE`.
const DECAY_SLOPE: f64 = 0.05;
/// `NR_ALLPASS_LINKS`.
const LINKS: usize = 3;
/// `a_Smooth`.
const SMOOTH: f64 = 0.25;
/// `gamma`,
/// the transient impact factor.
const TRANSIENT_IMPACT: f64 = 1.5;
/// `q_phi`,
/// the fractional delay length constant.
const FRACTIONAL_DELAY: f64 = 0.39;
/// The longest delay of a sub subband's samples:
/// that of 14 subsamples of
/// the bands between the all-pass filters' and the short delay's.
const MAX_DELAY: usize = 14;
/// The delay before the all-pass filters,
/// `z^-2`.
const ALLPASS_DELAY: usize = 2;
/// A period of every delay line:
/// 14 and the all-pass filters' 3,
/// 4 and 5
/// divide it.
const PERIOD: usize = 420;

/// What the decorrelator keeps from one subsample to the next.
#[derive(Clone, Debug)]
pub struct Decorrelator {
    resolution: Resolution,
    /// The subsample,
    /// modulo [`PERIOD`].
    time: usize,
    /// The last [`MAX_DELAY`] samples of each sub subband.
    delayed: Box<[[Complex; MAX_DELAY]; MAX_SUBBANDS]>,
    /// The state of each all-pass link of each sub subband that has them,
    /// `w(n - d(m))` of `w = x / (1 - a * g * Q * z^-d)`,
    /// of 5 at most.
    links: Box<[[[Complex; 5]; LINKS]; MAX_SUBBANDS]>,
    /// `P_PeakDecayNrg`,
    /// `P_SmoothNrg` and `P_SmoothPeakDecayDiffNrg` of
    /// each stereo band,
    /// of the subsample before.
    peak: [f64; 34],
    smooth: [f64; 34],
    smooth_difference: [f64; 34],
    /// The constants of each sub subband's filter:
    /// `phi_Fract(k)`,
    /// and of
    /// each link,
    /// `Q_Fract_allpass(k, m)` and `a(m) * g_DecaySlope(k)`.
    phi: Vec<Complex>,
    q: Vec<[Complex; LINKS]>,
    a: Vec<[f64; LINKS]>,
}

impl Decorrelator {
    pub fn new(resolution: Resolution) -> Self {
        // NR_ALLPASS_BANDS and DECAY_CUTOFF (8.6.5.5.1).
        let (allpass, cutoff) = match resolution {
            Resolution::Twenty => (30, 10),
            Resolution::ThirtyFour => (50, 32),
        };
        // fcenter (Tables 8.40 and 8.41).
        let center = |k: usize| match resolution {
            Resolution::Twenty if k < 10 => CENTER_20[k],
            Resolution::Twenty => k as f64 + 0.5 - 7.0,
            Resolution::ThirtyFour if k < 32 => CENTER_34[k],
            Resolution::ThirtyFour => k as f64 + 0.5 - 27.0,
        };
        let phi = (0..allpass)
            .map(|k| Complex::cis(-PI * FRACTIONAL_DELAY * center(k)))
            .collect();
        let q = (0..allpass)
            .map(|k| std::array::from_fn(|m| Complex::cis(-PI * FRACTIONAL_DELAYS[m] * center(k))))
            .collect();
        let a = (0..allpass)
            .map(|k| {
                let slope = match k > cutoff {
                    true => f64::max(0.0, 1.0 - DECAY_SLOPE * (k - cutoff) as f64),
                    false => 1.0,
                };
                std::array::from_fn(|m| ALLPASS_COEFFICIENTS[m] * slope)
            })
            .collect();
        Self {
            resolution,
            time: 0,
            delayed: Box::new([[Complex::ZERO; MAX_DELAY]; MAX_SUBBANDS]),
            links: Box::new([[[Complex::ZERO; 5]; LINKS]; MAX_SUBBANDS]),
            peak: [0.0; 34],
            smooth: [0.0; 34],
            smooth_difference: [0.0; 34],
            phi,
            q,
            a,
        }
    }

    pub fn resolution(&self) -> Resolution {
        self.resolution
    }

    /// Zeros the samples before of the sub subbands from `first` on.
    pub fn reset(&mut self, first: usize) {
        for delayed in self.delayed.iter_mut().skip(first) {
            *delayed = [Complex::ZERO; MAX_DELAY];
        }
        for links in self.links.iter_mut().skip(first) {
            *links = [[Complex::ZERO; 5]; LINKS];
        }
    }

    /// Whether what it keeps is within `limit` of zero.
    pub fn within(&self, limit: f64) -> bool {
        let complex = |x: &Complex| x.re.abs() <= limit && x.im.abs() <= limit;
        self.delayed.iter().flatten().all(complex)
            && self.links.iter().flatten().flatten().all(complex)
            && (self.peak.iter())
                .chain(&self.smooth)
                .chain(&self.smooth_difference)
                .all(|x| x.abs() <= limit)
    }

    /// The decorrelated samples `d` of a subsample's sub subband samples
    /// `s`,
    /// whose stereo bands `bands` gives.
    pub fn decorrelate(&mut self, s: &[Complex], bands: &[Band], d: &mut [Complex]) {
        let resolution = self.resolution;
        let stereo_bands = resolution.bands();
        // Transient detection (8.6.5.5.3).
        let mut power = [0.0; 34];
        for (s, band) in s.iter().zip(bands) {
            power[usize::from(band.band)] += s.norm_sqr();
        }
        let mut gain = [1.0; 34];
        for i in 0..stereo_bands {
            let p = power[i];
            let decayed = PEAK_DECAY * self.peak[i];
            self.peak[i] = if decayed < p { p } else { decayed };
            // H_Smooth(z) = a / (1 + (a - 1) z^-1).
            self.smooth[i] = SMOOTH * p + (1.0 - SMOOTH) * self.smooth[i];
            let difference = self.peak[i] - p;
            self.smooth_difference[i] =
                SMOOTH * difference + (1.0 - SMOOTH) * self.smooth_difference[i];
            if TRANSIENT_IMPACT * self.smooth_difference[i] > self.smooth[i] {
                gain[i] = self.smooth[i] / (TRANSIENT_IMPACT * self.smooth_difference[i]);
            }
        }
        // SHORT_DELAY_BAND.
        let short = match resolution {
            Resolution::Twenty => 42,
            Resolution::ThirtyFour => 62,
        };
        let t = self.time;
        for (k, ((&s, band), d)) in s.iter().zip(bands).zip(d.iter_mut()).enumerate() {
            let delay = match k {
                _ if k < self.phi.len() => ALLPASS_DELAY,
                _ if k < short => MAX_DELAY,
                _ => 1,
            };
            let delayed = &mut self.delayed[k];
            let before = delayed[(t + MAX_DELAY - delay) % MAX_DELAY];
            delayed[t % MAX_DELAY] = s;
            let mut y = before;
            if k < self.phi.len() {
                // H_k(z) = z^-2 phi_Fract(k) times, of each link m,
                // (Q z^-d - a g) / (1 - a g Q z^-d) (8.6.5.5.2).
                y = self.phi[k] * y;
                let links = self.links[k].iter_mut().zip(ALLPASS_DELAYS);
                for ((links, delay), (&q, &a)) in links.zip(self.q[k].iter().zip(&self.a[k])) {
                    let state = &mut links[t % delay];
                    let w = y + (q * *state).scale(a);
                    y = (q * *state) - w.scale(a);
                    *state = w;
                }
            }
            // d_k = G_TransientRatioMapped(k) H_k s_k (8.6.5.5.4).
            *d = y.scale(gain[usize::from(band.band)]);
        }
        self.time = (t + 1) % PERIOD;
    }
}
