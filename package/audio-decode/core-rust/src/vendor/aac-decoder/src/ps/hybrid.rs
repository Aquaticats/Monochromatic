// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! The hybrid filterbanks (ISO/IEC 14496-3,
//! 8.6.5.3 and 8.6.5.7):
//! the
//! lower QMF subbands split into sub subbands,
//! of 10 and 20 stereo bands
//! (Figures 8.20 and 8.21) or of 34 (Figures 8.22 and 8.23),
//! and added
//! back.

use std::f64::consts::{PI, TAU};
use std::sync::OnceLock;

use crate::sbr::qmf::{Complex, SYNTHESIS_BANDS};

use super::tables::{G0_20, G0_34, G1_34, G12_20, G234_34};

/// The length of the filters that split the lower QMF subbands.
const TAPS: usize = 13;

/// Their delay,
/// in QMF subsamples:
/// the subsamples before and after one
/// that they filter it with.
pub const DELAY: usize = 6;

/// The most QMF subbands that are split:
/// 5,
/// of 34 stereo bands.
pub const SPLIT: usize = 5;

/// The most sub subbands:
/// 91,
/// of 34 stereo bands (`NR_BANDS`,
/// 8.6.5.5.1).
pub const MAX_SUBBANDS: usize = 91;

/// The stereo bands of the parameters,
/// which choose the hybrid
/// filterbank:
/// 10 and 20 have one,
/// 34 another (8.6.5.6.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resolution {
    Twenty,
    ThirtyFour,
}

impl Resolution {
    /// `NR_PAR_BANDS`,
    /// the stereo bands.
    pub fn bands(self) -> usize {
        match self {
            Self::Twenty => 20,
            Self::ThirtyFour => 34,
        }
    }

    /// `NR_BANDS`,
    /// the sub subbands.
    pub fn subbands(self) -> usize {
        match self {
            Self::Twenty => 71,
            Self::ThirtyFour => 91,
        }
    }

    /// The QMF subbands that are split (Table 8.36).
    pub fn split(self) -> usize {
        match self {
            Self::Twenty => 3,
            Self::ThirtyFour => 5,
        }
    }

    /// The sub subband of QMF subband `p` where it is not split:
    /// past the
    /// sub subbands of those that are.
    pub fn subband(self, p: usize) -> usize {
        match self {
            Self::Twenty => p + 7,
            Self::ThirtyFour => p + 27,
        }
    }

    /// The sub subbands that each split QMF subband gives,
    /// in order.
    fn ranges(self) -> &'static [std::ops::Range<usize>] {
        match self {
            Self::Twenty => &[0..6, 6..8, 8..10],
            Self::ThirtyFour => &[0..12, 12..20, 20..24, 24..28, 28..32],
        }
    }
}

/// The filters `G_q^p[n]` of each split QMF subband `p`,
/// by `q` (8.6.5.3).
type Filters = Vec<Vec<[Complex; TAPS]>>;

/// Type A:
/// `g[n] * exp(j * 2 * pi / Q * (q + 1/2) * (n - 6))`.
fn type_a(g: &[f64; TAPS], subbands: usize) -> Vec<[Complex; TAPS]> {
    (0..subbands)
        .map(|q| {
            std::array::from_fn(|n| {
                let phase = TAU / subbands as f64 * (q as f64 + 0.5) * (n as f64 - 6.0);
                Complex::cis(phase).scale(g[n])
            })
        })
        .collect()
}

/// Type B:
/// `g[n] * cos(2 * pi / Q * q * (n - 6))`,
/// of `Q` 2.
fn type_b(g: &[f64; TAPS]) -> Vec<[Complex; TAPS]> {
    (0..2)
        .map(|q| {
            std::array::from_fn(|n| {
                let phase = PI * q as f64 * (n as f64 - 6.0);
                Complex::new(g[n] * phase.cos(), 0.0)
            })
        })
        .collect()
}

fn filters(resolution: Resolution) -> &'static Filters {
    static TWENTY: OnceLock<Filters> = OnceLock::new();
    static THIRTY_FOUR: OnceLock<Filters> = OnceLock::new();
    match resolution {
        // Table 8.36: subband 0 into 8 of type A, 1 and 2 into 2 of type B.
        Resolution::Twenty => {
            TWENTY.get_or_init(|| vec![type_a(&G0_20, 8), type_b(&G12_20), type_b(&G12_20)])
        }
        // Subband 0 into 12, 1 into 8, and 2, 3 and 4 into 4, of type A.
        Resolution::ThirtyFour => THIRTY_FOUR.get_or_init(|| {
            vec![
                type_a(&G0_34, 12),
                type_a(&G1_34, 8),
                type_a(&G234_34, 4),
                type_a(&G234_34, 4),
                type_a(&G234_34, 4),
            ]
        }),
    }
}

