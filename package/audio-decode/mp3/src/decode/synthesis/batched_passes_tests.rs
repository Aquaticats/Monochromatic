//! Tests of the NEON and `simd128` kernels against the scalar arithmetic.
#![cfg(any(
    target_arch = "aarch64",
    all(target_arch = "wasm32", target_feature = "simd128")
))]

#[cfg(target_arch = "aarch64")]
use super::super::aarch64::{
    expand_g_neon as expand_g_batched,
    matrixing1_neon as matrixing1,
    matrixing4_neon as matrixing4,
    window_neon as window,
    window2_neon as window2,
};
use super::super::scalar::{
    expand_g,
    half_dct_t,
    matrixing_fast,
    window_scalar,
};
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
use super::super::wasm32::{
    expand_g_wasm as expand_g_batched,
    matrixing1_wasm as matrixing1,
    matrixing4_wasm as matrixing4,
    window_wasm as window,
    window2_wasm as window2,
};
use super::super::{
    as_uninit,
    head_after,
    polyphase_impl,
    window_simd,
};
use super::{
    polyphase_batched,
    polyphase_stereo_batched,
};
use crate::decode::synth_window::SYNTH_D;
use crate::decode::test_inputs::{
    hostile,
    negative_zero_times,
    same,
};
use crate::frame::{
    GRANULE_LINES,
    SUBBAND_LINES,
    SUBBANDS,
};

/// The four-pass matrixing and the vector expand against `matrixing_fast`,
/// bit for bit,
/// at every pass group the batched synthesis uses and more.
#[test]
#[cfg(any(
    target_arch = "aarch64",
    all(target_arch = "wasm32", target_feature = "simd128")
))]
fn matrixing4_matches_scalar() {
    let mut st = 0x2468_ace1u32;
    let smooth: [f32; GRANULE_LINES] = std::array::from_fn(|i| {
        st = st.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let x = (st >> 8) as f32 / (1u32 << 23) as f32 - 1.0;
        if i % 13 == 0 {
            -0.0
        } else {
            x * 10f32.powi((i % 9) as i32 - 4)
        }
    });
    for seed in 0..64 {
        let time = if seed == 0 {
            smooth
        } else {
            std::array::from_fn(|i| hostile(seed, i))
        };
        for v in 0..=SUBBAND_LINES - 4 {
            let mut g = [[0f32; 32]; 4];
            // SAFETY: this arch's SIMD is a compile-time baseline; `v + 4 <= 18`.
            unsafe { matrixing4(&time, v, &mut g) };
            for (j, gj) in g.iter().enumerate() {
                let s: [f32; SUBBANDS] = std::array::from_fn(|k| time[k * SUBBAND_LINES + v + j]);
                let want = matrixing_fast(&s);
                let mut got = [f32::NAN; 64];
                // SAFETY: this arch's SIMD is a compile-time baseline.
                unsafe { expand_g_batched(gj, &mut got) };
                assert_eq!(expand_g(gj).map(f32::to_bits), got.map(f32::to_bits));
                for i in 0..64 {
                    assert!(
                        same(want[i], got[i]),
                        "seed {seed} pass {} V[{i}]: {:e} vs {:e}",
                        v + j,
                        want[i],
                        got[i]
                    );
                }
            }
        }
    }
}

/// The one-pass matrixing against `matrixing_fast`,
/// bit for bit,
/// at every
/// pass,
/// on hostile inputs.
#[test]
#[cfg(any(
    target_arch = "aarch64",
    all(target_arch = "wasm32", target_feature = "simd128")
))]
fn matrixing1_matches_scalar() {
    for seed in 0..64 {
        let time: [f32; GRANULE_LINES] = std::array::from_fn(|i| hostile(seed, i));
        for v in 0..SUBBAND_LINES {
            let mut g = [f32::NAN; 32];
            // SAFETY: this arch's SIMD is a compile-time baseline; `v < 18`.
            unsafe { matrixing1(&time, v, &mut g) };
            let s: [f32; SUBBANDS] = std::array::from_fn(|k| time[k * SUBBAND_LINES + v]);
            let want = matrixing_fast(&s);
            let got = expand_g(&g);
            for i in 0..64 {
                assert!(same(want[i], got[i]), "seed {seed} pass {v} V[{i}]");
            }
        }
    }
}

