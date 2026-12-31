//! Hybrid synthesis stage 2:
//! the 32-band polyphase synthesis filterbank.
//!
//! Each of the 18 passes takes 32 subband samples and produces 32 PCM samples.
//! A 32→64 cosine matrixing feeds the 1024-sample FIFO `V[]`;
//! a windowing step
//! gathers `U[]` from `V[]`,
//! multiplies by the 512-tap `D[]` window,
//! and sums to
//! 32 outputs.
//! The matrixing is computed here;
//! `D[]` is tabulated in [`tables`](crate::tables).

use std::f64::consts::PI;
use std::mem::MaybeUninit;
use std::sync::OnceLock;

// Monochromatic: factor the Layer III transform on AArch64. The upstream
// dot product remains the bitwise control for its direct-kernel tests.
#[cfg(any(target_arch = "aarch64", target_arch = "x86_64"))]
mod dct32;

use crate::frame::{
    GRANULE_LINES,
    SUBBAND_LINES,
    SUBBANDS,
};

use super::synth_window::SYNTH_D;
use crate::dmath::Det;

/// Matrixing coefficients `N[i][k] = cos((16+i)·(2k+1)·π/64)`,
/// 64×32.
/// The dense
/// reference — still the source of truth that [`matrixing_fast`] is gated against.
#[cfg(test)]
fn matrix() -> &'static [[f32; SUBBANDS]; 64] {
    static T: OnceLock<[[f32; SUBBANDS]; 64]> = OnceLock::new();
    return T.get_or_init(|| {
        let mut n = [[0f32; SUBBANDS]; 64];
        for (i, row) in n.iter_mut().enumerate() {
            for (k, c) in row.iter_mut().enumerate() {
                *c = (PI / 64.0 * (16 + i) as f64 * (2 * k + 1) as f64).dcos() as f32;
            }
        }
        return n;
    });
}

/// Half-width DCT kernel `C[m][k] = cos(m·(2k+1)·π/64)`,
/// `m=0..31`,
/// `k=0..15` —
/// the 32 distinct matrixing values `G[m]` after both symmetries are folded out.
fn half_dct() -> &'static [[f32; 16]; 32] {
    static T: OnceLock<[[f32; 16]; 32]> = OnceLock::new();
    return T.get_or_init(|| {
        let mut c = [[0f32; 16]; 32];
        for (m, row) in c.iter_mut().enumerate() {
            for (k, e) in row.iter_mut().enumerate() {
                *e = (PI / 64.0 * m as f64 * (2 * k + 1) as f64).dcos() as f32;
            }
        }
        return c;
    });
}

/// **B3** — the 64 matrixing outputs `V[i] = Σ_k cos((16+i)(2k+1)π/64)·s[k]`,
/// computed via two exact cosine symmetries instead of a dense 64×32 product:
///
/// * within `k`:
///   `cos(m·(63−2k)π/64) = (−1)^m cos(m·(2k+1)π/64)` folds the 32
///   inputs into 16 sum/difference terms,
///   so each `G[m]` is 16 mults not 32;
/// * across `i`:
///   every `V[i]` is a signed copy of one of just 32 values
///   `G[m] = Σ_k cos(m(2k+1)π/64)·s[k]` (`m=0..31`) — `V[16]` is identically 0.
///
/// 512 mults vs 2048.
/// Equal to [`matrix`] up to float reassociation (the symmetry
/// is exact;
/// only ULP rounding differs) — pinned by `fast_matrixing_matches_dense`.
fn matrixing_fast(s: &[f32; SUBBANDS]) -> [f32; 64] {
    // Fold k↔31−k: even-m terms use the sum, odd-m terms the difference.
    let mut plus = [0f32; 16];
    let mut minus = [0f32; 16];
    for k in 0..16 {
        plus[k] = s[k] + s[31 - k];
        minus[k] = s[k] - s[31 - k];
    }
    // The 32 distinct DCT outputs G[0..31], `k` outer: each `G[m]` still sums
    // its 16 terms in `k` order, so this is bit-identical to one dot product per
    // `m` (pinned by `matrixing_fast_matches_serial`), but the 32 accumulators
    // are independent. One `m` at a time was a chain of 16 dependent adds, and
    // this scalar twin is the whole matrixing on wasm32 without simd128.
    let ct = half_dct_t();
    let mut g = [0f32; 32];
    for k in 0..16 {
        let (p, q) = (plus[k], minus[k]);
        for m in (0..32).step_by(2) {
            g[m] += ct[k][m] * p;
            g[m + 1] += ct[k][m + 1] * q;
        }
    }
    // Map G → the 64 V outputs by sign/index (V[16] = 0).
    return expand_g(&g);
}

/// `half_dct` transposed to `[k][m]`,
/// so the 32 outputs `G[m]` are CONTIGUOUS
/// for a fixed `k`.
/// Built once.
///
/// This is what makes the matrixing vectorisable without reassociating anything:
/// the natural loop reduces over `k` (a horizontal sum,
/// which would need
/// reassociation and stop being bit-identical),
/// but with `m` as the lane,
/// each
/// `G[m]` accumulates over `k` in the ORIGINAL order,
/// independently.
fn half_dct_t() -> &'static [[f32; 32]; 16] {
    static T: OnceLock<[[f32; 32]; 16]> = OnceLock::new();
    return T.get_or_init(|| {
        let c = half_dct();
        let mut t = [[0f32; 32]; 16];
        for (m, row) in c.iter().enumerate() {
            for (k, v) in row.iter().enumerate() {
                t[k][m] = *v;
            }
        }
        return t;
    });
}

/// **D5** — AVX twin of [`matrixing_fast`],
/// 8 of the 32 `G[m]` per lane.
///
/// Bit-identical for the same reason as [`window_avx`]:
/// `m` is the lane,
/// so each
/// output accumulates its 16 terms in the original `k` order,
/// with separate
/// mul+add rather than FMA.
/// The even/odd `m` split (even takes the sum-folded
/// input,
/// odd the difference-folded one) becomes a single blend,
/// because a
/// lane group always starts on an even `m`.
///
/// # Safety
/// Caller must have verified AVX is available.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
unsafe fn matrixing_avx(
    s: &[f32; SUBBANDS],
    dst: &mut [f32; 64],
) {
    use std::arch::x86_64::*;
    let ct = half_dct_t();
    let mut plus = [0f32; 16];
    let mut minus = [0f32; 16];
    for k in 0..16 {
        plus[k] = s[k] + s[31 - k];
        minus[k] = s[k] - s[31 - k];
    }
    // SAFETY: a register constant -- no memory access; the ISA is this fn's contract. Redundant from Rust 1.86 (safe target-feature calls), required at the crate's MSRV (1.85).
    #[allow(unused_unsafe)]
    let mut acc = [unsafe { _mm256_setzero_ps() }; 4];
    for k in 0..16 {
        // SAFETY: `ct[k]` is `[f32; 32]` (`half_dct_t`); `v * 8 + 8 <= 32` for `v < 4`.
        unsafe {
            // Lane m takes plus[k] when m is even, minus[k] when odd. Each group
            // of 8 starts at a multiple of 8, hence always even, so one mask does.
            let src = _mm256_blend_ps(_mm256_set1_ps(plus[k]), _mm256_set1_ps(minus[k]), 0xAA);
            for (v, accv) in acc.iter_mut().enumerate() {
                let c = _mm256_loadu_ps(ct[k].as_ptr().add(v * 8));
                *accv = _mm256_add_ps(*accv, _mm256_mul_ps(c, src));
            }
        }
    }
    // SAFETY: AVX per this fn's contract.
    unsafe { expand_g_avx(&acc, dst) };
}

/// **D14** — [`expand_g`] in registers:
/// the 32 `G[m]` (four accumulators,
/// `G[8v..8v + 8]` in `acc[v]`) become the 64 `V` values by reversal,
/// a
/// one-lane shift and sign flips,
/// stored as eight full vectors.
///
/// Pure data movement:
/// every output is one `G[m]`,
/// `-G[m]` (an XOR of the sign
/// bit -- exactly what f32 negation is) or the `+0.0` of `V[16]`,
/// the same as
/// the scalar map.
/// What it replaces cost far more than its 64 moves:
/// the scalar
/// map stored `V` one float at a time,
/// and the next readers (the by-value
/// return,
/// the FIFO copy,
/// the window's loads of the newest slot) read it back
/// eight floats at a time,
/// which the core cannot forward from eight separate
/// stores -- each such load waited for the stores to retire.
/// Measured as a
/// ceiling probe (map stubbed out) it was ~25% of the whole decode.
/// Pinned by `expand_g_avx_matches_scalar`.
///
/// # Safety
/// Caller must have verified AVX is available.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
unsafe fn expand_g_avx(
    acc: &[std::arch::x86_64::__m256; 4],
    dst: &mut [f32; 64],
) {
    use std::arch::x86_64::*;
    // SAFETY: register-only operations; AVX per this fn's contract. The stores
    // write `dst[8t..8t + 8]` for `t < 8`, inside the `[f32; 64]`.
    unsafe {
        let sign = _mm256_set1_ps(-0.0);
        let zero = _mm256_setzero_ps();
        // Reverse eight lanes: within each 128-bit half, then swap the halves.
        let rev = |x: __m256| {
            let r = _mm256_permute_ps(x, 0x1B);
            return _mm256_permute2f128_ps(r, r, 0x01);
        };
        // `[p7, x0, x1, .. x6]`: x moved up one lane, p's top lane shifted in.
        let shift1 = |x: __m256, p: __m256| {
            let t = _mm256_permute2f128_ps(x, p, 0x03); // [p.hi, x.lo]
            let rx = _mm256_permute_ps(x, 0x93); // per half [x3, x0, x1, x2]
            let rt = _mm256_permute_ps(t, 0x93); // per half lane 0 = t[3]
            return _mm256_blend_ps(rx, rt, 0x11);
        };
        // N[v] = -reverse(G[8v..8v + 8]).
        let n: [__m256; 4] = [
            _mm256_xor_ps(rev(acc[0]), sign),
            _mm256_xor_ps(rev(acc[1]), sign),
            _mm256_xor_ps(rev(acc[2]), sign),
            _mm256_xor_ps(rev(acc[3]), sign),
        ];
        let d = dst.as_mut_ptr();
        _mm256_storeu_ps(d, acc[2]); // V[0..8]   = G[16..24]
        _mm256_storeu_ps(d.add(8), acc[3]); // V[8..16]  = G[24..32]
        _mm256_storeu_ps(d.add(16), shift1(n[3], zero)); // [+0, -G31 .. -G25]
        _mm256_storeu_ps(d.add(24), shift1(n[2], n[3])); // [-G24 .. -G17]
        _mm256_storeu_ps(d.add(32), shift1(n[1], n[2])); // [-G16 .. -G9]
        _mm256_storeu_ps(d.add(40), shift1(n[0], n[1])); // [-G8 .. -G1]
        _mm256_storeu_ps(d.add(48), _mm256_xor_ps(acc[0], sign)); // -G[0..8]
        _mm256_storeu_ps(d.add(56), _mm256_xor_ps(acc[1], sign)); // -G[8..16]
    }
}

