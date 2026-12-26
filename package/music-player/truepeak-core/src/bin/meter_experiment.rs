//! Temporary experiment comparing true-peak interpolation candidates on invented signals.

use std::f64::consts::PI;
use std::hint::black_box;
use std::time::Instant;

const ITU_TAPS: usize = 12;

// ITU-R BS.1770-5 Annex 2, section 3, the 48 kHz 4-phase FIR interpolation table.
const ITU: [[f64; ITU_TAPS]; 4] = [
    [
        0.0017089843750,
        0.0109863281250,
        -0.0196533203125,
        0.0332031250000,
        -0.0594482421875,
        0.1373291015625,
        0.9721679687500,
        -0.1022949218750,
        0.0476074218750,
        -0.0266113281250,
        0.0148925781250,
        -0.0083007812500,
    ],
    [
        -0.0291748046875,
        0.0292968750000,
        -0.0517578125000,
        0.0891113281250,
        -0.1665039062500,
        0.4650878906250,
        0.7797851562500,
        -0.2003173828125,
        0.1015625000000,
        -0.0582275390625,
        0.0330810546875,
        -0.0189208984375,
    ],
    [
        -0.0189208984375,
        0.0330810546875,
        -0.0582275390625,
        0.1015625000000,
        -0.2003173828125,
        0.7797851562500,
        0.4650878906250,
        -0.1665039062500,
        0.0891113281250,
        -0.0517578125000,
        0.0292968750000,
        -0.0291748046875,
    ],
    [
        -0.0083007812500,
        0.0148925781250,
        -0.0266113281250,
        0.0476074218750,
        -0.1022949218750,
        0.9721679687500,
        0.1373291015625,
        -0.0594482421875,
        0.0332031250000,
        -0.0196533203125,
        0.0109863281250,
        0.0017089843750,
    ],
];

const MAX_PHASES: usize = 8;
const MAX_TAPS: usize = 64;

fn cubic_peak(samples: &[f32], channels: usize) -> f32 {
    if channels == 0 {
        return 0.0;
    }
    let mut win = vec![[0.0f32; 4]; channels];
    let mut filled = vec![0usize; channels];
    let mut cursor = 0usize;
    let mut peak = 0.0f32;
    let half = 1.0f32 / 2.0;
    let quarter = half / 2.0;
    let three_quarters = half + quarter;
    for &sample in samples {
        let channel = cursor;
        let window = win[channel];
        let shifted = [window[1], window[2], window[3], sample];
        win[channel] = shifted;
        filled[channel] = (filled[channel] + 1).min(4);
        let mut local = sample.abs();
        if filled[channel] == 4 {
            for t in [quarter, half, three_quarters] {
                let t2 = t * t;
                let t3 = t2 * t;
                let p0 = shifted[0];
                let p1 = shifted[1];
                let p2 = shifted[2];
                let p3 = shifted[3];
                let value = half
                    * (2.0 * p1
                        + (p2 - p0) * t
                        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
                        + (3.0 * p1 - 3.0 * p2 + p3 - p0) * t3);
                local = local.max(value.abs());
            }
        }
        peak = peak.max(local);
        cursor = (cursor + 1) % channels;
    }
    return peak;
}

struct Filters {
    phases: usize,
    taps: usize,
    rows: Vec<[f32; MAX_PHASES]>,
}

fn i0(x: f64) -> f64 {
    let mut sum = 1.0;
    let mut term = 1.0;
    for k in 1..40 {
        term *= (x / 2.0) / k as f64;
        sum += term * term;
    }
    return sum;
}

