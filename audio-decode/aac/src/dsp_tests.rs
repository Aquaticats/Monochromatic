//! What:
//!     Unit tests for the numerical core in `dsp`:
//!     dequantisation,
//!     scalefactor gains,
//!     the direct MDCT and IMDCT,
//!     the windows,
//!     the fast f64 MDCT/IMDCT against the direct oracles,
//!     and the Radix2Fft plans.
//! Why:
//!     The repository linter requires unit tests in a sidecar file named `*_tests.rs`.
//!     These tests compare every fast path with its direct oracle at the sample level and check the table formulas.

use super::mdct_fft::imdct_fast;
use super::*;

/// The fast FFT-based MDCT must match the direct O(N²) oracle at both block sizes,
/// on raw and encoder-scaled (×32768) input.
#[test]
#[cfg_attr(miri, ignore = "too slow to interpret: over 2 minutes under Miri")]
fn mdct_fast_matches_direct() {
    for &n in &[256usize, 2048] {
        for &scale in &[1.0f32, 32768.0] {
            let x: Vec<f32> = (0..n)
                .map(|i| {
                    return scale
                        * (0.3 * (i as f64 * 0.021).sin() + 0.2 * (i as f64 * 0.005).cos()) as f32;
                })
                .collect();
            let (a, b) = (mdct(&x), mdct_fast(&x));
            let tol = 2e-3 * scale.max(1.0);
            for k in 0..n / 2 {
                assert!(
                    (a[k] - b[k]).abs() < tol,
                    "n={n} scale={scale} k={k}: {} vs {}",
                    a[k],
                    b[k]
                );
            }
        }
    }
}

/// The fast IMDCT must match the direct O(N²) oracle at every size the codecs use (2048/256 AAC-LC,
/// 1920/240 for 960-frame and 1024/960 for LD/ELD once
/// they exist fall back to the oracle until they get their own core),
/// on broadband input at the decoder's ~16-bit scale.
#[test]
#[cfg_attr(miri, ignore = "too slow to interpret: over 2 minutes under Miri")]
fn imdct_fast_matches_direct() {
    for &l in &[16usize, 128, 1024] {
        let x: Vec<f32> = (0..l)
            .map(|k| {
                let kf = k as f64;
                return (8000.0 * (kf * 0.37).sin() * (-kf / l as f64).exp()
                    + 300.0 * (kf * 1.9).cos()) as f32;
            })
            .collect();
        let (a, b) = (imdct(&x), imdct_fast(&x));
        let peak = a.iter().fold(0f32, |m, v| return m.max(v.abs()));
        for i in 0..2 * l {
            assert!(
                (a[i] - b[i]).abs() <= 1e-4 * peak.max(1.0),
                "l={l} i={i}: {} vs {}",
                a[i],
                b[i]
            );
        }
    }
}

/// The decisive correctness check:
/// windowed MDCT → IMDCT → windowed overlap-add reconstructs the original signal in the steady-state region
/// (TDAC).
/// If the IMDCT/window math is wrong,
/// this fails.
#[test]
fn mdct_imdct_overlap_add_perfectly_reconstructs() {
    let n = 64usize;
    let half = n / 2;
    let w = sine_window(n);
    // A deterministic, broadband test signal.
    let len = 4 * n;
    let signal: Vec<f32> = (0..len)
        .map(|i| return (0.3 * (i as f64 * 0.21).sin() + 0.2 * (i as f64 * 0.05).cos()) as f32)
        .collect();

    let mut out = vec![0f32; len];
    let mut p = 0;
    while p + n <= len {
        let framed: Vec<f32> = (0..n).map(|i| return signal[p + i] * w[i]).collect();
        let synth = imdct(&mdct(&framed));
        for i in 0..n {
            out[p + i] += synth[i] * w[i];
        }
        p += half;
    }

    // Interior (≥ one full frame from each edge) must match the input.
    for i in n..(len - n) {
        assert!(
            (out[i] - signal[i]).abs() < 1e-3,
            "reconstruction error at {i}: {} vs {}",
            out[i],
            signal[i]
        );
    }
}

#[test]
fn dequant_matches_spec_curve() {
    assert_eq!(dequant(0), 0.0);
    assert_eq!(dequant(1), 1.0);
    assert!((dequant(2) - 2f32.powf(4.0 / 3.0)).abs() < 1e-5);
    assert!((dequant(-3) + 3f32.powf(4.0 / 3.0)).abs() < 1e-4);
    // Monotonic and sign-preserving.
    assert!(dequant(10) > dequant(9));
    assert!(dequant(-5) < 0.0);
}

#[test]
fn sf_gain_is_quarter_db_steps() {
    assert!((sf_gain(100) - 1.0).abs() < 1e-6); // sf 100 → unity
    assert!((sf_gain(104) - 2.0).abs() < 1e-5); // +4 → ×2
    assert!((sf_gain(96) - 0.5).abs() < 1e-6); // −4 → ×0.5
}

/// w[n]² + w[n+N/2]² = 1 is the Princen-Bradley condition both AAC windows
/// must satisfy for the filterbank to reconstruct perfectly.
fn assert_princen_bradley(w: &[f32]) {
    let half = w.len() / 2;
    for n in 0..half {
        let s = w[n] * w[n] + w[n + half] * w[n + half];
        assert!((s - 1.0).abs() < 1e-4, "PB violated at {n}: {s}");
    }
}

#[test]
fn sine_window_satisfies_princen_bradley() {
    assert_princen_bradley(&sine_window(256));
}

#[test]
fn kbd_window_satisfies_princen_bradley() {
    assert_princen_bradley(&kbd_window(256, 4.0));
    assert_princen_bradley(&kbd_window(256, 6.0));
}

/// The table lookup must equal the formula bit for bit,
/// on both sides of the table boundary.
#[test]
fn dequant_table_matches_formula() {
    for q in -9000i32..=9000 {
        assert_eq!(
            super::dequant(q).to_bits(),
            super::dequant_formula(q).to_bits(),
            "q={q}"
        );
    }
    for q in [i32::MIN + 1, -100_000, 100_000, i32::MAX] {
        assert_eq!(
            super::dequant(q).to_bits(),
            super::dequant_formula(q).to_bits(),
            "q={q}"
        );
    }
}

#[test]
fn sf_gain_table_matches_formula() {
    for sf in -300..600 {
        assert_eq!(
            super::sf_gain(sf).to_bits(),
            super::sf_gain_formula(sf).to_bits(),
            "sf={sf}"
        );
    }
}