/// NEON matrixing for four consecutive passes `v..v + 4` at once,
/// into
/// `g[pass][m]`:
/// the 32 distinct values `G[m]` before [`expand_g`].
///
/// The lane is the PASS here.
/// Each `G[m]` of each pass still accumulates its 16
/// terms in the original `k` order,
/// from the same sum and difference of the same
/// two subband samples,
/// with separate mul+add -- bit-identical to
/// [`matrixing_fast`] (pinned by `matrixing4_matches_scalar`).
/// `time` is
/// subband-major,
/// so a pass group's samples of one subband are contiguous:
/// one
/// load replaces four strided gathers,
/// and each cosine is loaded once for four
/// passes instead of once per pass.
///
/// # Safety
/// NEON is baseline on AArch64.
/// `v + 4 <= SUBBAND_LINES`,
/// checked.
#[cfg(target_arch = "aarch64")]
unsafe fn matrixing4_neon(
    time: &[f32; GRANULE_LINES],
    v: usize,
    g: &mut [[f32; 32]; 4],
) {
    use std::arch::aarch64::*;
    assert!(v + 4 <= SUBBAND_LINES);
    let ct = half_dct_t();
    for half in 0..2 {
        // SAFETY: a register constant.
        #[allow(unused_unsafe)]
        let mut acc = [unsafe { vdupq_n_f32(0.0) }; 16];
        for k in 0..16 {
            // SAFETY: `k * 18 + v + 4 <= 31 * 18 + 18 = 576` by the assert above,
            // and `half * 16 + 16 <= 32`.
            unsafe {
                let a = vld1q_f32(time.as_ptr().add(k * SUBBAND_LINES + v));
                let b = vld1q_f32(time.as_ptr().add((31 - k) * SUBBAND_LINES + v));
                let (plus, minus) = (vaddq_f32(a, b), vsubq_f32(a, b));
                for q in 0..4 {
                    let c = vld1q_f32(ct[k].as_ptr().add(half * 16 + q * 4));
                    let r = &mut acc[q * 4..q * 4 + 4];
                    r[0] = vaddq_f32(r[0], vmulq_laneq_f32::<0>(plus, c));
                    r[1] = vaddq_f32(r[1], vmulq_laneq_f32::<1>(minus, c));
                    r[2] = vaddq_f32(r[2], vmulq_laneq_f32::<2>(plus, c));
                    r[3] = vaddq_f32(r[3], vmulq_laneq_f32::<3>(minus, c));
                }
            }
        }
        for q in 0..4 {
            let mut block = [0f32; 16];
            // SAFETY: `block` holds the four interleaved four-lane vectors.
            unsafe {
                vst4q_f32(
                    block.as_mut_ptr(),
                    float32x4x4_t(acc[q * 4], acc[q * 4 + 1], acc[q * 4 + 2], acc[q * 4 + 3]),
                );
            }
            for (pass, row) in g.iter_mut().enumerate() {
                let m = half * 16 + q * 4;
                row[m..m + 4].copy_from_slice(&block[pass * 4..pass * 4 + 4]);
            }
        }
    }
}

/// [`expand_g`] straight into the FIFO slot,
/// in vector stores:
/// the windowing
/// reads the slot back as vectors at once,
/// and a vector load over four scalar
/// stores cannot be forwarded from the store buffer.
/// Signs flip exactly and
/// `V[16]` is written as `+0.0`,
/// so the slot is bit-identical to [`expand_g`]'s.
///
/// # Safety
/// NEON is baseline on AArch64;
/// all accesses are into fixed-size arrays.
#[cfg(target_arch = "aarch64")]
unsafe fn expand_g_neon(
    g: &[f32; 32],
    slot: &mut [f32; 64],
) {
    use std::arch::aarch64::*;
    // SAFETY: every offset below is a four-float run inside `g` (32) or `slot` (64).
    unsafe {
        let (gp, sp) = (g.as_ptr(), slot.as_mut_ptr());
        for t in 0..4 {
            let x = vld1q_f32(gp.add(t * 4));
            vst1q_f32(sp.add(t * 4), vld1q_f32(gp.add(16 + t * 4)));
            vst1q_f32(sp.add(48 + t * 4), vnegq_f32(x));
        }
        let rev = |at: usize| {
            let x = vrev64q_f32(vld1q_f32(gp.add(at)));
            vextq_f32::<2>(x, x)
        };
        let mut before = vdupq_n_f32(0.0);
        for t in 0..8 {
            let now = rev(28 - 4 * t);
            let mut v = vnegq_f32(vextq_f32::<3>(before, now));
            if t == 0 {
                v = vsetq_lane_f32::<0>(0.0, v);
            }
            vst1q_f32(sp.add(16 + 4 * t), v);
            before = now;
        }
    }
}

#[cfg(any(
    target_arch = "aarch64",
    all(target_arch = "wasm32", target_feature = "simd128")
))]
/// [`polyphase_impl`]'s NEON and wasm `simd128` form for one channel:
/// the passes
/// of [`batched_passes`],
/// each windowed by [`window_neon`].
///
/// # Safety
/// The arch's SIMD must be available;
/// `head` must be a multiple of 64.
unsafe fn polyphase_batched<const FACTORED: bool>(
    time: &[f32; GRANULE_LINES],
    fifo: &mut [f32; 1024],
    head: usize,
    pcm: &mut [MaybeUninit<f32>; GRANULE_LINES],
) {
    #[cfg(target_arch = "aarch64")]
    use self::window_neon as window;
    #[cfg(target_arch = "wasm32")]
    use self::window_wasm as window;
    let d = &SYNTH_D;
    let each = |[f]: [&[f32; 1024]; 1], head: usize, v: usize| {
        let out: &mut [MaybeUninit<f32>; 32] = pcm[v * 32..]
            .first_chunk_mut()
            .expect("granule is 18 blocks of 32");
        // SAFETY: this fn's contract; `head` is a multiple of 64.
        unsafe { window(f, d, head, out) };
    };
    // SAFETY: this fn's contract.
    unsafe { batched_passes::<1, FACTORED>([time], [fifo], head, each) };
}

#[cfg(any(
    target_arch = "aarch64",
    all(target_arch = "wasm32", target_feature = "simd128")
))]
/// The 18 passes of [`polyphase_impl`] for `C` channels side by side,
/// on NEON or
/// wasm `simd128`:
/// the matrixing runs four passes at a time
/// ([`matrixing4_neon`]) for passes 0..16 and one at a time
/// ([`matrixing1_neon`]) for the last two,
/// then each pass advances `head`,
/// expands every channel's new slot and calls `window(fifo, head, pass)`.
/// A fifth four-pass group would compute four passes to keep two.
///
/// # Safety
/// The arch's SIMD must be available;
/// `head` must be a multiple of 64.
#[allow(clippy::inline_always)]
#[inline(always)]
unsafe fn batched_passes<const C: usize, const FACTORED: bool>(
    time: [&[f32; GRANULE_LINES]; C],
    mut fifo: [&mut [f32; 1024]; C],
    mut head: usize,
    mut window: impl FnMut([&[f32; 1024]; C], usize, usize),
) {
    #[cfg(target_arch = "aarch64")]
    use self::{
        expand_g_neon as expand,
        matrixing1_neon as matrixing1,
        matrixing4_neon as matrixing4,
    };
    #[cfg(target_arch = "wasm32")]
    use self::{
        expand_g_wasm as expand,
        matrixing1_wasm as matrixing1,
        matrixing4_wasm as matrixing4,
    };
    let mut step = |v: usize, g: [&[f32; 32]; C]| {
        head = (head + 1024 - 64) & 0x3C0;
        for (f, gc) in fifo.iter_mut().zip(g) {
            let slot: &mut [f32; 64] = (&mut f[head..head + 64])
                .try_into()
                .expect("head is a multiple of 64 below 1024");
            // SAFETY: this fn's contract.
            unsafe { expand(gc, slot) };
        }
        window(fifo.each_ref().map(|f| &**f), head, v);
    };
    let mut g = [[[0f32; 32]; 4]; C];
    #[cfg(target_arch = "aarch64")]
    if FACTORED {
        // A final overlapping group supplies the last two time steps without
        // reading past the granule. Only its two new rows advance the FIFO.
        for from in (0..SUBBAND_LINES).step_by(4) {
            let offset = from.min(SUBBAND_LINES - 4);
            for (t, gc) in time.iter().zip(&mut g) {
                dct32::four::<std::arch::aarch64::float32x4_t>(t, offset, gc);
            }
            for row in from - offset..4 {
                step(offset + row, g.each_ref().map(|gc| &gc[row]));
            }
        }
        return;
    }
    for from in (0..16).step_by(4) {
        for (t, gc) in time.iter().zip(&mut g) {
            // SAFETY: this fn's contract; `from + 4 <= 16`.
            unsafe { matrixing4(t, from, gc) };
        }
        for j in 0..4 {
            step(from + j, g.each_ref().map(|gc| &gc[j]));
        }
    }
    for v in 16..SUBBAND_LINES {
        for (t, gc) in time.iter().zip(&mut g) {
            // SAFETY: this fn's contract; `v < 18`.
            unsafe { matrixing1(t, v, &mut gc[0]) };
        }
        step(v, g.each_ref().map(|gc| &gc[0]));
    }
}