fn design_kaiser(phases: usize, taps: usize, beta: f64) -> Filters {
    let length = phases * taps;
    let center = (length as f64 - 1.0) / 2.0;
    let mut rows = vec![[0.0f32; MAX_PHASES]; taps];
    let mut sums = vec![0.0f64; phases];
    let norm = i0(beta);
    for tap in 0..taps {
        for phase in 0..phases {
            let index = phases * tap + phase;
            let offset = (index as f64 - center) / phases as f64;
            let u = (offset + taps as f64 / 2.0) / taps as f64;
            let w = if (0.0..=1.0).contains(&u) {
                let inner = 1.0 - (2.0 * u - 1.0) * (2.0 * u - 1.0);
                i0(beta * inner.max(0.0).sqrt()) / norm
            } else {
                0.0
            };
            let sinc = if offset == 0.0 {
                1.0
            } else {
                (PI * offset).sin() / (PI * offset)
            };
            rows[tap][phase] = (sinc * w) as f32;
            sums[phase] += sinc * w;
        }
    }
    for tap in 0..taps {
        for phase in 0..phases {
            rows[tap][phase] = (f64::from(rows[tap][phase]) / sums[phase]) as f32;
        }
    }
    return Filters {
        phases,
        taps,
        rows,
    };
}

fn itu_filters() -> Filters {
    let mut rows = vec![[0.0f32; MAX_PHASES]; ITU_TAPS];
    for tap in 0..ITU_TAPS {
        for phase in 0..4 {
            rows[tap][phase] = ITU[phase][tap] as f32;
        }
    }
    return Filters {
        phases: 4,
        taps: ITU_TAPS,
        rows,
    };
}

fn fir_peak(samples: &[f32], channels: usize, filters: &Filters) -> f32 {
    if channels == 0 {
        return 0.0;
    }
    let taps = filters.taps;
    let phases = filters.phases;
    let mut history = vec![[0.0f32; MAX_TAPS]; channels];
    let mut filled = vec![0usize; channels];
    let mut cursor = 0usize;
    let mut peak = 0.0f32;
    for &sample in samples {
        let channel = cursor;
        let window = &mut history[channel];
        for index in (1..taps).rev() {
            window[index] = window[index - 1];
        }
        window[0] = sample;
        filled[channel] = (filled[channel] + 1).min(taps);
        let mut local = sample.abs();
        if filled[channel] == taps {
            for phase in 0..phases {
                let mut sum = 0.0f32;
                for tap in 0..taps {
                    sum += filters.rows[tap][phase] * window[tap];
                }
                local = local.max(sum.abs());
            }
        }
        peak = peak.max(local);
        cursor = (cursor + 1) % channels;
    }
    return peak;
}

fn reference_weights(oversampling: usize, half_width: usize) -> Vec<Vec<f64>> {
    let mut weights = vec![vec![0.0f64; 2 * half_width + 1]; oversampling];
    for phase in 0..oversampling {
        let frac = phase as f64 / oversampling as f64;
        for offset_index in 0..(2 * half_width + 1) {
            let offset = offset_index as isize - half_width as isize;
            let argument = frac - offset as f64;
            let sinc = if argument == 0.0 {
                1.0
            } else {
                (PI * argument).sin() / (PI * argument)
            };
            let u = (argument + half_width as f64) / (2.0 * half_width as f64);
            let window = if (0.0..=1.0).contains(&u) {
                0.35875 - 0.48829 * (2.0 * PI * u).cos()
                    + 0.14128 * (4.0 * PI * u).cos()
                    - 0.01168 * (6.0 * PI * u).cos()
            } else {
                0.0
            };
            weights[phase][offset_index] = sinc * window;
        }
        let mut sum = 0.0f64;
        for weight in &weights[phase] {
            sum += weight;
        }
        for weight in &mut weights[phase] {
            *weight /= sum;
        }
    }
    return weights;
}

