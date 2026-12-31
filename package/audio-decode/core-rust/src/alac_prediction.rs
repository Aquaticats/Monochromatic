// SPDX-License-Identifier: LGPL-3.0-or-later
//! Restore samples from Apple Lossless linear prediction errors.
//! Rust port of FFmpeg n9.1 libavcodec/alac.c lpc_prediction.
//! Copyright (c) 2005 David Hammerton.
//! Original licence LGPL-2.1-or-later.
//! The predictor is adaptive:
//! each prediction error updates the next sample's coefficients.

use super::{
    Config,
    bits::Bits,
    invalid,
};
use std::io;

/// Five bits encode an order.
/// The all-ones value denotes simple differences.
const DIFFERENCES: usize = (1 << 5) - 1;
/// Prediction mode 15 applies one extra first-order pass before the normal predictor.
const DOUBLE_PASS: u32 = 15;

/// Read coefficients in coded order and store the oldest sample's weight first.
pub(super) struct Predictor {
    double_pass: bool,
    quant: u32,
    multiplier: u32,
    order: usize,
    weights: [i16; DIFFERENCES],
}

impl Predictor {
    /// The channel headers precede both the low bytes and the coded residuals.
    pub(super) fn read(
        bits: &mut Bits<'_>,
        config: &Config,
    ) -> io::Result<Self> {
        let mode = bits.take(4)?;
        if !matches!(mode, 0 | DOUBLE_PASS) {
            return Err(invalid("Unknown ALAC prediction mode"));
        }
        let quant = bits.take(4)?;
        let multiplier = bits.take(3)? * config.history_multiplier / 4;
        let order = bits.take(5)? as usize;
        let mut weights = [0; DIFFERENCES];
        for coefficient in weights[..order].iter_mut().rev() {
            *coefficient = bits.take(u16::BITS)? as i16;
        }
        return Ok(Self {
            double_pass: mode == DOUBLE_PASS,
            quant,
            multiplier,
            order,
            weights,
        });
    }

    /// What:
    /// Recover one whole channel in place.
    /// Why:
    /// Each packet contains independent prediction history.
    /// Reusing the
    /// same allocation after an error or seek does not affect the waveform.
    /// In TypeScript,
    /// `readErrors(samples); undoDifferences(samples); predict(samples)`.
    pub(super) fn decode(
        &mut self,
        bits: &mut Bits<'_>,
        config: &Config,
        width: u32,
        samples: &mut [i32],
    ) -> io::Result<()> {
        if !bits.residuals(config, self.multiplier, width, samples)? {
            return Ok(());
        }
        let clip = i32::BITS - width;
        if self.double_pass {
            integrate(samples, clip);
        }
        if self.order == 0 {
            return Ok(());
        }
        if self.order == DIFFERENCES {
            integrate(samples, clip);
            return Ok(());
        }
        // The final packet may be shorter than the predictor warm-up.
        let warm = (self.order + 1).min(samples.len());
        integrate(&mut samples[..warm], clip);
        // Fixed orders let LLVM specialize the multiply and weight update loops.
        // Apple's dp_dec.c specializes 4 and 8. tone.alac.m4a uses 6 and 4,
        // and seek.alac.m4a uses 4 in every packet.
        match self.order {
            4 => self.restore::<4>(samples, clip),
            6 => self.restore::<6>(samples, clip),
            8 => self.restore::<8>(samples, clip),
            _ => self.restore::<0>(samples, clip),
        }
        return Ok(());
    }

    /// What:
    /// Predict each sample relative to the value preceding the filter window.
    /// Why:
    /// Both multiplication and addition use 32-bit modular arithmetic.
    /// The original bit width determines sign extension of each resulting sample.
    /// In TypeScript,
    /// use Math.imul for integral products and signed shifts for clipping.
    fn restore<const FIXED: usize>(
        &mut self,
        samples: &mut [i32],
        clip: u32,
    ) {
        let size = if FIXED == 0 { self.order } else { FIXED };
        let weights = &mut self.weights[..size];
        // A shift of zero needs no rounding, including streams with a unit divisor.
        let half = (1i32 << self.quant) >> 1;
        for index in size + 1..samples.len() {
            let (past, next) = samples.split_at_mut(index);
            let residual = next[0];
            let base = past[index - size - 1];
            let window = &past[index - size..];
            let mut sum = half;
            for n in 0..size {
                let value = window[n].wrapping_sub(base);
                sum = sum.wrapping_add(value.wrapping_mul(i32::from(weights[n])));
            }
            let sample = (sum >> self.quant)
                .wrapping_add(base)
                .wrapping_add(residual);
            next[0] = (sample << clip) >> clip;
            if residual == 0 {
                continue;
            }
            // Adjust from oldest to newest. For a negative error, shift a
            // negative product: arithmetic right shift must round down.
            let direction = residual.signum();
            let mut remaining = residual;
            for n in 0..size {
                let delta = base.wrapping_sub(window[n]);
                let step = delta.signum() * direction;
                weights[n] = weights[n].wrapping_sub(step as i16);
                let scaled = delta.wrapping_mul(step) >> self.quant;
                remaining = remaining.wrapping_sub(scaled.wrapping_mul(n as i32 + 1));
                if remaining.wrapping_mul(direction) <= 0 {
                    break;
                }
            }
        }
    }
}

/// The first sample is absolute.
/// Add each following difference to the
/// preceding reconstructed value and sign-extend only the transmitted bits.
fn integrate(
    samples: &mut [i32],
    clip: u32,
) {
    if let Some((&mut first, tail)) = samples.split_first_mut() {
        let mut previous = first;
        for sample in tail {
            previous = (previous.wrapping_add(*sample) << clip) >> clip;
            *sample = previous;
        }
    }
}
