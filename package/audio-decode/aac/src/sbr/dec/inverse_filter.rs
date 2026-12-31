//! The per-band inverse filter that flattens the low band before it is copied up.
use super::Cpx;
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
use super::inverse_filter_avx::hf_sums_avx;

/// Covariance-method LPC of order 2 per low band (§4.6.18.6.2).
pub(super) fn hf_inverse_filter(
    x_low: &[[Cpx; 40]],
    band_count: usize,
    alpha0: &mut [Cpx; 64],
    alpha1: &mut [Cpx; 64],
) {
    // The window sums of every band first: eight bands per AVX pass where the
    // CPU has it (each lane one band's own sequential sums), the rest scalar.
    let mut sums = [[0f32; 5]; 64];
    let k0 = band_count.min(64).min(x_low.len());
    // `k`: the bands the AVX pass covered.
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    let k = {
        let mut k = 0;
        if std::is_x86_feature_detected!("avx") {
            while k + 8 <= k0 {
                let (rows, out) = (&x_low[k..k + 8], &mut sums[k..k + 8]);
                // SAFETY: AVX detected just above; `rows` and `out` are exactly
                // the eight entries `hf_sums_avx` reads and writes.
                unsafe { hf_sums_avx(rows, out) };
                k += 8;
            }
        }
        k
    };
    #[cfg(not(all(feature = "simd", target_arch = "x86_64")))]
    let k = 0;
    for (x, out) in x_low[k..k0].iter().zip(&mut sums[k..k0]) {
        *out = hf_sums_scalar(x);
    }
    for (band, x) in x_low.iter().enumerate().take(k0) {
        let [r0, r1, i1, r2, i2] = sums[band];
        // phi(i, j) over the window, in the standard's notation.
        let phi01 = [
            r2 + x[0][0] * x[2][0] + x[0][1] * x[2][1],
            i2 + x[0][0] * x[2][1] - x[0][1] * x[2][0],
        ];
        let phi22 = r0 + x[0][0] * x[0][0] + x[0][1] * x[0][1];
        let phi11 = r0 + x[38][0] * x[38][0] + x[38][1] * x[38][1];
        let phi12 = [
            r1 + x[0][0] * x[1][0] + x[0][1] * x[1][1],
            i1 + x[0][0] * x[1][1] - x[0][1] * x[1][0],
        ];
        let phi00 = [
            r1 + x[38][0] * x[39][0] + x[38][1] * x[39][1],
            i1 + x[38][0] * x[39][1] - x[38][1] * x[39][0],
        ];

        let dk = phi22 * phi11 - (phi12[0] * phi12[0] + phi12[1] * phi12[1]) / 1.000_001;
        let a1 = if dk == 0.0 {
            [0.0, 0.0]
        } else {
            let tr = phi00[0] * phi12[0] - phi00[1] * phi12[1] - phi01[0] * phi11;
            let ti = phi00[0] * phi12[1] + phi00[1] * phi12[0] - phi01[1] * phi11;
            [tr / dk, ti / dk]
        };
        let a0 = if phi11 == 0.0 {
            [0.0, 0.0]
        } else {
            let tr = phi00[0] + a1[0] * phi12[0] + a1[1] * phi12[1];
            let ti = phi00[1] + a1[1] * phi12[0] - a1[0] * phi12[1];
            [-tr / phi11, -ti / phi11]
        };
        if a1[0] * a1[0] + a1[1] * a1[1] >= 16.0 || a0[0] * a0[0] + a0[1] * a0[1] >= 16.0 {
            alpha0[band] = [0.0, 0.0];
            alpha1[band] = [0.0, 0.0];
        } else {
            alpha0[band] = a0;
            alpha1[band] = a1;
        }
    }
}

/// One band's covariance window sums `[r0, r1, i1, r2, i2]`:
/// `Σ x[i]·x[i]*`,
/// `Σ x[i]·x[i+1]*` (real and imaginary) and `Σ x[i]·x[i+2]*` over
/// `i = 1..38`,
/// accumulated in that order (the scalar oracle of
/// [`hf_sums_avx`]).
#[inline]
pub(super) fn hf_sums_scalar(x: &[Cpx; 40]) -> [f32; 5] {
    let (mut r0, mut r1, mut i1, mut r2, mut i2) = (0f32, 0f32, 0f32, 0f32, 0f32);
    for i in 1..38 {
        r0 += x[i][0] * x[i][0] + x[i][1] * x[i][1];
        r1 += x[i][0] * x[i + 1][0] + x[i][1] * x[i + 1][1];
        i1 += x[i][0] * x[i + 1][1] - x[i][1] * x[i + 1][0];
        r2 += x[i][0] * x[i + 2][0] + x[i][1] * x[i + 2][1];
        i2 += x[i][0] * x[i + 2][1] - x[i][1] * x[i + 2][0];
    }
    return [r0, r1, i1, r2, i2];
}

#[inline]
pub(super) fn sum_square(
    row: &[Cpx; 40],
    lo: usize,
    hi: usize,
) -> f32 {
    let (mut s0, mut s1) = (0f32, 0f32);
    let mut i = lo;
    while i + 1 < hi {
        s0 += row[i][0] * row[i][0];
        s1 += row[i][1] * row[i][1];
        s0 += row[i + 1][0] * row[i + 1][0];
        s1 += row[i + 1][1] * row[i + 1][1];
        i += 2;
    }
    if i < hi {
        s0 += row[i][0] * row[i][0];
        s1 += row[i][1] * row[i][1];
    }
    return s0 + s1;
}