/// One pass of the matrixing with `m` as the lane,
/// into `g[m]`:
/// lanes `4q..4q+4`
/// of each step take `[plus, minus, plus, minus]` of subband pair `k`,
/// so every
/// `G[m]` sums its 16 terms in `k` order with separate mul and add,
/// as in
/// [`matrixing_fast`].
/// For the passes left over after the four-pass groups.
///
/// # Safety
/// NEON is baseline on AArch64.
/// `v < SUBBAND_LINES`,
/// checked.
#[cfg(target_arch = "aarch64")]
unsafe fn matrixing1_neon(
    time: &[f32; GRANULE_LINES],
    v: usize,
    g: &mut [f32; 32],
) {
    use std::arch::aarch64::*;
    assert!(v < SUBBAND_LINES);
    let ct = half_dct_t();
    // SAFETY: a register constant.
    #[allow(unused_unsafe)]
    let mut acc = [unsafe { vdupq_n_f32(0.0) }; 8];
    for k in 0..16 {
        let (a, b) = (
            time[k * SUBBAND_LINES + v],
            time[(31 - k) * SUBBAND_LINES + v],
        );
        let pm = [a + b, a - b, a + b, a - b];
        // SAFETY: `pm` is four floats; `ct[k]` is 32 and `q * 4 + 4 <= 32`.
        unsafe {
            let src = vld1q_f32(pm.as_ptr());
            for (q, accq) in acc.iter_mut().enumerate() {
                *accq = vaddq_f32(*accq, vmulq_f32(vld1q_f32(ct[k].as_ptr().add(q * 4)), src));
            }
        }
    }
    for (q, accq) in acc.iter().enumerate() {
        // SAFETY: `q * 4 + 4 <= 32`.
        unsafe { vst1q_f32(g.as_mut_ptr().add(q * 4), *accq) };
    }
}

/// wasm `simd128` twin of [`matrixing1_neon`].
///
/// # Safety
/// `simd128` is a compile-time feature here.
/// `v < SUBBAND_LINES`,
/// checked.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
unsafe fn matrixing1_wasm(
    time: &[f32; GRANULE_LINES],
    v: usize,
    g: &mut [f32; 32],
) {
    use std::arch::wasm32::*;
    assert!(v < SUBBAND_LINES);
    let ct = half_dct_t();
    let mut acc = [f32x4_splat(0.0); 8];
    for k in 0..16 {
        let (a, b) = (
            time[k * SUBBAND_LINES + v],
            time[(31 - k) * SUBBAND_LINES + v],
        );
        let src = f32x4(a + b, a - b, a + b, a - b);
        for (q, accq) in acc.iter_mut().enumerate() {
            // SAFETY: `ct[k]` is 32 floats and `q * 4 + 4 <= 32`.
            let c = unsafe { v128_load(ct[k].as_ptr().add(q * 4).cast()) };
            *accq = f32x4_add(*accq, f32x4_mul(c, src));
        }
    }
    for (q, accq) in acc.iter().enumerate() {
        // SAFETY: `q * 4 + 4 <= 32`.
        unsafe { v128_store(g.as_mut_ptr().add(q * 4).cast(), *accq) };
    }
}

/// wasm `simd128` twin of [`matrixing4_neon`]:
/// the pass is the lane,
/// each `G[m]`
/// sums its 16 terms in `k` order with separate `f32x4_mul` and `f32x4_add`.
/// The sixteen accumulators are named locals,
/// even `m` on `plus` and odd on
/// `minus`:
/// as an array indexed in a loop,
/// LLVM kept them in linear memory (a
/// load and a store per multiply-add) and chose the source with a select.
///
/// # Safety
/// `simd128` is a compile-time feature here.
/// `v + 4 <= SUBBAND_LINES`,
/// checked.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
unsafe fn matrixing4_wasm(
    time: &[f32; GRANULE_LINES],
    v: usize,
    g: &mut [[f32; 32]; 4],
) {
    use std::arch::wasm32::*;
    assert!(v + 4 <= SUBBAND_LINES);
    let ct = half_dct_t();
    for half in 0..2 {
        let z = f32x4_splat(0.0);
        let (mut e0, mut e1, mut e2, mut e3, mut e4, mut e5, mut e6, mut e7) =
            (z, z, z, z, z, z, z, z);
        let (mut o0, mut o1, mut o2, mut o3, mut o4, mut o5, mut o6, mut o7) =
            (z, z, z, z, z, z, z, z);
        for k in 0..16 {
            // SAFETY: `k * 18 + v + 4 <= 31 * 18 + 18 = 576` by the assert above.
            let (a, b) = unsafe {
                (
                    v128_load(time.as_ptr().add(k * SUBBAND_LINES + v).cast()),
                    v128_load(time.as_ptr().add((31 - k) * SUBBAND_LINES + v).cast()),
                )
            };
            let (plus, minus) = (f32x4_add(a, b), f32x4_sub(a, b));
            let r = ct[k][half * 16..].first_chunk::<16>().expect("half of 32");
            e0 = f32x4_add(e0, f32x4_mul(plus, f32x4_splat(r[0])));
            o0 = f32x4_add(o0, f32x4_mul(minus, f32x4_splat(r[1])));
            e1 = f32x4_add(e1, f32x4_mul(plus, f32x4_splat(r[2])));
            o1 = f32x4_add(o1, f32x4_mul(minus, f32x4_splat(r[3])));
            e2 = f32x4_add(e2, f32x4_mul(plus, f32x4_splat(r[4])));
            o2 = f32x4_add(o2, f32x4_mul(minus, f32x4_splat(r[5])));
            e3 = f32x4_add(e3, f32x4_mul(plus, f32x4_splat(r[6])));
            o3 = f32x4_add(o3, f32x4_mul(minus, f32x4_splat(r[7])));
            e4 = f32x4_add(e4, f32x4_mul(plus, f32x4_splat(r[8])));
            o4 = f32x4_add(o4, f32x4_mul(minus, f32x4_splat(r[9])));
            e5 = f32x4_add(e5, f32x4_mul(plus, f32x4_splat(r[10])));
            o5 = f32x4_add(o5, f32x4_mul(minus, f32x4_splat(r[11])));
            e6 = f32x4_add(e6, f32x4_mul(plus, f32x4_splat(r[12])));
            o6 = f32x4_add(o6, f32x4_mul(minus, f32x4_splat(r[13])));
            e7 = f32x4_add(e7, f32x4_mul(plus, f32x4_splat(r[14])));
            o7 = f32x4_add(o7, f32x4_mul(minus, f32x4_splat(r[15])));
        }
        let acc = [
            e0, o0, e1, o1, e2, o2, e3, o3, e4, o4, e5, o5, e6, o6, e7, o7,
        ];
        for q in 0..4 {
            let [a, b, c, d] = [acc[q * 4], acc[q * 4 + 1], acc[q * 4 + 2], acc[q * 4 + 3]];
            let (t0, t1) = (
                i32x4_shuffle::<0, 4, 1, 5>(a, b),
                i32x4_shuffle::<2, 6, 3, 7>(a, b),
            );
            let (t2, t3) = (
                i32x4_shuffle::<0, 4, 1, 5>(c, d),
                i32x4_shuffle::<2, 6, 3, 7>(c, d),
            );
            let rows = [
                i32x4_shuffle::<0, 1, 4, 5>(t0, t2),
                i32x4_shuffle::<2, 3, 6, 7>(t0, t2),
                i32x4_shuffle::<0, 1, 4, 5>(t1, t3),
                i32x4_shuffle::<2, 3, 6, 7>(t1, t3),
            ];
            for (row, r) in g.iter_mut().zip(rows) {
                // SAFETY: `half * 16 + q * 4 + 4 <= 32`.
                unsafe { v128_store(row.as_mut_ptr().add(half * 16 + q * 4).cast(), r) };
            }
        }
    }
}

/// wasm `simd128` twin of [`expand_g_neon`].
///
/// # Safety
/// `simd128` is a compile-time feature here;
/// all accesses are into fixed-size arrays.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
unsafe fn expand_g_wasm(
    g: &[f32; 32],
    slot: &mut [f32; 64],
) {
    use std::arch::wasm32::*;
    // SAFETY: every offset below is a four-float run inside `g` (32) or `slot` (64).
    unsafe {
        let (gp, sp) = (g.as_ptr(), slot.as_mut_ptr());
        for t in 0..4 {
            v128_store(sp.add(t * 4).cast(), v128_load(gp.add(16 + t * 4).cast()));
            v128_store(
                sp.add(48 + t * 4).cast(),
                f32x4_neg(v128_load(gp.add(t * 4).cast())),
            );
        }
        let mut before = f32x4_splat(0.0);
        for t in 0..8 {
            let x = v128_load(gp.add(28 - 4 * t).cast());
            let now = i32x4_shuffle::<3, 2, 1, 0>(x, x);
            let mut v = f32x4_neg(i32x4_shuffle::<3, 4, 5, 6>(before, now));
            if t == 0 {
                v = f32x4_replace_lane::<0>(v, 0.0);
            }
            v128_store(sp.add(16 + 4 * t).cast(), v);
            before = now;
        }
    }
}

