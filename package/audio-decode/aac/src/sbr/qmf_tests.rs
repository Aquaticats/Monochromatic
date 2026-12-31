// SPDX-License-Identifier: LGPL-3.0-or-later
//! Tests for the SBR QMF banks.
use super::scalar::{
    ana_fold_scalar,
    ana_post_scalar,
    dct_post_scalar,
    qmf_window_scalar,
    split_slot_scalar,
};
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
use super::x86_64::qmf_window_sse;
use super::{
    QmfSynthState,
    qmf_analysis,
    qmf_synthesis,
};

use super::*;

#[test]
fn ana_fold_matches_scalar() {
    let mut seed = 0x2545_f491u32;
    let mut rnd = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        return (seed >> 8) as f32 / (1 << 23) as f32 * 2.0 - 1.0;
    };
    let p = plans();
    for _ in 0..200 {
        let seg: Vec<f32> = (0..320).map(|_| return rnd() * 32768.0).collect();
        let (mut a, mut b) = ([[0f32; 2]; 64], [[0f32; 2]; 64]);
        ana_fold(p, &seg, &mut a);
        ana_fold_scalar(p, &seg, &mut b);
        let bits = |x: &[Cpx; 64]| {
            return x
                .iter()
                .flatten()
                .map(|v| return v.to_bits())
                .collect::<Vec<_>>();
        };
        assert_eq!(bits(&a), bits(&b));
    }
}

#[test]
fn ana_post_matches_scalar() {
    let mut seed = 0x1b87_3593u32;
    let mut rnd = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let e = (seed >> 24) as i32 - 128;
        return (seed as i32 as f32) * 2f32.powi(e / 8 - 31);
    };
    let p = plans();
    for _ in 0..500 {
        let a: [Cpx; 64] = std::array::from_fn(|_| return [rnd(), rnd()]);
        let (mut x, mut y) = ([[7f32; 2]; 32], [[7f32; 2]; 32]);
        ana_post(p, &a, &mut x);
        ana_post_scalar(p, &a, &mut y);
        let bits = |v: &[Cpx; 32]| {
            return v
                .iter()
                .flatten()
                .map(|f| return f.to_bits())
                .collect::<Vec<_>>();
        };
        assert_eq!(bits(&x), bits(&y));
    }
}

#[test]
fn split_slot_matches_scalar() {
    let p = plans();
    let mut seed = 0x6c07_8965u32;
    let mut rnd = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        return (seed >> 8) as f32 / (1 << 23) as f32 * 2.0 - 1.0;
    };
    for bands in [32usize, 64] {
        let mut slot: Vec<Cpx> = (0..bands).map(|_| return [rnd(), rnd()]).collect();
        slot[1][1] = 0.0; // the sign flip of +0 must give -0
        slot[3][1] = -0.0;
        let (mut ar, mut ai, mut br, mut bi) = ([7f32; 64], [7f32; 64], [7f32; 64], [7f32; 64]);
        split_slot(p, &slot, &mut ar, &mut ai);
        split_slot_scalar(&slot, &mut br, &mut bi);
        let bits = |x: &[f32; 64]| return x.map(f32::to_bits);
        assert_eq!(bits(&ar), bits(&br), "re bands {bands}");
        assert_eq!(bits(&ai), bits(&bi), "im bands {bands}");
    }
}

#[test]
fn dct_post_matches_scalar() {
    let p = plans();
    let mut seed = 0x1234_5679u32;
    let mut rnd = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        return (seed >> 8) as f32 / (1 << 23) as f32 * 2.0 - 1.0;
    };
    for _ in 0..100 {
        let s0: [f32; 64] = std::array::from_fn(|_| return rnd() * 1e4);
        let s1: [f32; 64] = std::array::from_fn(|_| return rnd() * 1e4);
        let (mut a, mut b) = ([0f32; 128], [0f32; 128]);
        dct_post(p, &s0, &s1, &mut a);
        dct_post_scalar(&s0, &s1, &mut b);
        assert_eq!(a.map(f32::to_bits), b.map(f32::to_bits));
    }
}

