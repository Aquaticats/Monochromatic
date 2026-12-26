//! Temporary timing comparison of the production meter,
//! the retired cubic meter and a plain loop.

use std::f64::consts::PI;
use std::hint::black_box;
use std::time::Instant;
use truepeak_core::TruePeakMeter;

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

fn plain_peak(samples: &[f32]) -> f32 {
    let mut peak = 0.0f32;
    for &sample in samples {
        peak = peak.max(sample.abs());
    }
    return peak;
}

fn mastered(rate: u32, channels: usize, frames: usize) -> Vec<f32> {
    let mut signal = vec![0.0f32; frames * channels];
    for frame in 0..frames {
        let time = frame as f64 / f64::from(rate);
        for channel in 0..channels {
            let phase = channel as f64 * 0.17;
            let mut low = 0.0f64;
            for harmonic in 1..=12 {
                low += ((harmonic as f64) * (2.0 * PI * 110.0 * time + phase)
                    + harmonic as f64 * 0.3)
                    .sin()
                    / harmonic as f64;
            }
            let limited = ((low * 0.9 * 2.2).tanh()) / 0.975;
            let value = limited.max(-0.95).min(0.95) * 0.99;
            signal[frame * channels + channel] = value as f32;
        }
    }
    return signal;
}

fn new_peak(samples: &[f32], channels: usize) -> f32 {
    let mut meter = TruePeakMeter::new(channels);
    meter.feed(samples);
    return meter.peak();
}

fn median(values: &mut [f64]) -> f64 {
    values.sort_by(|a, b| a.partial_cmp(b).unwrap());
    return values[values.len() / 2];
}

fn main() {
    let rate = 44100u32;
    let channels = 2usize;
    let frames = 60 * rate as usize;
    let signal = mastered(rate, channels, frames);
    let mut cubic_times = Vec::new();
    let mut new_times = Vec::new();
    let mut plain_times = Vec::new();
    for round in 0..9 {
        if round % 2 == 0 {
            let start = Instant::now();
            let value = black_box(cubic_peak(&signal, channels));
            cubic_times.push(start.elapsed().as_secs_f64() * 1000.0);
            black_box(value);
            let start = Instant::now();
            let value = black_box(new_peak(&signal, channels));
            new_times.push(start.elapsed().as_secs_f64() * 1000.0);
            black_box(value);
            let start = Instant::now();
            let value = black_box(plain_peak(&signal));
            plain_times.push(start.elapsed().as_secs_f64() * 1000.0);
            black_box(value);
        } else {
            let start = Instant::now();
            let value = black_box(new_peak(&signal, channels));
            new_times.push(start.elapsed().as_secs_f64() * 1000.0);
            black_box(value);
            let start = Instant::now();
            let value = black_box(cubic_peak(&signal, channels));
            cubic_times.push(start.elapsed().as_secs_f64() * 1000.0);
            black_box(value);
            let start = Instant::now();
            let value = black_box(plain_peak(&signal));
            plain_times.push(start.elapsed().as_secs_f64() * 1000.0);
            black_box(value);
        }
    }
    let cubic = median(&mut cubic_times);
    let new = median(&mut new_times);
    let plain = median(&mut plain_times);
    println!(
        "TIMING minute_stereo_44100 old_ms={cubic:.2} new_ms={new:.2} ratio_to_old={:.3} plain_ms={plain:.2} ratio_to_plain={:.2} old_vs_plain={:.2} old_range=[{:.2},{:.2}] new_range=[{:.2},{:.2}]",
        new / cubic,
        new / plain,
        cubic / plain,
        cubic_times.iter().cloned().fold(f64::INFINITY, f64::min),
        cubic_times.iter().cloned().fold(0.0f64, f64::max),
        new_times.iter().cloned().fold(f64::INFINITY, f64::min),
        new_times.iter().cloned().fold(0.0f64, f64::max),
    );
    println!(
        "PEAKS old={:.5} new={:.5} plain={:.5}",
        cubic_peak(&signal, channels),
        new_peak(&signal, channels),
        plain_peak(&signal)
    );
}
