#[cfg(any(
    target_arch = "x86_64",
    target_arch = "aarch64",
    all(target_arch = "wasm32", target_feature = "simd128")
))]
use super::cosine_and_window_tables::cos36_t_avx;

/// **D15** — one long subband,
/// end to end in AVX registers:
/// the 18 dot
/// products ([`imdct36_avx`]'s sums,
/// lane-reordered),
/// the window and its two
/// mirrors,
/// the overlap-add,
/// the new overlap and the frequency inversion.
///
/// Every value is produced by the operations the scalar body uses,
/// in the same
/// order:
/// `samp[n] = acc * w[n]`,
/// `samp[17 - n] = (-acc) * w[17 - n]` (the
/// negation is a sign-bit XOR,
/// then the same multiply),
/// `samp[53 - n] =
/// acc * w[53 - n]`,
/// `out = samp + overlap`,
/// and `-out` on odd samples of odd
/// subbands.
/// The scalar form wrote `samp` one float at a time and then read it
/// back in vector-sized loads (the overlap-add vectorises),
/// which the core
/// cannot forward from single-float stores;
/// a ceiling probe with the mirror and
/// window stubbed out read 1.17x of the whole decode.
/// Pinned by
/// `hybrid_matches_reference_bitwise`.
///
/// # Safety
/// Caller must have verified AVX is available.
/// `base + 18 <= 576`.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
pub(super) unsafe fn long_subband_avx(
    lines: &[f32; 18],
    win: &[f32; 36],
    overlap: &mut [f32; 18],
    out: &mut [f32; 18],
    odd: bool,
) {
    use std::arch::x86_64::*;
    let ct = cos36_t_avx();
    // SAFETY: AVX per this fn's contract; every load/store below is inside a
    // fixed-size array (`ct` rows are 24, `win` 36, `overlap`/`out` 18: the
    // 8-float spans start at 0 or 10, and 10 + 8 = 18).
    unsafe {
        let mut acc = [_mm256_setzero_ps(); 3];
        for (k, row) in ct.iter().enumerate() {
            let x = _mm256_set1_ps(lines[k]);
            for (v, accv) in acc.iter_mut().enumerate() {
                let c = _mm256_loadu_ps(row.as_ptr().add(v * 8));
                *accv = _mm256_add_ps(*accv, _mm256_mul_ps(c, x));
            }
        }
        let [a, b, c] = acc;
        let sign = _mm256_set1_ps(-0.0);
        let rev = |x: __m256| {
            let r = _mm256_permute_ps(x, 0x1B);
            return _mm256_permute2f128_ps(r, r, 0x01);
        };
        let w = win.as_ptr();
        let mut cc = [0f32; 8];
        _mm256_storeu_ps(cc.as_mut_ptr(), c);
        let (acc8, acc26) = (cc[0], cc[1]);
        // First half: samp[0..8] = A * w, samp[8] = acc8 * w8,
        // samp[9] = (-acc8) * w9, samp[10..18] = (-rev A) * w[10..18].
        let s_lo = _mm256_mul_ps(a, _mm256_loadu_ps(w));
        let s_hi = _mm256_mul_ps(_mm256_xor_ps(rev(a), sign), _mm256_loadu_ps(w.add(10)));
        let s8 = acc8 * win[8];
        let s9 = -acc8 * win[9];
        // Second half (the next overlap): samp[18..26] = B * w, samp[26] =
        // acc26 * w26, samp[27] = acc26 * w27, samp[28..36] = rev B * w.
        let t_lo = _mm256_mul_ps(b, _mm256_loadu_ps(w.add(18)));
        let t_hi = _mm256_mul_ps(rev(b), _mm256_loadu_ps(w.add(28)));
        let t8 = acc26 * win[26];
        let t9 = acc26 * win[27];
        // Overlap-add, then the inversion of odd samples on odd subbands.
        let ov = overlap.as_mut_ptr();
        let o = out.as_mut_ptr();
        let mut o_lo = _mm256_add_ps(s_lo, _mm256_loadu_ps(ov));
        let mut o_hi = _mm256_add_ps(s_hi, _mm256_loadu_ps(ov.add(10)));
        let o8 = s8 + overlap[8];
        let mut o9 = s9 + overlap[9];
        if odd {
            // Lanes 1, 3, 5, 7: samples 1..7 and (from 10) 11..17.
            let odd_sign = _mm256_setr_ps(0.0, -0.0, 0.0, -0.0, 0.0, -0.0, 0.0, -0.0);
            o_lo = _mm256_xor_ps(o_lo, odd_sign);
            o_hi = _mm256_xor_ps(o_hi, odd_sign);
            o9 = -o9;
        }
        _mm256_storeu_ps(o, o_lo);
        _mm256_storeu_ps(o.add(10), o_hi);
        out[8] = o8;
        out[9] = o9;
        _mm256_storeu_ps(ov, t_lo);
        _mm256_storeu_ps(ov.add(10), t_hi);
        overlap[8] = t8;
        overlap[9] = t9;
    }
}

