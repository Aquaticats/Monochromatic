// Copyright (c) 2026 StayBlue
// SPDX-License-Identifier: MIT

//! The filterbank (clause 15):
//! each window sequence's lines are
//! transformed by the IMDCT (clause 15.3.1),
//! once over the whole window or
//! once over each of the eight short windows of an `EIGHT_SHORT_SEQUENCE`,
//! windowed by the sequence and its shapes (clause 15.3.2),
//! and overlapped
//! and added with the sequence before (clause 15.3.3).

mod imdct;
mod windows;

use crate::raw_data_block::ics::{COEFFICIENTS, WindowSequence, WindowShape};
use imdct::Imdct;
use windows::window;

/// The samples of a long window,
/// `N`:
/// those of a window sequence.
const LONG_WINDOW: usize = 2 * COEFFICIENTS;
/// The samples of a short window,
/// `N`.
const SHORT_WINDOW: usize = 256;
/// The lines of a short window.
const SHORT_LINES: usize = SHORT_WINDOW / 2;
/// Where the first short window of an `EIGHT_SHORT_SEQUENCE` starts,
/// each
/// of the others `SHORT_LINES` after the one before,
/// and where the short
/// slope of a `LONG_STOP_SEQUENCE` starts (clause 15.3.2,
/// c and d).
const FIRST_SHORT: usize = 448;
/// Where the short slope of a `LONG_START_SEQUENCE` starts (clause 15.3.2,
/// b).
const START_SLOPE: usize = 1472;

/// One channel's filterbank:
/// the right half of the window sequence before,
/// and its shape.
#[derive(Clone, Debug)]
pub struct Filterbank {
    /// `z_{i-1,n+N/2}`,
    /// the windowed samples of the sequence before from
    /// `N/2` on.
    overlap: [f64; COEFFICIENTS],
    /// The `window_shape` of the sequence before,
    /// `None` before the first.
    previous_shape: Option<WindowShape>,
}

impl Default for Filterbank {
    /// A filterbank before the first window sequence of its channel.
    ///
    /// Its output for that sequence overlaps silence.
    fn default() -> Self {
        // Spec gap: clause 15.3.3 adds the first sequence's left half to
        // the right half of the sequence before, which it does not have.
        // It is taken as silent, as the output of a channel that started
        // in silence would be. Settled by decoding with ffmpeg and FAAD2
        // (black box): both give the first block of a stream whose first
        // window sequence is loud as an overlap with silence; the test is
        // `the_first_block_decodes_as_ffmpeg_and_faad_decode_it`.
        Self {
            overlap: [0.0; COEFFICIENTS],
            previous_shape: None,
        }
    }
}

impl Filterbank {
    /// Whether every sample it keeps for the next window sequence to
    /// overlap is within `limit` of zero.
    pub fn overlap_within(&self, limit: f64) -> bool {
        self.overlap.iter().all(|x| x.abs() <= limit)
    }

