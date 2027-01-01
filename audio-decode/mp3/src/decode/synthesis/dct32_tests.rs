//! Tests of the four-lane cosine transform against the direct definition.
use super::*;
#[cfg(target_arch = "aarch64")]
type Simd = std::arch::aarch64::float32x4_t;
#[cfg(target_arch = "x86_64")]
type Simd = std::arch::x86_64::__m128;

#[test]
fn every_basis_and_dense_input_matches_double_precision_definition() {
    let mut seed = 48_000_u32;
    for case in 0..64 {
        let time = std::array::from_fn(|index| {
            if case < 32 {
                return f32::from(index / SUBBAND_LINES == case);
            }
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            return seed as f32 / u32::MAX as f32 - 0.5;
        });
        for start in [0, 4, 8, 12, SUBBAND_LINES - 4] {
            let mut out = [[0.0; 32]; 4];
            four::<Simd>(&time, start, &mut out);
            for (lane, row) in out.iter().enumerate() {
                for (m, &actual) in row.iter().enumerate() {
                    let expected = (0..32)
                        .map(|k| {
                            let angle = (m * (2 * k + 1)) as f64 * std::f64::consts::PI / 64.0;
                            return f64::from(time[k * SUBBAND_LINES + start + lane]) * angle.cos();
                        })
                        .sum::<f64>();
                    assert!(
                        (f64::from(actual) - expected).abs() <= 1.0 / 32768.0,
                        "case={case} pass={} bin={m}: {actual} != {expected}",
                        start + lane
                    );
                }
            }
        }
    }
}
