//! Unit tests for the shared eight-phase true-peak meter.

use super::*;

const EPS: f32 = 1e-4;

// A plain signal long enough for the 52-sample window to fill and interpolate.
fn ramplike(count: usize) -> Vec<f32> {
    let mut samples = Vec::with_capacity(count);
    for index in 0..count {
        let phase = index as f32 * 0.37;
        samples.push(0.8 * phase.sin() + 0.1 * (phase * 2.3).cos());
    }
    return samples;
}

// The filter table sums each phase to unit DC gain, so a steady constant reads its level.
#[test]
fn constant_signal_reads_its_own_level() {
    let samples = vec![0.9_f32; 200];
    let peak = true_peak_interleaved(&samples, 1);
    assert!((peak - 0.9).abs() < EPS, "constant peak {peak}");
}

// A window with fewer than 52 samples reports the raw sample peak and does not ring on zeros.
#[test]
fn short_window_reports_sample_peak_without_zero_ringing() {
    let samples = vec![0.9_f32; TAPS - 1];
    assert_eq!(true_peak_interleaved(&samples, 1), 0.9);
}

// An inter-sample overshoot above equal samples is found once the window is full.
#[test]
fn detects_inter_sample_peak_above_samples() {
    let mut samples = vec![0.0_f32; 60];
    samples.extend([0.9_f32, 0.9]);
    samples.extend(vec![0.0_f32; 60]);
    let peak = true_peak_interleaved(&samples, 1);
    assert!(
        peak > 1.1,
        "inter-sample peak should exceed the 0.9 samples, got {peak}"
    );
    assert!(peak < 1.2, "overshoot stays near the reference, got {peak}");
}

// Silence is a zero peak (the gain math maps that to unity gain), never a NaN.
#[test]
fn silence_is_zero_peak() {
    let samples = [0.0_f32; 128];
    assert_eq!(true_peak_interleaved(&samples, 2), 0.0);
}

// A zero-channel request is handled as silence, not a divide-by-zero.
#[test]
fn zero_channels_is_zero_peak() {
    let samples = [0.5_f32; 8];
    assert_eq!(true_peak_interleaved(&samples, 0), 0.0);
}

// The streaming meter itself also accepts a zero-channel construction without panicking.
#[test]
fn zero_channel_meter_ignores_fed_samples_without_panicking() {
    let mut meter = TruePeakMeter::new(0);
    meter.feed(&[0.5_f32; 8]);
    assert_eq!(meter.peak(), 0.0);
}

// The raw sample magnitude is always a lower bound on the reported peak.
#[test]
fn peak_is_at_least_max_sample() {
    let samples = [0.1_f32, -0.7, 0.3, 0.6, -0.2, 0.4];
    let peak = true_peak_interleaved(&samples, 2);
    assert!(
        peak >= 0.7 - EPS,
        "peak {peak} should be at least the 0.7 sample magnitude"
    );
}

// The channel cursor must persist across feed calls, so splitting a stereo stream at a
// mid-frame (odd) boundary yields the same peak as feeding it whole.
#[test]
fn channel_routing_survives_mid_frame_chunk_split() {
    let mut stereo = Vec::new();
    for frame in 0..200 {
        let left = if frame % 2 == 0 { 0.9 } else { 0.1 };
        let right = if frame % 2 == 0 { -0.2 } else { 0.5 };
        stereo.push(left);
        stereo.push(right);
    }
    let whole = true_peak_interleaved(&stereo, 2);
    let mut meter = TruePeakMeter::new(2);
    for chunk in stereo.chunks(3) {
        meter.feed(chunk);
    }
    let split = meter.peak();
    assert!(
        (whole - split).abs() < 1e-6,
        "whole {whole} vs mid-frame split {split}"
    );
}

// Every block size, including mid-frame splits, gives bitwise the same peak.
#[test]
fn same_answer_for_every_block_size() {
    let mono = ramplike(137);
    let mut stereo = Vec::new();
    for (index, &sample) in mono.iter().enumerate() {
        stereo.push(sample);
        stereo.push(0.5 * (index as f32 * 0.11).sin());
    }
    let mut six = Vec::new();
    for (index, &sample) in mono.iter().enumerate() {
        for channel in 0..6 {
            six.push(sample * (1.0 - channel as f32 * 0.1) + (index + channel) as f32 * 0.001);
        }
    }
    for (name, channels, samples) in [
        ("mono", 1usize, &mono),
        ("stereo", 2, &stereo),
        ("six", 6, &six),
    ] {
        let whole = true_peak_interleaved(samples, channels);
        for block in 1..=64usize {
            let mut meter = TruePeakMeter::new(channels);
            for chunk in samples.chunks(block) {
                meter.feed(chunk);
            }
            assert_eq!(
                whole.to_bits(),
                meter.peak().to_bits(),
                "{name} differs at block size {block}"
            );
        }
        let mut meter = TruePeakMeter::new(channels);
        meter.feed(samples);
        assert_eq!(whole.to_bits(), meter.peak().to_bits(), "{name} whole");
    }
}

