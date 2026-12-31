// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! The IMDCT of clause 15.3.1:
//!
//! `x_{i,n} = 2/N sum_{k=0}^{N/2-1} spec[i][k] cos(2 pi / N (n + n_0)(k +
//! 1/2))` for `0 <= n < N`,
//! with `n_0 = (N/2 + 1) / 2`,
//!
//! computed through a DCT-IV of `N/2` points and a complex DFT of `N/4`.
//!
//! With `M = N/2` and `m = n + M/2`,
//! the cosine's argument is `pi / M (m +
//! 1/2)(k + 1/2)`,
//! so `x_{i,n} = c(m) / M` for the DCT-IV `c(m) =
//! sum_{k=0}^{M-1} spec[i][k] cos(pi / M (m + 1/2)(k + 1/2))`,
//! which is
//! even about `m = -1/2`,
//! odd about `m = M - 1/2`,
//! and changes sign over
//! `2M`.
//! So the DCT-IV's `M` values `Y_m = c(m)`,
//! `0 <= m < M`,
//! give the
//! `N` samples:
//!
//! `x_n = Y_{n + M/2} / M` for `0 <= n < M/2`,
//! `x_n = -Y_{3M/2 - 1 - n} / M` for `M/2 <= n < 3M/2`,
//! and
//! `x_n = -Y_{n - 3M/2} / M` for `3M/2 <= n < 2M`.
//!
//! The DCT-IV,
//! as in chelys's MDCT,
//! takes the `M/2` complex values `v_p =
//! (X_{2p} + i X_{M - 1 - 2p}) e^(-i pi (4p + 1) / 4M)`,
//! their DFT `V_q`,
//! and `W_q = V_q e^(-i pi q / M)`;
//! then `Y_{2q} = Re W_q` and `Y_{M - 1 -
//! 2q} = -Im W_q`.

use std::f64::consts::PI;
use std::sync::OnceLock;

use super::{LONG_WINDOW, SHORT_WINDOW};
use crate::fft::{Complex, Fft};

/// The most lines of a window:
/// the 1024 of a long one.
const MAX_LINES: usize = LONG_WINDOW / 2;

/// `e^(i * angle)`.
fn unit(angle: f64) -> Complex {
    let (im, re) = angle.sin_cos();
    Complex { re, im }
}

/// The IMDCT of one window length,
/// with its twiddle factors precomputed.
#[derive(Debug)]
pub struct Imdct {
    /// `e^(-i pi (4p + 1) / 4M)` for `p < M/2`.
    pre: Vec<Complex>,
    /// `e^(-i pi q / M) / M` for `q < M/2`:
    /// the twiddle after the DFT,
    /// with
    /// the IMDCT's factor of `2/N`.
    post: Vec<Complex>,
    fft: Fft,
}

impl Imdct {
    /// The IMDCT of windows of `N` samples,
    /// `LONG_WINDOW` or
    /// `SHORT_WINDOW`,
    /// shared by every channel.
    pub fn of(len: usize) -> &'static Self {
        static IMDCTS: [OnceLock<Imdct>; 2] = [const { OnceLock::new() }; 2];
        debug_assert!(len == LONG_WINDOW || len == SHORT_WINDOW);
        IMDCTS[usize::from(len == SHORT_WINDOW)].get_or_init(|| Self::new(len))
    }

    fn new(window_len: usize) -> Self {
        let lines = window_len / 2;
        let m = lines as f64;
        Self {
            pre: (0..lines / 2)
                .map(|p| unit(-PI * (4 * p + 1) as f64 / (4.0 * m)))
                .collect(),
            post: (0..lines / 2)
                .map(|q| {
                    let w = unit(-PI * q as f64 / m);
                    Complex {
                        re: w.re / m,
                        im: w.im / m,
                    }
                })
                .collect(),
            fft: Fft::new(lines / 2),
        }
    }

    /// The samples `x_n` of the lines `spec`,
    /// into `x`,
    /// twice as many.
    pub fn transform(&self, spec: &[f64], x: &mut [f64]) {
        let m = 2 * self.pre.len();
        debug_assert_eq!(spec.len(), m);
        debug_assert_eq!(x.len(), 2 * m);
        let mut v = [Complex::default(); MAX_LINES / 2];
        let v = &mut v[..m / 2];
        self.fft.transform_from(
            |p| {
                let folded = Complex {
                    re: spec[2 * p],
                    im: spec[m - 1 - 2 * p],
                };
                folded * self.pre[p]
            },
            v,
        );
        // Y_m / M, into the first M samples for the moment.
        let (y, rest) = x.split_at_mut(m);
        for (q, (v, &post)) in v.iter().zip(&self.post).enumerate() {
            let w = *v * post;
            y[2 * q] = w.re;
            y[m - 1 - 2 * q] = -w.im;
        }
        // The second half of the samples, from Y.
        let half = m / 2;
        for n in m..2 * m {
            rest[n - m] = match n < 3 * half {
                true => -y[3 * half - 1 - n],
                false => -y[n - 3 * half],
            };
        }
        // The first half, in place of Y: it reads only Y_{M/2} to Y_{M-1},
        // kept before they are overwritten.
        let mut upper = [0.0; MAX_LINES / 2];
        let upper = &mut upper[..half];
        upper.copy_from_slice(&y[half..]);
        for n in 0..half {
            y[n] = upper[n];
            y[half + n] = -upper[half - 1 - n];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The IMDCT as clause 15.3.1 writes it,
    /// summed directly.
    pub fn direct(spec: &[f64]) -> Vec<f64> {
        let n_len = 2.0 * spec.len() as f64;
        let n0 = (n_len / 2.0 + 1.0) / 2.0;
        (0..2 * spec.len())
            .map(|n| {
                let sum: f64 = (spec.iter().enumerate())
                    .map(|(k, &s)| {
                        s * (2.0 * PI / n_len * (n as f64 + n0) * (k as f64 + 0.5)).cos()
                    })
                    .sum();
                2.0 / n_len * sum
            })
            .collect()
    }

    #[test]
    fn matches_the_formula_of_the_standard() {
        for len in [SHORT_WINDOW, LONG_WINDOW] {
            let spec: Vec<f64> = (0..len / 2)
                .map(|k| (k as f64 * 0.731).sin() * 1000.0 + 0.25 * (k as f64 * 0.05).cos())
                .collect();
            let mut x = vec![0.0; len];
            Imdct::of(len).transform(&spec, &mut x);
            let direct = direct(&spec);
            for (n, (fast, direct)) in x.iter().zip(&direct).enumerate() {
                assert!(
                    (fast - direct).abs() < 1e-9,
                    "N = {len}, n = {n}: {fast} against {direct}"
                );
            }
        }
    }
}