#[test]
fn qmf_window_matches_scalar() {
    let mut seed = 0x9e37_79b9u32;
    let mut rnd = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        return (seed >> 8) as f32 / (1 << 23) as f32 * 2.0 - 1.0;
    };
    for bands in [32usize, 64] {
        for _ in 0..50 {
            let vb: Vec<f32> = (0..20 * bands).map(|_| return rnd() * 30000.0).collect();
            let win: Vec<f32> = (0..10 * bands).map(|_| return rnd()).collect();
            let (mut a, mut b) = (vec![0f32; bands], vec![0f32; bands]);
            qmf_window(plans(), &mut a, &vb, &win);
            qmf_window_scalar(&mut b, &vb, &win);
            let bits = |x: &[f32]| return x.iter().map(|v| return v.to_bits()).collect::<Vec<_>>();
            assert_eq!(bits(&a), bits(&b), "bands {bands}");
            // The dispatcher prefers AVX; hold the SSE twin to the oracle too.
            #[cfg(all(feature = "simd", target_arch = "x86_64"))]
            {
                // SAFETY: SSE is baseline; lengths are exactly 20·b / 10·b.
                unsafe { qmf_window_sse(&mut a, &vb, &win) };
                assert_eq!(bits(&a), bits(&b), "sse bands {bands}");
            }
        }
    }
}

/// The standard's direct analysis (oracle).
fn analysis_direct(
    input: &[f32],
    hist: &mut [f64],
    w: &mut [[Cpx; 32]; 32],
    nts: usize,
) {
    let ns = 64 * nts;
    let mut buf = vec![0f64; 288 + ns];
    buf[..288].copy_from_slice(hist);
    for (b, &s) in buf[288..].iter_mut().zip(&input[..ns]) {
        *b = f64::from(s) * 32768.0;
    }
    for (l, slot) in w.iter_mut().enumerate().take(2 * nts) {
        let end = 320 + 32 * l;
        let mut u = [0f64; 64];
        for n in 0..320 {
            u[n & 63] += buf[end - 1 - n] * f64::from(QMF_WINDOW[2 * n]);
        }
        for (k, out) in slot.iter_mut().enumerate() {
            let (mut re, mut im) = (0f64, 0f64);
            for (n, un) in u.iter().enumerate() {
                let a = PI * (k as f64 + 0.5) * (2.0 * n as f64 - 0.5) / 64.0;
                re += un * 2.0 * a.cos();
                im += un * 2.0 * a.sin();
            }
            *out = [re as f32, im as f32];
        }
    }
    hist.copy_from_slice(&buf[ns..]);
}

/// The standard's direct synthesis (oracle);
/// `v` newest first.
fn synthesis_direct(
    out: &mut [f32],
    xs: &[[Cpx; 64]],
    v: &mut [f64],
    nts: usize,
    ds: bool,
) {
    let bands = if ds { 32 } else { 64 };
    let vlen = 2 * bands;
    let total = 10 * vlen;
    for (l, slot) in xs.iter().enumerate().take(2 * nts) {
        v.copy_within(0..total - vlen, vlen);
        for (n, v_entry) in v.iter_mut().enumerate().take(vlen) {
            let mut acc = 0f64;
            for (k, x) in slot.iter().enumerate().take(bands) {
                let a = if ds {
                    PI * (k as f64 + 0.5) * (2.0 * n as f64 - 127.5) / 64.0
                } else {
                    PI * (k as f64 + 0.5) * (2.0 * n as f64 - 255.0) / 128.0
                };
                acc += (f64::from(x[0]) * a.cos() - f64::from(x[1]) * a.sin()) / 64.0;
            }
            *v_entry = acc;
        }
        let step = if ds { 2 } else { 1 };
        for (j, o) in out[l * bands..(l + 1) * bands].iter_mut().enumerate() {
            let mut acc = 0f64;
            for i in 0..5 {
                acc += v[2 * vlen * i + j] * f64::from(QMF_WINDOW[step * (2 * bands * i + j)]);
                acc += v[2 * vlen * i + 3 * bands + j]
                    * f64::from(QMF_WINDOW[step * (2 * bands * i + bands + j)]);
            }
            *o = (acc / 32768.0) as f32;
        }
    }
}

fn noise(
    n: usize,
    seed: u32,
) -> Vec<f32> {
    let mut s = seed;
    return (0..n)
        .map(|_| {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            return (s >> 8) as f32 / (1u32 << 24) as f32 - 0.5;
        })
        .collect();
}

