// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! The QMF banks of SBR (ISO/IEC 14496-3,
//! 4.6.18.4):
//! the analysis bank of
//! 32 subbands,
//! which splits the core's output (Figure 4.42);
//! and the
//! synthesis banks of 64 subbands (Figure 4.43),
//! and of 32 for the
//! downsampled SBR tool (Figure 4.44),
//! which make the output of the
//! subband samples.

use std::f64::consts::PI;
use std::ops::{Add, AddAssign, Mul, Sub};

use super::tables::QMF_WINDOW;

/// A complex subband sample.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Complex {
    pub re: f64,
    pub im: f64,
}

impl Complex {
    pub const ZERO: Self = Self { re: 0.0, im: 0.0 };

    pub const fn new(re: f64, im: f64) -> Self {
        Self { re, im }
    }

    /// `exp(i theta)`.
    pub fn cis(theta: f64) -> Self {
        let (im, re) = theta.sin_cos();
        Self { re, im }
    }

    /// `X*`.
    pub fn conj(self) -> Self {
        Self::new(self.re, -self.im)
    }

    /// `|X|^2`.
    pub fn norm_sqr(self) -> f64 {
        self.re * self.re + self.im * self.im
    }

    pub fn scale(self, x: f64) -> Self {
        Self::new(self.re * x, self.im * x)
    }
}

impl Add for Complex {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self::new(self.re + other.re, self.im + other.im)
    }
}

impl AddAssign for Complex {
    fn add_assign(&mut self, other: Self) {
        *self = *self + other;
    }
}

impl Sub for Complex {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self::new(self.re - other.re, self.im - other.im)
    }
}

impl Mul for Complex {
    type Output = Self;
    fn mul(self, other: Self) -> Self {
        Self::new(
            self.re * other.re - self.im * other.im,
            self.re * other.im + self.im * other.re,
        )
    }
}

/// The subbands of the analysis bank,
/// and of each QMF subsample of core
/// output.
pub const ANALYSIS_BANDS: usize = 32;

/// The subbands of the synthesis bank.
pub const SYNTHESIS_BANDS: usize = 64;

/// The analysis bank of Figure 4.42:
/// from 32 samples of core output,
/// 32
/// complex subband samples,
/// of `M(k,n) = 2 exp(i pi (k + 0.5)(2n - 0.5) /
/// 64)`.
#[derive(Clone, Debug)]
pub struct Analysis {
    /// `x`,
    /// the latest 320 samples,
    /// the newest first.
    x: [f64; 320],
}

impl Default for Analysis {
    fn default() -> Self {
        Self { x: [0.0; 320] }
    }
}

/// `M(k, n)` of the analysis bank,
/// by `k` and `n`.
fn analysis_matrix() -> &'static [[Complex; 64]; ANALYSIS_BANDS] {
    use std::sync::OnceLock;
    static MATRIX: OnceLock<Box<[[Complex; 64]; ANALYSIS_BANDS]>> = OnceLock::new();
    MATRIX.get_or_init(|| {
        let mut m = Box::new([[Complex::ZERO; 64]; ANALYSIS_BANDS]);
        for (k, row) in m.iter_mut().enumerate() {
            for (n, m) in row.iter_mut().enumerate() {
                let theta = PI / 64.0 * (k as f64 + 0.5) * (2.0 * n as f64 - 0.5);
                *m = Complex::cis(theta).scale(2.0);
            }
        }
        m
    })
}

impl Analysis {
    /// Whether the samples the bank keeps are within `limit` of zero.
    pub fn within(&self, limit: f64) -> bool {
        self.x.iter().all(|x| x.abs() <= limit)
    }

    /// The subband samples `W[k][l]` of the QMF subsample of `input`,
    /// 32
    /// samples of core output,
    /// the oldest first.
    pub fn analyze(&mut self, input: &[f64]) -> [Complex; ANALYSIS_BANDS] {
        debug_assert_eq!(input.len(), ANALYSIS_BANDS);
        self.x.copy_within(..320 - 32, 32);
        // x[31] takes the first new sample, x[0] the last.
        for (x, &sample) in self.x[..32].iter_mut().rev().zip(input) {
            *x = sample;
        }
        // z[n] = x[n] c[2n]; u[n] = z[n] + z[n + 64] + ... + z[n + 256].
        let mut u = [0.0; 64];
        for (n, u) in u.iter_mut().enumerate() {
            *u = (0..5)
                .map(|j| self.x[n + 64 * j] * QMF_WINDOW[2 * (n + 64 * j)])
                .sum();
        }
        let matrix = analysis_matrix();
        let mut w = [Complex::ZERO; ANALYSIS_BANDS];
        for (w, row) in w.iter_mut().zip(matrix) {
            for (&u, &m) in u.iter().zip(row) {
                *w += m.scale(u);
            }
        }
        w
    }
}

/// The synthesis bank of Figure 4.43,
/// of `bands` 64,
/// or of the downsampled
/// bank of Figure 4.44,
/// of `bands` 32:
/// from a QMF subsample's `bands`
/// complex subband samples,
/// `bands` output samples.
#[derive(Clone, Debug)]
pub struct Synthesis {
    /// `v`,
    /// of `20 bands` samples,
    /// the newest first.
    v: Vec<f64>,
    bands: usize,
}

/// Adjacent output rows of the QMF synthesis matrix.
/// The 64- and 32-band banks both tile exactly.
/// Using independent outputs
/// gives LLVM two AVX2 vectors or four NEON vectors without reassociating
/// the additions that form each sample.
const LANES: usize = 8;
type Columns = ([f64; LANES], [f64; LANES]);

