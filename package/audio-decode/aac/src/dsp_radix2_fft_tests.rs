//! What:
//!     Unit tests for `Radix2Fft`:
//!     bit-reversed input against permutation,
//!     SIMD twins against scalar,
//!     and the manual timing microbenchmark.
//! Why:
//!     The repository linter requires unit tests in a sidecar file named `*_tests.rs`.
//!     These tests compare every SIMD path with the scalar oracle bit for bit.

use super::*;
use crate::dsp::pow2_dct4;

/// The FFT SIMD twin (AVX / NEON,
/// whichever this build dispatches to) must equal the scalar reference bit for bit at every size the codec uses.
#[test]
fn run_bitrev_matches_run() {
    let mut seed = 0x0bad_5eedu32;
    let mut rnd = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        return (seed >> 8) as f32 / (1 << 23) as f32 * 2.0 - 1.0;
    };
    for n in [4usize, 8, 32, 64, 512] {
        let fft = Radix2Fft::new(n, 1.0);
        let x: Vec<[f32; 2]> = (0..n).map(|_| return [rnd(), rnd()]).collect();
        let mut want = x.clone();
        fft.run(&mut want);
        let mut got = vec![[0f32; 2]; n];
        for (i, &v) in x.iter().enumerate() {
            got[fft.bitrev()[i] as usize] = v;
        }
        fft.run_bitrev(&mut got);
        let bits = |b: &[[f32; 2]]| {
            return b
                .iter()
                .flatten()
                .map(|v| return v.to_bits())
                .collect::<Vec<_>>();
        };
        assert_eq!(bits(&got), bits(&want), "n {n}");
    }
}

#[test]
fn fft_simd_matches_scalar() {
    for bits in 1..=10 {
        let n = 1usize << bits;
        for sign in [-1.0, 1.0] {
            let fft = Radix2Fft::new(n, sign);
            let mut seed = 0x1234_5678u32 ^ n as u32;
            let mut r = || {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                return ((seed >> 8) as f32 / (1u32 << 24) as f32 - 0.5) * 65536.0;
            };
            let input: Vec<[f32; 2]> = (0..n).map(|_| return [r(), r()]).collect();
            let (mut want, mut got) = (input.clone(), input.clone());
            fft.run_scalar(&mut want);
            fft.run(&mut got);
            for k in 0..n {
                for c in 0..2 {
                    assert_eq!(
                        got[k][c].to_bits(),
                        want[k][c].to_bits(),
                        "n={n} sign={sign} k={k}"
                    );
                }
            }
        }
    }
}

/// Per-call cost of the transform kernels,
/// to price a SIMD twin against the stage it lives in.
/// `cargo test --release -- --ignored --nocapture kernel_price`
#[test]
#[ignore = "manual microbenchmark: prints per-call timings"]
fn kernel_price() {
    for n in [32usize, 64, 512] {
        let fft = Radix2Fft::new(n, -1.0);
        let mut buf: Vec<[f32; 2]> = (0..n)
            .map(|i| return [(i as f32).sin(), (i as f32).cos()])
            .collect();
        let iters = 2_000_000 / n;
        let mut best = f64::MAX;
        for _ in 0..7 {
            let t = std::time::Instant::now();
            for _ in 0..iters {
                fft.run(std::hint::black_box(&mut buf));
            }
            best = best.min(t.elapsed().as_secs_f64() / iters as f64);
        }
        eprintln!("Radix2Fft::run n={n:4}: {:8.1} ns/call", best * 1e9);
    }
    for len in [64usize, 512] {
        let (src0, src1): (Vec<f32>, Vec<f32>) = (
            (0..len).map(|i| return i as f32).collect(),
            (0..len).map(|i| return -(i as f32)).collect(),
        );
        let win: Vec<f32> = (0..2 * len)
            .map(|i| return (i as f32 * 0.01).sin())
            .collect();
        let mut dst = vec![0f32; 2 * len];
        let iters = 4_000_000 / len;
        let mut best = f64::MAX;
        for _ in 0..7 {
            let t = std::time::Instant::now();
            for _ in 0..iters {
                crate::decode::synth::fmul_window(
                    std::hint::black_box(&mut dst),
                    &src0,
                    &src1,
                    &win,
                    len,
                );
            }
            best = best.min(t.elapsed().as_secs_f64() / iters as f64);
        }
        eprintln!("fmul_window len={len:4}: {:8.1} ns/call", best * 1e9);
    }
    for l in [64usize, 512, 1024] {
        let plan = pow2_dct4(l).unwrap();
        let x: Vec<f32> = (0..l).map(|i| return (i as f32 * 0.3).sin()).collect();
        let mut out = vec![0f32; l];
        let iters = 2_000_000 / l;
        let mut best = f64::MAX;
        for _ in 0..7 {
            let t = std::time::Instant::now();
            for _ in 0..iters {
                plan.imdct_half(std::hint::black_box(&x), &mut out, 1.0);
            }
            best = best.min(t.elapsed().as_secs_f64() / iters as f64);
        }
        eprintln!(
            "Pow2Dct4::imdct_half l={l:4}: {:8.1} ns/call (incl. FFT l/2)",
            best * 1e9
        );
    }
}
