//! Invented signals shared by the meter's reference checks.

use std::f64::consts::PI;

pub(crate) const RATES: [u32; 4] = [44100, 48000, 96000, 192000];
const FRAMES: usize = 1024;

pub(crate) struct Case {
    pub(crate) label: String,
    pub(crate) rate: u32,
    pub(crate) channels: usize,
    pub(crate) samples: Vec<f32>,
}

fn fade(signal: &mut [f32], channels: usize, ramp: usize) {
    let frames = signal.len() / channels;
    if frames <= 2 * ramp {
        return;
    }
    for frame in 0..ramp {
        let u = frame as f32 / ramp as f32;
        let gain = 0.5 - 0.5 * (PI as f32 * u).cos();
        for channel in 0..channels {
            signal[frame * channels + channel] *= gain;
            signal[(frames - 1 - frame) * channels + channel] *= gain;
        }
    }
}

fn make_signal(
    rate: u32,
    channels: usize,
    kind: &str,
    frequency: f64,
    phase: f64,
    seed: u32,
    clip: f64,
) -> Vec<f32> {
    let mut signal = vec![0.0_f32; FRAMES * channels];
    let mut state = if seed == 0 { 1_u32 } else { seed };
    for frame in 0..FRAMES {
        for channel in 0..channels {
            let time = frame as f64 / f64::from(rate);
            let channel_phase = phase + channel as f64 * 0.17;
            let value = if kind == "tone" {
                0.95 * (2.0 * PI * frequency * time + channel_phase).sin()
            } else if kind == "clipped_tone" {
                let raw = (2.0 * PI * frequency * time + channel_phase).sin();
                let clipped = raw.max(-clip).min(clip);
                0.95 * clipped / clip
            } else if kind == "square" {
                if (2.0 * PI * frequency * time + channel_phase).sin() >= 0.0 {
                    0.999_f64
                } else {
                    -0.999_f64
                }
            } else if kind == "alternating" {
                if frame % 2 == 0 { 1.0_f64 } else { -1.0_f64 }
            } else if kind == "noise_hard" {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                let uniform = (state as f64 / u32::MAX as f64) * 2.0 - 1.0;
                let raw = uniform * 3.0;
                raw.max(-0.98).min(0.98) * 0.99
            } else {
                let mut low = 0.0_f64;
                for harmonic in 1..=12 {
                    low += ((harmonic as f64) * (2.0 * PI * frequency * time + channel_phase)
                        + harmonic as f64 * 0.3)
                        .sin()
                        / harmonic as f64;
                }
                let limited = ((low * 0.9 * 2.2).tanh()) / 0.975;
                limited.max(-0.95).min(0.95) * 0.99
            };
            signal[frame * channels + channel] = value as f32;
        }
    }
    fade(&mut signal, channels, 64);
    return signal;
}

fn add(
    cases: &mut Vec<Case>,
    label: &str,
    rate: u32,
    channels: usize,
    samples: Vec<f32>,
) {
    cases.push(Case {
        label: label.to_string(),
        rate,
        channels,
        samples,
    });
}

pub(crate) fn build_signals() -> Vec<Case> {
    let mut cases: Vec<Case> = Vec::new();
    for &rate in &RATES {
        let mut index = 0_usize;
        let fractions = [0.05, 0.137, 0.211, 0.293, 0.367, 0.451, 0.477];
        let phases = [0.19, 0.71];
        for &fraction in &fractions {
            for &phase in &phases {
                let channels = [1_usize, 2, 6][index % 3];
                let samples = make_signal(
                    rate,
                    channels,
                    "tone",
                    fraction * f64::from(rate),
                    phase,
                    0,
                    1.0,
                );
                add(&mut cases, "tone", rate, channels, samples);
                index += 1;
            }
        }
        for &absolute in &[100.0, 440.0, 997.0, 5000.0, 10000.0, 15000.0, 19000.0] {
            if absolute >= 0.48 * f64::from(rate) {
                continue;
            }
            let channels = [1_usize, 2, 6][index % 3];
            let samples = make_signal(rate, channels, "tone", absolute, 0.37, 0, 1.0);
            add(&mut cases, "tone", rate, channels, samples);
            index += 1;
        }
        for &fraction in &[0.2, 0.451] {
            for &phase in &[0.13, 0.5] {
                for &clip in &[0.6, 0.999] {
                    let channels = [1_usize, 2, 6][index % 3];
                    let samples = make_signal(
                        rate,
                        channels,
                        "clipped_tone",
                        fraction * f64::from(rate),
                        phase,
                        0,
                        clip,
                    );
                    let label = if clip < 0.9 {
                        "clipped_tone"
                    } else {
                        "square"
                    };
                    add(&mut cases, label, rate, channels, samples);
                    index += 1;
                }
            }
        }
        for seed in 1..=2_u32 {
            for channels in [1_usize, 2, 6] {
                let samples = make_signal(rate, channels, "noise_hard", 0.0, 0.0, seed, 1.0);
                add(&mut cases, "noise_hard", rate, channels, samples);
            }
        }
        for &frequency in &[110.0, 997.0] {
            let channels = [1_usize, 2, 6][index % 3];
            let samples = make_signal(rate, channels, "mastered", frequency, 0.0, 3, 1.0);
            add(&mut cases, "mastered", rate, channels, samples);
            index += 1;
        }
        for channels in [1_usize, 2, 6] {
            let samples = make_signal(rate, channels, "alternating", 0.0, 0.0, 0, 1.0);
            add(&mut cases, "alternating", rate, channels, samples);
            let samples = make_signal(rate, channels, "square", 997.0, 0.0, 0, 1.0);
            add(&mut cases, "square_997", rate, channels, samples);
        }
    }
    return cases;
}
