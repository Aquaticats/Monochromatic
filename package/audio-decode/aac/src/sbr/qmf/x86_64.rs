// SPDX-License-Identifier: LGPL-3.0-or-later
//! x86-64 SSE and AVX twins of the SBR QMF scalar oracle functions.
#![cfg(all(feature = "simd", target_arch = "x86_64"))]
use super::{
    Cpx,
    Plans,
};

/// AVX twin of [`ana_post`],
/// four complex products per op:
/// `a·Re(w) -/+
/// swap(a)·Im(w)` via `addsub` is the scalar's `a0·b0 − a1·b1` and
/// `a1·b0 + a0·b1` (the same two products and one sum or difference per lane;
/// the operands of the sum commute exactly),
/// with no FMA,
/// as in the FFT twin.
/// Bit-identical (`ana_post_matches_scalar`).
///
/// # Safety
/// AVX must be available;
/// `p.ana_post.len() >= 32`.
/// A trip at `k` reads
/// `a[k..k + 4]` and `ana_post[k..k + 4]` and writes `out[k..k + 4]`,
/// `k + 4 <= 32`.
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
#[target_feature(enable = "avx")]
pub(super) unsafe fn ana_post_avx(
    p: &Plans,
    a: &[Cpx; 64],
    out: &mut [Cpx; 32],
) {
    // SAFETY: the caller meets this function's # Safety contract: feature check and listed slice bounds.
    unsafe {
        use std::arch::x86_64::*;
        debug_assert!(p.ana_post.len() >= 32);
        let (ap, wp, op) = (
            a.as_ptr().cast::<f32>(),
            p.ana_post.as_ptr().cast::<f32>(),
            out.as_mut_ptr().cast::<f32>(),
        );
        let mut k = 0;
        while k < 32 {
            let x = _mm256_loadu_ps(ap.add(2 * k));
            let w = _mm256_loadu_ps(wp.add(2 * k));
            let xs = _mm256_permute_ps::<0b10_11_00_01>(x);
            let t = _mm256_addsub_ps(
                _mm256_mul_ps(x, _mm256_moveldup_ps(w)),
                _mm256_mul_ps(xs, _mm256_movehdup_ps(w)),
            );
            _mm256_storeu_ps(op.add(2 * k), t);
            k += 4;
        }
    }
}

/// AVX twin of [`ana_fold`].
/// With `m = 63 − n` the fold is the forward sum
/// `t[256+m] + t[192+m] + t[128+m] + t[64+m] + t[m]` (the scalar's order),
/// the
/// window product fused in;
/// eight `m` per trip,
/// then one lane reversal puts
/// them in `n` order and each `u` is doubled into its complex pair for the
/// pre-twiddle product.
/// Same products and sums,
/// so bit-identical
/// (`ana_fold_matches_scalar`).
///
/// # Safety
/// AVX must be available;
/// `seg.len() >= 320`,
/// `p.ana_win.len() == 320`,
/// `p.ana_pre.len() == 64`.
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
#[target_feature(enable = "avx")]
pub(super) unsafe fn ana_fold_avx(
    p: &Plans,
    seg: &[f32],
    a: &mut [Cpx; 64],
) {
    // SAFETY: the caller meets this function's # Safety contract: feature check and listed slice bounds.
    unsafe {
        use std::arch::x86_64::*;
        let (s, w) = (seg.as_ptr(), p.ana_win.as_ptr());
        let (pre, ap) = (
            p.ana_pre.as_ptr().cast::<f32>(),
            a.as_mut_ptr().cast::<f32>(),
        );
        let rev = p.fft64.bitrev();
        let tz =
            |k: usize| return _mm256_mul_ps(_mm256_loadu_ps(s.add(k)), _mm256_loadu_ps(w.add(k)));
        let mut m = 0;
        while m < 64 {
            let mut u = tz(256 + m);
            u = _mm256_add_ps(u, tz(192 + m));
            u = _mm256_add_ps(u, tz(128 + m));
            u = _mm256_add_ps(u, tz(64 + m));
            u = _mm256_add_ps(u, tz(m));
            // Lane k holds u(63 − m − k); reverse so lane k is u(n0 + k).
            let r = _mm256_permute_ps::<0x1B>(_mm256_permute2f128_ps::<0x01>(u, u));
            let (lo, hi) = (_mm256_unpacklo_ps(r, r), _mm256_unpackhi_ps(r, r));
            let n0 = 56 - m;
            let d0 = _mm256_permute2f128_ps::<0x20>(lo, hi);
            let d1 = _mm256_permute2f128_ps::<0x31>(lo, hi);
            let e0 = _mm256_mul_ps(d0, _mm256_loadu_ps(pre.add(2 * n0)));
            let e1 = _mm256_mul_ps(d1, _mm256_loadu_ps(pre.add(2 * n0 + 8)));
            // Each complex value to its bit-reversed slot, 64 bits at a time.
            for (h, e) in [(0, e0), (4, e1)] {
                let lo_pd = _mm_castps_pd(_mm256_castps256_ps128(e));
                let hi_pd = _mm_castps_pd(_mm256_extractf128_ps::<1>(e));
                let slot = |q: usize| return ap.add(2 * rev[n0 + h + q] as usize).cast::<f64>();
                _mm_storel_pd(slot(0), lo_pd);
                _mm_storeh_pd(slot(1), lo_pd);
                _mm_storel_pd(slot(2), hi_pd);
                _mm_storeh_pd(slot(3), hi_pd);
            }
            m += 8;
        }
    }
}

