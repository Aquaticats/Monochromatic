//! Tests of the synthesis filter bank's entry points and dispatch.
use super::have_simd;
#[cfg(target_arch = "x86_64")]
use super::matrixing_simd;
use super::scalar::window_scalar;
#[cfg(target_arch = "x86_64")]
use super::scalar::{
    expand_g,
    matrixing_fast,
};
#[cfg(target_arch = "x86_64")]
use super::x86_64::expand_g_avx;
use super::{
    as_uninit,
    head_after,
    polyphase,
    polyphase_blocks,
    polyphase_impl,
    polyphase_into,
    polyphase_stereo,
    polyphase_stereo_into,
    window_simd,
};
use crate::decode::synth_window::SYNTH_D;
use crate::frame::{
    GRANULE_LINES,
    SUBBAND_LINES,
    SUBBANDS,
};

/// A ring carried from granule to granule by its head gives the bits of one rotated back to 0 after each,
/// mono and stereo,
/// over more than one turn.
#[test]
fn carried_head_matches_rotated_ring() {
    let mut st = 0x2545_F491u32;
    let mut granule = || -> [f32; GRANULE_LINES] {
        return std::array::from_fn(|_| {
            st ^= st << 13;
            st ^= st >> 17;
            st ^= st << 5;
            return (st >> 8) as f32 / (1u32 << 24) as f32 - 0.5;
        });
    };
    let mut rotated = [[0f32; 1024]; 3];
    let mut carried = [[0f32; 1024]; 3];
    let mut head = 0;
    // One granule is already more than a turn of the ring (1,152 slots).
    for g in 0..if cfg!(miri) { 2 } else { 20 } {
        let (l, r) = (granule(), granule());
        let want_mono = polyphase(&l, &mut rotated[2]);
        let mut mono = [0f32; GRANULE_LINES];
        polyphase_into::<false>(&l, &mut carried[2], head, as_uninit(&mut mono));
        assert_eq!(mono.map(f32::to_bits), want_mono.map(f32::to_bits), "{g}");

        let [f0, f1, _] = &mut rotated;
        let mut want = [0f32; 2 * GRANULE_LINES];
        polyphase_stereo([&l, &r], [f0, f1], &mut want);
        let [c0, c1, _] = &mut carried;
        let mut got = [0f32; 2 * GRANULE_LINES];
        polyphase_stereo_into::<false>([&l, &r], [c0, c1], head, as_uninit(&mut got));
        assert_eq!(got.map(f32::to_bits), want.map(f32::to_bits), "{g}");
        head = head_after(head);
    }
}

/// The D14 register expansion gate:
/// the register expand is bit-identical to the scalar `expand_g` in every lane,
/// signed zeros,
/// infinities and NaN payloads included
/// (negation must be a pure sign flip).
#[test]
#[cfg(target_arch = "x86_64")]
fn expand_g_avx_matches_scalar() {
    if !have_simd() {
        eprintln!("no SIMD twin on this host - scalar path only, gate skipped");
        return;
    }
    let mut st = 0x510E_527Fu32;
    for trial in 0..512 {
        let mut g = [0f32; 32];
        for (m, x) in g.iter_mut().enumerate() {
            st ^= st << 13;
            st ^= st >> 17;
            st ^= st << 5;
            *x = match (st >> 28) & 7 {
                0 => 0.0,
                1 => -0.0,
                2 => f32::from_bits(0x7FC0_0000 | (st & 0x3F_FFFF)),
                3 => f32::NEG_INFINITY,
                _ => (st >> 8) as f32 / (1u32 << 24) as f32 - 0.5 + m as f32,
            };
        }
        let want = expand_g(&g);
        let mut got = [0f32; 64];
        // SAFETY: gated on `have_simd()` above; loads are from `g` (32 floats).
        unsafe {
            use std::arch::x86_64::*;
            let acc = [
                _mm256_loadu_ps(g.as_ptr()),
                _mm256_loadu_ps(g.as_ptr().add(8)),
                _mm256_loadu_ps(g.as_ptr().add(16)),
                _mm256_loadu_ps(g.as_ptr().add(24)),
            ];
            expand_g_avx(&acc, &mut got);
        }
        for i in 0..64 {
            assert_eq!(got[i].to_bits(), want[i].to_bits(), "V[{i}] trial {trial}");
        }
    }
}