/// wasm `simd128` twin of [`long_subband_avx`]:
/// the same lane order
/// ([`IMDCT_N_AVX`]),
/// the same operations in the same order,
/// four lanes wide.
/// Five accumulators cover the 18 outputs (the AVX order packs `n = 8` and
/// `n = 26` into the fifth),
/// where [`imdct36_wasm`] runs six over the padded 24.
/// The scalar mirror,
/// window and overlap-add tail it replaces cost more on wasm
/// than the dot products.
/// Pinned by `hybrid_matches_reference_bitwise`,
/// `hybrid_matches_reference_hostile` and `long_subband_starts_from_positive_zero`.
///
/// # Safety
/// `simd128` is a compile-time feature here;
/// every access is inside a
/// fixed-size array.
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
pub(super) unsafe fn long_subband_wasm(
    lines: &[f32; 18],
    win: &[f32; 36],
    overlap: &mut [f32; 18],
    out: &mut [f32; 18],
    odd: bool,
) {
    use std::arch::wasm32::*;
    let ct = cos36_t_avx();
    // SAFETY: `ct` rows are 24 floats and the loads read lanes 0..20; `win` is
    // 36 and the loads start at 0, 4, 10, 14, 18, 22, 28 and 32; `overlap` and
    // `out` are 18 and the four-float spans start at 0, 4, 10 and 14.
    unsafe {
        let z = f32x4_splat(0.0);
        let (mut a0, mut a1, mut b0, mut b1, mut c) = (z, z, z, z, z);
        for (k, row) in ct.iter().enumerate() {
            let x = f32x4_splat(lines[k]);
            let r = row.as_ptr();
            a0 = f32x4_add(a0, f32x4_mul(v128_load(r.cast()), x));
            a1 = f32x4_add(a1, f32x4_mul(v128_load(r.add(4).cast()), x));
            b0 = f32x4_add(b0, f32x4_mul(v128_load(r.add(8).cast()), x));
            b1 = f32x4_add(b1, f32x4_mul(v128_load(r.add(12).cast()), x));
            c = f32x4_add(c, f32x4_mul(v128_load(r.add(16).cast()), x));
        }
        let acc8 = f32x4_extract_lane::<0>(c);
        let acc26 = f32x4_extract_lane::<1>(c);
        let rev = |x: v128| return i32x4_shuffle::<3, 2, 1, 0>(x, x);
        let w = win.as_ptr();
        let ld = |p: *const f32| return v128_load(p.cast());
        let s0 = f32x4_mul(a0, ld(w));
        let s1 = f32x4_mul(a1, ld(w.add(4)));
        let s2 = f32x4_mul(f32x4_neg(rev(a1)), ld(w.add(10)));
        let s3 = f32x4_mul(f32x4_neg(rev(a0)), ld(w.add(14)));
        let s8 = acc8 * win[8];
        let s9 = -acc8 * win[9];
        let t0 = f32x4_mul(b0, ld(w.add(18)));
        let t1 = f32x4_mul(b1, ld(w.add(22)));
        let t2 = f32x4_mul(rev(b1), ld(w.add(28)));
        let t3 = f32x4_mul(rev(b0), ld(w.add(32)));
        let t8 = acc26 * win[26];
        let t9 = acc26 * win[27];
        let ov = overlap.as_mut_ptr();
        let o = out.as_mut_ptr();
        let mut q0 = f32x4_add(s0, ld(ov));
        let mut q1 = f32x4_add(s1, ld(ov.add(4)));
        let mut q2 = f32x4_add(s2, ld(ov.add(10)));
        let mut q3 = f32x4_add(s3, ld(ov.add(14)));
        let o8 = s8 + overlap[8];
        let mut o9 = s9 + overlap[9];
        if odd {
            let m = f32x4(0.0, -0.0, 0.0, -0.0);
            q0 = v128_xor(q0, m);
            q1 = v128_xor(q1, m);
            q2 = v128_xor(q2, m);
            q3 = v128_xor(q3, m);
            o9 = -o9;
        }
        v128_store(o.cast(), q0);
        v128_store(o.add(4).cast(), q1);
        v128_store(o.add(10).cast(), q2);
        v128_store(o.add(14).cast(), q3);
        out[8] = o8;
        out[9] = o9;
        v128_store(ov.cast(), t0);
        v128_store(ov.add(4).cast(), t1);
        v128_store(ov.add(10).cast(), t2);
        v128_store(ov.add(14).cast(), t3);
        overlap[8] = t8;
        overlap[9] = t9;
    }
}