/// AVX twin of [`split_slot`]:
/// eight complex values per trip,
/// deinterleaved by
/// a cross-lane exchange and two in-lane shuffles;
/// the odd-`k` negation is a
/// sign-bit XOR,
/// exactly the scalar's `-x`.
///
/// # Safety
/// AVX must be available;
/// `slot.len() % 8 == 0` and `slot.len() <= 64`.
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
#[target_feature(enable = "avx")]
pub(super) unsafe fn split_slot_avx(
    slot: &[Cpx],
    xr: &mut [f32; 64],
    xi: &mut [f32; 64],
) {
    // SAFETY: the caller meets this function's # Safety contract: feature check and listed slice bounds.
    unsafe {
        use std::arch::x86_64::*;
        let (src, rp, ip) = (
            slot.as_ptr().cast::<f32>(),
            xr.as_mut_ptr(),
            xi.as_mut_ptr(),
        );
        let odd = _mm256_setr_ps(0.0, -0.0, 0.0, -0.0, 0.0, -0.0, 0.0, -0.0);
        let mut k = 0;
        while k < slot.len() {
            let (a, b) = (
                _mm256_loadu_ps(src.add(2 * k)),
                _mm256_loadu_ps(src.add(2 * k + 8)),
            );
            // [c0 c1 | c4 c5] and [c2 c3 | c6 c7]: the shuffles then yield k order.
            let lo = _mm256_permute2f128_ps::<0x20>(a, b);
            let hi = _mm256_permute2f128_ps::<0x31>(a, b);
            _mm256_storeu_ps(rp.add(k), _mm256_shuffle_ps::<0x88>(lo, hi));
            _mm256_storeu_ps(
                ip.add(k),
                _mm256_xor_ps(_mm256_shuffle_ps::<0xDD>(lo, hi), odd),
            );
            k += 8;
        }
    }
}

/// AVX twin of [`dct_post`]:
/// eight `i` per trip,
/// `s1` read reversed and the
/// mirrored half stored reversed;
/// same differences,
/// sums and scale,
/// so
/// bit-identical (`dct_post_matches_scalar`).
///
/// # Safety
/// AVX must be available.
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
#[target_feature(enable = "avx")]
pub(super) unsafe fn dct_post_avx(
    s0: &[f32; 64],
    s1: &[f32; 64],
    v: &mut [f32; 128],
) {
    // SAFETY: the caller meets this function's # Safety contract: feature check and listed slice bounds.
    unsafe {
        use std::arch::x86_64::*;
        let rev =
            |x: __m256| return _mm256_permute_ps::<0x1B>(_mm256_permute2f128_ps::<0x01>(x, x));
        let (p0, p1, vp) = (s0.as_ptr(), s1.as_ptr(), v.as_mut_ptr());
        let c = _mm256_set1_ps(1.0 / 64.0);
        let mut i = 0;
        while i < 64 {
            let a = _mm256_loadu_ps(p0.add(i));
            let b = rev(_mm256_loadu_ps(p1.add(56 - i))); // lane k: s1[63 − i − k]
            _mm256_storeu_ps(vp.add(i), _mm256_mul_ps(_mm256_sub_ps(b, a), c));
            _mm256_storeu_ps(vp.add(120 - i), rev(_mm256_mul_ps(_mm256_add_ps(b, a), c)));
            i += 8;
        }
    }
}