fn reference_peak(
    samples: &[f32],
    channels: usize,
    oversampling: usize,
    weights: &[Vec<f64>],
) -> f64 {
    if channels == 0 {
        return 0.0;
    }
    let half_width = (weights[0].len() - 1) / 2;
    let frames = samples.len() / channels;
    let mut peak = 0.0f64;
    let mut signal = vec![0.0f64; frames + 2 * half_width];
    for channel in 0..channels {
        signal.fill(0.0);
        for frame in 0..frames {
            signal[frame + half_width] = f64::from(samples[frame * channels + channel]);
        }
        for weight in weights {
            for center in 0..frames {
                let mut sum = 0.0f64;
                for offset_index in 0..(2 * half_width + 1) {
                    sum += weight[offset_index] * signal[center + offset_index];
                }
                peak = peak.max(sum.abs());
            }
        }
    }
    return peak;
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
    frames: usize,
    kind: &str,
    frequency: f64,
    phase: f64,
    seed: u32,
    clip: f64,
) -> Vec<f32> {
    let mut signal = vec![0.0f32; frames * channels];
    let mut state = if seed == 0 { 1u32 } else { seed };
    for frame in 0..frames {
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
                if frame % 2 == 0 {
                    1.0_f64
                } else {
                    -1.0_f64
                }
            } else if kind == "noise_hard" {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                let uniform = (state as f64 / u32::MAX as f64) * 2.0 - 1.0;
                let raw = uniform * 3.0;
                raw.max(-0.98).min(0.98) * 0.99
            } else if kind == "mastered" {
                let mut low = 0.0f64;
                for harmonic in 1..=12 {
                    low += ((harmonic as f64)
                        * (2.0 * PI * frequency * time + channel_phase)
                        + harmonic as f64 * 0.3)
                        .sin()
                        / harmonic as f64;
                }
                let raw = low * 0.9;
                let limited = (raw * 2.2).tanh() / 0.975;
                limited.max(-0.95).min(0.95) * 0.99
            } else {
                0.0_f64
            };
            signal[frame * channels + channel] = value as f32;
        }
    }
    fade(&mut signal, channels, 64);
    return signal;
}

struct Case {
    label: String,
    rate: u32,
    channels: usize,
    samples: Vec<f32>,
}

fn build_cases() -> Vec<Case> {
    let rates = [44100u32, 48000, 96000, 192000];
    let fractions = [0.05, 0.071, 0.137, 0.211, 0.293, 0.367, 0.417, 0.451, 0.477];
    let phases = [0.0, 0.19, 0.43, 0.71];
    let mut cases = Vec::new();
    let frames = 1024usize;
    for &rate in &rates {
        let mut tone_index = 0usize;
        for &fraction in &fractions {
            for &phase in &phases {
                let channels = match tone_index % 3 {
                    0 => 1,
                    1 => 2,
                    _ => 6,
                };
                let signal = make_signal(
                    rate,
                    channels,
                    frames,
                    "tone",
                    fraction * f64::from(rate),
                    phase,
                    0,
                    1.0,
                );
                cases.push(Case {
                    label: "tone".to_string(),
                    rate,
                    channels,
                    samples: signal,
                });
                tone_index += 1;
            }
        }
        for &absolute in &[100.0, 440.0, 997.0, 5000.0, 10000.0, 15000.0, 19000.0] {
            if absolute >= 0.48 * f64::from(rate) {
                continue;
            }
            for &phase in &[0.13, 0.37, 0.63] {
                let channels = if ((absolute as usize) / 1000 + 1) % 3 == 0 {
                    6
                } else if ((absolute as usize) / 1000) % 3 == 0 {
                    1
                } else {
                    2
                };
                let signal = make_signal(
                    rate,
                    channels,
                    frames,
                    "tone",
                    absolute,
                    phase,
                    0,
                    1.0,
                );
                cases.push(Case {
                    label: "tone".to_string(),
                    rate,
                    channels,
                    samples: signal,
                });
            }
        }
        let mut extra = 0usize;
        for &fraction in &[0.10, 0.20, 0.30, 0.40, 0.451] {
            for &phase in &[0.13, 0.5] {
                for &clip in &[0.6, 0.999] {
                    let channels = match extra % 3 {
                        0 => 1,
                        1 => 2,
                        _ => 6,
                    };
                    let signal = make_signal(
                        rate,
                        channels,
                        frames,
                        "clipped_tone",
                        fraction * f64::from(rate),
                        phase,
                        0,
                        clip,
                    );
                    cases.push(Case {
                        label: if clip < 0.9 {
                            "clipped_tone 0.6".to_string()
                        } else {
                            "square".to_string()
                        },
                        rate,
                        channels,
                        samples: signal,
                    });
                    extra += 1;
                }
            }
        }
        for seed in 1..=3u32 {
            for channels in [1usize, 2, 6] {
                let signal = make_signal(rate, channels, frames, "noise_hard", 0.0, 0.0, seed, 1.0);
                cases.push(Case {
                    label: "noise_hard".to_string(),
                    rate,
                    channels,
                    samples: signal,
                });
            }
        }
        for &frequency in &[110.0, 997.0] {
            for seed in 1..=2u32 {
                for channels in [1usize, 2, 6] {
                    let signal =
                        make_signal(rate, channels, frames, "mastered", frequency, 0.0, seed, 1.0);
                    cases.push(Case {
                        label: "mastered".to_string(),
                        rate,
                        channels,
                        samples: signal,
                    });
                }
            }
        }
        for channels in [1usize, 2, 6] {
            let alternating = make_signal(rate, channels, frames, "alternating", 0.0, 0.0, 0, 1.0);
            cases.push(Case {
                label: "alternating".to_string(),
                rate,
                channels,
                samples: alternating,
            });
            let square = make_signal(rate, channels, frames, "square", 997.0, 0.0, 0, 1.0);
            cases.push(Case {
                label: "square 997".to_string(),
                rate,
                channels,
                samples: square,
            });
        }
    }
    return cases;
}

