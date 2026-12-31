// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! Perceptual noise substitution (ISO/IEC 14496-3,
//! clause 4.6.13.3):
//! noise
//! in place of the coefficients of the bands of `NOISE_HCB`,
//! at the energy
//! each band's noise energy gives.

use crate::raw_data_block::ics::{COEFFICIENTS, ChannelStream};
use crate::sampling_frequency::SamplingFrequency;

/// The generator of the noise,
/// `gen_rand_vector()`.
//
// Spec gap: the clause leaves the generator to the decoder, but for "A
// suitable random number generator can be realized using one
// multiplication/accumulation per random value". This is a linear
// congruential generator of that cost (Numerical Recipes' constants), whose
// values are never zero, so that the sum of their squares is not either.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Noise(u32);

impl Default for Noise {
    fn default() -> Self {
        Self(0x1f2e_3d4c)
    }
}

impl Noise {
    /// A value in -1 to 1,
    /// never zero.
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (f64::from(self.0 as i32) + 0.5) / 2_147_483_648.0
    }

    /// Fills the bands of `NOISE_HCB` of `stream` in `spec`,
    /// its
    /// coefficients in window order at the scalefactor bands of
    /// `frequency`,
    /// with noise at their noise energies.
    pub fn substitute(
        &mut self,
        stream: &ChannelStream,
        frequency: SamplingFrequency,
        spec: &mut [f64; COEFFICIENTS],
    ) {
        for (g, sfb, lines) in stream.info.window_bands(frequency) {
            if !stream.band_types[g][sfb].is_noise() {
                continue;
            }
            let band = &mut spec[lines];
            let mut nrg = 0.0;
            for x in band.iter_mut() {
                *x = self.next();
                nrg += *x * *x;
            }
            // Spec reading: the clause's `scale *= 2.0^(0.25*noise_nrg
            // [g][sfb]) / sqrt_nrg` multiplies a scale it never sets. It is
            // read as `scale =`, which gives the band the energy that "the
            // overall power of the substituted spectral coefficients"
            // describes: (2^(0.25 noise_nrg))^2.
            let scale = energy_scale(stream.scalefactors[g][sfb]) / nrg.sqrt();
            for x in band.iter_mut() {
                *x *= scale;
            }
        }
    }
}

/// `2^(0.25 noise_nrg)`:
/// the root of the energy of a band of noise.
pub fn energy_scale(noise_nrg: i32) -> f64 {
    (0.25 * f64::from(noise_nrg)).exp2()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raw_data_block::ics::Codebook;

    #[test]
    fn noise_has_the_energy_of_its_band() {
        const FS: SamplingFrequency = SamplingFrequency::Hz48000;
        let mut stream = ChannelStream::default();
        stream.info.max_sfb = 3;
        // Band 0 of codebook 1, bands 1 and 2 of noise at energies 2^(10/2)
        // and 2^(-3/2).
        stream.band_types[0][..3].copy_from_slice(&[Codebook(1), Codebook::NOISE, Codebook::NOISE]);
        stream.scalefactors[0][..3].copy_from_slice(&[100, 10, -3]);
        let mut spec = [0.0; COEFFICIENTS];
        spec[..4].fill(7.0);
        let mut noise = Noise::default();
        noise.substitute(&stream, FS, &mut spec);
        assert_eq!(spec[..4], [7.0; 4]);
        let energy = |lines: &[f64]| lines.iter().map(|x| x * x).sum::<f64>();
        // Bands 1 and 2 are coefficients 4 to 7 and 8 to 11 (Table 46).
        assert!((energy(&spec[4..8]) - 32.0).abs() < 1e-12);
        assert!((energy(&spec[8..12]) - 2f64.powf(-1.5)).abs() < 1e-15);
        assert!(spec[12..].iter().all(|&x| x == 0.0));
        // Each band's noise differs from the last's.
        let shape = |lines: &[f64]| {
            lines
                .iter()
                .map(|x| x / energy(lines).sqrt())
                .collect::<Vec<_>>()
        };
        assert_ne!(shape(&spec[4..8]), shape(&spec[8..12]));
    }
}
