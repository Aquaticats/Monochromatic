// SPDX-License-Identifier: LGPL-3.0-or-later
//! Scalar oracle functions for the SBR QMF banks.
use super::{
    Cpx,
    Plans,
    cmul,
};

/// The scalar oracle of [`ana_post`].
pub(super) fn ana_post_scalar(
    p: &Plans,
    a: &[Cpx; 64],
    out: &mut [Cpx; 32],
) {
    for (k, o) in out.iter_mut().enumerate() {
        *o = cmul(a[k], p.ana_post[k]);
    }
}

/// The scalar oracle of [`ana_fold`].
pub(super) fn ana_fold_scalar(
    p: &Plans,
    seg: &[f32],
    a: &mut [Cpx; 64],
) {
    // With x[n] newest first (x[n] = seg[319−n]), z(n) = x(n)·c(2n) is the
    // time-ordered segment times the reversed window; u(n) = Σ_j z(n+64j).
    let mut t = [0f32; 320];
    for ((tq, &x), &c) in t.iter_mut().zip(seg).zip(&p.ana_win) {
        *tq = x * c;
    }
    let rev = p.fft64.bitrev();
    for n in 0..64 {
        let u = t[319 - n] + t[255 - n] + t[191 - n] + t[127 - n] + t[63 - n];
        a[rev[n] as usize] = [u * p.ana_pre[n][0], u * p.ana_pre[n][1]];
    }
}

/// The scalar oracle of [`split_slot`].
pub(super) fn split_slot_scalar(
    slot: &[Cpx],
    xr: &mut [f32; 64],
    xi: &mut [f32; 64],
) {
    for (k, x) in slot.iter().enumerate() {
        xr[k] = x[0];
        xi[k] = if k & 1 == 1 { -x[1] } else { x[1] };
    }
}

/// The scalar oracle of [`dct_post`].
pub(super) fn dct_post_scalar(
    s0: &[f32; 64],
    s1: &[f32; 64],
    v: &mut [f32; 128],
) {
    for i in 0..64 {
        v[i] = (s1[63 - i] - s0[i]) * (1.0 / 64.0);
        v[127 - i] = (s1[63 - i] + s0[i]) * (1.0 / 64.0);
    }
}

/// The scalar oracle of [`qmf_window`].
pub(super) fn qmf_window_scalar(
    o: &mut [f32],
    vb: &[f32],
    win: &[f32],
) {
    let bands = o.len();
    let vlen = 2 * bands;
    o.fill(0.0);
    for i in 0..5 {
        let (va, wa) = (&vb[2 * vlen * i..][..bands], &win[2 * bands * i..][..bands]);
        let (vb2, wb) = (
            &vb[2 * vlen * i + 3 * bands..][..bands],
            &win[2 * bands * i + bands..][..bands],
        );
        for j in 0..bands {
            o[j] += va[j] * wa[j];
            o[j] += vb2[j] * wb[j];
        }
    }
    for x in o.iter_mut() {
        *x *= 1.0 / 32768.0;
    }
}
