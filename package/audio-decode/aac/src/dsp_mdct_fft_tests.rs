//! What:
//!     Unit tests for the fast MDCT and IMDCT and the f64 FFT they rest on.
//! Why:
//!     The repository linter requires unit tests in a sidecar file named `*_tests.rs`.
//!     These tests compare the restructured FFT with its straightforward reference loop
//!     and the fast transforms with the direct O(N^2) oracles.

use super::*;

/// The straightforward FFT [`fft`] restructures:
/// the bit-exactness oracle.
#[cfg(test)]
fn fft_ref(
    re: &mut [f64],
    im: &mut [f64],
    tw_c: &[f64],
    tw_s: &[f64],
) {
    let n = re.len();
    // Bit-reversal permutation.
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    // Butterfly stages, indexing the flattened per-stage twiddle tables.
    let mut off = 0usize;
    let mut len = 2usize;
    while len <= n {
        let half = len / 2;
        let mut base = 0;
        while base < n {
            for k in 0..half {
                let (a, b) = (base + k, base + k + half);
                let (cr, ci) = (tw_c[off + k], tw_s[off + k]);
                let tr = cr * re[b] - ci * im[b];
                let ti = cr * im[b] + ci * re[b];
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
            }
            base += len;
        }
        off += half;
        len <<= 1;
    }
}

/// The restructured f64 FFT is the reference loop's arithmetic in the same order:
/// bit for bit equal on random input at every size up to 1024
/// (including the MDCT's 64 and 512),
/// with the MDCT plans' own twiddles.
#[test]
fn fft_matches_reference_bit_exact() {
    let mut seed = 0xff7_u64;
    let mut next = || {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        return ((seed >> 11) as f64 / (1u64 << 53) as f64 - 0.5) * 6.0e4;
    };
    for bits in 0..=10 {
        let m = 1usize << bits;
        let tw = MdctTwiddles::build(4 * m);
        let swaps = bitrev_swaps(m);
        for _ in 0..20 {
            let re: Vec<f64> = (0..m).map(|_| return next()).collect();
            let im: Vec<f64> = (0..m).map(|_| return next()).collect();
            let (mut r1, mut i1, mut r2, mut i2) = (re.clone(), im.clone(), re, im);
            fft(&mut r1, &mut i1, &tw.fft_c, &tw.fft_s, &swaps);
            fft_ref(&mut r2, &mut i2, &tw.fft_c, &tw.fft_s);
            for k in 0..m {
                assert_eq!(r1[k].to_bits(), r2[k].to_bits(), "m={m} re[{k}]");
                assert_eq!(i1[k].to_bits(), i2[k].to_bits(), "m={m} im[{k}]");
            }
        }
    }
}
