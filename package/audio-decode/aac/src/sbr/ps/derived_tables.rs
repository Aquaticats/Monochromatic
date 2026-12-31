use super::Cpx;
use std::f64::consts::{
    PI,
    SQRT_2,
};
use std::sync::OnceLock;

pub(super) struct PsTables {
    pub(super) pd_re_smooth: Vec<f32>,
    pub(super) pd_im_smooth: Vec<f32>,
    pub(super) ha: Vec<[[f32; 4]; 8]>,
    pub(super) hb: Vec<[[f32; 4]; 8]>,
    pub(super) f20_0_8: Vec<[Cpx; 8]>,
    pub(super) f34_0_12: Vec<[Cpx; 8]>,
    pub(super) f34_1_8: Vec<[Cpx; 8]>,
    pub(super) f34_2_4: Vec<[Cpx; 8]>,
    pub(super) q_fract_allpass: [Vec<[Cpx; 3]>; 2],
    pub(super) phi_fract: [Vec<Cpx>; 2],
}

fn filters_from_proto(
    proto: &[f32; 7],
    bands: usize,
) -> Vec<[Cpx; 8]> {
    return (0..bands)
        .map(|q| {
            let mut f = [[0f32; 2]; 8];
            for (n, &p) in proto.iter().enumerate() {
                let theta = 2.0 * PI * (q as f64 + 0.5) * (n as f64 - 6.0) / bands as f64;
                f[n] = [
                    (f64::from(p) * theta.cos()) as f32,
                    (f64::from(p) * -theta.sin()) as f32,
                ];
            }
            return f;
        })
        .collect();
}