// take_peak reads and resets the running max while keeping the window continuous, so the
// max of the per-segment peaks equals the continuous whole-buffer peak exactly.
#[test]
fn take_peak_segments_match_continuous_peak() {
    let mut samples = vec![0.0_f32; 70];
    samples.extend([0.9_f32, 0.9]);
    samples.extend(vec![0.0_f32; 80]);
    let whole = true_peak_interleaved(&samples, 1);
    let mut meter = TruePeakMeter::new(1);
    meter.feed(&samples[0..71]);
    let segment_one = meter.take_peak();
    meter.feed(&samples[71..]);
    let segment_two = meter.take_peak();
    assert!((segment_one.max(segment_two) - whole).abs() < 1e-6);
    assert_eq!(meter.peak(), 0.0);
}

// Feeding sample-by-sample matches feeding the whole buffer (window state persists).
#[test]
fn per_sample_feeding_matches_whole_buffer() {
    let samples = ramplike(120);
    let whole = true_peak_interleaved(&samples, 1);
    let mut meter = TruePeakMeter::new(1);
    for &sample in &samples {
        meter.feed(&[sample]);
    }
    assert!((whole - meter.peak()).abs() < 1e-6);
}

// A stereo signal with a loud right channel and quiet left channel is routed correctly.
#[test]
fn channels_are_independent() {
    let mut stereo = Vec::new();
    for frame in 0..160 {
        let left = 0.1 * (frame as f32 * 0.2).sin();
        let right = 0.9 * (frame as f32 * 0.2).sin();
        stereo.push(left);
        stereo.push(right);
    }
    let both = true_peak_interleaved(&stereo, 2);
    let mut only_right = Vec::new();
    for frame in 0..160 {
        only_right.push(0.0_f32);
        only_right.push(0.9 * (frame as f32 * 0.2).sin());
    }
    let right = true_peak_interleaved(&only_right, 2);
    assert!((both - right).abs() < 1e-5, "both {both} right {right}");
}

// The tables follow the documented Kaiser-windowed sinc design, not hand tuning.
#[test]
fn coefficients_match_the_kaiser_window_design() {
    let phases = PHASES as f64;
    let taps = TAPS as f64;
    let half_delay = (TAPS / 2 - 1) as f64;
    let beta = 3.0_f64;
    let norm = bessel_i0(beta);
    let mut cols = [[0.0_f64; TAPS]; PHASES];
    let mut sums = [0.0_f64; PHASES];
    for age in 0..TAPS {
        for phase in 0..PHASES {
            let offset = age as f64 - half_delay - phase as f64 / phases;
            let u = (offset + taps / 2.0) / taps;
            let window = if (0.0..=1.0).contains(&u) {
                bessel_i0(beta * (1.0 - (2.0 * u - 1.0).powi(2)).max(0.0).sqrt()) / norm
            } else {
                0.0
            };
            let sinc = if offset == 0.0 {
                1.0
            } else {
                (std::f64::consts::PI * offset).sin() / (std::f64::consts::PI * offset)
            };
            cols[phase][age] = sinc * window;
            sums[phase] += sinc * window;
        }
    }
    for phase in 1..PHASES {
        for age in 0..TAPS {
            cols[phase][age] /= sums[phase];
        }
    }
    for age in 0..PAIRS {
        let mirror = TAPS - 1 - age;
        {
            let plus = (cols[1][age] + cols[1][mirror]) * 0.5;
            let minus = (cols[1][age] - cols[1][mirror]) * 0.5;
            for lane in 0..4 {
                assert!((plus - f64::from(PLUS_COEFFICIENTS[age][0][lane])).abs() < 1e-7);
                assert!((minus - f64::from(MINUS_COEFFICIENTS[age][0][lane])).abs() < 1e-7);
            }
        }
        for lane in 0..4 {
            assert!((cols[2][age] - f64::from(PLUS_COEFFICIENTS[age][1][lane])).abs() < 1e-7);
        }
    }
}

fn bessel_i0(x: f64) -> f64 {
    let mut sum = 1.0;
    let mut term = 1.0;
    for k in 1..60 {
        term *= (x / 2.0) / k as f64;
        sum += term * term;
    }
    return sum;
}


// The meter stays within a small multiple of a plain loop over the same samples.
#[test]
fn meter_stays_fast_against_plain_sample_loop() {
    let frames = 20 * 44100;
    let channels = 2;
    let mut samples = Vec::with_capacity(frames * channels);
    let mut state = 7_u32;
    for _ in 0..frames * channels {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let value = (state as f32 / u32::MAX as f32) * 2.0 - 1.0;
        samples.push(value * 0.99);
    }
    let plain_start = std::time::Instant::now();
    let mut plain_peak = 0.0_f32;
    for &sample in &samples {
        plain_peak = plain_peak.max(sample.abs());
    }
    let plain = plain_start.elapsed().as_secs_f64();
    let meter_start = std::time::Instant::now();
    let meter_peak = true_peak_interleaved(&samples, channels);
    let meter = meter_start.elapsed().as_secs_f64();
    let ratio = meter / plain;
    assert!(meter_peak >= plain_peak - 1e-4);
    assert!(
        ratio <= 70.0,
        "meter took {ratio:.1} times the plain sample loop, limit 70"
    );
}
