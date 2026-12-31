// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     The AArch64 NEON twin of the SBR QMF synthesis window,
//!     processing eight output columns at a time with the processor's 128-bit vector instructions.
//!     NEON is part of the AArch64 architecture,
//!     so no runtime feature check is needed.
//! Why:
//!     Android phones and Apple Silicon run AArch64,
//!     and the window step is the hottest part of synthesis;
//!     the NEON twin keeps the same per-column multiply and add order as the scalar
//!     oracle so its output stays bit-identical.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Built in to Rust's std::arch::aarch64 module; no Node module provides NEON intrinsics.
//! ```
#![cfg(all(feature = "simd", target_arch = "aarch64"))]

/// What:
///     `std::arch::aarch64::*` imports the AArch64 NEON intrinsics and vector types:
///     `vld1q_f32` loads four floats,
///     `vmulq_f32` multiplies four lanes,
///     `vaddq_f32` adds them,
///     `vdupq_n_f32` broadcasts one float and `vst1q_f32` stores four floats.
/// Why:
///     The synthesis window calls these instructions in a loop;
///     a glob import brings them all in without one `use` per intrinsic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in to Rust's std::arch::aarch64 module.
/// ```
use std::arch::aarch64::*;

/// What:
///     `qmf_window_neon` is the NEON twin of `qmf_window`:
///     for each group of eight output columns it holds two four-lane accumulators `a0` and `a1`,
///     adds the ten products of the window sum with separate multiply and add,
///     and scales them by `1/32768` at the end.
/// Why:
///     Eight columns of the ten-term window sum are computed in registers without reloading the output;
///     separate multiply and add (never `vfmaq`,
///     the fused multiply-add) keeps each rounding step the same as the scalar code,
///     so results are bit-identical.
///     A worked example:
///     for `bands = 64`,
///     `a0` accumulates columns `j..j+4` and `a1` columns `j+4..j+8`;
///     the five block pairs at FIFO offsets `4b*i + j` and `4b*i + 3b + j` line up with
///     the window blocks at `2b*i` and `2b*i + b`.
///
/// # Safety
///     `o.len()` must be a multiple of 8,
///     `vb.len()` at least `20 * o.len()`, and `win.len()` at least `10 * o.len()`;
///     NEON is baseline on AArch64, so no feature check is needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function qmfWindowNeon(o: Float32Array, vb: Float32Array, win: Float32Array): void { /* 8 in two regs */ }
/// ```
#[cfg(all(feature = "simd", target_arch = "aarch64"))]
pub(super) unsafe fn qmf_window_neon(
    o: &mut [f32],
    vb: &[f32],
    win: &[f32],
) {
    // What:     `unsafe { ... }` permits the NEON intrinsic calls under the caller's length promise.
    // Why:      The loads and stores go through raw pointers; the SAFETY line records the bounds
    //           argument.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // raw vector operations
    // ```
    // SAFETY: the caller meets this function's # Safety contract: NEON is
    // baseline on aarch64 and every pointer offset stays within the listed slices.
    unsafe {
        // What:     `b` is the output width, `op`, `v`, `w` are raw float pointers to the output,
        //           FIFO and window arrays, and `scale` is four copies of `1.0 / 32768.0`.
        // Why:      The scale and bases are set up once for the whole window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const b = o.length, [op, v, w] = [o.data, vb.data, win.data];
        // const scale = vdupq_n_f32(1.0 / 32768.0);
        // ```
        let b = o.len();
        let (op, v, w) = (o.as_mut_ptr(), vb.as_ptr(), win.as_ptr());
        let scale = vdupq_n_f32(1.0 / 32768.0);
        // What:     `j` starts at 0 and steps by 8 over the output columns.
        // Why:      Each trip writes eight output samples through two four-lane stores.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let j = 0;
        // ```
        let mut j = 0;
        // What:     `while j < b` loops over the eight-column groups; `b` is a multiple of 8.
        // Why:      The dispatch checks divisibility before calling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (j < b) {
        // ```
        while j < b {
            // What:     `a0` and `a1` are two four-lane zero accumulators for columns `j..j+4` and
            //           `j+4..j+8`.
            // Why:      Keeping the columns in registers avoids reloading the output per term.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let a0 = vdupq_n_f32(0), a1 = vdupq_n_f32(0);
            // ```
            let (mut a0, mut a1) = (vdupq_n_f32(0.0), vdupq_n_f32(0.0));
            // What:     `for i in 0..5` walks the five block pairs; for each, `va`/`wa` and `vc`/`wc`
            //           are the pointer offsets of the first and second block and their weights.
            //           `vld1q_f32` loads four floats, `vmulq_f32` multiplies lane by lane, and
            //           `vaddq_f32` adds into the accumulators.
            // Why:      The comment records that separate multiply and add (never `vfmaq`) keeps the
            //           scalar's two-rounding behaviour.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let i = 0; i < 5; i++) {
            //   const va = v + 4 * b * i + j, wa = w + 2 * b * i + j;
            //   const vc = v + 4 * b * i + 3 * b + j, wc = w + 2 * b * i + b + j;
            //   a0 = add(a0, mul(load4(va), load4(wa)));
            //   a1 = add(a1, mul(load4(va + 4), load4(wa + 4)));
            //   a0 = add(a0, mul(load4(vc), load4(wc)));
            //   a1 = add(a1, mul(load4(vc + 4), load4(wc + 4)));
            // }
            // ```
            for i in 0..5 {
                let (va, wa) = (v.add(4 * b * i + j), w.add(2 * b * i + j));
                let (vc, wc) = (v.add(4 * b * i + 3 * b + j), w.add(2 * b * i + b + j));
                // Separate multiply and add (never vfmaq): the scalar rounds twice.
                a0 = vaddq_f32(a0, vmulq_f32(vld1q_f32(va), vld1q_f32(wa)));
                a1 = vaddq_f32(a1, vmulq_f32(vld1q_f32(va.add(4)), vld1q_f32(wa.add(4))));
                a0 = vaddq_f32(a0, vmulq_f32(vld1q_f32(vc), vld1q_f32(wc)));
                a1 = vaddq_f32(a1, vmulq_f32(vld1q_f32(vc.add(4)), vld1q_f32(wc.add(4))));
            }
            // What:     the two stores write `a0 * scale` to `o[j..j+4]` and `a1 * scale` to
            //           `o[j+4..j+8]`; `j += 8` advances to the next group.
            // Why:      The scale is applied once at the end.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // vst1q_f32(op + j, vmulq_f32(a0, scale));
            // vst1q_f32(op + j + 4, vmulq_f32(a1, scale));
            // j += 8;
            // ```
            vst1q_f32(op.add(j), vmulq_f32(a0, scale));
            vst1q_f32(op.add(j + 4), vmulq_f32(a1, scale));
            j += 8;
        }
    }
}