fn percentile(sorted: &[f64], fraction: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let index = ((sorted.len() - 1) as f64 * fraction).round() as usize;
    return sorted[index];
}

struct Candidate {
    name: &'static str,
    kind: usize,
    filters: Option<Filters>,
}

fn measure_candidate(case: &Case, candidate: &Candidate) -> f32 {
    if candidate.kind == 0 {
        return cubic_peak(&case.samples, case.channels);
    }
    match &candidate.filters {
        Some(filters) => return fir_peak(&case.samples, case.channels, filters),
        None => return 0.0,
    }
}

fn report(cases: &[Case], reference_peaks: &[f64], candidates: &[Candidate]) {
    for candidate in candidates {
        let mut errors = Vec::with_capacity(cases.len());
        let mut signed_min = 0.0f64;
        let mut signed_max = 0.0f64;
        let mut worst_label = String::new();
        let mut worst_error = 0.0f64;
        for (index, case) in cases.iter().enumerate() {
            let measured = f64::from(measure_candidate(case, candidate));
            let reference = reference_peaks[index];
            let error = 20.0 * (measured / reference).log10();
            errors.push(error.abs());
            signed_min = signed_min.min(error);
            signed_max = signed_max.max(error);
            if error.abs() > worst_error {
                worst_error = error.abs();
                worst_label = case.label.clone();
            }
        }
        errors.sort_by(|a, b| a.partial_cmp(b).unwrap());
        println!(
            "ERRORS {} n={} median={:.4} p99={:.4} worst={:.4} under={:.4} over={:.4} worst_kind={}",
            candidate.name,
            cases.len(),
            percentile(&errors, 0.5),
            percentile(&errors, 0.99),
            errors[errors.len() - 1],
            signed_min,
            signed_max,
            worst_label
        );
        for kind in ["tone", "square", "clipped_tone 0.6", "noise_hard", "mastered", "alternating"] {
            let mut subset = Vec::new();
            for (index, case) in cases.iter().enumerate() {
                if case.label == kind {
                    let measured = f64::from(measure_candidate(case, candidate));
                    let error = 20.0 * (measured / reference_peaks[index]).log10();
                    subset.push(error.abs());
                }
            }
            subset.sort_by(|a, b| a.partial_cmp(b).unwrap());
            if !subset.is_empty() {
                println!(
                    "  KIND {kind} n={} median={:.4} p99={:.4} worst={:.4}",
                    subset.len(),
                    percentile(&subset, 0.5),
                    percentile(&subset, 0.99),
                    subset[subset.len() - 1]
                );
            }
        }
    }
}