/// SSE twin of [`qmf_window`].
///
/// # Safety
/// `o.len() % 8 == 0`,
/// `vb.len() >= 20·o.len()`,
/// `win.len() >= 10·o.len()`:
/// the
/// trip for columns `j..j+8` reads `vb[4b·i + j..][..8]`,
/// `vb[4b·i + 3b + j..][..8]`,
/// `win[2b·i + j..][..8]` and `win[2b·i + b + j..][..8]` for `i < 5`.
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
pub(super) unsafe fn qmf_window_sse(
    o: &mut [f32],
    vb: &[f32],
    win: &[f32],
) {
    // SAFETY: the caller meets this function's # Safety contract: feature check and listed slice bounds.
    unsafe {
        use std::arch::x86_64::*;
        let b = o.len();
        let (op, v, w) = (o.as_mut_ptr(), vb.as_ptr(), win.as_ptr());
        let scale = _mm_set1_ps(1.0 / 32768.0);
        let mut j = 0;
        while j < b {
            let (mut a0, mut a1) = (_mm_setzero_ps(), _mm_setzero_ps());
            for i in 0..5 {
                let (va, wa) = (v.add(4 * b * i + j), w.add(2 * b * i + j));
                let (vc, wc) = (v.add(4 * b * i + 3 * b + j), w.add(2 * b * i + b + j));
                a0 = _mm_add_ps(a0, _mm_mul_ps(_mm_loadu_ps(va), _mm_loadu_ps(wa)));
                a1 = _mm_add_ps(
                    a1,
                    _mm_mul_ps(_mm_loadu_ps(va.add(4)), _mm_loadu_ps(wa.add(4))),
                );
                a0 = _mm_add_ps(a0, _mm_mul_ps(_mm_loadu_ps(vc), _mm_loadu_ps(wc)));
                a1 = _mm_add_ps(
                    a1,
                    _mm_mul_ps(_mm_loadu_ps(vc.add(4)), _mm_loadu_ps(wc.add(4))),
                );
            }
            _mm_storeu_ps(op.add(j), _mm_mul_ps(a0, scale));
            _mm_storeu_ps(op.add(j + 4), _mm_mul_ps(a1, scale));
            j += 8;
        }
    }
}

/// AVX twin of [`qmf_window`]:
/// one 8-column register per trip,
/// and VEX folds
/// the unaligned window operand into the multiply.
///
/// # Safety
///
/// As [`qmf_window_sse`],
/// and AVX must be available.
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
#[target_feature(enable = "avx")]
pub(super) unsafe fn qmf_window_avx(
    o: &mut [f32],
    vb: &[f32],
    win: &[f32],
) {
    // SAFETY: the caller meets this function's # Safety contract: feature check and listed slice bounds.
    unsafe {
        use std::arch::x86_64::*;
        let b = o.len();
        let (op, v, w) = (o.as_mut_ptr(), vb.as_ptr(), win.as_ptr());
        let scale = _mm256_set1_ps(1.0 / 32768.0);
        let mut j = 0;
        while j < b {
            let mut a = _mm256_setzero_ps();
            for i in 0..5 {
                let (va, wa) = (v.add(4 * b * i + j), w.add(2 * b * i + j));
                let (vc, wc) = (v.add(4 * b * i + 3 * b + j), w.add(2 * b * i + b + j));
                a = _mm256_add_ps(a, _mm256_mul_ps(_mm256_loadu_ps(va), _mm256_loadu_ps(wa)));
                a = _mm256_add_ps(a, _mm256_mul_ps(_mm256_loadu_ps(vc), _mm256_loadu_ps(wc)));
            }
            _mm256_storeu_ps(op.add(j), _mm256_mul_ps(a, scale));
            j += 8;
        }
    }
}