pub(super) fn tables() -> &'static PsTables {
    static T: OnceLock<PsTables> = OnceLock::new();
    return T.get_or_init(|| {
        let r = std::f32::consts::FRAC_1_SQRT_2;
        let ipdopd_sin = [0.0, r, 1.0, r, 0.0, -r, -1.0, -r];
        let ipdopd_cos = [1.0, r, 0.0, -r, -1.0, -r, 0.0, r];
        let mut pd_re_smooth = vec![0f32; 512];
        let mut pd_im_smooth = vec![0f32; 512];
        for pd0 in 0..8 {
            for pd1 in 0..8 {
                for pd2 in 0..8 {
                    let re: f32 = 0.25 * ipdopd_cos[pd0] + 0.5 * ipdopd_cos[pd1] + ipdopd_cos[pd2];
                    let im: f32 = 0.25 * ipdopd_sin[pd0] + 0.5 * ipdopd_sin[pd1] + ipdopd_sin[pd2];
                    let mag = 1.0 / f64::from(im).hypot(f64::from(re));
                    pd_re_smooth[pd0 * 64 + pd1 * 8 + pd2] = (f64::from(re) * mag) as f32;
                    pd_im_smooth[pd0 * 64 + pd1 * 8 + pd2] = (f64::from(im) * mag) as f32;
                }
            }
        }
        let iid_par_dequant: [f32; 46] = [
            0.056_234_132,
            0.125_892_53,
            0.199_526_24,
            0.316_227_76,
            0.446_683_6,
            0.630_957_37,
            0.794_328_2,
            1.0,
            1.258_925_4,
            1.584_893_2,
            2.238_721_1,
            3.162_277_7,
            5.011_872_3,
            7.943_282,
            17.782_795,
            0.003_162_277_6,
            0.005_623_413_2,
            0.01,
            0.017_782_794,
            0.031_622_775,
            0.056_234_132,
            0.079_432_82,
            0.112_201_85,
            0.158_489_32,
            0.223_872_11,
            0.316_227_76,
            0.398_107_17,
            0.501_187_2,
            0.630_957_37,
            0.794_328_2,
            1.0,
            1.258_925_4,
            1.584_893_2,
            1.995_262_3,
            2.511_886_4,
            3.162_277_7,
            4.466_836,
            6.309_573_7,
            8.912_509,
            12.589_254,
            17.782_795,
            31.622_776,
            56.234_13,
            100.0,
            177.827_94,
            316.227_75,
        ];
        let icc_invq: [f32; 8] = [1.0, 0.937, 0.84118, 0.60092, 0.36764, 0.0, -0.589, -1.0];
        let acos_icc_invq: [f32; 8] = [
            0.0,
            0.35685527,
            0.57133466,
            0.926_144_7,
            1.1943263,
            std::f32::consts::FRAC_PI_2,
            2.200_617,
            std::f32::consts::PI,
        ];
        let mut ha = vec![[[0f32; 4]; 8]; 46];
        let mut hb = vec![[[0f32; 4]; 8]; 46];
        for iid in 0..46 {
            let c = iid_par_dequant[iid];
            let c1 = std::f32::consts::SQRT_2 / (1.0 + c * c).sqrt();
            let c2 = c * c1;
            for icc in 0..8 {
                // Mixing procedure R_A (ICC modes 0-2).
                let alpha = 0.5f32 * acos_icc_invq[icc];
                let beta = alpha * (c1 - c2) * std::f32::consts::FRAC_1_SQRT_2;
                ha[iid][icc] = [
                    c2 * (beta + alpha).cos(),
                    c1 * (beta - alpha).cos(),
                    c2 * (beta + alpha).sin(),
                    c1 * (beta - alpha).sin(),
                ];
                // Mixing procedure R_B (ICC modes 3-5).
                let rho = icc_invq[icc].max(0.05);
                let mut alpha_b = 0.5f32 * (2.0 * c * rho).atan2(c * c - 1.0);
                let mu_base = c + 1.0 / c;
                let mu = (1.0 + (4.0 * rho * rho - 4.0) / (mu_base * mu_base)).sqrt();
                let gamma = ((1.0 - mu) / (1.0 + mu)).sqrt().atan();
                if alpha_b < 0.0 {
                    alpha_b = (f64::from(alpha_b) + PI / 2.0) as f32;
                }
                let (ac, as_, gc, gs) = (
                    f64::from(alpha_b.cos()),
                    f64::from(alpha_b.sin()),
                    f64::from(gamma.cos()),
                    f64::from(gamma.sin()),
                );
                hb[iid][icc] = [
                    (SQRT_2 * ac * gc) as f32,
                    (SQRT_2 * as_ * gc) as f32,
                    (-SQRT_2 * as_ * gs) as f32,
                    (SQRT_2 * ac * gs) as f32,
                ];
            }
        }
        let f_center_20: [i8; 10] = [-3, -1, 1, 3, 5, 7, 10, 14, 18, 22];
        let f_center_34: [i8; 32] = [
            2, 6, 10, 14, 18, 22, 26, 30, 34, -10, -6, -2, 51, 57, 15, 21, 27, 33, 39, 45, 54, 66,
            78, 42, 102, 66, 78, 90, 102, 114, 126, 90,
        ];
        let links: [f32; 3] = [0.43, 0.75, 0.347];
        let gain = 0.39f32;
        let mut q_fract_allpass = [Vec::new(), Vec::new()];
        let mut phi_fract = [Vec::new(), Vec::new()];
        for (is34, (n, base)) in [(30usize, 6.5f32), (50, 26.5)].into_iter().enumerate() {
            for k in 0..n {
                let f_center = if is34 == 0 {
                    f_center_20.get(k).map(|&v| return f64::from(v) * 0.125)
                } else {
                    f_center_34.get(k).map(|&v| return f64::from(v) / 24.0)
                }
                .unwrap_or_else(|| return k as f64 - f64::from(base));
                let mut q = [[0f32; 2]; 3];
                for (m, &l) in links.iter().enumerate() {
                    let theta = -PI * f64::from(l) * f_center;
                    q[m] = [theta.cos() as f32, theta.sin() as f32];
                }
                q_fract_allpass[is34].push(q);
                let theta = -PI * f64::from(gain) * f_center;
                phi_fract[is34].push([theta.cos() as f32, theta.sin() as f32]);
            }
        }
        return PsTables {
            pd_re_smooth,
            pd_im_smooth,
            ha,
            hb,
            f20_0_8: filters_from_proto(
                &[
                    0.007_460_829_3,
                    0.022_704_21,
                    0.045_468_66,
                    0.072_661_14,
                    0.098_851_085,
                    0.117_937_1,
                    0.125,
                ],
                8,
            ),
            f34_0_12: filters_from_proto(
                &[
                    0.040_811_8,
                    0.038_128_11,
                    0.051_449_083,
                    0.063_998_31,
                    0.074_283_14,
                    0.081_003_48,
                    0.083_333_336,
                ],
                12,
            ),
            f34_1_8: filters_from_proto(
                &[
                    0.015_656_756,
                    0.037_527_163,
                    0.054_178_912,
                    0.084_170_44,
                    0.103_073_44,
                    0.122_224_525,
                    0.125,
                ],
                8,
            ),
            f34_2_4: filters_from_proto(
                &[
                    -0.059_082_113,
                    -0.048_714_984,
                    0.0,
                    0.077_787_24,
                    0.164_863_04,
                    0.232_798_56,
                    0.25,
                ],
                4,
            ),
            q_fract_allpass,
            phi_fract,
        };
    });
}
