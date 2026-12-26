//! Reference checks for the true-peak meter on invented signals.
//!
//! The reference oversamples by 32 with a 129-input-sample Blackman-Harris windowed sinc,
//! so it is neither the production meter nor the four-phase recommendation filter.
//! Signals cover tones,
//! clipped tones,
//! hard-clipped noise,
//! mastered-like limited material,
//! full-scale alternating samples,
//! and a 997 Hz square at 44.1,
//! 48,
//! 96 and 192 kHz in mono,
//! stereo and six channels.

use crate::meter::reference_signals_tests::build_signals;
use crate::probe_estimated_peak;
use crate::true_peak_interleaved;
use std::f64::consts::PI;
use std::sync::OnceLock;

const REFERENCE_OVERSAMPLING: usize = 32;
const REFERENCE_HALF_WIDTH: usize = 64;
const PROBE_MARGIN_DB: f64 = 0.30;

struct Measured {
    label: String,
    rate: u32,
    channels: usize,
    samples: Vec<f32>,
    reference_peak: f64,
}

fn sinc(argument: f64) -> f64 {
    if argument == 0.0 {
        return 1.0;
    }
    return (PI * argument).sin() / (PI * argument);
}

fn reference_weights() -> Vec<Vec<f64>> {
    let width = 2 * REFERENCE_HALF_WIDTH + 1;
    let mut weights = vec![vec![0.0_f64; width]; REFERENCE_OVERSAMPLING];
    for phase in 0..REFERENCE_OVERSAMPLING {
        let fraction = phase as f64 / REFERENCE_OVERSAMPLING as f64;
        for offset_index in 0..width {
            let offset = offset_index as isize - REFERENCE_HALF_WIDTH as isize;
            let argument = fraction - offset as f64;
            let u = (argument + REFERENCE_HALF_WIDTH as f64)
                / (2.0 * REFERENCE_HALF_WIDTH as f64);
            let window = if (0.0..=1.0).contains(&u) {
                0.35875 - 0.48829 * (2.0 * PI * u).cos()
                    + 0.14128 * (4.0 * PI * u).cos()
                    - 0.01168 * (6.0 * PI * u).cos()
            } else {
                0.0
            };
            weights[phase][offset_index] = sinc(argument) * window;
        }
        let sum: f64 = weights[phase].iter().sum();
        for weight in &mut weights[phase] {
            *weight /= sum;
        }
    }
    return weights;
}

fn reference_peak(samples: &[f32], channels: usize, weights: &[Vec<f64>]) -> f64 {
    if channels == 0 {
        return 0.0;
    }
    let frames = samples.len() / channels;
    let width = 2 * REFERENCE_HALF_WIDTH + 1;
    let mut signal = vec![0.0_f64; frames + 2 * REFERENCE_HALF_WIDTH];
    let mut peak = 0.0_f64;
    for channel in 0..channels {
        signal.fill(0.0);
        for frame in 0..frames {
            signal[frame + REFERENCE_HALF_WIDTH] =
                f64::from(samples[frame * channels + channel]);
        }
        for weight in weights {
            for center in 0..frames {
                let mut sum = 0.0_f64;
                for offset_index in 0..width {
                    sum += weight[offset_index] * signal[center + offset_index];
                }
                peak = peak.max(sum.abs());
            }
        }
    }
    return peak;
}

fn measured_cases() -> &'static [Measured] {
    static CASES: OnceLock<Vec<Measured>> = OnceLock::new();
    return CASES.get_or_init(build_measured);
}

fn build_measured() -> Vec<Measured> {
    let weights = reference_weights();
    let mut measured = Vec::new();
    for case in build_signals() {
        let reference = reference_peak(&case.samples, case.channels, &weights);
        measured.push(Measured {
            label: case.label,
            rate: case.rate,
            channels: case.channels,
            samples: case.samples,
            reference_peak: reference,
        });
    }
    return measured;
}

fn percentile(sorted: &[f64], fraction: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let index = ((sorted.len() - 1) as f64 * fraction).round() as usize;
    return sorted[index];
}

#[test]
fn agrees_with_32x_windowed_sinc_reference_over_invented_signals() {
    let cases = measured_cases();
    let mut errors = Vec::with_capacity(cases.len());
    let mut signed_min = 0.0_f64;
    let mut signed_max = 0.0_f64;
    let mut worst_label = String::new();
    let mut worst_error = 0.0_f64;
    for case in cases {
        let measured = f64::from(true_peak_interleaved(&case.samples, case.channels));
        let error = 20.0 * (measured / case.reference_peak).log10();
        errors.push(error.abs());
        signed_min = signed_min.min(error);
        signed_max = signed_max.max(error);
        if error.abs() > worst_error {
            worst_error = error.abs();
            worst_label = format!(
                "{} at {} Hz, {} channels",
                case.label, case.rate, case.channels
            );
        }
    }
    errors.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let median = percentile(&errors, 0.5);
    let p99 = percentile(&errors, 0.99);
    let worst = errors[errors.len() - 1];
    println!(
        "REFERENCE meter n={} median={:.4} dB p99={:.4} dB worst={:.4} dB under={:.4} over={:.4} worst={worst_label}",
        cases.len(),
        median,
        p99,
        worst,
        signed_min,
        signed_max
    );
    assert!(median <= 0.05, "median error too large: {median:.4} dB");
    assert!(p99 <= 0.35, "p99 error too large: {p99:.4} dB");
    assert!(
        worst <= 0.5,
        "worst error too large: {worst:.4} dB ({worst_label})"
    );
}