/// wasm `simd128` twin of [`window_neon`]:
/// the same lanes,
/// the same order.
///
/// # Safety
/// `simd128` is a compile-time feature here;
/// `head` is masked inside.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
unsafe fn window_wasm(
    fifo: &[f32; 1024],
    d: &[f32; 512],
    head: usize,
    out: &mut [MaybeUninit<f32>; 32],
) {
    use std::arch::wasm32::*;
    let head = head & !63;
    let mut acc = [f32x4_splat(0.0); 8];
    for i in 0..8 {
        let a = (head + i * 128) & 0x3C0;
        let b = (head + i * 128 + 96) & 1023;
        for (v, accv) in acc.iter_mut().enumerate() {
            // SAFETY: as in `window_neon`: `a <= 960`, `b <= 992`, `d` offsets end by 512.
            unsafe {
                let fa = v128_load(fifo.as_ptr().add(a + v * 4).cast());
                let da = v128_load(d.as_ptr().add(i * 64 + v * 4).cast());
                *accv = f32x4_add(*accv, f32x4_mul(fa, da));
                let fb = v128_load(fifo.as_ptr().add(b + v * 4).cast());
                let db = v128_load(d.as_ptr().add(i * 64 + 32 + v * 4).cast());
                *accv = f32x4_add(*accv, f32x4_mul(fb, db));
            }
        }
    }
    for (v, accv) in acc.iter().enumerate() {
        // SAFETY: `out` holds 32 f32 slots; `v * 4 + 4 <= 32` for `v < 8`.
        unsafe { v128_store(out.as_mut_ptr().cast::<f32>().add(v * 4).cast(), *accv) };
    }
}

/// This arch's SIMD matrixing,
/// one pass at a time:
/// AVX on x86_64.
/// NEON and wasm
/// `simd128` matrix four passes at once in [`polyphase_batched`] and never come
/// here,
/// so elsewhere this is [`matrixing_fast`].
///
/// # Safety
/// Caller must have checked [`super::isa::simd_available`].
#[inline]
unsafe fn matrixing_simd(
    s: &[f32; SUBBANDS],
    dst: &mut [f32; 64],
) {
    #[cfg(target_arch = "x86_64")]
    // SAFETY: forwards this fn's contract (the caller checked `simd_available()`).
    unsafe {
        matrixing_avx(s, dst);
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        *dst = matrixing_fast(s);
    }
}

/// Map the 32 distinct DCT outputs onto the 64 `V` values by sign and index
/// (`V[16]` is identically zero).
/// Shared by the scalar and AVX matrixing.
#[inline]
fn expand_g(g: &[f32; 32]) -> [f32; 64] {
    let mut vv = [0f32; 64];
    for (i, vi) in vv.iter_mut().enumerate() {
        *vi = if i < 16 {
            g[16 + i]
        } else if i == 16 {
            0.0
        } else if i < 48 {
            -g[48 - i]
        } else {
            -g[i - 48]
        };
    }
    return vv;
}

/// **D4** — AVX twin of the 16-tap windowing sum,
/// 8 outputs per lane.
///
/// BIT-IDENTICAL to the scalar loop,
/// not merely close:
/// each output `j` stays in
/// its own lane and accumulates its 16 taps in the original order (i ascending,
/// the `a` term before the `b` term),
/// and separate `mul`+`add` are used rather
/// than FMA — an FMA would round once where the scalar rounds twice.
/// Pinned by
/// `window_simd_matches_scalar`.
///
/// Worth doing because auto-vectorization demonstrably did NOT happen here:
/// `--emit asm` on the scalar version counts 0 packed ops against 1698 scalar
/// ones,
/// even after the operands were made contiguous.
///
/// # Safety
/// Caller must have verified AVX is available.
/// All memory bounds are established
/// inside (fixed-size arrays;
/// `head` is masked to a multiple of 64).
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
unsafe fn window_avx(
    fifo: &[f32; 1024],
    d: &[f32; 512],
    start: usize,
    out: &mut [MaybeUninit<f32>; 32],
) {
    use std::arch::x86_64::*;
    // `polyphase` only ever passes a multiple of 64; masking makes the bounds
    // below hold for ANY `head`, so the kernel's soundness is local (one `and`).
    let head = start & !63;
    // SAFETY: a register constant -- no memory access; the ISA is this fn's contract. Redundant from Rust 1.86 (safe target-feature calls), required at the crate's MSRV (1.85).
    #[allow(unused_unsafe)]
    let mut acc = [unsafe { _mm256_setzero_ps() }; 4];
    for i in 0..8 {
        // `a` is masked with 960, `b` with 1023, and the asymmetry is the point.
        // `head` starts at 0 and advances by `(head + 1024 - 64) & 1023`, so it is
        // always 64-aligned and `head + i * 128` has its low six bits clear -- the
        // narrower mask is the identity for `a` AND proves `a <= 960`, hence
        // `a + 32 <= 1024`, removing the span's bounds check. It is NOT valid for
        // `b`: `+ 96` is not 64-aligned (96 mod 64 = 32), so masking bit 5 away
        // there destroys signal. Tried; it moved the decode hash and failed two
        // reconstruction tests.
        let a = (head + i * 128) & 0x3C0; // 960
        let b = (head + i * 128 + 96) & 1023;
        for (v, accv) in acc.iter_mut().enumerate() {
            // SAFETY: `head` is masked to a multiple of 64 above, so `a <= 960` and `b` is 32 mod 64 with `b <= 992`: both 32-float spans (`+ v * 8 + 8 <= + 32`) end inside `fifo` (1024). `d` offsets reach `7 * 64 + 32 + 24 + 8 = 512`, its length.
            unsafe {
                let fa = _mm256_loadu_ps(fifo.as_ptr().add(a + v * 8));
                let da = _mm256_loadu_ps(d.as_ptr().add(i * 64 + v * 8));
                *accv = _mm256_add_ps(*accv, _mm256_mul_ps(fa, da));
                let fb = _mm256_loadu_ps(fifo.as_ptr().add(b + v * 8));
                let db = _mm256_loadu_ps(d.as_ptr().add(i * 64 + 32 + v * 8));
                *accv = _mm256_add_ps(*accv, _mm256_mul_ps(fb, db));
            }
        }
    }
    for (v, accv) in acc.iter().enumerate() {
        // SAFETY: `out` holds 32 f32 slots; `v * 8 + 8 <= 32` for `v < 4`.
        unsafe { _mm256_storeu_ps(out.as_mut_ptr().cast::<f32>().add(v * 8), *accv) };
    }
}

/// NEON twin of [`window_avx`]:
/// 4 outputs per lane,
/// 8 accumulators,
/// the same tap
/// order (i ascending,
/// `a` before `b`) with separate `vmulq` + `vaddq`.
/// Pinned by
/// `window_simd_matches_scalar` under qemu-aarch64.
///
/// # Safety
/// NEON is baseline on AArch64;
/// all memory bounds are established inside
/// (fixed-size arrays;
/// `head` is masked to a multiple of 64).
#[cfg(target_arch = "aarch64")]
unsafe fn window_neon(
    fifo: &[f32; 1024],
    d: &[f32; 512],
    head: usize,
    out: &mut [MaybeUninit<f32>; 32],
) {
    use std::arch::aarch64::*;
    // See `window_avx`: masking makes the spans' bounds independent of the caller.
    let head = head & !63;
    // SAFETY: a register constant -- no memory access; the ISA is this fn's contract. Redundant from Rust 1.86 (safe target-feature calls), required at the crate's MSRV (1.85).
    #[allow(unused_unsafe)]
    let mut acc = [unsafe { vdupq_n_f32(0.0) }; 8];
    for i in 0..8 {
        let a = (head + i * 128) & 0x3C0; // 960
        let b = (head + i * 128 + 96) & 1023;
        for (v, accv) in acc.iter_mut().enumerate() {
            // SAFETY: `head` is masked to a multiple of 64 above, so `a <= 960` and `b <= 992`: both 32-float spans (`+ v * 4 + 4 <= + 32`) end inside `fifo` (1024). `d` offsets reach `7 * 64 + 32 + 28 + 4 = 512`, its length.
            unsafe {
                let fa = vld1q_f32(fifo.as_ptr().add(a + v * 4));
                let da = vld1q_f32(d.as_ptr().add(i * 64 + v * 4));
                *accv = vaddq_f32(*accv, vmulq_f32(fa, da));
                let fb = vld1q_f32(fifo.as_ptr().add(b + v * 4));
                let db = vld1q_f32(d.as_ptr().add(i * 64 + 32 + v * 4));
                *accv = vaddq_f32(*accv, vmulq_f32(fb, db));
            }
        }
    }
    for (v, accv) in acc.iter().enumerate() {
        // SAFETY: `out` holds 32 f32 slots; `v * 4 + 4 <= 32` for `v < 8`.
        unsafe { vst1q_f32(out.as_mut_ptr().cast::<f32>().add(v * 4), *accv) };
    }
}

/// This arch's SIMD windowing (AVX / NEON / wasm `simd128` / scalar).
///
/// # Safety
/// Caller must have checked [`super::isa::simd_available`],
/// and `head` must be a
/// multiple of 64.
#[inline]
unsafe fn window_simd(
    fifo: &[f32; 1024],
    d: &[f32; 512],
    head: usize,
    out: &mut [MaybeUninit<f32>; 32],
) {
    #[cfg(target_arch = "x86_64")]
    // SAFETY: forwards this fn's contract (the caller checked `simd_available()`).
    unsafe {
        window_avx(fifo, d, head, out);
    }
    #[cfg(target_arch = "aarch64")]
    // SAFETY: forwards this fn's contract (the caller checked `simd_available()`).
    unsafe {
        window_neon(fifo, d, head, out)
    }
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    // SAFETY: forwards this fn's contract (`simd128` is enabled).
    unsafe {
        window_wasm(fifo, d, head, out);
    }
    #[cfg(not(any(
        target_arch = "x86_64",
        target_arch = "aarch64",
        all(target_arch = "wasm32", target_feature = "simd128")
    )))]
    window_scalar_into(fifo, d, head, out)
}