/// Both matrixing twins on signed-zero inputs where every product of `G[m]`
/// is `-0.0`,
/// for each `m`:
/// the sum is `+0.0` only because the accumulator
/// starts at `+0.0`,
/// as in `matrixing_fast`.
#[test]
#[cfg(any(
    target_arch = "aarch64",
    all(target_arch = "wasm32", target_feature = "simd128")
))]
fn matrixing_starts_from_positive_zero() {
    let ct = half_dct_t();
    for m in 0..32 {
        let mut time = [0f32; GRANULE_LINES];
        for k in 0..16 {
            let z = negative_zero_times(ct[k][m]);
            let (a, b) = match (m % 2, z.is_sign_negative()) {
                (_, false) => (0.0, 0.0),
                (0, true) => (-0.0, -0.0),
                (_, true) => (-0.0, 0.0),
            };
            for v in 0..SUBBAND_LINES {
                time[k * SUBBAND_LINES + v] = a;
                time[(31 - k) * SUBBAND_LINES + v] = b;
            }
        }
        for v in 0..SUBBAND_LINES {
            let s: [f32; SUBBANDS] = std::array::from_fn(|k| time[k * SUBBAND_LINES + v]);
            let want = matrixing_fast(&s);
            let mut g = [f32::NAN; 32];
            // SAFETY: this arch's SIMD is a compile-time baseline; `v < 18`.
            unsafe { matrixing1(&time, v, &mut g) };
            let got = expand_g(&g);
            for i in 0..64 {
                assert!(same(want[i], got[i]), "matrixing1 G[{m}] pass {v} V[{i}]");
            }
            if v + 4 <= SUBBAND_LINES {
                let mut g4 = [[f32::NAN; 32]; 4];
                // SAFETY: as above; `v + 4 <= 18`.
                unsafe { matrixing4(&time, v, &mut g4) };
                let got = expand_g(&g4[0]);
                for i in 0..64 {
                    assert!(same(want[i], got[i]), "matrixing4 G[{m}] pass {v} V[{i}]");
                }
            }
        }
    }
}

/// The two-channel windowing on FIFOs where every product of every output
/// is `-0.0`,
/// at every legal `head`:
/// each sum is `+0.0` only because the
/// accumulators start at `+0.0`,
/// as in `window_scalar`.
#[test]
#[cfg(any(
    target_arch = "aarch64",
    all(target_arch = "wasm32", target_feature = "simd128")
))]
fn window2_starts_from_positive_zero() {
    #[cfg(target_arch = "aarch64")]
    use super::window2_neon as window2;
    #[cfg(target_arch = "wasm32")]
    use super::window2_wasm as window2;
    let d = &SYNTH_D;
    for head in (0..1024).step_by(64) {
        let mut fifo = [f32::NAN; 1024];
        for i in 0..8 {
            let a = (head + i * 128) & 0x3C0;
            let b = (head + i * 128 + 96) & 1023;
            for j in 0..32 {
                fifo[a + j] = negative_zero_times(d[i * 64 + j]);
                fifo[b + j] = negative_zero_times(d[i * 64 + 32 + j]);
            }
        }
        let mut want = [f32::NAN; 32];
        window_scalar(&fifo, d, head, &mut want);
        let mut got = [f32::NAN; 64];
        // SAFETY: this arch's SIMD is a compile-time baseline; `head` steps by 64.
        unsafe { window2(&fifo, &fifo, d, head, as_uninit(&mut got)) };
        for j in 0..32 {
            for c in 0..2 {
                assert!(same(want[j], got[2 * j + c]), "head {head} ch {c} out[{j}]");
            }
        }
    }
}

/// The mono twin of [`window2_starts_from_positive_zero`]:
/// every product
/// is `-0.0`,
/// so each sum is `+0.0` only because the accumulators start at
/// `+0.0`,
/// as in `window_scalar`.
#[test]
#[cfg(any(
    target_arch = "aarch64",
    all(target_arch = "wasm32", target_feature = "simd128")
))]
fn window_starts_from_positive_zero() {
    #[cfg(target_arch = "aarch64")]
    use super::window_neon as window;
    #[cfg(target_arch = "wasm32")]
    use super::window_wasm as window;
    let d = &SYNTH_D;
    for head in (0..1024).step_by(64) {
        let mut fifo = [f32::NAN; 1024];
        for i in 0..8 {
            let a = (head + i * 128) & 0x3C0;
            let b = (head + i * 128 + 96) & 1023;
            for j in 0..32 {
                fifo[a + j] = negative_zero_times(d[i * 64 + j]);
                fifo[b + j] = negative_zero_times(d[i * 64 + 32 + j]);
            }
        }
        let mut want = [f32::NAN; 32];
        window_scalar(&fifo, d, head, &mut want);
        let mut got = [f32::NAN; 32];
        // SAFETY: this arch's SIMD is a compile-time baseline; `head` steps by 64.
        unsafe { window(&fifo, d, head, as_uninit(&mut got)) };
        for j in 0..32 {
            assert!(same(want[j], got[j]), "head {head} out[{j}]");
        }
    }
}