/// ISO/IEC 14496-3 Figures 4.43 and 4.44.
/// Store N(k,n) in groups of
/// adjacent n for each k.
/// A bank still uses the same set of coefficients.
fn synthesis_matrix(bands: usize) -> &'static [Vec<Columns>] {
    use std::sync::OnceLock;
    type Matrix = Vec<Vec<Columns>>;
    static MATRICES: [OnceLock<Matrix>; 2] = [OnceLock::new(), OnceLock::new()];
    let full = bands == SYNTHESIS_BANDS;
    MATRICES[usize::from(full)].get_or_init(|| {
        let b = bands as f64;
        let offset = if full { 255.0 } else { 127.5 };
        let mut matrix = Vec::with_capacity(2 * bands / LANES);
        for first in (0..2 * bands).step_by(LANES) {
            let mut group = Vec::with_capacity(bands);
            for k in 0..bands {
                let mut re = [0.0; LANES];
                let mut im = [0.0; LANES];
                for lane in 0..LANES {
                    let n = first + lane;
                    let theta = PI / (2.0 * b) * (k as f64 + 0.5) * (2.0 * n as f64 - offset);
                    let c = Complex::cis(theta);
                    re[lane] = c.re / 64.0;
                    im[lane] = c.im / 64.0;
                }
                group.push((re, im));
            }
            matrix.push(group);
        }
        matrix
    })
}

impl Synthesis {
    /// A bank of `bands` subbands,
    /// 64 or 32.
    pub fn new(bands: usize) -> Self {
        debug_assert!(bands == SYNTHESIS_BANDS || bands == ANALYSIS_BANDS);
        Self {
            v: vec![0.0; 20 * bands],
            bands,
        }
    }

    /// Whether the samples the bank keeps are within `limit` of zero.
    pub fn within(&self, limit: f64) -> bool {
        self.v.iter().all(|v| v.abs() <= limit)
    }

    /// The subbands of the bank.
    pub fn bands(&self) -> usize {
        self.bands
    }

    /// Writes the output samples of the QMF subsample `x`,
    /// the subband
    /// samples `X[k][l]` of the bank's subbands,
    /// to `out`.
    pub fn synthesize(&mut self, x: &[Complex], out: &mut [f64]) {
        let bands = self.bands;
        debug_assert!(x.len() >= bands && out.len() == bands);
        let len = self.v.len();
        self.v.copy_within(..len - 2 * bands, 2 * bands);
        // v[n] = sum over k of Re(X[k] N(k, n)).
        let (groups, _) = self.v.as_chunks_mut::<LANES>();
        for (v, rows) in groups.iter_mut().zip(synthesis_matrix(bands)) {
            let mut sums = [0.0; LANES];
            for (sample, (re, im)) in x.iter().zip(rows) {
                for lane in 0..LANES {
                    sums[lane] += sample.re * re[lane] - sample.im * im[lane];
                }
            }
            *v = sums;
        }
        // g from v, w = g c, and each output sample the sum of 10 of w; the
        // window is c for 64 bands, every other coefficient of it for 32.
        let step = SYNTHESIS_BANDS / bands;
        for (k, out) in out.iter_mut().enumerate() {
            let mut sum = 0.0;
            for n in 0..5 {
                let g0 = self.v[4 * bands * n + k];
                let g1 = self.v[4 * bands * n + 3 * bands + k];
                sum += g0 * QMF_WINDOW[step * (2 * bands * n + k)];
                sum += g1 * QMF_WINDOW[step * (2 * bands * n + bands + k)];
            }
            *out = sum;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Upsamples `input` by the analysis bank and a synthesis bank of
    /// `bands`,
    /// the subbands above the analysis bank's silent.
    fn through(input: &[f64], bands: usize) -> Vec<f64> {
        let mut analysis = Analysis::default();
        let mut synthesis = Synthesis::new(bands);
        let mut output = Vec::new();
        for chunk in input.chunks_exact(32) {
            let w = analysis.analyze(chunk);
            let mut x = [Complex::ZERO; 64];
            x[..32].copy_from_slice(&w);
            let mut out = vec![0.0; bands];
            synthesis.synthesize(&x[..bands], &mut out);
            output.extend(out);
        }
        output
    }

    /// The banks pass a tone below the core's Nyquist frequency at its
    /// amplitude,
    /// delayed by 578 samples at twice the rate,
    /// and by 289 at
    /// the same rate through the downsampled bank.
    #[test]
    fn the_banks_pass_a_tone_delayed() {
        let tone = |n: f64, period: f64| (2.0 * PI * n / period).sin();
        let input: Vec<f64> = (0..4096).map(|n| tone(n as f64, 37.0)).collect();
        // At twice the rate, the tone's period is twice as long.
        for (bands, period, delay) in [(64, 74.0, 578.0), (32, 37.0, 289.0)] {
            let output = through(&input, bands);
            let worst = (1500..output.len())
                .map(|n| (output[n] - tone(n as f64 - delay, period)).abs())
                .fold(0.0, f64::max);
            // The banks reconstruct nearly perfectly, to within a ripple.
            assert!(worst < 2e-3, "{bands} bands: {worst}");
        }
        // An impulse comes out where the delay puts it.
        let mut impulse = vec![0.0; 2048];
        impulse[1000] = 1.0;
        let output = through(&impulse, 64);
        assert!((output[2578] - 1.0).abs() < 1e-4);
        let output = through(&impulse, 32);
        assert!((output[1289] - 1.0).abs() < 1e-4);
    }
}