/// [`window_scalar`] into storage that need not be initialised.
#[inline]
fn window_scalar_into(
    fifo: &[f32; 1024],
    d: &[f32; 512],
    head: usize,
    out: &mut [MaybeUninit<f32>; 32],
) {
    let mut block = [0f32; 32];
    window_scalar(fifo, d, head, &mut block);
    for (o, x) in out.iter_mut().zip(block) {
        o.write(x);
    }
}

/// The scalar windowing sum — the oracle the SIMD twin is gated against,
/// and the
/// fallback on machines without AVX.
#[inline]
/// One 32-sample output block of the polyphase window.
///
/// `out` is a fixed-size block,
/// not a slice:
/// as `&mut [f32]` the compiler cannot
/// know it holds 32 elements,
/// so each of the two accumulations per tap carried a
/// bounds check -- 512 of them per call,
/// in the stage that is ~30% of decode.
///
/// REFUTED,
/// kept as a warning:
/// masking the FIFO offsets with 960 instead of 1023
/// looked equivalent -- `head` is 64-aligned,
/// so `head + i * 128` has its low six
/// bits clear -- and would have proven `a + 32 <= 1024`,
/// removing the span checks.
/// It is wrong for the SECOND offset:
/// `+ 96` is not 64-aligned (96 mod 64 = 32),
/// so
/// the narrower mask clears a bit that carries signal.
/// Caught immediately by the
/// decode hash and two reconstruction tests.
fn window_scalar(
    fifo: &[f32; 1024],
    d: &[f32; 512],
    head: usize,
    out: &mut [f32; 32],
) {
    out.fill(0.0);
    for i in 0..8 {
        // `a` is masked with 960, `b` with 1023, and the asymmetry is the point.
        // `head` starts at 0 and advances by `(head + 1024 - 64) & 1023`, so it is
        // always 64-aligned and `head + i * 128` has its low six bits clear -- the
        // narrower mask is the identity for `a` AND proves `a <= 960`, hence
        // `a + 32 <= 1024`, removing the span's bounds check. It is NOT valid for
        // `b`: `+ 96` is not 64-aligned (96 mod 64 = 32), so masking bit 5 away
        // there destroys signal. Tried; it moved the decode hash and failed two
        // reconstruction tests.
        let a = (head + i * 128) & 0x3C0; // 960
        let b = (head + i * 128 + 96) & 1023;
        let (fa, fb) = (&fifo[a..a + 32], &fifo[b..b + 32]);
        let (da, db) = (&d[i * 64..i * 64 + 32], &d[i * 64 + 32..i * 64 + 64]);
        for j in 0..32 {
            out[j] += fa[j] * da[j];
            out[j] += fb[j] * db[j];
        }
    }
}

/// Raw SIMD availability,
/// for the oracle tests (they must run the kernel whatever
/// `MP3_ISA` says).
/// The shipping path asks [`super::isa::use_simd`],
/// resolved
/// once per call rather than per pass.
#[cfg(test)]
fn have_simd() -> bool {
    return super::isa::simd_available();
}

/// Run the synthesis filterbank for one channel's granule (subband-major `time`),
/// returning 576 PCM samples.
/// `fifo` is the persistent `V[]` state.
pub fn polyphase(
    time: &[f32; GRANULE_LINES],
    fifo: &mut [f32; 1024],
) -> [f32; GRANULE_LINES] {
    let mut pcm = [0f32; GRANULE_LINES];
    polyphase_into::<false>(time, fifo, 0, as_uninit(&mut pcm));
    // Callers of this form hold `V[]` with its newest slot first.
    fifo.rotate_left(head_after(0));
    return pcm;
}

/// Where a granule's 18 passes,
/// of 64 slots each,
/// leave a ring that began at
/// `head`.
/// The decoder keeps this between granules;
/// rotating the ring back to 0
/// after each one moved 1,024 floats per channel.
#[inline]
pub(crate) fn head_after(head: usize) -> usize {
    return (head + 1024 * 2 - 64 * SUBBAND_LINES) & 1023;
}

/// [`polyphase`] on a ring whose newest slot is at `head` (a multiple of 64),
/// into
/// storage that need not be initialised;
/// every one of the 576 samples is written.
/// The ring's newest slot is at `head_after(head)` afterwards.
pub(crate) fn polyphase_into<const FACTORED: bool>(
    time: &[f32; GRANULE_LINES],
    fifo: &mut [f32; 1024],
    head: usize,
    out: &mut [MaybeUninit<f32>; GRANULE_LINES],
) {
    // Resolved once per call, not per pass (codec-measurement: the A/B switch
    // itself is measurement overhead if it sits in the hot loop).
    let simd = super::isa::use_simd();
    super::prof::kernel_tally(
        if simd {
            &super::prof::K_SYNTH_SIMD
        } else {
            &super::prof::K_SYNTH_SCALAR
        },
        SUBBAND_LINES as u64,
    );
    // One `#[target_feature]` boundary per granule rather than two per pass: the
    // AVX entry compiles the whole body with AVX, so `matrixing_avx` and
    // `window_avx` inline instead of being called 36 times (see `imdct::hybrid`).
    #[cfg(target_arch = "x86_64")]
    if simd {
        // SAFETY: on x86_64 `use_simd()` is true only when AVX was detected.
        unsafe { polyphase_avx(time, fifo, head, out) };
        return;
    }
    #[cfg(any(
        target_arch = "aarch64",
        all(target_arch = "wasm32", target_feature = "simd128")
    ))]
    if simd {
        // SAFETY: `use_simd()` means NEON or simd128 here; `head` is a multiple of 64.
        unsafe { polyphase_batched::<FACTORED>(time, fifo, head, out) };
        return;
    }
    polyphase_impl(time, fifo, head, out, simd);
}

/// [`polyphase_impl`] compiled with AVX enabled,
/// so the kernel calls inside inline.
///
/// # Safety
/// AVX must be available.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
unsafe fn polyphase_avx(
    time: &[f32; GRANULE_LINES],
    fifo: &mut [f32; 1024],
    head: usize,
    out: &mut [MaybeUninit<f32>; GRANULE_LINES],
) {
    polyphase_impl(time, fifo, head, out, true);
}

/// The synthesis body;
/// `simd` selects the kernel twins.
// Load-bearing: the body must inline INTO the `#[target_feature]` entry so the
// kernels inline with it (docs/plans/mp3-kernel-ledger.md, brick 4).
#[allow(clippy::inline_always)]
#[inline(always)]
fn polyphase_impl(
    time: &[f32; GRANULE_LINES],
    fifo: &mut [f32; 1024],
    mut head: usize,
    pcm: &mut [MaybeUninit<f32>; GRANULE_LINES],
    simd: bool,
) {
    let d = &SYNTH_D;

    // **D2** — the V FIFO is addressed circularly rather than shifted. Logical
    // index `L` (0 = newest) lives at physical `(head + L) & 1023`, so advancing
    // the FIFO by 64 is a subtraction on `head` instead of a 960-float memmove.
    //
    // The old form moved 960 floats on every one of the 18 passes — 17,280 float
    // moves per granule per channel, ~17.5 GB across a 7-minute track. Here
    // nothing moves: the caller carries `head` from granule to granule.
    //
    // Every span stays contiguous, so nothing is given up in exchange: `head` is
    // always a multiple of 64, `i*128` a multiple of 128, and 1024 a multiple of
    // 32 — so each 32-long run sits inside one 32-aligned block and never wraps
    // mid-run.
    for v in 0..SUBBAND_LINES {
        // Gather this pass's 32 subband samples.
        let mut s = [0f32; SUBBANDS];
        for (k, sv) in s.iter_mut().enumerate() {
            *sv = time[k * SUBBAND_LINES + v];
        }
        // Advance V by 64 and matrix the new 64 values into the front.
        head = (head + 1024 - 64) & 0x3C0;
        let slot: &mut [f32; 64] = (&mut fifo[head..head + 64])
            .try_into()
            .expect("head is a multiple of 64 below 1024");
        if simd {
            // SAFETY: `simd` came from `use_simd()` above.
            unsafe { matrixing_simd(&s, slot) };
        } else {
            *slot = matrixing_fast(&s);
        }
        // Build U from V, window with D, sum 16 taps → one PCM sample per j.
        //
        // `i` outer, `j` inner: each of the four operands is then a CONTIGUOUS
        // 32-float run, which auto-vectorizes. The old `j`-outer form walked the
        // FIFO with a stride of 128 floats in its inner loop, which cannot
        // vectorize, and it recomputed the two circular indices 32 times over.
        //
        // Each `out[j]` still accumulates its 16 taps in the original order
        // (i ascending, the `a` term before the `b` term), so this is
        // bit-identical, not merely close.
        let out: &mut [MaybeUninit<f32>; 32] = pcm[v * 32..]
            .first_chunk_mut()
            .expect("granule is 18 blocks of 32");
        if simd {
            // SAFETY: `simd` was resolved from `use_simd()` before the loop;
            // `head` is a multiple of 64 so both spans leave 32 floats in bounds.
            unsafe { window_simd(fifo, d, head, out) };
        } else {
            window_scalar_into(fifo, d, head, out);
        }
    }
}