#[test]
fn probe_margin_holds_on_the_invented_signals() {
    let cases = measured_cases();
    let mut worst_window_underread_db = 0.0_f64;
    let mut worst_reference_underread_db = 0.0_f64;
    let mut worst_window_label = String::new();
    let mut worst_reference_label = String::new();
    for case in cases {
        let window_frames = 256_usize;
        let hop = 384_usize;
        let frames = case.samples.len() / case.channels;
        let mut window_max = 0.0_f32;
        let mut start = 0_usize;
        while start + window_frames <= frames {
            let slice =
                &case.samples[start * case.channels..(start + window_frames) * case.channels];
            window_max = window_max.max(true_peak_interleaved(slice, case.channels));
            start += hop;
        }
        let full_meter = f64::from(true_peak_interleaved(&case.samples, case.channels));
        let estimated = probe_estimated_peak(f64::from(window_max), PROBE_MARGIN_DB);
        let window_underread = 20.0 * (full_meter / f64::from(window_max)).log10();
        if window_underread > worst_window_underread_db {
            worst_window_underread_db = window_underread;
            worst_window_label = format!("{} at {} Hz", case.label, case.rate);
        }
        let reference_underread = 20.0 * (case.reference_peak / estimated).log10();
        if reference_underread > worst_reference_underread_db {
            worst_reference_underread_db = reference_underread;
            worst_reference_label = format!("{} at {} Hz", case.label, case.rate);
        }
        assert!(
            estimated >= full_meter,
            "probe margin {PROBE_MARGIN_DB} dB failed on {worst_window_label}: estimated {estimated} full {full_meter}"
        );
    }
    println!(
        "PROBE margin {PROBE_MARGIN_DB} dB worst window under-read {worst_window_underread_db:.4} dB on {worst_window_label}; worst against reference {worst_reference_underread_db:.4} dB on {worst_reference_label}"
    );
}

#[test]
fn candidate_sweep_for_notes() {
    fn i0(x: f64) -> f64 {
        let mut sum = 1.0;
        let mut term = 1.0;
        for k in 1..60 {
            term *= (x / 2.0) / k as f64;
            sum += term * term;
        }
        return sum;
    }
    fn candidate_peak(samples: &[f32], channels: usize, r: usize, t: usize, beta: f64) -> f32 {
        let h = t / 2 - 1;
        let mut cols = vec![vec![0.0_f64; t]; r];
        let mut sums = vec![0.0_f64; r];
        let norm = i0(beta);
        for a in 0..t {
            for p in 0..r {
                let off = a as f64 - h as f64 - p as f64 / r as f64;
                let u = (off + t as f64 / 2.0) / t as f64;
                let w = if (0.0..=1.0).contains(&u) {
                    i0(beta * (1.0 - (2.0 * u - 1.0).powi(2)).max(0.0).sqrt()) / norm
                } else {
                    0.0
                };
                let sinc = if off == 0.0 { 1.0 } else { (PI * off).sin() / (PI * off) };
                cols[p][a] = sinc * w;
                sums[p] += sinc * w;
            }
        }
        for p in 1..r {
            for a in 0..t {
                cols[p][a] /= sums[p];
            }
        }
        let mut ring = vec![vec![0.0_f32; t]; channels];
        let mut filled = vec![0_usize; channels];
        let mut cursor = 0_usize;
        let mut peak = 0.0_f32;
        for &sample in samples {
            let ch = cursor;
            for a in (1..t).rev() {
                ring[ch][a] = ring[ch][a - 1];
            }
            ring[ch][0] = sample;
            filled[ch] = (filled[ch] + 1).min(t);
            let mut local = sample.abs();
            if filled[ch] == t {
                for p in 1..r {
                    let mut sum = 0.0_f32;
                    for a in 0..t {
                        sum += (cols[p][a] as f32) * ring[ch][a];
                    }
                    local = local.max(sum.abs());
                }
            }
            peak = peak.max(local);
            cursor = (cursor + 1) % channels;
        }
        return peak;
    }
    let cases = measured_cases();
    let combos: [(usize, usize, f64); 8] = [
        (4, 32, 3.0), (4, 32, 4.0), (4, 36, 3.0), (4, 40, 3.0),
        (6, 24, 3.0), (6, 28, 3.0), (6, 28, 4.0), (4, 28, 3.0),
    ]; 16] = [
        (4, 44, 3.0), (4, 44, 4.0), (4, 48, 3.0), (4, 48, 4.0),
        (4, 52, 3.0), (4, 56, 3.0), (4, 60, 3.0), (4, 64, 4.0),
        (6, 36, 3.0), (6, 40, 3.0), (6, 44, 3.0), (6, 48, 3.0),
        (8, 32, 3.0), (8, 36, 3.0), (8, 40, 3.0), (8, 40, 4.0),
    ];
    for (r, t, beta) in combos {
        let mut errors = Vec::new();
        let mut worst = 0.0_f64;
        for case in cases {
            let measured = f64::from(candidate_peak(&case.samples, case.channels, r, t, beta));
            let error = (20.0 * (measured / case.reference_peak).log10()).abs();
            errors.push(error);
            worst = worst.max(error);
        }
        errors.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let med = percentile(&errors, 0.5);
        let p99 = percentile(&errors, 0.99);
        println!("SWEEP R{r} T{t} beta{beta}: median {med:.4} p99 {p99:.4} worst {worst:.4}");
    }
}
