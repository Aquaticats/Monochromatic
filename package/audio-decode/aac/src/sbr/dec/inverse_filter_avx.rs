//! The x86-64 AVX twin of the window sums in inverse_filter.rs.
use super::Cpx;

/// AVX twin of [`hf_sums_scalar`] for eight bands at once:
/// lane `l` carries
/// band `LANE_BAND[l]`,
/// whose slot `i` is gathered from its row,
/// so every lane
/// performs exactly that band's scalar sequence (the same two products,
/// one
/// sum or difference and one accumulation per step,
/// no FMA,
/// no reordering
/// across steps).
/// Bit-identical (`hf_sums_avx_matches_scalar`).
/// Slots
/// `i + 1` and `i + 2` are carried in registers,
/// so each step gathers one.
///
/// # Safety
/// AVX must be available;
/// `rows.len() >= 8` and `out.len() >= 8`.
/// Reads
/// `rows[r][i]` for `r < 8`,
/// `i < 40`.
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
#[target_feature(enable = "avx")]
pub(super) unsafe fn hf_sums_avx(
    rows: &[[Cpx; 40]],
    out: &mut [[f32; 5]],
) {
    // SAFETY: the caller meets this function's # Safety contract: feature check and listed slice bounds.
    unsafe {
        use std::arch::x86_64::*;
        /// The band each lane holds after the even/odd split below.
        const LANE_BAND: [usize; 8] = [0, 1, 4, 5, 2, 3, 6, 7];
        debug_assert!(rows.len() >= 8 && out.len() >= 8);
        let base = rows.as_ptr().cast::<u8>();
        // Slot `i` of all eight bands as (re, im) vectors; a row is 40 complex
        // values of 8 bytes, read with unaligned 64-bit loads (`Cpx` is only
        // 4-aligned).
        let slot = |i: usize| {
            let pair = |a: usize, b: usize| {
                return _mm_castsi128_ps(_mm_unpacklo_epi64(
                    _mm_loadu_si64(base.add(8 * (40 * a + i))),
                    _mm_loadu_si64(base.add(8 * (40 * b + i))),
                ));
            };
            let lo = _mm256_set_m128(pair(2, 3), pair(0, 1));
            let hi = _mm256_set_m128(pair(6, 7), pair(4, 5));
            return (
                _mm256_shuffle_ps::<0b10_00_10_00>(lo, hi),
                _mm256_shuffle_ps::<0b11_01_11_01>(lo, hi),
            );
        };
        let z = _mm256_setzero_ps();
        let (mut r0, mut r1, mut i1, mut r2, mut i2) = (z, z, z, z, z);
        let (mut a, mut b, mut c) = (slot(1), slot(2), slot(3));
        for i in 1..38 {
            r0 = _mm256_add_ps(
                r0,
                _mm256_add_ps(_mm256_mul_ps(a.0, a.0), _mm256_mul_ps(a.1, a.1)),
            );
            r1 = _mm256_add_ps(
                r1,
                _mm256_add_ps(_mm256_mul_ps(a.0, b.0), _mm256_mul_ps(a.1, b.1)),
            );
            i1 = _mm256_add_ps(
                i1,
                _mm256_sub_ps(_mm256_mul_ps(a.0, b.1), _mm256_mul_ps(a.1, b.0)),
            );
            r2 = _mm256_add_ps(
                r2,
                _mm256_add_ps(_mm256_mul_ps(a.0, c.0), _mm256_mul_ps(a.1, c.1)),
            );
            i2 = _mm256_add_ps(
                i2,
                _mm256_sub_ps(_mm256_mul_ps(a.0, c.1), _mm256_mul_ps(a.1, c.0)),
            );
            if i + 3 < 40 {
                (a, b, c) = (b, c, slot(i + 3));
            }
        }
        let mut lanes = [[0f32; 8]; 5];
        for (dst, v) in lanes.iter_mut().zip([r0, r1, i1, r2, i2]) {
            _mm256_storeu_ps(dst.as_mut_ptr(), v);
        }
        for (l, &band) in LANE_BAND.iter().enumerate() {
            out[band] = [
                lanes[0][l],
                lanes[1][l],
                lanes[2][l],
                lanes[3][l],
                lanes[4][l],
            ];
        }
    }
}