/// The synthesis filterbank over any number of passes,
/// for one channel:
/// each
/// block of 32 subband samples becomes 32 PCM samples,
/// written to
/// `pcm[(block * 32 + j) * stride]` (`stride` 2 interleaves a stereo frame when
/// `pcm` starts at the channel's first slot).
/// `fifo` is the persistent `V[]`.
///
/// Layers I and II deliver 12 and 36 blocks a frame rather than Layer III's 18,
/// so they cannot use [`polyphase`]'s granule shape.
/// This runs the same
/// matrixing and windowing sums ([`matrixing_fast`],
/// [`window_scalar`]) in the
/// same order,
/// and the SIMD twins are bit-identical to those,
/// so the output is
/// exactly what [`polyphase`] produces for the same passes on either ISA arm
/// (pinned by `polyphase_blocks_matches_polyphase`).
/// It stays on the scalar
/// twins so it adds no `unsafe`;
/// the Layer II decoder feeds whole 18-pass
/// granules to [`polyphase`] / [`polyphase_stereo`] and only Layer I's 12-pass
/// frames come here.
/// Samples that would land past the end of `pcm` are dropped.
///
/// # Panics
/// Never:
/// the one `expect` takes a 64-float run of the 1024-float FIFO at a
/// `head` that is always a multiple of 64.
pub fn polyphase_blocks(
    blocks: &[[f32; SUBBANDS]],
    fifo: &mut [f32; 1024],
    pcm: &mut [f32],
    stride_in: usize,
) {
    let d = &SYNTH_D;
    let stride = stride_in.max(1);
    // See `polyphase_impl` (D2): circular FIFO, rotated back once at the end.
    let mut head = 0usize;
    let mut out = [0f32; 32];
    for (v, s) in blocks.iter().enumerate() {
        head = (head + 1024 - 64) & 1023;
        let slot: &mut [f32; 64] = (&mut fifo[head..head + 64])
            .try_into()
            .expect("head is a multiple of 64 below 1024");
        *slot = matrixing_fast(s);
        window_scalar(fifo, d, head, &mut out);
        for (j, &x) in out.iter().enumerate() {
            if let Some(p) = pcm.get_mut((v * 32 + j) * stride) {
                *p = x;
            }
        }
    }
    fifo.rotate_left(head);
}

/// **D12** — the synthesis filterbank for BOTH channels of a stereo granule at
/// once,
/// writing interleaved PCM (`out[2 * n + ch]`).
///
/// Per channel this is exactly [`polyphase`]:
/// the same passes,
/// the same
/// matrixing and windowing sums in the same order.
/// What changes is that the
/// two channels' passes run side by side in one AVX kernel,
/// so each step keeps
/// eight independent accumulators live instead of four (the 16-deep add chains
/// were the bound),
/// the shared cosine and window rows are loaded once for both
/// channels,
/// and the interleave is two register shuffles per eight samples
/// instead of a separate pass over the granule.
/// Pinned by
/// `polyphase_stereo_matches_two_mono_passes`.
pub fn polyphase_stereo(
    time: [&[f32; GRANULE_LINES]; 2],
    fifo: [&mut [f32; 1024]; 2],
    out: &mut [f32; 2 * GRANULE_LINES],
) {
    let [f0, f1] = fifo;
    polyphase_stereo_into::<false>(time, [&mut *f0, &mut *f1], 0, as_uninit(out));
    // As in `polyphase`: this form's rings start at 0.
    f0.rotate_left(head_after(0));
    f1.rotate_left(head_after(0));
}

/// `x` as output storage.
/// Callers only ever write samples through the result,
/// so
/// `x` stays initialised.
pub(crate) fn as_uninit<const N: usize>(x: &mut [f32; N]) -> &mut [MaybeUninit<f32>; N] {
    // SAFETY: `MaybeUninit<f32>` has the layout of `f32`, and the borrow is the
    // caller's. The kernels below write `f32`s through it and nothing else, so no
    // element of `x` is ever left uninitialised.
    unsafe { return &mut *std::ptr::from_mut(x).cast() }
}

/// [`polyphase_stereo`] on rings whose newest slots are both at `head` (a multiple
/// of 64;
/// [`head_after`] it afterwards),
/// into storage that need not be
/// initialised;
/// every one of the 1,152 samples is written.
/// The decoder appends to
/// its PCM with this,
/// where zeroing the granule first cost 4,600 bytes of stores
/// that nothing read.
pub(crate) fn polyphase_stereo_into<const FACTORED: bool>(
    time: [&[f32; GRANULE_LINES]; 2],
    fifo: [&mut [f32; 1024]; 2],
    head: usize,
    out: &mut [MaybeUninit<f32>; 2 * GRANULE_LINES],
) {
    let simd = super::isa::use_simd();
    #[cfg(target_arch = "x86_64")]
    if simd {
        super::prof::kernel_tally(&super::prof::K_SYNTH_SIMD, 2 * SUBBAND_LINES as u64);
        // SAFETY: on x86_64 `use_simd()` is true only when AVX was detected.
        unsafe { polyphase_stereo_avx(time, fifo, head, out) };
        return;
    }
    #[cfg(any(
        target_arch = "aarch64",
        all(target_arch = "wasm32", target_feature = "simd128")
    ))]
    if simd {
        super::prof::kernel_tally(&super::prof::K_SYNTH_SIMD, 2 * SUBBAND_LINES as u64);
        // SAFETY: `use_simd()` means NEON or simd128 here; `head` is a multiple of 64.
        unsafe { polyphase_stereo_batched::<FACTORED>(time, fifo, head, out) };
        return;
    }
    // Elsewhere: two mono passes and an interleave.
    let [f0, f1] = fifo;
    let (mut a, mut b) = ([0f32; GRANULE_LINES], [0f32; GRANULE_LINES]);
    polyphase_into::<false>(time[0], f0, head, as_uninit(&mut a));
    polyphase_into::<false>(time[1], f1, head, as_uninit(&mut b));
    for ((o, &l), &r) in out.as_chunks_mut::<2>().0.iter_mut().zip(&a).zip(&b) {
        o[0].write(l);
        o[1].write(r);
    }
}

#[cfg(any(
    target_arch = "aarch64",
    all(target_arch = "wasm32", target_feature = "simd128")
))]
/// The NEON and wasm `simd128` body of [`polyphase_stereo`]:
/// the passes of
/// [`batched_passes`] for both channels,
/// windowed together in [`window2_neon`],
/// which loads each window row once for the two channels and writes the
/// interleaved PCM itself.
///
/// # Safety
/// The arch's SIMD must be available;
/// `head` must be a multiple of 64.
unsafe fn polyphase_stereo_batched<const FACTORED: bool>(
    time: [&[f32; GRANULE_LINES]; 2],
    fifo: [&mut [f32; 1024]; 2],
    head: usize,
    out: &mut [MaybeUninit<f32>; 2 * GRANULE_LINES],
) {
    #[cfg(target_arch = "aarch64")]
    use self::window2_neon as window2;
    #[cfg(target_arch = "wasm32")]
    use self::window2_wasm as window2;
    let d = &SYNTH_D;
    let each = |[f0, f1]: [&[f32; 1024]; 2], head: usize, v: usize| {
        let o: &mut [MaybeUninit<f32>; 64] = out[v * 64..]
            .first_chunk_mut()
            .expect("granule is 18 blocks of 64");
        // SAFETY: this fn's contract; `head` is a multiple of 64.
        unsafe { window2(f0, f1, d, head, o) };
    };
    // SAFETY: this fn's contract.
    unsafe { batched_passes::<2, FACTORED>(time, fifo, head, each) };
}

/// [`window_neon`] for two channels at once,
/// into interleaved PCM
/// (`out[2 * j + ch]`).
/// Each output sums the same products in the same order as
/// [`window_neon`];
/// the window rows are loaded once for both channels,
/// the 32
/// outputs run as two halves of four vectors per channel,
/// and `vst2q_f32`
/// stores each pair of vectors interleaved.
///
/// # Safety
/// NEON is baseline on AArch64;
/// `head` is masked inside.
#[cfg(target_arch = "aarch64")]
unsafe fn window2_neon(
    f0: &[f32; 1024],
    f1: &[f32; 1024],
    d: &[f32; 512],
    head: usize,
    out: &mut [MaybeUninit<f32>; 64],
) {
    use std::arch::aarch64::*;
    let head = head & !63;
    for half in 0..2 {
        // SAFETY: a register constant.
        #[allow(unused_unsafe)]
        let z = unsafe { vdupq_n_f32(0.0) };
        let (mut l, mut r) = ([z; 4], [z; 4]);
        for i in 0..8 {
            let a = (head + i * 128) & 0x3C0;
            let b = (head + i * 128 + 96) & 1023;
            for q in 0..4 {
                let v = half * 16 + q * 4;
                // SAFETY: as in `window_neon`: `a <= 960` and `b <= 992` with
                // `v + 4 <= 32`, and the `d` offsets end by 512.
                unsafe {
                    let da = vld1q_f32(d.as_ptr().add(i * 64 + v));
                    let db = vld1q_f32(d.as_ptr().add(i * 64 + 32 + v));
                    l[q] = vaddq_f32(l[q], vmulq_f32(vld1q_f32(f0.as_ptr().add(a + v)), da));
                    r[q] = vaddq_f32(r[q], vmulq_f32(vld1q_f32(f1.as_ptr().add(a + v)), da));
                    l[q] = vaddq_f32(l[q], vmulq_f32(vld1q_f32(f0.as_ptr().add(b + v)), db));
                    r[q] = vaddq_f32(r[q], vmulq_f32(vld1q_f32(f1.as_ptr().add(b + v)), db));
                }
            }
        }
        for q in 0..4 {
            let at = 2 * (half * 16 + q * 4);
            // SAFETY: `at + 8 <= 64`.
            unsafe {
                vst2q_f32(
                    out.as_mut_ptr().cast::<f32>().add(at),
                    float32x4x2_t(l[q], r[q]),
                );
            }
        }
    }
}