/// The D12 two-channel gate:
/// the two-channel synthesis is bit-identical to two mono passes on the scalar oracle,
/// interleaved over consecutive granules (the FIFOs carry),
/// with signed zeros and silent subbands in the input.
#[test]
fn polyphase_stereo_matches_two_mono_passes() {
    let mut st = 0x6A09_E667u32;
    let mut next = move || {
        st ^= st << 13;
        st ^= st >> 17;
        st ^= st << 5;
        return st;
    };
    let (mut fa0, mut fa1) = ([0f32; 1024], [0f32; 1024]);
    let (mut fb0, mut fb1) = ([0f32; 1024], [0f32; 1024]);
    for g in 0..40 {
        let mut t = [[0f32; GRANULE_LINES]; 2];
        for (c, tc) in t.iter_mut().enumerate() {
            for (i, x) in tc.iter_mut().enumerate() {
                let r = next();
                *x = if (i / 18 + c + g) % 7 == 0 || r % 11 == 0 {
                    if r & 1 == 0 { 0.0 } else { -0.0 }
                } else {
                    (r >> 8) as f32 / (1u32 << 24) as f32 - 0.5
                };
            }
        }
        let mut got = [0f32; 2 * GRANULE_LINES];
        polyphase_stereo([&t[0], &t[1]], [&mut fa0, &mut fa1], &mut got);
        // The scalar kernels, on rings rotated back to 0.
        let scalar = |time, fifo: &mut [f32; 1024]| {
            let mut pcm = [0f32; GRANULE_LINES];
            polyphase_impl(time, fifo, 0, as_uninit(&mut pcm), false);
            fifo.rotate_left(head_after(0));
            return pcm;
        };
        let l = scalar(&t[0], &mut fb0);
        let r = scalar(&t[1], &mut fb1);
        for n in 0..GRANULE_LINES {
            assert_eq!(got[2 * n].to_bits(), l[n].to_bits(), "L[{n}] granule {g}");
            assert_eq!(
                got[2 * n + 1].to_bits(),
                r[n].to_bits(),
                "R[{n}] granule {g}"
            );
        }
        assert!(
            fa0.iter()
                .zip(&fb0)
                .all(|(x, y)| return x.to_bits() == y.to_bits())
        );
        assert!(
            fa1.iter()
                .zip(&fb1)
                .all(|(x, y)| return x.to_bits() == y.to_bits())
        );
    }
}

/// The D5 matrixing gate:
/// the AVX matrixing must be bit-identical to the scalar `matrixing_fast`.
/// It can be because `m` is the lane:
/// each of the 32 outputs accumulates its 16 terms in the original `k` order,
/// so nothing is reassociated.
/// Reducing over `k` instead,
/// the natural SIMD shape,
/// would be a horizontal sum and would not be bit-identical.
#[test]
#[cfg(target_arch = "x86_64")]
fn matrixing_simd_matches_scalar() {
    if !have_simd() {
        eprintln!("no SIMD twin on this host - scalar path only, gate skipped");
        return;
    }
    let mut st = 0x3C6E_F372u32;
    let mut rng = || {
        st = st.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        return (st >> 8) as f32 / (1u32 << 24) as f32 - 0.5;
    };
    for trial in 0..64 {
        let mut s = [0f32; SUBBANDS];
        for v in &mut s {
            *v = rng();
        }
        let a = matrixing_fast(&s);
        // SAFETY: gated on `have_simd()` above.
        let mut b = [0f32; 64];
        unsafe { matrixing_simd(&s, &mut b) };
        assert_eq!(a, b, "matrixing SIMD/scalar mismatch on trial {trial}");
    }
}