fn timing(candidates: &[Candidate]) {
    let frames = 60 * 44100usize;
    let channels = 2usize;
    let signal = make_signal(44100, channels, frames, "mastered", 110.0, 0.0, 7, 1.0);
    let case = Case {
        label: String::new(),
        rate: 44100,
        channels,
        samples: signal,
    };
    for candidate in candidates {
        black_box(measure_candidate(&case, candidate));
    }
    for candidate in candidates {
        let mut times = Vec::new();
        for _round in 0..3 {
            let start = Instant::now();
            let value = black_box(measure_candidate(&case, candidate));
            let elapsed = start.elapsed().as_secs_f64() * 1000.0;
            times.push(elapsed);
            black_box(value);
        }
        times.sort_by(|a, b| a.partial_cmp(b).unwrap());
        println!(
            "TIMING {} median_ms={:.2} range=[{:.2},{:.2}]",
            candidate.name,
            percentile(&times, 0.5),
            times[0],
            times[times.len() - 1]
        );
    }
}

fn main() {
    let cases = build_cases();
    println!("CASES {}", cases.len());
    let reference64 = reference_weights(32, 64);
    let reference128 = reference_weights(32, 128);
    let mut max_diff = 0.0f64;
    for index in 0..cases.len().min(20) {
        let case = &cases[index];
        let a = reference_peak(&case.samples, case.channels, 32, &reference64);
        let b = reference_peak(&case.samples, case.channels, 32, &reference128);
        let diff = (20.0 * (a / b).log10()).abs();
        max_diff = max_diff.max(diff);
    }
    println!("REFERENCE half64_vs_half128_max_db_first20={max_diff:.5}");
    let mut reference_peaks: Vec<f64> = Vec::with_capacity(cases.len());
    for case in &cases {
        reference_peaks.push(reference_peak(
            &case.samples,
            case.channels,
            32,
            &reference64,
        ));
    }
    let candidates = vec![
        Candidate { name: "cubic", kind: 0, filters: None },
        Candidate { name: "itu4x12", kind: 1, filters: Some(itu_filters()) },
        Candidate { name: "kaiser4x48b4", kind: 1, filters: Some(design_kaiser(4, 48, 4.0)) },
        Candidate { name: "kaiser4x64b4", kind: 1, filters: Some(design_kaiser(4, 64, 4.0)) },
        Candidate { name: "hann4x64", kind: 1, filters: Some(design_kaiser(4, 64, 0.0)) },
        Candidate { name: "kaiser8x24b4", kind: 1, filters: Some(design_kaiser(8, 24, 4.0)) },
        Candidate { name: "kaiser8x28b4", kind: 1, filters: Some(design_kaiser(8, 28, 4.0)) },
        Candidate { name: "kaiser8x32b5", kind: 1, filters: Some(design_kaiser(8, 32, 5.0)) },
        Candidate { name: "kaiser8x40b4", kind: 1, filters: Some(design_kaiser(8, 40, 4.0)) },
        Candidate { name: "kaiser8x48b4", kind: 1, filters: Some(design_kaiser(8, 48, 4.0)) },
        Candidate { name: "hann8x64", kind: 1, filters: Some(design_kaiser(8, 64, 0.0)) },
    ];
    report(&cases, &reference_peaks, &candidates);
    let timed = vec![
        Candidate { name: "cubic", kind: 0, filters: None },
        Candidate { name: "itu4x12", kind: 1, filters: Some(itu_filters()) },
        Candidate { name: "kaiser8x28b4", kind: 1, filters: Some(design_kaiser(8, 28, 4.0)) },
        Candidate { name: "kaiser8x32b5", kind: 1, filters: Some(design_kaiser(8, 32, 5.0)) },
        Candidate { name: "kaiser8x48b4", kind: 1, filters: Some(design_kaiser(8, 48, 4.0)) },
    ];
    timing(&timed);
}
