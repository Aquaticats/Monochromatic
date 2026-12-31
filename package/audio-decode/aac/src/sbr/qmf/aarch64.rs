// SPDX-License-Identifier: LGPL-3.0-or-later
//! NEON twin of the SBR QMF synthesis window.
#![cfg(all(feature = "simd", target_arch = "aarch64"))]

/// NEON twin of [`qmf_window`].
///
/// # Safety
///
/// As [`qmf_window_sse`] (NEON is baseline on aarch64).
#[cfg(all(feature = "simd", target_arch = "aarch64"))]
pub(super) unsafe fn qmf_window_neon(
    o: &mut [f32],
    vb: &[f32],
    win: &[f32],
) {
    // SAFETY: the caller meets this function's # Safety contract: NEON is
    // baseline on aarch64 and every pointer offset stays within the listed slices.
    unsafe {
        use std::arch::aarch64::*;
        let b = o.len();
        let (op, v, w) = (o.as_mut_ptr(), vb.as_ptr(), win.as_ptr());
        let scale = vdupq_n_f32(1.0 / 32768.0);
        let mut j = 0;
        while j < b {
            let (mut a0, mut a1) = (vdupq_n_f32(0.0), vdupq_n_f32(0.0));
            for i in 0..5 {
                let (va, wa) = (v.add(4 * b * i + j), w.add(2 * b * i + j));
                let (vc, wc) = (v.add(4 * b * i + 3 * b + j), w.add(2 * b * i + b + j));
                // Separate multiply and add (never vfmaq): the scalar rounds twice.
                a0 = vaddq_f32(a0, vmulq_f32(vld1q_f32(va), vld1q_f32(wa)));
                a1 = vaddq_f32(a1, vmulq_f32(vld1q_f32(va.add(4)), vld1q_f32(wa.add(4))));
                a0 = vaddq_f32(a0, vmulq_f32(vld1q_f32(vc), vld1q_f32(wc)));
                a1 = vaddq_f32(a1, vmulq_f32(vld1q_f32(vc.add(4)), vld1q_f32(wc.add(4))));
            }
            vst1q_f32(op.add(j), vmulq_f32(a0, scale));
            vst1q_f32(op.add(j + 4), vmulq_f32(a1, scale));
            j += 8;
        }
    }
}