/// [`window_wasm`] for two channels at once,
/// into interleaved PCM
/// (`out[2 * j + ch]`).
/// Each output sums the same products in the same order as
/// [`window_wasm`];
/// the window rows are loaded once for both channels,
/// and the
/// 32 outputs run as two halves of four vectors per channel,
/// eight accumulators
/// live.
///
/// # Safety
/// `simd128` is a compile-time feature here;
/// `head` is masked inside.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
unsafe fn window2_wasm(
    f0: &[f32; 1024],
    f1: &[f32; 1024],
    d: &[f32; 512],
    head: usize,
    out: &mut [MaybeUninit<f32>; 64],
) {
    use std::arch::wasm32::*;
    let head = head & !63;
    for half in 0..2 {
        let z = f32x4_splat(0.0);
        let (mut l, mut r) = ([z; 4], [z; 4]);
        for i in 0..8 {
            let a = (head + i * 128) & 0x3C0;
            let b = (head + i * 128 + 96) & 1023;
            for q in 0..4 {
                let v = half * 16 + q * 4;
                // SAFETY: as in `window_wasm`: `a <= 960` and `b <= 992` with
                // `v + 4 <= 32`, and the `d` offsets end by 512.
                unsafe {
                    let da = v128_load(d.as_ptr().add(i * 64 + v).cast());
                    let db = v128_load(d.as_ptr().add(i * 64 + 32 + v).cast());
                    let la = v128_load(f0.as_ptr().add(a + v).cast());
                    let ra = v128_load(f1.as_ptr().add(a + v).cast());
                    l[q] = f32x4_add(l[q], f32x4_mul(la, da));
                    r[q] = f32x4_add(r[q], f32x4_mul(ra, da));
                    let lb = v128_load(f0.as_ptr().add(b + v).cast());
                    let rb = v128_load(f1.as_ptr().add(b + v).cast());
                    l[q] = f32x4_add(l[q], f32x4_mul(lb, db));
                    r[q] = f32x4_add(r[q], f32x4_mul(rb, db));
                }
            }
        }
        for q in 0..4 {
            let at = 2 * (half * 16 + q * 4);
            // SAFETY: `at + 8 <= 64`.
            unsafe {
                let o = out.as_mut_ptr().cast::<f32>().add(at);
                v128_store(o.cast(), i32x4_shuffle::<0, 4, 1, 5>(l[q], r[q]));
                v128_store(o.add(4).cast(), i32x4_shuffle::<2, 6, 3, 7>(l[q], r[q]));
            }
        }
    }
}

/// The AVX body of [`polyphase_stereo`].
///
/// # Safety
/// AVX must be available.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
unsafe fn polyphase_stereo_avx(
    time: [&[f32; GRANULE_LINES]; 2],
    fifo: [&mut [f32; 1024]; 2],
    mut head: usize,
    out: &mut [MaybeUninit<f32>; 2 * GRANULE_LINES],
) {
    let [f0, f1] = fifo;
    let d = &SYNTH_D;
    // See `polyphase_impl` (D2): circular FIFO, both channels advance together.
    for v in 0..SUBBAND_LINES {
        let mut s0 = [0f32; SUBBANDS];
        let mut s1 = [0f32; SUBBANDS];
        for k in 0..SUBBANDS {
            s0[k] = time[0][k * SUBBAND_LINES + v];
            s1[k] = time[1][k * SUBBAND_LINES + v];
        }
        head = (head + 1024 - 64) & 0x3C0;
        let d0: &mut [f32; 64] = (&mut f0[head..head + 64])
            .try_into()
            .expect("64-aligned slot");
        let d1: &mut [f32; 64] = (&mut f1[head..head + 64])
            .try_into()
            .expect("64-aligned slot");
        // SAFETY: AVX per this fn's contract.
        unsafe { matrixing2_avx(&s0, &s1, d0, d1) };
        let o: &mut [MaybeUninit<f32>; 64] = out[v * 64..]
            .first_chunk_mut()
            .expect("granule is 18 blocks of 2 x 32");
        // SAFETY: AVX per this fn's contract; `head` is a multiple of 64.
        unsafe { window2_avx(f0, f1, d, head, o) };
    }
}

/// [`matrixing_avx`] for two channels in one pass:
/// per channel the identical
/// lane-wise sums (same `k` order,
/// separate mul and add),
/// with the cosine rows
/// loaded once for both.
///
/// # Safety
/// Caller must have verified AVX is available.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
unsafe fn matrixing2_avx(
    s0: &[f32; SUBBANDS],
    s1: &[f32; SUBBANDS],
    d0: &mut [f32; 64],
    d1: &mut [f32; 64],
) {
    use std::arch::x86_64::*;
    let ct = half_dct_t();
    let (mut p0, mut m0, mut p1, mut m1) = ([0f32; 16], [0f32; 16], [0f32; 16], [0f32; 16]);
    for k in 0..16 {
        p0[k] = s0[k] + s0[31 - k];
        m0[k] = s0[k] - s0[31 - k];
        p1[k] = s1[k] + s1[31 - k];
        m1[k] = s1[k] - s1[31 - k];
    }
    // SAFETY: a register constant -- no memory access; the ISA is this fn's contract. Redundant from Rust 1.86 (safe target-feature calls), required at the crate's MSRV (1.85).
    #[allow(unused_unsafe)]
    let (mut a0, mut a1) = unsafe { ([_mm256_setzero_ps(); 4], [_mm256_setzero_ps(); 4]) };
    for k in 0..16 {
        // SAFETY: `ct[k]` is `[f32; 32]` (`half_dct_t`); `v * 8 + 8 <= 32` for `v < 4`.
        unsafe {
            // Even lanes take the sum-folded input, odd lanes the difference.
            let x0 = _mm256_blend_ps(_mm256_set1_ps(p0[k]), _mm256_set1_ps(m0[k]), 0xAA);
            let x1 = _mm256_blend_ps(_mm256_set1_ps(p1[k]), _mm256_set1_ps(m1[k]), 0xAA);
            for v in 0..4 {
                let c = _mm256_loadu_ps(ct[k].as_ptr().add(v * 8));
                a0[v] = _mm256_add_ps(a0[v], _mm256_mul_ps(c, x0));
                a1[v] = _mm256_add_ps(a1[v], _mm256_mul_ps(c, x1));
            }
        }
    }
    // SAFETY: AVX per this fn's contract.
    unsafe {
        expand_g_avx(&a0, d0);
        expand_g_avx(&a1, d1);
    }
}