/// NEON twin of [`long_subband_wasm`]:
/// the same lanes,
/// the same operations in
/// the same order.
/// Pinned by `hybrid_matches_reference_bitwise`,
/// `hybrid_matches_reference_hostile` and `long_subband_starts_from_positive_zero`.
///
/// # Safety
/// NEON is baseline on AArch64;
/// every access is inside a fixed-size array.
#[cfg(target_arch = "aarch64")]
pub(super) unsafe fn long_subband_neon(
    lines: &[f32; 18],
    win: &[f32; 36],
    overlap: &mut [f32; 18],
    out: &mut [f32; 18],
    odd: bool,
) {
    use std::arch::aarch64::*;
    let ct = cos36_t_avx();
    // SAFETY: as in `long_subband_wasm`: `ct` rows are 24 floats and the loads
    // read lanes 0..20; `win` is 36 and the loads start at 0, 4, 10, 14, 18, 22,
    // 28 and 32; `overlap` and `out` are 18 and the spans start at 0, 4, 10, 14.
    unsafe {
        let z = vdupq_n_f32(0.0);
        let (mut a0, mut a1, mut b0, mut b1, mut c) = (z, z, z, z, z);
        for (k, row) in ct.iter().enumerate() {
            let x = vdupq_n_f32(lines[k]);
            let r = row.as_ptr();
            a0 = vaddq_f32(a0, vmulq_f32(vld1q_f32(r), x));
            a1 = vaddq_f32(a1, vmulq_f32(vld1q_f32(r.add(4)), x));
            b0 = vaddq_f32(b0, vmulq_f32(vld1q_f32(r.add(8)), x));
            b1 = vaddq_f32(b1, vmulq_f32(vld1q_f32(r.add(12)), x));
            c = vaddq_f32(c, vmulq_f32(vld1q_f32(r.add(16)), x));
        }
        let acc8 = vgetq_lane_f32::<0>(c);
        let acc26 = vgetq_lane_f32::<1>(c);
        let rev = |x: float32x4_t| {
            let r = vrev64q_f32(x);
            return vextq_f32::<2>(r, r);
        };
        let w = win.as_ptr();
        let s0 = vmulq_f32(a0, vld1q_f32(w));
        let s1 = vmulq_f32(a1, vld1q_f32(w.add(4)));
        let s2 = vmulq_f32(vnegq_f32(rev(a1)), vld1q_f32(w.add(10)));
        let s3 = vmulq_f32(vnegq_f32(rev(a0)), vld1q_f32(w.add(14)));
        let s8 = acc8 * win[8];
        let s9 = -acc8 * win[9];
        let t0 = vmulq_f32(b0, vld1q_f32(w.add(18)));
        let t1 = vmulq_f32(b1, vld1q_f32(w.add(22)));
        let t2 = vmulq_f32(rev(b1), vld1q_f32(w.add(28)));
        let t3 = vmulq_f32(rev(b0), vld1q_f32(w.add(32)));
        let t8 = acc26 * win[26];
        let t9 = acc26 * win[27];
        let ov = overlap.as_mut_ptr();
        let o = out.as_mut_ptr();
        let mut q0 = vaddq_f32(s0, vld1q_f32(ov));
        let mut q1 = vaddq_f32(s1, vld1q_f32(ov.add(4)));
        let mut q2 = vaddq_f32(s2, vld1q_f32(ov.add(10)));
        let mut q3 = vaddq_f32(s3, vld1q_f32(ov.add(14)));
        let o8 = s8 + overlap[8];
        let mut o9 = s9 + overlap[9];
        if odd {
            let m = vreinterpretq_u32_f32(vld1q_f32([0.0, -0.0, 0.0, -0.0].as_ptr()));
            let flip = |x: float32x4_t| {
                return vreinterpretq_f32_u32(veorq_u32(vreinterpretq_u32_f32(x), m));
            };
            q0 = flip(q0);
            q1 = flip(q1);
            q2 = flip(q2);
            q3 = flip(q3);
            o9 = -o9;
        }
        vst1q_f32(o, q0);
        vst1q_f32(o.add(4), q1);
        vst1q_f32(o.add(10), q2);
        vst1q_f32(o.add(14), q3);
        out[8] = o8;
        out[9] = o9;
        vst1q_f32(ov, t0);
        vst1q_f32(ov.add(4), t1);
        vst1q_f32(ov.add(10), t2);
        vst1q_f32(ov.add(14), t3);
        overlap[8] = t8;
        overlap[9] = t9;
    }
}
