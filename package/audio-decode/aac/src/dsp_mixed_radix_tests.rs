//! What:
//!     Unit tests for the mixed-radix DCT-IV plans and the `imdct_half`/`mdct_any` dispatchers.
//! Why:
//!     The repository linter requires unit tests in a sidecar file named `*_tests.rs`.
//!     These tests compare the mixed-radix paths with the direct `imdct` and `mdct` oracles.

use super::*;
use crate::dsp::{
    imdct,
    mdct,
};

/// The half IMDCT must equal the middle half of the direct oracle for every frame length the decoder uses,
/// power-of-two or not.
#[test]
#[cfg_attr(miri, ignore = "too slow to interpret: over 2 minutes under Miri")]
fn imdct_half_matches_middle_of_direct() {
    for &l in &[1024usize, 960, 512, 480, 128, 120] {
        let x: Vec<f32> = (0..l)
            .map(|k| {
                return (5000.0 * ((k as f64) * 0.61).sin() / (1.0 + k as f64 * 0.01)) as f32;
            })
            .collect();
        let full = imdct(&x);
        let mut half = vec![0f32; l];
        imdct_half(&x, &mut half, 1.0);
        let peak = full.iter().fold(0f32, |m, v| return m.max(v.abs()));
        for k in 0..l {
            assert!(
                (full[l / 2 + k] - half[k]).abs() <= 1e-4 * peak.max(1.0),
                "l={l} k={k}: {} vs {}",
                full[l / 2 + k],
                half[k]
            );
        }
    }
}

#[test]
#[cfg_attr(miri, ignore = "too slow to interpret: over 2 minutes under Miri")]
fn mdct_any_matches_direct() {
    for &n in &[1920usize, 240, 2048] {
        let x: Vec<f32> = (0..n)
            .map(|i| return ((i as f64 * 0.013).sin() * 0.7) as f32)
            .collect();
        let (a, b) = (mdct(&x), mdct_any(&x));
        for k in 0..n / 2 {
            assert!(
                (a[k] - b[k]).abs() < 2e-3,
                "n={n} k={k}: {} vs {}",
                a[k],
                b[k]
            );
        }
    }
}
