//! Tests for the SBR decoder modules.
use super::Cpx;
use super::huffman::books;
use super::inverse_filter::hf_sums_scalar;
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
use super::inverse_filter_avx::hf_sums_avx;

/// The eight-band AVX window sums equal each band's scalar sums bit for
/// bit,
/// on rows mixing magnitudes over a wide exponent range.
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
#[test]
fn hf_sums_avx_matches_scalar() {
    if !std::is_x86_feature_detected!("avx") {
        return;
    }
    let mut seed = 0x6a09_e667u32;
    let mut rnd = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let e = (seed >> 24) as i32 - 128;
        return (seed as i32 as f32) * 2f32.powi(e / 10 - 31);
    };
    for _ in 0..200 {
        let rows: Vec<[Cpx; 40]> = (0..8)
            .map(|_| return std::array::from_fn(|_| return [rnd(), rnd()]))
            .collect();
        let mut got = [[0f32; 5]; 8];
        // SAFETY: AVX checked above; eight rows and eight outputs.
        unsafe { hf_sums_avx(&rows, &mut got) };
        for (r, g) in rows.iter().zip(&got) {
            let want = hf_sums_scalar(r);
            assert_eq!(g.map(f32::to_bits), want.map(f32::to_bits));
        }
    }
}

#[test]
fn sbr_books_are_prefix_complete() {
    let b = books();
    for book in [
        &b.env_1_5_t,
        &b.env_1_5_f,
        &b.bal_1_5_t,
        &b.bal_1_5_f,
        &b.env_3_0_t,
        &b.env_3_0_f,
        &b.bal_3_0_t,
        &b.bal_3_0_f,
        &b.noise_t,
        &b.noise_bal_t,
    ] {
        let kraft: f64 = book
            .entries
            .iter()
            .map(|e| return 0.5f64.powi(i32::from(e.1)))
            .sum();
        assert!((kraft - 1.0).abs() < 1e-9, "kraft {kraft}");
    }
}
