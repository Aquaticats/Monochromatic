//! The AArch64 NEON twins of the synthesis filter bank's matrixing and window sums.

use std::mem::MaybeUninit;

use crate::frame::{
    GRANULE_LINES,
    SUBBAND_LINES,
};

use super::scalar::half_dct_t;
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
pub(super) unsafe fn matrixing4_neon(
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
        for (k, row) in ct.iter().enumerate() {
            // SAFETY: `k * 18 + v + 4 <= 31 * 18 + 18 = 576` by the assert above,
            // and `half * 16 + 16 <= 32`.
            unsafe {
                let a = vld1q_f32(time.as_ptr().add(k * SUBBAND_LINES + v));
                let b = vld1q_f32(time.as_ptr().add((31 - k) * SUBBAND_LINES + v));
                let (plus, minus) = (vaddq_f32(a, b), vsubq_f32(a, b));
                for q in 0..4 {
                    let c = vld1q_f32(row.as_ptr().add(half * 16 + q * 4));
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
pub(super) unsafe fn expand_g_neon(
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
            return vextq_f32::<2>(x, x);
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
pub(super) unsafe fn matrixing1_neon(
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
pub(super) unsafe fn window_neon(
    fifo: &[f32; 1024],
    d: &[f32; 512],
    start: usize,
    out: &mut [MaybeUninit<f32>; 32],
) {
    use std::arch::aarch64::*;
    // See `window_avx`: masking makes the spans' bounds independent of the caller.
    let head = start & !63;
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
pub(super) unsafe fn window2_neon(
    f0: &[f32; 1024],
    f1: &[f32; 1024],
    d: &[f32; 512],
    start: usize,
    out: &mut [MaybeUninit<f32>; 64],
) {
    use std::arch::aarch64::*;
    let head = start & !63;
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