#[test]
#[cfg_attr(miri, ignore = "too slow to interpret: over 2 minutes under Miri")]
fn fast_banks_match_the_direct_definitions() {
    let (mut hf, mut hd) = (vec![0f32; 288 + 1024], vec![0f64; 288]);
    let (mut wf, mut wd) = ([[[0f32; 2]; 32]; 32], [[[0f32; 2]; 32]; 32]);
    let mut sf = QmfSynthState::new();
    let mut sd = vec![0f64; 1280];
    let mut dsf = QmfSynthState::new();
    let mut dsd = vec![0f64; 640];
    let mut worst = 0f32;
    for frame in 0..5 {
        let input = noise(1024, frame);
        qmf_analysis(&input, &mut hf, &mut wf, 16);
        analysis_direct(&input, &mut hd, &mut wd, 16);
        for (a, b) in wf.iter().flatten().zip(wd.iter().flatten()) {
            worst = worst.max((a[0] - b[0]).abs()).max((a[1] - b[1]).abs());
        }
        let mut xs = vec![[[0f32; 2]; 64]; 38];
        for (l, s) in wd.iter().enumerate() {
            xs[l][..32].copy_from_slice(s);
            for k in 32..64 {
                xs[l][k] = [s[k - 32][1] * 0.3, s[k - 32][0] * -0.2];
            }
        }
        let (mut of, mut od) = (vec![0f32; 2048], vec![0f32; 2048]);
        qmf_synthesis(&mut of, &xs, &mut sf, 16, false);
        synthesis_direct(&mut od, &xs, &mut sd, 16, false);
        let e = of
            .iter()
            .zip(&od)
            .fold(0f32, |m, (a, b)| return m.max((a - b).abs()));
        assert!(e < 2e-5, "synthesis error {e}");
        let (mut of_ds, mut od_ds) = (vec![0f32; 1024], vec![0f32; 1024]);
        qmf_synthesis(&mut of_ds, &xs, &mut dsf, 16, true);
        synthesis_direct(&mut od_ds, &xs, &mut dsd, 16, true);
        let e_ds = of_ds
            .iter()
            .zip(&od_ds)
            .fold(0f32, |m, (a, b)| return m.max((a - b).abs()));
        assert!(e_ds < 2e-5, "downsampled synthesis error {e_ds}");
    }
    // Subband samples are at ±32768·(window gain) scale.
    assert!(worst < 0.05, "analysis error {worst}");
}

/// Analysis then synthesis with nothing in between is a unity-gain 2x
/// upsampler (64-band) or a unity-gain identity (32-band downsampled).
#[test]
#[cfg_attr(miri, ignore = "too slow to interpret: over 2 minutes under Miri")]
fn qmf_round_trip_is_unity_gain() {
    let mut hist = vec![0f32; 288 + 1024];
    let mut w = [[[0f32; 2]; 32]; 32];
    let mut v = QmfSynthState::new();
    let mut ds = QmfSynthState::new();
    let (mut up, mut same) = (Vec::new(), Vec::new());
    let f = 1000.0 / 22050.0;
    for frame in 0..6 {
        let input: Vec<f32> = (0..1024)
            .map(|i| return (0.5 * (2.0 * PI * f * f64::from(frame * 1024 + i)).sin()) as f32)
            .collect();
        qmf_analysis(&input, &mut hist, &mut w, 16);
        let mut xs = vec![[[0f32; 2]; 64]; 38];
        for (l, s) in w.iter().enumerate() {
            xs[l][..32].copy_from_slice(s);
        }
        let mut out = vec![0f32; 2048];
        qmf_synthesis(&mut out, &xs, &mut v, 16, false);
        up.extend_from_slice(&out);
        let mut out_ds = vec![0f32; 1024];
        qmf_synthesis(&mut out_ds, &xs, &mut ds, 16, true);
        same.extend_from_slice(&out_ds);
    }
    let peak = up[4096..].iter().fold(0f32, |a, &b| return a.max(b.abs()));
    assert!((peak - 0.5).abs() < 0.01, "peak {peak}");
    // The downsampled bank reconstructs the input (delayed) near-perfectly.
    let input: Vec<f32> = (0..6 * 1024)
        .map(|i| return (0.5 * (2.0 * PI * f * f64::from(i)).sin()) as f32)
        .collect();
    let best = (0..600)
        .map(|d| {
            let (mut s, mut e) = (0f64, 0f64);
            for t in 2048..6 * 1024 {
                let r = f64::from(input[t - d]);
                s += r * r;
                e += (f64::from(same[t]) - r).powi(2);
            }
            return 10.0 * (s / e).log10();
        })
        .fold(f64::MIN, f64::max);
    assert!(best > 50.0, "downsampled round trip {best:.1} dB");
}
