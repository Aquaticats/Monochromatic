// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! The inverse quantization of the spectral coefficients (clause 10.3),
//! and the scalefactors applied to them (clause 11.3.3).

use std::sync::OnceLock;

use crate::raw_data_block::ics::{COEFFICIENTS, ChannelStream};
use crate::sampling_frequency::SamplingFrequency;

/// The largest magnitude of a quantized coefficient (clause 10.3).
const MAX_QUANT: usize = 8191;

/// `SF_OFFSET` (clause 11.3.3).
const SF_OFFSET: i32 = 100;

/// `x^(4/3)` for each magnitude `x` of a quantized coefficient.
fn powers() -> &'static [f64; MAX_QUANT + 1] {
    static POWERS: OnceLock<Box<[f64; MAX_QUANT + 1]>> = OnceLock::new();
    POWERS.get_or_init(|| {
        let mut powers = Box::new([0.0; MAX_QUANT + 1]);
        for (x, power) in powers.iter_mut().enumerate() {
            let x = x as f64;
            *power = x * x.cbrt();
        }
        powers
    })
}

/// `x_invquant = Sign(x_quant) |x_quant|^(4/3)` (clause 10.3).
fn inverse_quantize(x_quant: i32) -> f64 {
    // The reader refuses magnitudes above MAX_QUANT; `get` keeps any other
    // value from indexing out of bounds.
    let magnitude = powers()
        .get(x_quant.unsigned_abs() as usize)
        .copied()
        .unwrap_or(0.0);
    if x_quant < 0 { -magnitude } else { magnitude }
}

/// `gain = 2^(0.25 (sf - SF_OFFSET))`,
/// `get_scale_factor_gain()` (clause
/// 11.3.3).
fn scale_factor_gain(sf: i32) -> f64 {
    (f64::from(sf - SF_OFFSET) * 0.25).exp2()
}

/// The spectral coefficients `x_rescal` of `stream`,
/// at the scalefactor
/// bands of `frequency`,
/// in window order,
/// into `spec`:
/// each quantized
/// coefficient inverse quantized and scaled by its band's scalefactor.
/// Bands of `ZERO_HCB`,
/// and those after `max_sfb`,
/// are zero.
///
/// The caller handles the bands of `NOISE_HCB` and of the intensity
/// codebooks,
/// whose `scalefactors` are not scalefactors and whose
/// coefficients this leaves zero.
pub fn reconstruct(
    stream: &ChannelStream,
    frequency: SamplingFrequency,
    spec: &mut [f64; COEFFICIENTS],
) {
    spec.fill(0.0);
    for (g, sfb, lines) in stream.info.window_bands(frequency) {
        if stream.band_types[g][sfb].spectrum().is_none() {
            continue;
        }
        let gain = scale_factor_gain(stream.scalefactors[g][sfb]);
        for (x_rescal, &x_quant) in spec[lines.clone()].iter_mut().zip(&stream.spectrum[lines]) {
            *x_rescal = inverse_quantize(x_quant) * gain;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverse_quantizes_by_the_power_of_four_thirds() {
        assert_eq!(inverse_quantize(0), 0.0);
        assert_eq!(inverse_quantize(1), 1.0);
        assert_eq!(inverse_quantize(-1), -1.0);
        assert!((inverse_quantize(8) - 16.0).abs() < 1e-12);
        assert!((inverse_quantize(-27) + 81.0).abs() < 1e-12);
        let largest = 8191f64.powf(4.0 / 3.0);
        assert!((inverse_quantize(8191) - largest).abs() < 1e-9 * largest);
        // Out of range, as the reader never gives.
        assert_eq!(inverse_quantize(8192), 0.0);
        assert_eq!(inverse_quantize(i32::MIN), 0.0);
    }

    #[test]
    fn scales_by_a_quarter_power_of_two_per_step() {
        assert_eq!(scale_factor_gain(100), 1.0);
        assert_eq!(scale_factor_gain(104), 2.0);
        assert_eq!(scale_factor_gain(96), 0.5);
        assert!((scale_factor_gain(101) - 2f64.powf(0.25)).abs() < 1e-15);
        assert_eq!(scale_factor_gain(0), 2f64.powi(-25));
        assert_eq!(scale_factor_gain(255), 2f64.powf(38.75));
    }
}
