//! What:
//!     Unit tests and the bit-exact reference bodies for `Pow2Dct4`:
//!     the restructured rotations against those indexed reference forms,
//!     and the SSE twins against the scalar bodies.
//! Why:
//!     The repository linter requires unit tests in a sidecar file named `*_tests.rs`.
//!     These tests compare every restructured and vectorised path with its scalar reference bit for bit.

use super::*;

impl Pow2Dct4 {
    /// The pre-restructure indexed forms,
    /// kept as the bit-exact oracle.
    #[cfg(test)]
    fn dct4_reference(
        &self,
        x: &[f32],
        out: &mut [f32],
    ) {
        let (l, m) = (self.l, self.l / 2);
        let mut v = vec![[0f32; 2]; m];
        for (p, vp) in v.iter_mut().enumerate() {
            let (yr, yi) = (x[2 * p], x[l - 1 - 2 * p]);
            let [c, s] = self.pre[p];
            *vp = [yr * c + yi * s, yi * c - yr * s];
        }
        self.fft.run_scalar(&mut v);
        for (p, &[vr, vi]) in v.iter().enumerate() {
            let [c, s] = self.post[p];
            out[2 * p] = vr * c + vi * s;
            out[l - 1 - 2 * p] = vr * s - vi * c;
        }
    }

    #[cfg(test)]
    fn imdct_half_reference(
        &self,
        spec: &[f32],
        out: &mut [f32],
        gain: f32,
    ) {
        let (l, m) = (self.l, self.l / 2);
        let mut v = vec![[0f32; 2]; m];
        for (p, vp) in v.iter_mut().enumerate() {
            let (yr, yi) = (spec[2 * p], spec[l - 1 - 2 * p]);
            let [c, s] = self.pre[p];
            *vp = [yr * c + yi * s, yi * c - yr * s];
        }
        self.fft.run_scalar(&mut v);
        let scale = gain / l as f32;
        for (p, &[vr, vi]) in v.iter().enumerate() {
            let [c, s] = self.post[p];
            out[l - 1 - 2 * p] = -(vr * c + vi * s) * scale;
            out[2 * p] = -(vr * s - vi * c) * scale;
        }
    }
}

/// The restructured rotations (and the FFT twin under them) must equal the original indexed forms bit for bit.
#[test]
fn dct4_and_imdct_half_match_reference() {
    for bits in 4..=11 {
        let l = 1usize << bits;
        let plan = pow2_dct4(l).unwrap();
        let x: Vec<f32> = (0..l)
            .map(|i| return ((i as f32 * 0.37).sin() * 12345.0) + i as f32)
            .collect();
        let (mut got, mut want) = (vec![0f32; l], vec![0f32; l]);
        plan.dct4(&x, &mut got, &mut vec![[0f32; 2]; l / 2]);
        plan.dct4_reference(&x, &mut want);
        assert!(
            got.iter()
                .zip(&want)
                .all(|(a, b)| return a.to_bits() == b.to_bits()),
            "dct4 l={l}"
        );
        plan.imdct_half(&x, &mut got, 0.37);
        plan.imdct_half_reference(&x, &mut want, 0.37);
        assert!(
            got.iter()
                .zip(&want)
                .all(|(a, b)| return a.to_bits() == b.to_bits()),
            "imdct_half l={l}"
        );
    }
}

/// The SSE pre- and post-rotations equal their scalar bodies bit for bit,
/// on every plan size and on wide-ranging pseudo-random data.
#[test]
fn imdct_rotations_sse_match_scalar() {
    let mut seed = 0x2545_f491u32;
    let mut rnd = move || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let e = (seed >> 24) as i32 - 128;
        return (seed as i32 as f32) * 2f32.powi(e / 8 - 31);
    };
    for bits in 4..=11 {
        let l = 1usize << bits;
        let m = l / 2;
        let plan = pow2_dct4(l).unwrap();
        for _ in 0..8 {
            let x: Vec<f32> = (0..l).map(|_| return rnd()).collect();
            let mut a = vec![MaybeUninit::<[f32; 2]>::uninit(); m];
            let mut b = vec![MaybeUninit::<[f32; 2]>::uninit(); m];
            let va = plan.rotate_in_uninit(&x, &mut a).to_vec();
            let vb = plan.rotate_in_uninit_scalar(&x, &mut b).to_vec();
            assert!(
                va.iter()
                    .flatten()
                    .zip(vb.iter().flatten())
                    .all(|(p, q)| return p.to_bits() == q.to_bits()),
                "rotate_in l={l}"
            );
            let scale = rnd().abs() + 1e-3;
            let (mut oa, mut ob) = (vec![0f32; l], vec![0f32; l]);
            #[cfg(all(feature = "simd", target_arch = "x86_64"))]
            // SAFETY: SSE is baseline; `va` holds m entries, `oa` 2m, m % 4 == 0.
            unsafe {
                plan.post_sse(&va, &mut oa, scale);
            }
            #[cfg(not(all(feature = "simd", target_arch = "x86_64")))]
            plan.post_scalar(&va, &mut oa, scale);
            plan.post_scalar(&va, &mut ob, scale);
            assert!(
                oa.iter()
                    .zip(&ob)
                    .all(|(p, q)| return p.to_bits() == q.to_bits()),
                "post l={l}"
            );
            // The DCT-IV's own post-rotation twin.
            #[cfg(all(feature = "simd", target_arch = "x86_64"))]
            // SAFETY: SSE is baseline; `va` holds m entries, `oa` 2m, m % 4 == 0.
            unsafe {
                plan.dct4_post_sse(&va, &mut oa);
            }
            #[cfg(not(all(feature = "simd", target_arch = "x86_64")))]
            plan.dct4_post_scalar(&va, &mut oa);
            plan.dct4_post_scalar(&va, &mut ob);
            assert!(
                oa.iter()
                    .zip(&ob)
                    .all(|(p, q)| return p.to_bits() == q.to_bits()),
                "dct4 post l={l}"
            );
        }
    }
}