    /// The output samples `out_{i,n}` of a window sequence of `sequence`
    /// and `shape`,
    /// whose lines are `spec`,
    /// in window order,
    /// into `out`.
    pub fn synthesize(
        &mut self,
        spec: &[f64; COEFFICIENTS],
        sequence: WindowSequence,
        shape: WindowShape,
        out: &mut [f64; COEFFICIENTS],
    ) {
        // "For the first block of the bitstream to be decoded the
        // window_shape of the left and right half of the window are
        // identical" (clause 15.3.2).
        let left = self.previous_shape.unwrap_or(shape);
        let right = shape;
        self.previous_shape = Some(right);
        let mut z = [0.0; LONG_WINDOW];
        match sequence {
            WindowSequence::EightShort => {
                // W_0 has the left half of the shape before; W_1 to W_7
                // that of the sequence's own (clause 15.3.2, c).
                let (first, rest) = (window(left, SHORT_WINDOW), window(right, SHORT_WINDOW));
                let mut x = [0.0; SHORT_WINDOW];
                for (j, spec) in spec.chunks_exact(SHORT_LINES).enumerate() {
                    Imdct::of(SHORT_WINDOW).transform(spec, &mut x);
                    let w_left = if j == 0 { first } else { rest };
                    let z = &mut z[FIRST_SHORT + j * SHORT_LINES..][..SHORT_WINDOW];
                    let (z_left, z_right) = z.split_at_mut(SHORT_LINES);
                    let (x_left, x_right) = x.split_at(SHORT_LINES);
                    add_product(z_left, x_left, &w_left[..SHORT_LINES]);
                    add_product(z_right, x_right, &rest[SHORT_LINES..]);
                }
            }
            sequence => {
                Imdct::of(LONG_WINDOW).transform(spec, &mut z);
                let (z_left, z_right) = z.split_at_mut(COEFFICIENTS);
                // The left half: W_LEFT,2048, or zeros, W_LEFT,256 and
                // ones (clause 15.3.2, a, b and d).
                match sequence {
                    WindowSequence::LongStop => {
                        let (zeros, rest) = z_left.split_at_mut(FIRST_SHORT);
                        zeros.fill(0.0);
                        multiply(
                            &mut rest[..SHORT_LINES],
                            &window(left, SHORT_WINDOW)[..SHORT_LINES],
                        );
                    }
                    _ => multiply(z_left, &window(left, LONG_WINDOW)[..COEFFICIENTS]),
                }
                // The right half: W_RIGHT,2048, or ones, W_RIGHT,256 and
                // zeros.
                match sequence {
                    WindowSequence::LongStart => {
                        let rest = &mut z_right[START_SLOPE - COEFFICIENTS..];
                        let (slope, zeros) = rest.split_at_mut(SHORT_LINES);
                        multiply(slope, &window(right, SHORT_WINDOW)[SHORT_LINES..]);
                        zeros.fill(0.0);
                    }
                    _ => multiply(z_right, &window(right, LONG_WINDOW)[COEFFICIENTS..]),
                }
            }
        }
        // out_{i,n} = z_{i,n} + z_{i-1,n+N/2} (clause 15.3.3).
        let (z_left, z_right) = z.split_at(COEFFICIENTS);
        for ((out, &z), &overlap) in out.iter_mut().zip(z_left).zip(&self.overlap) {
            *out = z + overlap;
        }
        self.overlap.copy_from_slice(z_right);
    }
}

/// `z(n) = z(n) * w(n)`.
fn multiply(z: &mut [f64], w: &[f64]) {
    for (z, &w) in z.iter_mut().zip(w) {
        *z *= w;
    }
}

/// `z(n) = z(n) + x(n) * w(n)`.
fn add_product(z: &mut [f64], x: &[f64], w: &[f64]) {
    for ((z, &x), &w) in z.iter_mut().zip(x).zip(w) {
        *z += x * w;
    }
}

#[cfg(test)]
mod tests {
    use std::f64::consts::PI;

    use super::*;

    /// The window `W(n)` of `sequence` (clause 15.3.2),
    /// of a left half of
    /// the shape `left` and a right half of `right`,
    /// written from the
    /// formulas apart from the decoder:
    /// for an `EIGHT_SHORT_SEQUENCE`,
    /// the
    /// window `W_j(n)` of short window `j`.
    fn w(
        sequence: WindowSequence,
        j: usize,
        left: WindowShape,
        right: WindowShape,
        n: usize,
    ) -> f64 {
        let w_left = |len: usize, n: usize| window(left, len)[n];
        let w_right = |len: usize, n: usize| window(right, len)[n];
        match sequence {
            WindowSequence::EightShort => match (j, n) {
                (0, 0..128) => w_left(256, n),
                _ => w_right(256, n),
            },
            WindowSequence::OnlyLong => match n {
                0..1024 => w_left(2048, n),
                _ => w_right(2048, n),
            },
            WindowSequence::LongStart => match n {
                0..1024 => w_left(2048, n),
                1024..1472 => 1.0,
                1472..1600 => w_right(256, n + 128 - 1472),
                _ => 0.0,
            },
            WindowSequence::LongStop => match n {
                0..448 => 0.0,
                448..576 => w_left(256, n - 448),
                576..1024 => 1.0,
                _ => w_right(2048, n),
            },
        }
    }

