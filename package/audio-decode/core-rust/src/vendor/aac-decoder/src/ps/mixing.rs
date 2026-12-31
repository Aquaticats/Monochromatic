// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! The stereo parameters' mixing coefficients (ISO/IEC 14496-3,
//! 8.6.5.6):
//! the parameters mapped to the stereo bands,
//! and the coefficients
//! `h11(b)`,
//! `h12(b)`,
//! `h21(b)` and `h22(b)` of each band by procedure Ra
//! or Rb,
//! rotated by the phase parameters.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, SQRT_2};

use crate::sbr::qmf::Complex;

use super::bitstream::MAX_BANDS;
use super::tables::{FROM_20_TO_34, FROM_34_TO_20, ICC_GRID, IID_GRID, IID_GRID_FINE, PHASE_GRID};

/// The coefficients of a stereo band,
/// `[h11, h12, h21, h22]`.
pub type Coefficients = [Complex; 4];

/// The indices of `from` stereo bands,
/// 10,
/// 20 or 34,
/// mapped to `to`,
/// 20 or
/// 34 (8.6.5.6.1):
/// 10 to 20 by duplicating each,
/// and 20 to 34 by Table
/// 8.45,
/// its means of two in integer arithmetic;
/// none,
/// of 0 bands,
/// mapped
/// to the default, 0.
//
// Spec reading: "ANSI-C integer arithmetic" is taken as C99's, whose
// division truncates toward zero, as Rust's does.
pub fn map(indices: &[i8; MAX_BANDS], from: usize, to: usize) -> [i8; MAX_BANDS] {
    let mut out = [0; MAX_BANDS];
    match (from, to) {
        (0, _) => {}
        (10, _) => {
            let twenty = std::array::from_fn(|b| if b < 20 { indices[b / 2] } else { 0 });
            out = map(&twenty, 20, to);
        }
        (20, 34) => {
            for (out, &(a, b)) in out.iter_mut().zip(&FROM_20_TO_34) {
                *out = ((i16::from(indices[a]) + i16::from(indices[b])) / 2) as i8;
            }
        }
        _ => out = *indices,
    }
    out
}

/// The coefficients of 34 stereo bands mapped to 20,
/// by Table 8.46,
/// or of
/// 20 mapped to 34,
/// by Table 8.45,
/// "by substituting idx_b by h_ij(b)"
/// (8.6.5.6.1).
pub fn map_coefficients(h: &[Coefficients; MAX_BANDS], from: usize) -> [Coefficients; MAX_BANDS] {
    let mut out = [[Complex::ZERO; 4]; MAX_BANDS];
    if from == 20 {
        for (out, &(a, b)) in out.iter_mut().zip(&FROM_20_TO_34) {
            *out = std::array::from_fn(|i| (h[a][i] + h[b][i]).scale(0.5));
        }
    } else {
        for (out, &(first, weights)) in out.iter_mut().zip(&FROM_34_TO_20) {
            let total: i32 = weights.iter().sum();
            *out = std::array::from_fn(|i| {
                let sum = (weights.iter().enumerate()).fold(Complex::ZERO, |a, (j, &w)| {
                    a + h[first + j][i].scale(f64::from(w))
                });
                sum.scale(1.0 / f64::from(total))
            });
        }
    }
    out
}

/// The coefficients of a stereo band of IID index `iid`,
/// on the fine grid
/// where `fine`,
/// and ICC index `icc`,
/// by procedure Rb where `rb` and Ra
/// otherwise (8.6.5.6.2).
pub fn coefficients(iid: i8, fine: bool, icc: i8, rb: bool) -> [f64; 4] {
    let iid = match fine {
        true => IID_GRID_FINE[(iid + 15) as usize],
        false => IID_GRID[(iid + 7) as usize],
    };
    let c = 10f64.powf(iid / 20.0);
    let rho = ICC_GRID[icc as usize];
    if !rb {
        let c1 = SQRT_2 / (1.0 + c * c).sqrt();
        let c2 = SQRT_2 * c / (1.0 + c * c).sqrt();
        let alpha = 0.5 * rho.acos();
        let beta = alpha * (c1 - c2) / SQRT_2;
        return [
            (alpha + beta).cos() * c2,
            (beta - alpha).cos() * c1,
            (alpha + beta).sin() * c2,
            (beta - alpha).sin() * c1,
        ];
    }
    // "In order to prevent instabilities".
    let rho = rho.max(0.05);
    let mut alpha = match c == 1.0 {
        false => 0.5 * (2.0 * c * rho / (c * c - 1.0)).atan(),
        true => FRAC_PI_4,
    };
    alpha -= (alpha / FRAC_PI_2).floor() * FRAC_PI_2;
    let mu = 1.0 + (4.0 * rho * rho - 4.0) / (c + 1.0 / c).powi(2);
    let gamma = ((1.0 - mu.sqrt()) / (1.0 + mu.sqrt())).sqrt().atan();
    [
        SQRT_2 * alpha.cos() * gamma.cos(),
        SQRT_2 * alpha.sin() * gamma.cos(),
        -SQRT_2 * alpha.sin() * gamma.sin(),
        SQRT_2 * alpha.cos() * gamma.sin(),
    ]
}

/// The phase that IPD or OPD indices `before2`,
/// `before` and `now`,
/// of the
/// two envelopes before and this one,
/// are smoothed to (8.6.5.6.3.2).
pub fn smoothed(before2: i8, before: i8, now: i8) -> f64 {
    let at = |index: i8| Complex::cis(PHASE_GRID[index as usize] * std::f64::consts::PI);
    let sum = at(before2).scale(0.25) + at(before).scale(0.5) + at(now);
    sum.im.atan2(sum.re)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Of IID 0 and ICC 1,
    /// the defaults,
    /// both procedures give each channel
    /// the mono signal and none of the decorrelated one.
    #[test]
    fn the_default_parameters_copy_the_mono_signal() {
        for rb in [false, true] {
            let h = coefficients(0, false, 0, rb);
            for (h, expected) in h.iter().zip([1.0, 1.0, 0.0, 0.0]) {
                assert!((h - expected).abs() < 1e-12, "{rb}: {h} for {expected}");
            }
        }
    }

    #[test]
    fn ten_bands_map_to_twenty_and_thirty_four() {
        let mut ten = [0; MAX_BANDS];
        for (b, i) in ten.iter_mut().take(10).enumerate() {
            *i = b as i8 - 4;
        }
        let twenty = map(&ten, 10, 20);
        assert_eq!(
            &twenty[..20],
            &[
                -4, -4, -3, -3, -2, -2, -1, -1, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5
            ]
        );
        let thirty_four = map(&ten, 10, 34);
        assert_eq!(thirty_four, map(&twenty, 20, 34));
        // Table 8.45: idx1 of 34 is (idx0 + idx1) / 2 of 20.
        let mut twenty = [0; MAX_BANDS];
        (twenty[0], twenty[1]) = (-3, 0);
        assert_eq!(map(&twenty, 20, 34)[1], -1);
    }
}
