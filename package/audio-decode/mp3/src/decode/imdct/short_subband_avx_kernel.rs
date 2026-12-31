use super::cosine_and_window_tables::Kernels;

/// One short subband:
/// three 12-point transforms,
/// windowed,
/// overlapped and added to the
/// last granule's tail,
/// as the scalar arm of `hybrid_impl` does it.
///
/// The six outputs a transform needs are one register that sums over the lines in the
/// scalar order; the other six are the same sums mirrored, `(-x) * w` being
/// `x * (-w)`. The scalar arm sums into zeroed samples, and `0 + x` makes a -0.0 a
/// +0.0, so the same zero is added here. Pinned by `hybrid_matches_reference_bitwise`
/// and `hybrid_matches_reference_hostile`.
///
/// # Safety
/// Caller must have verified AVX is available.
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
pub(super) unsafe fn short_subband_avx(
    lines: &[f32; 18],
    t: &Kernels,
    overlap: &mut [f32; 18],
    out: &mut [f32; 18],
    odd: bool,
) {
    use std::arch::x86_64::*;
    // SAFETY: AVX per this fn's contract. The tables' rows are 8 floats; `overlap` and
    // `out` are 18, and are read and written 8 at 0 and 6, then 4 at 12 and 2 at 16.
    unsafe {
        let zero = _mm256_setzero_ps();
        let [w0_row, w1_row] = &t.win_short_t;
        let (w0, w1) = (
            _mm256_loadu_ps(w0_row.as_ptr()),
            _mm256_loadu_ps(w1_row.as_ptr()),
        );
        let mirror = _mm256_setr_epi32(0, 1, 2, 2, 1, 0, 0, 0);
        // The two halves of each window's twelve samples, six lanes each.
        let mut halves = [[zero; 2]; 3];
        for (w, half) in halves.iter_mut().enumerate() {
            let mut acc = zero;
            for (k, row) in t.cos12_t.iter().enumerate() {
                let x = _mm256_set1_ps(lines[w + 3 * k]);
                acc = _mm256_add_ps(acc, _mm256_mul_ps(x, _mm256_loadu_ps(row.as_ptr())));
            }
            let first = _mm256_permutevar_ps(_mm256_permute2f128_ps(acc, acc, 0x00), mirror);
            let second = _mm256_permutevar_ps(_mm256_permute2f128_ps(acc, acc, 0x11), mirror);
            *half = [_mm256_mul_ps(first, w0), _mm256_mul_ps(second, w1)];
        }
        let [[a0, a1], [b0, b1], [c0, c1]] = halves;
        let s6 = _mm256_add_ps(zero, a0);
        let s12 = _mm256_add_ps(_mm256_add_ps(zero, a1), b0);
        let s18 = _mm256_add_ps(_mm256_add_ps(zero, b1), c0);
        let s24 = _mm256_add_ps(zero, c1);

        let flip = if odd {
            _mm256_setr_ps(0.0, -0.0, 0.0, -0.0, 0.0, -0.0, 0.0, -0.0)
        } else {
            zero
        };
        let ov = overlap.as_mut_ptr();
        let o0 = _mm256_add_ps(zero, _mm256_loadu_ps(ov));
        let o6 = _mm256_add_ps(s6, _mm256_loadu_ps(ov.add(6)));
        let o12 = _mm_add_ps(_mm256_castps256_ps128(s12), _mm_loadu_ps(ov.add(12)));
        let last = _mm_castpd_ps(_mm_load_sd(ov.add(16).cast()));
        let o16 = _mm_add_ps(_mm256_extractf128_ps(s12, 1), last);
        // Each store's two spare lanes are overwritten by the next.
        let o = out.as_mut_ptr();
        let half = _mm256_castps256_ps128(flip);
        _mm256_storeu_ps(o, _mm256_xor_ps(o0, flip));
        _mm256_storeu_ps(o.add(6), _mm256_xor_ps(o6, flip));
        _mm_storeu_ps(o.add(12), _mm_xor_ps(o12, half));
        _mm_store_sd(o.add(16).cast(), _mm_castps_pd(_mm_xor_ps(o16, half)));
        _mm256_storeu_ps(ov, s18);
        _mm256_storeu_ps(ov.add(6), s24);
        _mm_storeu_ps(ov.add(12), _mm_setzero_ps());
        _mm_store_sd(ov.add(16).cast(), _mm_setzero_pd());
    }
}
