use super::Cpx;
use super::PsState;
use super::derived_tables::tables;

/// Real 2-band split filter (center tap 0.5,
/// odd taps only).
const G1_Q2: [f32; 7] = [
    0.0,
    0.018_994_875,
    0.0,
    -0.072_931_394,
    0.0,
    0.305_966_32,
    0.5,
];

/// One complex hybrid filter output for a 13-tap window `x` (symmetric indexing).
#[inline]
fn hybrid_filter(
    x: &[Cpx],
    filter: &[Cpx; 8],
) -> Cpx {
    let mut re = filter[6][0] * x[6][0];
    let mut im = filter[6][0] * x[6][1];
    for j in 0..6 {
        let inre0 = x[j][0] + x[12 - j][0];
        let inre1 = x[j][1] - x[12 - j][1];
        let inim0 = x[j][1] + x[12 - j][1];
        let inim1 = x[j][0] - x[12 - j][0];
        re += filter[j][0] * inre0 - filter[j][1] * inre1;
        im += filter[j][0] * inim0 + filter[j][1] * inim1;
    }
    return [re, im];
}

impl PsState {
    pub(super) fn hybrid_analysis(
        &mut self,
        out: &mut [[Cpx; 32]],
        l: &[[Cpx; 64]],
        is34: bool,
    ) {
        let t = tables();
        let len = self.slots;
        for i in 0..5 {
            for (j, slot) in l.iter().enumerate().take(len + 6) {
                self.in_buf[i][j + 6] = slot[i];
            }
        }
        if is34 {
            for (band, (filter, base)) in [
                (&t.f34_0_12, 0usize),
                (&t.f34_1_8, 12),
                (&t.f34_2_4, 20),
                (&t.f34_2_4, 24),
                (&t.f34_2_4, 28),
            ]
            .into_iter()
            .enumerate()
            {
                for n in 0..len {
                    let x = &self.in_buf[band][n..n + 13];
                    for (q, f) in filter.iter().enumerate() {
                        out[base + q][n] = hybrid_filter(x, f);
                    }
                }
            }
            for (i, row) in out.iter_mut().enumerate().take(91).skip(32) {
                for n in 0..len {
                    row[n] = l[n][i - 27];
                }
            }
        } else {
            for n in 0..len {
                let x = &self.in_buf[0][n..n + 13];
                let mut tmp = [[0f32; 2]; 8];
                for (q, f) in t.f20_0_8.iter().enumerate() {
                    tmp[q] = hybrid_filter(x, f);
                }
                out[0][n] = tmp[6];
                out[1][n] = tmp[7];
                out[2][n] = tmp[0];
                out[3][n] = tmp[1];
                out[4][n] = [tmp[2][0] + tmp[5][0], tmp[2][1] + tmp[5][1]];
                out[5][n] = [tmp[3][0] + tmp[4][0], tmp[3][1] + tmp[4][1]];
            }
            for (band, base, reverse) in [(1usize, 6usize, true), (2, 8, false)] {
                for n in 0..len {
                    let x = &self.in_buf[band][n..n + 13];
                    let re_in = G1_Q2[6] * x[6][0];
                    let im_in = G1_Q2[6] * x[6][1];
                    let (mut re_op, mut im_op) = (0f32, 0f32);
                    for j in (0..6).step_by(2) {
                        re_op += G1_Q2[j + 1] * (x[j + 1][0] + x[12 - j - 1][0]);
                        im_op += G1_Q2[j + 1] * (x[j + 1][1] + x[12 - j - 1][1]);
                    }
                    let (a, b) = if reverse {
                        (base + 1, base)
                    } else {
                        (base, base + 1)
                    };
                    out[a][n] = [re_in + re_op, im_in + im_op];
                    out[b][n] = [re_in - re_op, im_in - im_op];
                }
            }
            for (i, row) in out.iter_mut().enumerate().take(71).skip(10) {
                for n in 0..len {
                    row[n] = l[n][i - 7];
                }
            }
        }
        for row in &mut self.in_buf {
            row.copy_within(len..len + 6, 0);
        }
    }
}

#[inline]
fn add_cpx(
    a: Cpx,
    b: Cpx,
) -> Cpx {
    return [a[0] + b[0], a[1] + b[1]];
}

#[inline]
fn sum_bands(
    inp: &[[Cpx; 32]],
    range: std::ops::Range<usize>,
    n: usize,
) -> Cpx {
    let mut s = [0f32; 2];
    for i in range {
        s = add_cpx(s, inp[i][n]);
    }
    return s;
}

pub(super) fn hybrid_synthesis(
    out: &mut [[Cpx; 64]],
    inp: &[[Cpx; 32]],
    is34: bool,
    len: usize,
) {
    for n in 0..len {
        let o = &mut out[n];
        if is34 {
            o[0] = sum_bands(inp, 0..12, n);
            o[1] = sum_bands(inp, 12..20, n);
            o[2] = sum_bands(inp, 20..24, n);
            o[3] = sum_bands(inp, 24..28, n);
            o[4] = sum_bands(inp, 28..32, n);
            for i in 5..64 {
                o[i] = inp[i + 27][n];
            }
        } else {
            let mut s = inp[0][n];
            for slot in inp.iter().take(6).skip(1) {
                s = add_cpx(s, slot[n]);
            }
            o[0] = s;
            o[1] = add_cpx(inp[6][n], inp[7][n]);
            o[2] = add_cpx(inp[8][n], inp[9][n]);
            for i in 3..64 {
                o[i] = inp[i + 7][n];
            }
        }
    }
}