/// The D4 windowing gate:
/// the AVX windowing twin must be bit-identical to the scalar oracle,
/// not within a tolerance.
/// It can be because each output stays in its own lane and accumulates in the original order,
/// and the kernel uses separate multiply and add rather than FMA
/// (an FMA rounds once where the scalar rounds twice,
/// which would change the result).
///
/// Swept over every legal `head` (multiples of 64) so the circular wrap is covered,
/// with random FIFO contents.
#[test]
fn window_simd_matches_scalar() {
    if !have_simd() {
        eprintln!("no SIMD twin on this host - scalar path only, gate skipped");
        return;
    }
    let mut st = 0x7F4A_7C15u32;
    let mut rng = || {
        st = st.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        return (st >> 8) as f32 / (1u32 << 24) as f32 - 0.5;
    };
    let mut fifo = [0f32; 1024];
    for f in &mut fifo {
        *f = rng();
    }
    let d = &SYNTH_D;
    for head in (0..1024).step_by(64) {
        let mut a = [0f32; 32];
        let mut b = [0f32; 32];
        window_scalar(&fifo, d, head, &mut a);
        // SAFETY: gated on `have_simd()`; `head` steps by 64.
        unsafe { window_simd(&fifo, d, head, as_uninit(&mut b)) };
        assert_eq!(a, b, "SIMD/scalar mismatch at head={head}");
    }
}

/// `polyphase_blocks` (the Layer I/II entry) is BIT-identical to `polyphase` on the same passes,
/// across consecutive calls (the FIFO carries),
/// whatever ISA arm `polyphase` takes.
#[test]
fn polyphase_blocks_matches_polyphase() {
    let mut st = 0x9B05_688Cu32;
    let mut next = move || {
        st ^= st << 13;
        st ^= st >> 17;
        st ^= st << 5;
        return (st >> 8) as f32 / (1u32 << 24) as f32 - 0.5;
    };
    let mut fa = [0f32; 1024];
    let mut fb = [0f32; 1024];
    for granule in 0..4 {
        let mut time = [0f32; GRANULE_LINES];
        for t in &mut time {
            *t = next();
        }
        let want = polyphase(&time, &mut fa);
        let mut blocks = [[0f32; SUBBANDS]; SUBBAND_LINES];
        for (v, b) in blocks.iter_mut().enumerate() {
            for (k, x) in b.iter_mut().enumerate() {
                *x = time[k * SUBBAND_LINES + v];
            }
        }
        // Two calls of 12 + 6 passes: the pass count need not be 18.
        let mut got = [0f32; GRANULE_LINES];
        polyphase_blocks(&blocks[..12], &mut fb, &mut got[..12 * 32], 1);
        polyphase_blocks(&blocks[12..], &mut fb, &mut got[12 * 32..], 1);
        for i in 0..GRANULE_LINES {
            assert_eq!(
                got[i].to_bits(),
                want[i].to_bits(),
                "granule {granule} [{i}]"
            );
        }
        assert_eq!(fa, fb, "FIFO state after granule {granule}");
    }
}

#[test]
fn fifo_advances_and_output_is_finite() {
    // Feed every pass (all-ones) so the FIFO stays populated across the 18
    // shifts. The window table is the real `SYNTH_D`, so the check is that the
    // output is finite and the matrixing leaves the FIFO non-empty.
    let time = [1f32; GRANULE_LINES];
    let mut fifo = [0f32; 1024];
    let pcm = polyphase(&time, &mut fifo);
    assert!(pcm.iter().all(|v| return v.is_finite()));
    assert!(
        fifo.iter().any(|&v| return v != 0.0),
        "matrixing must fill the FIFO"
    );
}