    /// The MDCT of the encoder (clause C.3.1.2),
    /// summed directly:
    /// `X_k = 2
    /// sum_{n=0}^{N-1} z_n cos(2 pi / N (n + n_0)(k + 1/2))`.
    fn mdct(z: &[f64]) -> Vec<f64> {
        let n_len = z.len() as f64;
        let n0 = (n_len / 2.0 + 1.0) / 2.0;
        (0..z.len() / 2)
            .map(|k| {
                let sum: f64 = (z.iter().enumerate())
                    .map(|(n, &z)| {
                        z * (2.0 * PI / n_len * (n as f64 + n0) * (k as f64 + 0.5)).cos()
                    })
                    .sum();
                2.0 * sum
            })
            .collect()
    }

    /// The lines of the window sequence over the 2048 samples `x`,
    /// by the
    /// encoder's windowing (clause C.3.1.1),
    /// in window order.
    fn analyse(
        x: &[f64],
        sequence: WindowSequence,
        left: WindowShape,
        right: WindowShape,
    ) -> [f64; COEFFICIENTS] {
        let mut spec = [0.0; COEFFICIENTS];
        match sequence {
            WindowSequence::EightShort => {
                for j in 0..8 {
                    let start = 448 + 128 * j;
                    let z: Vec<f64> = (0..256)
                        .map(|n| x[start + n] * w(sequence, j, left, right, n))
                        .collect();
                    spec[128 * j..][..128].copy_from_slice(&mdct(&z));
                }
            }
            _ => {
                let z: Vec<f64> = (0..2048)
                    .map(|n| x[n] * w(sequence, 0, left, right, n))
                    .collect();
                spec.copy_from_slice(&mdct(&z));
            }
        }
        spec
    }

    /// Time domain aliasing cancellation across every meaningful transition
    /// between window sequences (clause 15.3.1),
    /// with either shape and
    /// both:
    /// the output,
    /// a block late,
    /// is the input.
    #[test]
    fn reconstructs_the_input_across_every_transition() {
        use WindowSequence::*;
        let sequences = [
            EightShort, EightShort, LongStop, OnlyLong, OnlyLong, LongStart, EightShort, LongStop,
            LongStart, LongStop, OnlyLong, LongStart, LongStop, LongStart, EightShort, EightShort,
            LongStop, OnlyLong,
        ];
        let input: Vec<f64> = (0..(sequences.len() + 1) * 1024)
            .map(|t| {
                let t = t as f64;
                8000.0 * (0.013 * t).sin() + 3000.0 * (0.9 * t + 1.0).sin()
                    - 1000.0 * (t * 0.0007).cos()
            })
            .collect();
        use WindowShape::{KaiserBessel, Sine};
        let shapes: [fn(usize) -> WindowShape; 3] = [
            |_| Sine,
            |_| KaiserBessel,
            |i| if i % 3 == 1 { KaiserBessel } else { Sine },
        ];
        for shape in shapes {
            let mut filterbank = Filterbank::default();
            let mut out = [0.0; COEFFICIENTS];
            // The block before the input, silent, as the filterbank takes
            // the overlap before the first sequence.
            let mut x = vec![0.0; 1024];
            x.extend(&input);
            let mut previous = None;
            for (i, &sequence) in sequences.iter().enumerate() {
                let right = shape(i);
                let left = previous.unwrap_or(right);
                previous = Some(right);
                let spec = analyse(&x[1024 * i..][..2048], sequence, left, right);
                filterbank.synthesize(&spec, sequence, right, &mut out);
                for (n, (&out, &x)) in out.iter().zip(&x[1024 * i..]).enumerate() {
                    assert!(
                        (out - x).abs() < 1e-6,
                        "sequence {i} {sequence:?}, sample {n}: {out} against {x}"
                    );
                }
            }
        }
    }
}
