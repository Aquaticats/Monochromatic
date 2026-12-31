// SPDX-License-Identifier: LGPL-2.1-or-later
//! Four 32-point type-II cosine transforms in parallel.
//! Adapted 2026-12-31 for Monochromatic from FFmpeg n9.1
//! libavcodec/dct32_template.c,
//! copyright (c) 2001,
//! 2002 Fabrice Bellard.
//!
//! For reflected inputs x[k] and x[N-1-k],
//! the even bins are a half-length
//! transform of their sums.
//! Transform the differences divided by
//! 2 cos(pi (2k+1)/(2N)) and add adjacent bins for the odd outputs.
//! Five stages each use sixteen multiplications per pass.
//! Multiplications
//! and additions are grouped differently from the upstream direct dot products.
//! Each lane is a distinct time sample,
//! so no reduction crosses channels or time.

#[cfg(any(test, target_arch = "aarch64"))]
use crate::frame::{
    GRANULE_LINES,
    SUBBAND_LINES,
};
use crate::lanes::Four;

#[inline(always)]
fn dct2<F: Four>(x: [F; 2]) -> [F; 2] {
    return [
        x[0].add(x[1]),
        x[0].sub(x[1]).mul(F::all(std::f32::consts::FRAC_1_SQRT_2)),
    ];
}

// Materialize each fixed stage as a function so the compiler fully unrolls
// these bounded arrays, including the transposition into the next stage.
macro_rules! stage {
    ($name:ident, $next:ident, $n:literal, $scale:expr) => {
        #[inline(always)]
        fn $name<F: Four>(x: [F; $n]) -> [F; $n] {
            const HALF: usize = $n / 2;
            const SCALE: [f32; HALF] = $scale;
            let even = $next(std::array::from_fn(|i| return x[i].add(x[$n - 1 - i])));
            let odd = $next(std::array::from_fn(|i| {
                return x[i].sub(x[$n - 1 - i]).mul(F::all(SCALE[i]));
            }));
            let mut result = [even[0]; $n];
            for (i, slot) in result.chunks_mut(2).enumerate() {
                slot[0] = even[i];
                slot[1] = if i + 1 == HALF {
                    odd[i]
                } else {
                    odd[i].add(odd[i + 1])
                };
            }
            return result;
        }
    };
}

// 1/(2*cos(pi*(2*k+1)/(2*N))) rounded once to binary32, for k in 0..N/2.
stage!(dct4, dct2, 4, [0.5411961, 1.306563]);
stage!(
    dct8,
    dct4,
    8,
    [0.5097956, 0.6013449, 0.8999762, 2.562_915_6]
);
stage!(
    dct16,
    dct8,
    16,
    [
        0.5024193,
        0.5224986,
        0.566_944_06,
        0.6468218,
        0.7881546,
        1.0606777,
        1.7224471,
        5.1011486
    ]
);
stage!(
    dct32,
    dct16,
    32,
    [
        0.500603, 0.50547096, 0.5154473, 0.5310426, 0.5531039, 0.582935, 0.6225041, 0.6748083,
        0.7445363, 0.8393496, 0.9725682, 1.1694399, 1.4841646, 2.057781, 3.4076084, 10.190008
    ]
);

/// Input is subband-major,
/// output is time-major,
/// four consecutive passes at once.
/// The target supplies the decoder's baseline SIMD lane type.
#[inline]
#[cfg(any(test, target_arch = "aarch64"))]
pub(super) fn four<F: Four>(
    time: &[f32; GRANULE_LINES],
    start: usize,
    output: &mut [[f32; 32]; 4],
) {
    assert!(start <= SUBBAND_LINES - 4);
    let input = std::array::from_fn(|i| {
        let offset = i * SUBBAND_LINES + start;
        return F::load(
            time[offset..]
                .first_chunk()
                .expect("four time samples per band"),
        );
    });
    transformed_rows(input, output);
}

/// Layer I supplies time-major blocks.
/// Each vector gathers a single
/// subband at four consecutive time positions before the same transform.
#[inline]
pub(super) fn layer1<F: Four>(
    time: &[[f32; 32]; 4],
    output: &mut [[f32; 32]; 4],
) {
    let input =
        std::array::from_fn(|i| return F::load(&[time[0][i], time[1][i], time[2][i], time[3][i]]));
    transformed_rows(input, output);
}

#[inline]
fn transformed_rows<F: Four>(
    input: [F; 32],
    output: &mut [[f32; 32]; 4],
) {
    let coefficients = dct32(input);
    for (index, column) in coefficients.as_chunks::<4>().0.iter().enumerate() {
        let rows = F::transpose(*column);
        for (target, row) in output.iter_mut().zip(rows) {
            row.store(
                target[4 * index..]
                    .first_chunk_mut()
                    .expect("eight groups of four"),
            );
        }
    }
}

#[cfg(test)]
mod tests {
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
                                return f64::from(time[k * SUBBAND_LINES + start + lane])
                                    * angle.cos();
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
}

#[cfg(all(test, target_arch = "aarch64"))]
mod playback_tests {
    use super::super::{
        as_uninit,
        head_after,
        polyphase_into,
        polyphase_stereo_into,
    };
    use super::GRANULE_LINES;

    /// Compare the actual NEON path (including its final overlapping pair and
    /// FIFO wraparound) with the unmodified direct matrix on the same CPU.
    #[test]
    fn arm_factored_and_direct_synthesis_agree_within_one_signed_sample_step() {
        assert!(super::super::super::isa::use_simd());
        let mut seed = 44_100_u32;
        let mut granule = || -> [f32; GRANULE_LINES] {
            std::array::from_fn(|_| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                seed as f32 / u32::MAX as f32 - 0.5
            })
        };
        let mut direct = [[0.0; 1024]; 3];
        let mut fast = [[0.0; 1024]; 3];
        let mut max_error = 0.0f32;
        let mut check = |a: &[f32], b: &[f32]| {
            assert_eq!(a.len(), b.len());
            for (&x, &y) in a.iter().zip(b) {
                let error = (x - y).abs();
                assert!(error <= 1.0 / 32768.0, "direct {x} factored {y}");
                max_error = max_error.max(error);
            }
        };
        let mut head = 0;
        for _ in 0..64 {
            let (l, r) = (granule(), granule());
            let mut wanted = [0.0; GRANULE_LINES];
            let mut got = [0.0; GRANULE_LINES];
            polyphase_into::<false>(&l, &mut direct[2], head, as_uninit(&mut wanted));
            polyphase_into::<true>(&l, &mut fast[2], head, as_uninit(&mut got));
            check(&wanted, &got);
            let mut stereo_wanted = [0.0; 2 * GRANULE_LINES];
            let mut stereo_got = [0.0; 2 * GRANULE_LINES];
            let [d0, d1, _] = &mut direct;
            let [f0, f1, _] = &mut fast;
            polyphase_stereo_into::<false>([&l, &r], [d0, d1], head, as_uninit(&mut stereo_wanted));
            polyphase_stereo_into::<true>([&l, &r], [f0, f1], head, as_uninit(&mut stereo_got));
            check(&stereo_wanted, &stereo_got);
            for (a, b) in direct.iter().zip(&fast) {
                check(a, b);
            }
            head = head_after(head);
        }
        // The two decompositions must have different rounding on dense inputs.
        assert!(
            max_error > 0.0,
            "both control arms used the same arithmetic"
        );
        eprintln!("maximum direct versus factored error: {max_error}");
    }
}