/// [`window_avx`] for two channels,
/// writing the 2 x 32 outputs interleaved:
/// per channel the identical 16-tap sums (`i` ascending,
/// `a` before `b`,
/// separate mul and add),
/// with the window rows loaded once for both.
///
/// # Safety
/// Caller must have verified AVX is available.
/// Bounds are local,
/// as in
/// [`window_avx`] (`head` is masked to a multiple of 64).
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
unsafe fn window2_avx(
    f0: &[f32; 1024],
    f1: &[f32; 1024],
    d: &[f32; 512],
    start: usize,
    out: &mut [MaybeUninit<f32>; 64],
) {
    use std::arch::x86_64::*;
    let head = start & !63;
    // SAFETY: a register constant -- no memory access; the ISA is this fn's contract. Redundant from Rust 1.86 (safe target-feature calls), required at the crate's MSRV (1.85).
    #[allow(unused_unsafe)]
    let (mut a0, mut a1) = unsafe { ([_mm256_setzero_ps(); 4], [_mm256_setzero_ps(); 4]) };
    for i in 0..8 {
        // The offsets and masks of `window_avx` (`a <= 960`, `b <= 992`).
        let a = (head + i * 128) & 0x3C0;
        let b = (head + i * 128 + 96) & 1023;
        for v in 0..4 {
            // SAFETY: as in `window_avx`: both 32-float spans end inside each FIFO (1024), and the `d` offsets reach at most 512, its length.
            unsafe {
                let da = _mm256_loadu_ps(d.as_ptr().add(i * 64 + v * 8));
                let db = _mm256_loadu_ps(d.as_ptr().add(i * 64 + 32 + v * 8));
                let fa0 = _mm256_loadu_ps(f0.as_ptr().add(a + v * 8));
                let fa1 = _mm256_loadu_ps(f1.as_ptr().add(a + v * 8));
                a0[v] = _mm256_add_ps(a0[v], _mm256_mul_ps(fa0, da));
                a1[v] = _mm256_add_ps(a1[v], _mm256_mul_ps(fa1, da));
                let fb0 = _mm256_loadu_ps(f0.as_ptr().add(b + v * 8));
                let fb1 = _mm256_loadu_ps(f1.as_ptr().add(b + v * 8));
                a0[v] = _mm256_add_ps(a0[v], _mm256_mul_ps(fb0, db));
                a1[v] = _mm256_add_ps(a1[v], _mm256_mul_ps(fb1, db));
            }
        }
    }
    for v in 0..4 {
        // Interleave L/R: [l0 r0 l1 r1 .. l7 r7] for this lane group of eight.
        // SAFETY: `out` holds 64 f32 slots; `v * 16 + 16 <= 64` for `v < 4`.
        unsafe {
            let lo = _mm256_unpacklo_ps(a0[v], a1[v]);
            let hi = _mm256_unpackhi_ps(a0[v], a1[v]);
            let o = out.as_mut_ptr().cast::<f32>().add(v * 16);
            _mm256_storeu_ps(o, _mm256_permute2f128_ps(lo, hi, 0x20));
            _mm256_storeu_ps(o.add(8), _mm256_permute2f128_ps(lo, hi, 0x31));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ring carried from granule to granule by its head gives the bits of one
    /// rotated back to 0 after each,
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

    /// **D14 gate.**
    /// The register expand is BIT-identical to the scalar
    /// `expand_g` -- every lane,
    /// signed zeros,
    /// infinities and NaN payloads
    /// included (negation must be a pure sign flip).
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

    /// **D12 gate.**
    /// The two-channel synthesis is BIT-identical to two mono
    /// passes on the scalar oracle,
    /// interleaved -- over consecutive granules (the
    /// FIFOs carry),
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

    /// The scalar matrixing runs `k` outer for independent accumulators;
    /// this is
    /// the one-dot-product-per-`m` form it replaced,
    /// and the two must agree bit
    /// for bit,
    /// signed zeros included.
    #[test]
    fn matrixing_fast_matches_serial() {
        let serial = |s: &[f32; SUBBANDS]| {
            let c = half_dct();
            let plus: [f32; 16] = std::array::from_fn(|k| return s[k] + s[31 - k]);
            let minus: [f32; 16] = std::array::from_fn(|k| return s[k] - s[31 - k]);
            let g: [f32; 32] = std::array::from_fn(|m| {
                let src = if m & 1 == 0 { &plus } else { &minus };
                let mut acc = 0f32;
                for k in 0..16 {
                    acc += c[m][k] * src[k];
                }
                return acc;
            });
            return expand_g(&g);
        };
        let mut st = 0x6A09_E667u32;
        for trial in 0..512 {
            let s: [f32; SUBBANDS] = std::array::from_fn(|k| {
                st = st.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                match (st >> 28, k * 3 + trial) {
                    (0, _) => return 0.0,
                    (1, _) => return -0.0,
                    (_, x) if x % 7 == 0 => return 0.0,
                    _ => return (st >> 8) as f32 / (1u32 << 24) as f32 - 0.5,
                }
            });
            let (a, b) = (matrixing_fast(&s), serial(&s));
            for i in 0..64 {
                assert_eq!(a[i].to_bits(), b[i].to_bits(), "V[{i}] trial {trial}");
            }
        }
    }

    /// **D5 gate.**
    /// The AVX matrixing must be BIT-identical to the scalar
    /// `matrixing_fast`.
    /// It can be,
    /// because `m` is the lane:
    /// each of the 32
    /// outputs accumulates its 16 terms in the original `k` order,
    /// so nothing is
    /// reassociated.
    /// (Reducing over `k` instead — the natural SIMD shape — would
    /// be a horizontal sum and would NOT be bit-identical.)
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

    /// **D4 gate.**
    /// The AVX windowing twin must be BIT-identical to the scalar
    /// oracle — not within a tolerance.
    /// It can be,
    /// because each output stays in
    /// its own lane and accumulates in the original order,
    /// and the kernel uses
    /// separate mul+add rather than FMA (an FMA rounds once where the scalar
    /// rounds twice,
    /// which would change the result).
    ///
    /// Swept over every legal `head` (multiples of 64) so the circular wrap is
    /// covered,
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

    #[cfg(target_arch = "aarch64")]
    use super::{
        expand_g_neon as expand_g_batched,
        matrixing1_neon as matrixing1,
        matrixing4_neon as matrixing4,
    };
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    use super::{
        expand_g_wasm as expand_g_batched,
        matrixing1_wasm as matrixing1,
        matrixing4_wasm as matrixing4,
    };

    #[cfg(any(
        target_arch = "aarch64",
        all(target_arch = "wasm32", target_feature = "simd128")
    ))]
    use super::super::test_inputs::{
        hostile,
        negative_zero_times,
        same,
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
                    let s: [f32; SUBBANDS] =
                        std::array::from_fn(|k| time[k * SUBBAND_LINES + v + j]);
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

    #[test]
    fn matrix_matches_cosine_formula() {
        let n = matrix();
        // Spot-check a couple of entries against N[i][k] = cos((16+i)(2k+1)π/64).
        let e = |i: usize, k: usize| {
            return (PI / 64.0 * (16 + i) as f64 * (2 * k + 1) as f64).cos() as f32;
        };
        assert!((n[0][0] - e(0, 0)).abs() < 1e-6);
        assert!((n[33][7] - e(33, 7)).abs() < 1e-6);
        assert!((n[63][31] - e(63, 31)).abs() < 1e-6);
    }

    /// The dense 64×32 matrixing — the reference `matrixing_fast` must reproduce.
    fn matrixing_dense(s: &[f32; SUBBANDS]) -> [f32; 64] {
        let n = matrix();
        let mut v = [0f32; 64];
        for (i, vi) in v.iter_mut().enumerate() {
            let mut acc = 0f32;
            for k in 0..SUBBANDS {
                acc += n[i][k] * s[k];
            }
            *vi = acc;
        }
        return v;
    }

    /// **B3 gate.**
    /// The fast matrixing must equal the dense reference to float
    /// precision (the symmetries are exact;
    /// only ULP reassociation differs) — for
    /// many random subband inputs.
    /// A bug in the index/sign map shows up as a large
    /// error here,
    /// long before it could reach the FFmpeg-conformance check.
    #[test]
    #[cfg_attr(
        miri,
        ignore = "end-to-end / exhaustive: too slow to interpret under Miri (> 5 min)"
    )]
    fn fast_matrixing_matches_dense() {
        let mut st = 0x1234_9ABCu32;
        let mut rng = || {
            st = st.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            return (st >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0;
        };
        let mut worst = 0f32;
        for _ in 0..2000 {
            let mut s = [0f32; SUBBANDS];
            for sv in &mut s {
                *sv = rng() * 100.0;
            }
            let dense = matrixing_dense(&s);
            let fast = matrixing_fast(&s);
            for i in 0..64 {
                // relative error vs the row's scale (sum of |s|).
                let scale = s.iter().map(|x| return x.abs()).sum::<f32>().max(1.0);
                worst = worst.max((dense[i] - fast[i]).abs() / scale);
            }
        }
        eprintln!("[B3] worst relative matrixing error fast vs dense: {worst:.2e}");
        assert!(
            worst < 1e-5,
            "fast matrixing diverges from dense: {worst:.2e}"
        );
    }

    /// `polyphase_blocks` (the Layer I/II entry) is BIT-identical to
    /// `polyphase` on the same passes,
    /// across consecutive calls (the FIFO
    /// carries),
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
        // shifts. With the placeholder D (zeros) the PCM is zero but finite; the
        // matrixing/FIFO must run cleanly and leave the FIFO non-empty.
        let time = [1f32; GRANULE_LINES];
        let mut fifo = [0f32; 1024];
        let pcm = polyphase(&time, &mut fifo);
        assert!(pcm.iter().all(|v| return v.is_finite()));
        assert!(
            fifo.iter().any(|&v| return v != 0.0),
            "matrixing must fill the FIFO"
        );
    }
}

/// Keep the sixteen synthesis taps in the original order.
/// Each vector
/// holds four consecutive output samples,
/// so no lane depends on its neighbor.
/// The subband history and window tables are both aligned to 32-sample rows.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
#[inline]
fn layer1_window<F: crate::lanes::Four>(
    fifo: &[f32; 1024],
    head: usize,
    output: &mut [f32; 32],
) {
    let rows = fifo.as_chunks::<32>().0;
    let windows = SYNTH_D.as_chunks::<32>().0;
    let mut sums = [F::all(0.0); 8];
    for tap in 0..8 {
        let at = (head / 32 + tap * 4) & 31;
        let a = rows[at].as_chunks::<4>().0;
        let b = rows[(at + 3) & 31].as_chunks::<4>().0;
        let first = windows[2 * tap].as_chunks::<4>().0;
        let second = windows[2 * tap + 1].as_chunks::<4>().0;
        for lane in 0..8 {
            let x = F::load(&a[lane]).mul(F::load(&first[lane]));
            let y = F::load(&b[lane]).mul(F::load(&second[lane]));
            sums[lane] = sums[lane].add(x).add(y);
        }
    }
    for (samples, value) in output.as_chunks_mut::<4>().0.iter_mut().zip(sums) {
        value.store(samples);
    }
}

/// Layer I has twelve time slots.
/// Retain the FIFO head between frames so
/// the decoder does not rotate 1024 samples for each channel of every packet.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
pub(crate) fn layer1_blocks(
    blocks: &[[f32; SUBBANDS]; 12],
    fifo: &mut [f32; 1024],
    head: &mut usize,
    pcm: &mut [f32],
    stride: usize,
) {
    #[cfg(target_arch = "x86_64")]
    type Simd = std::arch::x86_64::__m128;
    #[cfg(target_arch = "aarch64")]
    type Simd = std::arch::aarch64::float32x4_t;
    let mut rows = [[0.0; 32]; 4];
    let mut output = [0.0; 32];
    for (group, values) in blocks.as_chunks::<4>().0.iter().enumerate() {
        dct32::layer1::<Simd>(values, &mut rows);
        for (phase, row) in rows.iter().enumerate() {
            *head = (*head + 1024 - 64) & 1023;
            let slot: &mut [f32; 64] = fifo[*head..].first_chunk_mut().expect("aligned FIFO slot");
            // Expand straight into the FIFO in three contiguous runs. The
            // center is identically positive zero. The reversed run includes
            // minus row[0], the first entry of the following forward run.
            slot[..16].copy_from_slice(&row[16..]);
            slot[16] = 0.0;
            for (to, &value) in slot[17..49].iter_mut().zip(row.iter().rev()) {
                *to = -value;
            }
            for (to, &value) in slot[48..].iter_mut().zip(&row[..16]) {
                *to = -value;
            }
            layer1_window::<Simd>(fifo, *head, &mut output);
            let at = (group * 4 + phase) * SUBBANDS;
            if stride == 1 {
                pcm[at..at + SUBBANDS].copy_from_slice(&output);
            } else {
                for (i, sample) in output.iter().enumerate() {
                    pcm[(at + i) * stride] = *sample;
                }
            }
        }
    }
}

/// Exercise consecutive mono and interleaved stereo frames across multiple
/// turns of the history ring.
/// The upstream direct product is the reference.
#[cfg(all(test, any(target_arch = "x86_64", target_arch = "aarch64")))]
#[test]
fn layer1_factored_output_matches_direct_within_one_signed_sample_step() {
    let mut seed = 48_000_u32;
    for stride in [1, 2] {
        let mut direct = [0.0; 1024];
        let mut factored = [0.0; 1024];
        let mut head = 0;
        for _ in 0..64 {
            let blocks = std::array::from_fn(|_| {
                return std::array::from_fn(|_| {
                    seed ^= seed << 13;
                    seed ^= seed >> 17;
                    seed ^= seed << 5;
                    return seed as f32 / u32::MAX as f32 - 0.5;
                });
            });
            let mut baseline = vec![0.0; 12 * SUBBANDS * stride];
            let mut actual = baseline.clone();
            polyphase_blocks(&blocks, &mut direct, &mut baseline, stride);
            layer1_blocks(&blocks, &mut factored, &mut head, &mut actual, stride);
            for (a, b) in baseline.iter().zip(actual) {
                assert!((a - b).abs() <= 1.0 / 32768.0, "direct {a} factored {b}");
            }
        }
    }
}