/// The sub subband samples `s_k(n)` of a QMF subsample,
/// from `split`,
/// the samples of the split QMF subbands from 6 subsamples before it to 6
/// after,
/// and `row`,
/// those of every QMF subband at it;
/// into `s`.
///
/// The filters' delay is compensated,
/// as for the SBR tool "the hybrid
/// filter structure ... does not introduce any algorithmic delay"
/// (Annex 8.A.3):
/// each sub subband sample is of the QMF subsample's time.
pub fn analyze(
    resolution: Resolution,
    split: &[[Complex; SPLIT]; 2 * DELAY + 1],
    row: &[Complex; SYNTHESIS_BANDS],
    s: &mut [Complex; MAX_SUBBANDS],
) {
    let filters = filters(resolution);
    let mut q = [Complex::ZERO; 12];
    for (p, (filters, range)) in filters.iter().zip(resolution.ranges()).enumerate() {
        // y[n] = sum over i of G[i] * x[n - i], at n 6 subsamples on.
        for (q, filter) in q.iter_mut().zip(filters) {
            *q = (filter.iter().enumerate())
                .map(|(i, &g)| g * split[2 * DELAY - i][p])
                .fold(Complex::ZERO, |a, b| a + b);
        }
        let s = &mut s[range.clone()];
        match (resolution, p) {
            // Figure 8.20: of subband 0, q 6 and 7 first, and q 2 and 5,
            // and 3 and 4, added.
            (Resolution::Twenty, 0) => {
                s.copy_from_slice(&[q[6], q[7], q[0], q[1], q[2] + q[5], q[3] + q[4]]);
            }
            // Of subband 1, q 1 then 0.
            (Resolution::Twenty, 1) => s.copy_from_slice(&[q[1], q[0]]),
            // Figure 8.22, and subband 2 of Figure 8.20: in the order of q.
            _ => s.copy_from_slice(&q[..s.len()]),
        }
    }
    let first = resolution.subband(resolution.split());
    s[first..resolution.subbands()].copy_from_slice(&row[resolution.split()..]);
}

/// The QMF subsample of sub subband samples `s` (Figures 8.21 and 8.23):
/// the sub subbands of each split QMF subband added,
/// the others as they
/// are.
pub fn synthesize(
    resolution: Resolution,
    s: &[Complex; MAX_SUBBANDS],
) -> [Complex; SYNTHESIS_BANDS] {
    let mut row = [Complex::ZERO; SYNTHESIS_BANDS];
    for (x, range) in row.iter_mut().zip(resolution.ranges()) {
        *x = s[range.clone()].iter().fold(Complex::ZERO, |a, &b| a + b);
    }
    let first = resolution.subband(resolution.split());
    row[resolution.split()..].copy_from_slice(&s[first..resolution.subbands()]);
    row
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sub subbands of a split QMF subband add up to it,
    /// as each
    /// type's filters add up to an impulse at their delay:
    /// what is split
    /// and added back is as it was.
    #[test]
    fn analysis_then_synthesis_gives_the_subbands_back() {
        for resolution in [Resolution::Twenty, Resolution::ThirtyFour] {
            let x = |l: usize, p: usize| {
                Complex::new((l * 7 + p) as f64 % 5.0, (l + 3 * p) as f64 % 3.0)
            };
            let split = std::array::from_fn(|l| std::array::from_fn(|p| x(l, p)));
            let row = std::array::from_fn(|p| x(DELAY, p));
            let mut s = [Complex::ZERO; MAX_SUBBANDS];
            analyze(resolution, &split, &row, &mut s);
            let back = synthesize(resolution, &s);
            for (p, (a, b)) in back.iter().zip(&row).enumerate() {
                let near = (a.re - b.re).abs() < 1e-12 && (a.im - b.im).abs() < 1e-12;
                assert!(near, "{resolution:?}, subband {p}: {a:?} for {b:?}");
            }
        }
    }
}
