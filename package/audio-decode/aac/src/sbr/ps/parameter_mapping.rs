use super::{
    MAX_ENV,
    MAX_PAR,
};

fn map_idx_10_to_20(
    out: &mut [i8; MAX_PAR],
    par: &[i8; MAX_PAR],
    full: bool,
) {
    let top = if full {
        9
    } else {
        out[10] = 0;
        4
    };
    for b in (0..=top).rev() {
        out[2 * b] = par[b];
        out[2 * b + 1] = par[b];
    }
}

#[inline]
fn to_i8(v: i32) -> i8 {
    return v as i8;
}

fn map_idx_34_to_20(
    out: &mut [i8; MAX_PAR],
    p: &[i8; MAX_PAR],
    full: bool,
) {
    let idx = p.map(i32::from);
    out[0] = to_i8((2 * idx[0] + idx[1]) / 3);
    out[1] = to_i8((idx[1] + 2 * idx[2]) / 3);
    out[2] = to_i8((2 * idx[3] + idx[4]) / 3);
    out[3] = to_i8((idx[4] + 2 * idx[5]) / 3);
    out[4] = to_i8((idx[6] + idx[7]) / 2);
    out[5] = to_i8((idx[8] + idx[9]) / 2);
    out[6] = to_i8(idx[10]);
    out[7] = to_i8(idx[11]);
    out[8] = to_i8((idx[12] + idx[13]) / 2);
    out[9] = to_i8((idx[14] + idx[15]) / 2);
    out[10] = to_i8(idx[16]);
    if full {
        out[11] = to_i8(idx[17]);
        out[12] = to_i8(idx[18]);
        out[13] = to_i8(idx[19]);
        out[14] = to_i8((idx[20] + idx[21]) / 2);
        out[15] = to_i8((idx[22] + idx[23]) / 2);
        out[16] = to_i8((idx[24] + idx[25]) / 2);
        out[17] = to_i8((idx[26] + idx[27]) / 2);
        out[18] = to_i8((idx[28] + idx[29] + idx[30] + idx[31]) / 4);
        out[19] = to_i8((idx[32] + idx[33]) / 2);
    }
}

fn map_idx_10_to_34(
    out: &mut [i8; MAX_PAR],
    p: &[i8; MAX_PAR],
    full: bool,
) {
    if full {
        out[28..34].fill(p[9]);
        out[24..28].fill(p[8]);
        out[20..24].fill(p[7]);
        out[18..20].fill(p[6]);
        out[16..18].fill(p[5]);
    } else {
        out[16] = 0;
    }
    out[12..16].fill(p[4]);
    out[10..12].fill(p[3]);
    out[6..10].fill(p[2]);
    out[3..6].fill(p[1]);
    out[0..3].fill(p[0]);
}

fn map_idx_20_to_34(
    out: &mut [i8; MAX_PAR],
    p: &[i8; MAX_PAR],
    full: bool,
) {
    if full {
        out[32..34].fill(p[19]);
        out[28..32].fill(p[18]);
        out[26..28].fill(p[17]);
        out[24..26].fill(p[16]);
        out[22..24].fill(p[15]);
        out[20..22].fill(p[14]);
        out[19] = p[13];
        out[18] = p[12];
        out[17] = p[11];
    }
    out[16] = p[10];
    out[15] = p[9];
    out[14] = p[9];
    out[13] = p[8];
    out[12] = p[8];
    out[11] = p[7];
    out[10] = p[6];
    out[9] = p[5];
    out[8] = p[5];
    out[7] = p[4];
    out[6] = p[4];
    out[5] = p[3];
    out[4] = ((i32::from(p[2]) + i32::from(p[3])) / 2) as i8;
    out[3] = p[2];
    out[2] = p[1];
    out[1] = ((i32::from(p[0]) + i32::from(p[1])) / 2) as i8;
    out[0] = p[0];
}

#[inline]
fn half_sum(
    a: f32,
    b: f32,
) -> f32 {
    return (a + b) * 0.5;
}

pub(super) fn map_val_34_to_20(par: &mut [f32; MAX_PAR]) {
    par[0] = (2.0 * par[0] + par[1]) * 0.333_333_33;
    par[1] = (par[1] + 2.0 * par[2]) * 0.333_333_33;
    par[2] = (2.0 * par[3] + par[4]) * 0.333_333_33;
    par[3] = (par[4] + 2.0 * par[5]) * 0.333_333_33;
    par[4] = half_sum(par[6], par[7]);
    par[5] = half_sum(par[8], par[9]);
    par[6] = par[10];
    par[7] = par[11];
    par[8] = half_sum(par[12], par[13]);
    par[9] = half_sum(par[14], par[15]);
    par[10] = par[16];
    par[11] = par[17];
    par[12] = par[18];
    par[13] = par[19];
    par[14] = half_sum(par[20], par[21]);
    par[15] = half_sum(par[22], par[23]);
    par[16] = half_sum(par[24], par[25]);
    par[17] = half_sum(par[26], par[27]);
    par[18] = (par[28] + par[29] + par[30] + par[31]) * 0.25;
    par[19] = half_sum(par[32], par[33]);
}

pub(super) fn map_val_20_to_34(par: &mut [f32; MAX_PAR]) {
    par[33] = par[19];
    par[32] = par[19];
    par[31] = par[18];
    par[30] = par[18];
    par[29] = par[18];
    par[28] = par[18];
    par[27] = par[17];
    par[26] = par[17];
    par[25] = par[16];
    par[24] = par[16];
    par[23] = par[15];
    par[22] = par[15];
    par[21] = par[14];
    par[20] = par[14];
    par[19] = par[13];
    par[18] = par[12];
    par[17] = par[11];
    par[16] = par[10];
    par[15] = par[9];
    par[14] = par[9];
    par[13] = par[8];
    par[12] = par[8];
    par[11] = par[7];
    par[10] = par[6];
    par[9] = par[5];
    par[8] = par[5];
    par[7] = par[4];
    par[6] = par[4];
    par[5] = par[3];
    par[4] = half_sum(par[2], par[3]);
    par[3] = par[2];
    par[2] = par[1];
    par[1] = half_sum(par[0], par[1]);
}

type ParRows = [[i8; MAX_PAR]; MAX_ENV];

/// Map a parameter set onto the processing band resolution;
/// `full` maps every
/// band (IID/ICC) rather than only the IPD/OPD range.
pub(super) fn remap(
    par: &ParRows,
    num_par: usize,
    num_env: usize,
    full: bool,
    is34: bool,
) -> ParRows {
    let mut out = *par;
    for e in 0..num_env {
        match (is34, num_par) {
            (true, 20 | 11) => map_idx_20_to_34(&mut out[e], &par[e], full),
            (true, 10 | 5) => map_idx_10_to_34(&mut out[e], &par[e], full),
            (false, 34 | 17) => map_idx_34_to_20(&mut out[e], &par[e], full),
            (false, 10 | 5) => map_idx_10_to_20(&mut out[e], &par[e], full),
            _ => {}
        }
    }
    return out;
}
