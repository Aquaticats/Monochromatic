use std::f64::consts::PI;
use std::sync::OnceLock;

use crate::dmath::Det;

pub(super) struct Kernels {
    pub(super) cos36: [[f32; 18]; 36],
    pub(super) cos12: [[f32; 6]; 12],
    /// Long(0),
    /// Start(1),
    /// Stop(3) windows;
    /// index 2 unused (short handled apart).
    pub(super) win: [[f32; 36]; 4],
    pub(super) win_short: [f32; 12],
    /// [`Self::cos12`] by line,
    /// for the outputs 0,
    /// 1,
    /// 2,
    /// 2,
    /// 6,
    /// 7,
    /// 8,
    /// 8,
    /// and the
    /// halves of [`Self::win_short`] with the mirrored outputs' minus in them:
    /// what
    /// `short_subband_avx` reads.
    #[cfg(target_arch = "x86_64")]
    pub(super) cos12_t: [[f32; 8]; 6],
    #[cfg(target_arch = "x86_64")]
    pub(super) win_short_t: [[f32; 8]; 2],
}

pub(super) fn kernels() -> &'static Kernels {
    static T: OnceLock<Kernels> = OnceLock::new();
    return T.get_or_init(|| {
        let mut cos36 = [[0f32; 18]; 36];
        for (n, row) in cos36.iter_mut().enumerate() {
            for (k, c) in row.iter_mut().enumerate() {
                *c = (PI / 72.0 * (2 * n + 1 + 18) as f64 * (2 * k + 1) as f64).dcos() as f32;
            }
        }
        let mut cos12 = [[0f32; 6]; 12];
        for (n, row) in cos12.iter_mut().enumerate() {
            for (k, c) in row.iter_mut().enumerate() {
                *c = (PI / 24.0 * (2 * n + 1 + 6) as f64 * (2 * k + 1) as f64).dcos() as f32;
            }
        }
        let sin = |x: f64| return x.dsin() as f32;
        let mut win = [[0f32; 36]; 4];
        for (n, slot) in win[0].iter_mut().enumerate() {
            *slot = sin(PI / 36.0 * (n as f64 + 0.5)); // Long
        }
        for (n, slot) in win[1].iter_mut().enumerate().take(18) {
            *slot = sin(PI / 36.0 * (n as f64 + 0.5)); // Start
        }
        for slot in win[1].iter_mut().take(24).skip(18) {
            *slot = 1.0;
        }
        for (n, slot) in win[1].iter_mut().enumerate().take(30).skip(24) {
            *slot = sin(PI / 12.0 * ((n - 18) as f64 + 0.5));
        }
        for (n, slot) in win[3].iter_mut().enumerate().take(12).skip(6) {
            *slot = sin(PI / 12.0 * ((n - 6) as f64 + 0.5)); // Stop
        }
        for slot in win[3].iter_mut().take(18).skip(12) {
            *slot = 1.0;
        }
        for (n, slot) in win[3].iter_mut().enumerate().skip(18) {
            *slot = sin(PI / 36.0 * (n as f64 + 0.5));
        }
        let mut win_short = [0f32; 12];
        for (n, w) in win_short.iter_mut().enumerate() {
            *w = sin(PI / 12.0 * (n as f64 + 0.5));
        }
        #[cfg(target_arch = "x86_64")]
        let cos12_t = std::array::from_fn(|k| {
            return [0, 1, 2, 2, 6, 7, 8, 8].map(|n: usize| return cos12[n][k]);
        });
        #[cfg(target_arch = "x86_64")]
        let w = &win_short;
        #[cfg(target_arch = "x86_64")]
        let win_short_t = [
            [w[0], w[1], w[2], -w[3], -w[4], -w[5], 0.0, 0.0],
            [w[6], w[7], w[8], w[9], w[10], w[11], 0.0, 0.0],
        ];
        return Kernels {
            cos36,
            cos12,
            win,
            win_short,
            #[cfg(target_arch = "x86_64")]
            cos12_t,
            #[cfg(target_arch = "x86_64")]
            win_short_t,
        };
    });
}

/// The 18 of the 36 long-block outputs that are actually computed;
/// the other 18
/// are exact mirrors of these (see the symmetries in `hybrid`).
pub(super) const IMDCT_N: [usize; 18] = [
    0, 1, 2, 3, 4, 5, 6, 7, 8, 18, 19, 20, 21, 22, 23, 24, 25, 26,
];

/// `cos36` transposed and compacted to `[k][j]`,
/// `j` indexing [`IMDCT_N`],
/// padded
/// from 18 to 24 columns so it covers exactly three 8-wide lanes.
///
/// Transposing is what lets the transform vectorise WITHOUT reassociating
/// anything:
/// the natural loop reduces over `k` (a horizontal sum),
/// but with the
/// OUTPUT index as the lane each `out[j]` still accumulates over `k` in the
/// original order.
/// The padding lanes compute garbage that is never read.
pub(super) fn cos36_t() -> &'static [[f32; 24]; 18] {
    static T: OnceLock<[[f32; 24]; 18]> = OnceLock::new();
    return T.get_or_init(|| {
        let c = &kernels().cos36;
        let mut t = [[0f32; 24]; 18];
        for (j, &n) in IMDCT_N.iter().enumerate() {
            for k in 0..18 {
                t[k][j] = c[n][k];
            }
        }
        return t;
    });
}

/// **D15** lane order for the AVX long-block path:
/// vector A = outputs
/// `n = 0..8`,
/// vector B = `n = 18..26`,
/// vector C = `[n = 8, n = 26]` (the rest
/// padding).
/// With the mirrored halves of the 36-point output being `n` reversed
/// (`17 - n`,
/// `53 - n`),
/// this order lets the mirror be a register reverse.
pub(super) const IMDCT_N_AVX: [usize; 18] = [
    0, 1, 2, 3, 4, 5, 6, 7, 18, 19, 20, 21, 22, 23, 24, 25, 8, 26,
];

/// `cos36` transposed to `[k][lane]` in [`IMDCT_N_AVX`] order,
/// padded to 24.
pub(super) fn cos36_t_avx() -> &'static [[f32; 24]; 18] {
    static T: OnceLock<[[f32; 24]; 18]> = OnceLock::new();
    return T.get_or_init(|| {
        let c = &kernels().cos36;
        let mut t = [[0f32; 24]; 18];
        for (j, &n) in IMDCT_N_AVX.iter().enumerate() {
            for k in 0..18 {
                t[k][j] = c[n][k];
            }
        }
        return t;
    });
}