/// The vector expand is a pure sign flip:
/// every lane BIT-identical to
/// `expand_g`,
/// signed zeros,
/// infinities and NaN payloads included.
#[test]
#[cfg(any(
    target_arch = "aarch64",
    all(target_arch = "wasm32", target_feature = "simd128")
))]
fn expand_g_batched_matches_scalar() {
    for seed in 0..256 {
        let mut g: [f32; 32] = std::array::from_fn(|i| hostile(seed, i));
        g[(seed as usize) % 32] = f32::from_bits(0x7fc0_1234 | ((seed & 1) << 31));
        let mut got = [f32::NAN; 64];
        // SAFETY: this arch's SIMD is a compile-time baseline.
        unsafe { expand_g_batched(&g, &mut got) };
        assert_eq!(
            expand_g(&g).map(f32::to_bits),
            got.map(f32::to_bits),
            "{seed}"
        );
    }
}

/// The windowing twin on hostile FIFO contents,
/// at every legal `head`.
#[test]
#[cfg(any(
    target_arch = "aarch64",
    all(target_arch = "wasm32", target_feature = "simd128")
))]
fn window_simd_matches_scalar_hostile() {
    let d = &SYNTH_D;
    for seed in 0..32 {
        let fifo: [f32; 1024] = std::array::from_fn(|i| hostile(seed, i));
        for head in (0..1024).step_by(64) {
            let mut a = [0f32; 32];
            let mut b = [0f32; 32];
            window_scalar(&fifo, d, head, &mut a);
            // SAFETY: this arch's SIMD is a compile-time baseline; `head` steps by 64.
            unsafe { window_simd(&fifo, d, head, as_uninit(&mut b)) };
            for j in 0..32 {
                assert!(same(a[j], b[j]), "seed {seed} head {head} out[{j}]");
            }
        }
    }
}

/// The shipping NEON / `simd128` synthesis against the scalar body,
/// carried
/// over consecutive granules from every starting `head`:
/// the PCM and the
/// whole FIFO,
/// bit for bit.
#[test]
#[cfg(any(
    target_arch = "aarch64",
    all(target_arch = "wasm32", target_feature = "simd128")
))]
fn polyphase_batched_matches_scalar() {
    for seed in 0..64u32 {
        let (mut fa, mut fb) = ([0f32; 1024], [0f32; 1024]);
        let mut head = (seed as usize * 64) & 1023;
        for gr in 0..4 {
            let time: [f32; GRANULE_LINES] = std::array::from_fn(|i| hostile(seed * 7 + gr, i));
            let (mut a, mut b) = ([0f32; GRANULE_LINES], [0f32; GRANULE_LINES]);
            polyphase_impl(&time, &mut fa, head, as_uninit(&mut a), false);
            // SAFETY: this arch's SIMD is a compile-time baseline; `head` is a multiple of 64.
            unsafe { polyphase_batched::<false>(&time, &mut fb, head, as_uninit(&mut b)) };
            for i in 0..GRANULE_LINES {
                assert!(same(a[i], b[i]), "seed {seed} granule {gr} pcm[{i}]");
            }
            for i in 0..1024 {
                assert!(same(fa[i], fb[i]), "seed {seed} granule {gr} fifo[{i}]");
            }
            head = head_after(head);
        }
    }
}

/// The NEON / `simd128` stereo synthesis against two scalar mono passes on hostile
/// inputs,
/// carried over consecutive granules from every starting `head`:
/// the
/// interleaved PCM and both FIFOs,
/// bit for bit.
#[test]
#[cfg(any(
    target_arch = "aarch64",
    all(target_arch = "wasm32", target_feature = "simd128")
))]
fn polyphase_stereo_batched_matches_scalar() {
    for seed in 0..64u32 {
        let mut fa = [[0f32; 1024]; 2];
        let mut fb = [[0f32; 1024]; 2];
        let mut head = (seed as usize * 64) & 1023;
        for gr in 0..4 {
            let t: [[f32; GRANULE_LINES]; 2] = std::array::from_fn(|c| {
                std::array::from_fn(|i| hostile(seed * 11 + gr * 2 + c as u32, i))
            });
            let mut got = [0f32; 2 * GRANULE_LINES];
            let [g0, g1] = &mut fa;
            // SAFETY: this arch's SIMD is a compile-time baseline; `head` is a multiple of 64.
            unsafe {
                super::polyphase_stereo_batched::<false>(
                    [&t[0], &t[1]],
                    [g0, g1],
                    head,
                    as_uninit(&mut got),
                );
            }
            for c in 0..2 {
                let mut want = [0f32; GRANULE_LINES];
                polyphase_impl(&t[c], &mut fb[c], head, as_uninit(&mut want), false);
                for n in 0..GRANULE_LINES {
                    assert!(
                        same(got[2 * n + c], want[n]),
                        "seed {seed} granule {gr} ch {c} pcm[{n}]"
                    );
                }
                for i in 0..1024 {
                    assert!(
                        same(fa[c][i], fb[c][i]),
                        "seed {seed} granule {gr} ch {c} fifo[{i}]"
                    );
                }
            }
            head = head_after(head);
        }
    }
}
