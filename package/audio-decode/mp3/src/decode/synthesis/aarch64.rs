//! What:
//!     The AArch64 NEON twins of the synthesis filter bank's matrixing and window sums.
//!     NEON registers hold four 32-bit floats,
//!     so each function here processes four lanes of work with the processor's vector instructions.
//! Why:
//!     Android phones and Apple silicon run AArch64 where NEON is part of the
//!     architecture and needs no run-time feature check;
//!     every function keeps the scalar products and addition order and never uses a fused multiply-add,
//!     so its output is bit-identical to the scalar arithmetic the tests check against.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Built in to Rust's std::arch::aarch64 module; no Node module exposes NEON
//! // intrinsics to ordinary TypeScript.
//! ```

/// What:
///     `MaybeUninit` is Rust's wrapper for storage with room for an `f32` that may not hold a value yet.
///     Its siblings `f32` (always initialised) and `Option<f32>` (a value or
///     nothing) differ in that writing through `MaybeUninit` does not drop an old
///     value and the compiler trusts the writer to fill every slot.
/// Why:
///     The window kernels write 32 or 64 output samples straight into the decoder's output buffer,
///     which was never zeroed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Nothing to import: a Float32Array always holds numbers.
/// ```
use std::mem::MaybeUninit;

/// What:
///     The frame layout constants:
///     `GRANULE_LINES` is 576 samples in a granule and `SUBBAND_LINES` is 18 passes per granule.
///     Their siblings are other integer types (`u32`,
///     `i32`);
///     array lengths need `usize` constants,
///     so these are that type.
/// Why:
///     This file's matrixing and window functions index the 576-sample granule and its 18 passes by these names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GRANULE_LINES, SUBBAND_LINES } from "../../frame.ts";
/// ```
use crate::frame::{
    GRANULE_LINES,
    SUBBAND_LINES,
};

/// What:
///     `half_dct_t` is the scalar module's transposed cosine table `ct[k][m] = cos(m * (2k + 1) * pi / 64)`;
///     each of its 16 rows holds the 32 output weights for one fold pair.
/// Why:
///     The NEON matrixing keeps `m` as the lane and accumulates over `k`,
///     so for each fold pair it loads four contiguous groups of four cosine weights.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { halfDctT } from "./scalar.ts";
/// ```
use super::scalar::half_dct_t;

/// What:
///     `matrixing4_neon` runs the cosine matrixing for four consecutive passes
///     `v` to `v + 4` at once and writes each pass's 32 sums `G[m]` into `g[pass][m]`.
///     Here the four vector lanes are the four passes,
///     not four outputs:
///     each lane holds one pass's sample of a subband,
///     and each cosine is loaded once and multiplied across all four passes.
/// Why:
///     `time` is subband-major,
///     so a pass group's samples of one subband are four contiguous floats (one load replaces four strided gathers);
///     every `G[m]` of every pass still adds its 16 terms in the original `k` order with separate multiply and add,
///     so the result is bit-identical to `matrixing_fast` (pinned by `matrixing4_matches_scalar`).
///
/// # Safety
///     NEON is baseline on AArch64;
///     the code asserts `v + 4 <= SUBBAND_LINES`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matrixing4Neon(time: Float32Array, v: number, g: Float32Array[]): void { /* 4 passes x 32 sums */ }
/// ```
#[cfg(target_arch = "aarch64")]
pub(super) unsafe fn matrixing4_neon(
    time: &[f32; GRANULE_LINES],
    v: usize,
    g: &mut [[f32; 32]; 4],
) {
    /// What:
    ///     `use std::arch::aarch64::*;` brings the AArch64 NEON intrinsics and vector types into scope:
    ///     `vld1q_f32` loads four floats,
    ///     `vaddq_f32`/`vsubq_f32` add and subtract four lanes,
    ///     `vmulq_laneq_f32` multiplies four lanes by one lane of another vector,
    ///     and `vst4q_f32` stores four vectors interleaved.
    /// Why:
    ///     The star import names every intrinsic directly in the bodies;
    ///     these names exist only on AArch64,
    ///     which this child module is gated on.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in to Rust's std::arch::aarch64 module.
    /// ```
    use std::arch::aarch64::*;
    // What:
    //     `assert!(v + 4 <= SUBBAND_LINES)` checks that the four-pass group fits
    //     inside the 18 passes of the granule.
    // Why:
    //     The loads below read `time[(31 - k) * 18 + v .. + 4]`, whose last index
    //     is 575 only when `v <= 14`;
    //     the assertion both panics on a bad caller and proves the bounds to the
    //     optimizer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!(v + 4 <= 18)) throw new Error("pass group out of range");
    // ```
    assert!(v + 4 <= SUBBAND_LINES);
    // What:
    //     `ct` borrows the 16-by-32 transposed cosine table.
    // Why:
    //     The loop below reads each fold pair's 32 output weights as two halves of
    //     16, four vectors per half.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ct = halfDctT();
    // ```
    let ct = half_dct_t();
    // What:
    //     `half` runs 0 and 1, selecting the first 16 and second 16 outputs `m`
    //     of the 32 sums.
    // Why:
    //     Sixteen accumulators fill the register set comfortably,
    //     so the 32 outputs are computed as two halves of 16.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let half = 0; half < 2; half++) { ... }
    // ```
    for half in 0..2 {
        // What:
        //     `acc` is 16 four-lane accumulators, each holding one output `G[m]`
        //     across the four passes, all starting at positive zero.
        // Why:
        //     Each output accumulates its 16 terms in `k` order in its own vector
        //     lane while the 16 accumulators stay in registers;
        //     starting at `+0.0` matches the scalar sum on signed zeros.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const acc = Array.from({ length: 16 }, () => vdupq_n_f32(0));
        // ```
        // SAFETY: a register constant.
        #[allow(unused_unsafe)]
        let mut acc = [unsafe { vdupq_n_f32(0.0) }; 16];
        // What:
        //     `for (k, row) in ct.iter().enumerate()` walks the 16 fold pairs with
        //     their row of 32 cosine weights.
        // Why:
        //     `row` is this pair's cosine row, and `k` picks the two time slices
        //     `k` and `31 - k` every pass group reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let k = 0; k < 16; k++) { const row = ct[k]; ... }
        // ```
        for (k, row) in ct.iter().enumerate() {
            // What:
            //     The `unsafe` block loads four passes' samples of subbands `k` and
            //     `31 - k`, forms their vector sum `plus` and difference `minus`,
            //     then for each group `q` of four outputs loads four cosines `c` and
            //     updates accumulators `r[0..4]`:
            //     even lanes `m` multiply `plus`, odd lanes `minus`, each lane-wise
            //     and with separate multiply and add.
            // Why:
            //     One load gives four passes because `time` is subband-major;
            //     the cosines are broadcast across the four pass lanes by
            //     `vmulq_laneq_f32`, so every pass multiplies the same weight;
            //     `0xAA` is not needed here because output `m`'s parity picks the
            //     source: the four values of each group alternate plus minus plus
            //     minus starting at an even `m`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const a = load4(time, k * 18 + v), b = load4(time, (31 - k) * 18 + v);
            // const plus = add4(a, b), minus = sub4(a, b);
            // for (let q = 0; q < 4; q++) {
            //   const c = load4(row, half * 16 + q * 4);
            //   r[0] = add4(r[0], mulLane(plus, c, 0));
            //   r[1] = add4(r[1], mulLane(minus, c, 1));
            //   r[2] = add4(r[2], mulLane(plus, c, 2));
            //   r[3] = add4(r[3], mulLane(minus, c, 3));
            // }
            // ```
            // SAFETY: `k * 18 + v + 4 <= 31 * 18 + 18 = 576` by the assert above,
            // and `half * 16 + 16 <= 32`.
            unsafe {
                let a = vld1q_f32(time.as_ptr().add(k * SUBBAND_LINES + v));
                let b = vld1q_f32(time.as_ptr().add((31 - k) * SUBBAND_LINES + v));
                let (plus, minus) = (vaddq_f32(a, b), vsubq_f32(a, b));
                for q in 0..4 {
                    let c = vld1q_f32(row.as_ptr().add(half * 16 + q * 4));
                    let r = &mut acc[q * 4..q * 4 + 4];
                    r[0] = vaddq_f32(r[0], vmulq_laneq_f32::<0>(plus, c));
                    r[1] = vaddq_f32(r[1], vmulq_laneq_f32::<1>(minus, c));
                    r[2] = vaddq_f32(r[2], vmulq_laneq_f32::<2>(plus, c));
                    r[3] = vaddq_f32(r[3], vmulq_laneq_f32::<3>(minus, c));
                }
            }
        }
        // What:
        //     For each group `q` of four outputs, transpose the four accumulators
        //     (which hold four passes each) into four pass rows and store
        //     `g[pass][m..m + 4]`.
        // Why:
        //     The accumulators are pass-lane vectors for four neighbouring `m`;
        //     the caller wants pass-major rows of 32 sums,
        //     so `vst4q_f32` interleaves the four vectors into a 16-float block
        //     where each pass's four weights sit together.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let q = 0; q < 4; q++) {
        //   const block = interleave4(acc[q * 4], acc[q * 4 + 1], acc[q * 4 + 2], acc[q * 4 + 3]);
        //   for (let pass = 0; pass < 4; pass++) g[pass].set(block.slice(pass * 4, pass * 4 + 4), half * 16 + q * 4);
        // }
        // ```
        for q in 0..4 {
            // What:
            //     `block` is a 16-float scratch array receiving the interleaved
            //     four vectors.
            // Why:
            //     `vst4q_f32` writes 16 floats in one instruction;
            //     the small copy below moves four per pass into `g`, where each row
            //     is contiguous.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const block = new Float32Array(16);
            // ```
            let mut block = [0f32; 16];
            // SAFETY: `block` holds the four interleaved four-lane vectors.
            unsafe {
                vst4q_f32(
                    block.as_mut_ptr(),
                    float32x4x4_t(acc[q * 4], acc[q * 4 + 1], acc[q * 4 + 2], acc[q * 4 + 3]),
                );
            }
            // What:
            //     For each of the four passes, copy its four consecutive weights
            //     from `block` into `g[pass]` at `m = half * 16 + q * 4`.
            // Why:
            //     This writes the pass-major layout `g[pass][m]` the rest of the
            //     filterbank expects.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let pass = 0; pass < 4; pass++)
            //   g[pass].set(block.subarray(pass * 4, pass * 4 + 4), half * 16 + q * 4);
            // ```
            for (pass, row) in g.iter_mut().enumerate() {
                let m = half * 16 + q * 4;
                row[m..m + 4].copy_from_slice(&block[pass * 4..pass * 4 + 4]);
            }
        }
    }
}

/// What:
///     `expand_g_neon` is `expand_g` written with NEON vector stores straight into the 64-value FIFO slot:
///     `V[0..16]` copies `G[16..32]`,
///     `V[16]` is positive zero,
///     `V[17..48]` is `-G[31]` down to `-G[1]`,
///     and `V[48..64]` is `-G[0..16]`.
/// Why:
///     The windowing reads the slot back as vectors immediately;
///     a vector load cannot be forwarded from four separate scalar stores in the store buffer,
///     so writing four-lane vectors here saves the stall.
///     Signs flip exactly and `V[16]` is `+0.0`,
///     so the result is bit-identical to the scalar `expand_g`.
///
/// # Safety
///     NEON is baseline on AArch64;
///     all accesses below stay inside the fixed 32- and 64-float arrays.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function expandGNeon(g: Float32Array, slot: Float32Array): void { /* same as expandG, vector stores */ }
/// ```
#[cfg(target_arch = "aarch64")]
pub(super) unsafe fn expand_g_neon(
    g: &[f32; 32],
    slot: &mut [f32; 64],
) {
    /// What:
    ///     `use std::arch::aarch64::*;` brings the NEON load,
    ///     store,
    ///     negate and shuffle intrinsics into scope.
    /// Why:
    ///     The function is pure register shuffling between `g` and `slot`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in to Rust's std::arch::aarch64 module.
    /// ```
    use std::arch::aarch64::*;
    // What:
    //     The `unsafe` block fills `slot` in two phases:
    //     first four copies of `g[16..32]` into `slot[0..16]` and four negated
    //     copies of `g[0..16]` into `slot[48..64]`,
    //     then eight reversed negated runs into `slot[16..48]` with the zero of
    //     `V[16]` patched into the first lane.
    // Why:
    //     This is the scalar `expand_g` map grouped into four-lane vector stores;
    //     every offset is a four-float run inside `g` (32) or `slot` (64).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let t = 0; t < 4; t++) {
    //   slot[t * 4..] = load4(g, 16 + t * 4);
    //   slot[48 + t * 4..] = neg(load4(g, t * 4));
    // }
    // // reversed negated middle runs (below)
    // ```
    // SAFETY: every offset below is a four-float run inside `g` (32) or `slot` (64).
    unsafe {
        let (gp, sp) = (g.as_ptr(), slot.as_mut_ptr());
        for t in 0..4 {
            let x = vld1q_f32(gp.add(t * 4));
            vst1q_f32(sp.add(t * 4), vld1q_f32(gp.add(16 + t * 4)));
            vst1q_f32(sp.add(48 + t * 4), vnegq_f32(x));
        }
        // What:
        //     `rev(at)` loads four floats of `g` at `at` and reverses their order
        //     within the vector with `vrev64q_f32` and `vextq_f32::<2>`.
        // Why:
        //     The middle of `V` walks `G` backwards;
        //     reversing a loaded four-float group gives the descending order without
        //     extra scalar loads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rev = (at: number) => reverse4(load4(g, at));
        // ```
        let rev = |at: usize| {
            let x = vrev64q_f32(vld1q_f32(gp.add(at)));
            return vextq_f32::<2>(x, x);
        };
        // What:
        //     `before` holds the previous reversed group, starting as four zeros,
        //     so each step can shift one previous lane into the new vector.
        // Why:
        //     The descending runs cross group boundaries: each store needs the last
        //     lane of the previous group plus the first three reversed lanes of the
        //     current one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let before = vdupq_n_f32(0);
        // ```
        let mut before = vdupq_n_f32(0.0);
        // What:
        //     `t` walks the eight four-lane groups filling `slot[16..48]`:
        //     `now` is the next reversed group at `28 - 4 * t`,
        //     `v` combines `before`'s top lane with `now`'s first three lanes and
        //     negates them,
        //     `t == 0` patches the first lane to `+0.0` (the zero of `V[16]`), and
        //     the store writes four floats.
        // Why:
        //     Every middle value of `V` is the negation of a reversed `G` entry;
        //     `+0.0` must be a positive zero bit pattern, not `-0.0`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let t = 0; t < 8; t++) {
        //   const now = rev(28 - 4 * t);
        //   let v = neg(shiftInTop(before, now));
        //   if (t === 0) v[0] = 0.0;
        //   st1q(slot, 16 + 4 * t, v);
        //   before = now;
        // }
        // ```
        for t in 0..8 {
            let now = rev(28 - 4 * t);
            let mut v = vnegq_f32(vextq_f32::<3>(before, now));
            if t == 0 {
                v = vsetq_lane_f32::<0>(0.0, v);
            }
            vst1q_f32(sp.add(16 + 4 * t), v);
            before = now;
        }
    }
}

/// What:
///     `matrixing1_neon` is the one-pass NEON matrixing:
///     it computes the 32 sums `G[m]` of a single pass `v` into `g[m]`.
///     Here the lane is output `m`,
///     not the pass:
///     four lanes take `[plus, minus, plus, minus]` of fold pair `k`,
///     multiplied by the four cosine weights for that group.
/// Why:
///     The four-pass kernel handles passes in groups of four,
///     which leaves the last two passes of the 18-pass granule;
///     this kernel handles one pass and produces the same bits as `matrixing_fast`,
///     because every `G[m]` sums its 16 terms in `k` order with separate multiply and add.
///
/// # Safety
///     NEON is baseline on AArch64;
///     the code asserts `v < SUBBAND_LINES`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matrixing1Neon(time: Float32Array, v: number, g: Float32Array): void;
/// ```
#[cfg(target_arch = "aarch64")]
pub(super) unsafe fn matrixing1_neon(
    time: &[f32; GRANULE_LINES],
    v: usize,
    g: &mut [f32; 32],
) {
    /// What:
    ///     `use std::arch::aarch64::*;` brings the NEON intrinsics into scope again,
    ///     for one pass's loads,
    ///     multiply-adds and stores.
    /// Why:
    ///     The function's inner loop is four-lane arithmetic without any memory shuffles between outputs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in to Rust's std::arch::aarch64 module.
    /// ```
    use std::arch::aarch64::*;
    // What:
    //     `assert!(v < SUBBAND_LINES)` checks the pass index is inside the 18
    //     passes.
    // Why:
    //     `time[(31 - k) * 18 + v]` must stay inside the 576 samples;
    //     the assertion panics early and proves the bound to the optimizer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!(v < 18)) throw new Error("pass out of range");
    // ```
    assert!(v < SUBBAND_LINES);
    // What:
    //     `ct` borrows the transposed cosine table.
    // Why:
    //     Each group `q` loads four contiguous output weights from one row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ct = halfDctT();
    // ```
    let ct = half_dct_t();
    // What:
    //     `acc` is eight four-lane accumulators covering the 32 outputs `G[m]`,
    //     all starting at positive zero.
    // Why:
    //     Eight vectors of four lanes hold 32 outputs independently;
    //     starting at `+0.0` matches the scalar accumulator on signed zeros.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const acc = Array.from({ length: 8 }, () => vdupq_n_f32(0));
    // ```
    // SAFETY: a register constant.
    #[allow(unused_unsafe)]
    let mut acc = [unsafe { vdupq_n_f32(0.0) }; 8];
    // What:
    //     `k` walks the 16 fold pairs; for each, read the scalar band samples
    //     `a = time[k * 18 + v]` and `b = time[(31 - k) * 18 + v]`,
    //     build `pm = [a + b, a - b, a + b, a - b]`,
    //     and update each of the eight four-lane accumulators with one cosine
    //     vector `c` and one multiply-add.
    // Why:
    //     Outputs in a group of four alternate even, odd, even, odd,
    //     so the lane pattern `[plus, minus, plus, minus]` selects the fold source;
    //     separate multiply and add keep the rounding identical to the scalar
    //     kernel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let k = 0; k < 16; k++) {
    //   const a = time[k * 18 + v], b = time[(31 - k) * 18 + v];
    //   const src = [a + b, a - b, a + b, a - b];
    //   for (let q = 0; q < 8; q++) acc[q] = add4(acc[q], mul4(load4(ct[k], q * 4), src));
    // }
    // ```
    for k in 0..16 {
        let (a, b) = (
            time[k * SUBBAND_LINES + v],
            time[(31 - k) * SUBBAND_LINES + v],
        );
        let pm = [a + b, a - b, a + b, a - b];
        // SAFETY: `pm` is four floats; `ct[k]` is 32 and `q * 4 + 4 <= 32`.
        unsafe {
            let src = vld1q_f32(pm.as_ptr());
            for (q, accq) in acc.iter_mut().enumerate() {
                *accq = vaddq_f32(*accq, vmulq_f32(vld1q_f32(ct[k].as_ptr().add(q * 4)), src));
            }
        }
    }
    // What:
    //     Store the eight accumulators to `g` at offsets `q * 4`, writing all 32
    //     sums.
    // Why:
    //     The outputs were held in registers for the whole 16-pair sum;
    //     one four-float store per group writes them to the caller's array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let q = 0; q < 8; q++) store4(g, q * 4, acc[q]);
    // ```
    for (q, accq) in acc.iter().enumerate() {
        // SAFETY: `q * 4 + 4 <= 32`.
        unsafe { vst1q_f32(g.as_mut_ptr().add(q * 4), *accq) };
    }
}

/// What:
///     `window_neon` is the NEON twin of `window_avx`:
///     it computes one block of 32 windowed outputs from the history `fifo`,
///     the window weights `d` and the ring head `start`,
///     four outputs per lane with eight accumulators.
///     Each output sums its 16 taps in the original order (i ascending,
///     the `a` term before the `b` term) with separate `vmulq` and `vaddq`,
///     so it is bit-identical to the scalar oracle (pinned by `window_simd_matches_scalar`).
/// Why:
///     The window sum is the busiest part of decoding,
///     and four-lane NEON keeps eight outputs' accumulators in registers across the whole 16-tap sum.
///
/// # Safety
///     NEON is baseline on AArch64;
///     all memory bounds are established inside (fixed-size arrays, and the ring
///     head is masked to a multiple of 64).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function windowNeon(fifo: Float32Array, d: Float32Array, start: number, out: Float32Array): void;
/// ```
#[cfg(target_arch = "aarch64")]
pub(super) unsafe fn window_neon(
    fifo: &[f32; 1024],
    d: &[f32; 512],
    start: usize,
    out: &mut [MaybeUninit<f32>; 32],
) {
    /// What:
    ///     `use std::arch::aarch64::*;` brings the NEON loads,
    ///     multiply-adds and stores into scope for the one-channel window.
    /// Why:
    ///     The body is an inner loop of loads and multiply-adds over eight accumulator vectors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in to Rust's std::arch::aarch64 module.
    /// ```
    use std::arch::aarch64::*;
    // What:
    //     `head` masks `start` to a multiple of 64.
    // Why:
    //     Callers pass a multiple of 64;
    //     masking makes the span bounds hold for any argument so the kernel's
    //     soundness is local (one `and`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const head = start & ~63;
    // ```
    // See `window_avx`: masking makes the spans' bounds independent of the caller.
    let head = start & !63;
    // What:
    //     `acc` is eight four-lane accumulators covering the 32 outputs, all
    //     starting at positive zero.
    // Why:
    //     Each output keeps its own lane and running sum;
    //     the start matches the scalar `out.fill(0.0)` on signed zeros.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const acc = Array.from({ length: 8 }, () => vdupq_n_f32(0));
    // ```
    // SAFETY: a register constant -- no memory access; the ISA is this fn's contract. Redundant from Rust 1.86 (safe target-feature calls), required at the crate's MSRV (1.85).
    #[allow(unused_unsafe)]
    let mut acc = [unsafe { vdupq_n_f32(0.0) }; 8];
    // What:
    //     `i` walks the 8 tap pairs (16 taps) that feed the 32 outputs.
    // Why:
    //     Each `i` fixes the two history offsets and the two window rows for all 32
    //     outputs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < 8; i++) { ... }
    // ```
    for i in 0..8 {
        // What:
        //     `a = (head + i * 128) & 0x3C0` (960) and
        //     `b = (head + i * 128 + 96) & 1023` are the two circular history
        //     offsets for this pair;
        //     the narrower `a` mask is the identity for the 64-aligned first offset
        //     and proves `a <= 960`, while `b` adds 96 (32 mod 64) and needs the
        //     full mask.
        // Why:
        //     Both 32-float spans stay inside the 1,024-float history;
        //     narrowing `b`'s mask too was tried and destroyed signal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const a = (head + i * 128) & 0x3c0;
        // const b = (head + i * 128 + 96) & 1023;
        // ```
        let a = (head + i * 128) & 0x3C0; // 960
        let b = (head + i * 128 + 96) & 1023;
        // What:
        //     `acc.iter_mut().enumerate()` walks the eight accumulators with index
        //     `v` (outputs `4v..4v + 4`).
        // Why:
        //     Each accumulator loads its own four history and window floats for this
        //     tap pair and adds the two products.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let v = 0; v < 8; v++) { ... }
        // ```
        for (v, accv) in acc.iter_mut().enumerate() {
            // What:
            //     The `unsafe` block loads and multiplies four lanes at a time:
            //     `fa` from `fifo[a + v * 4]`, `da` from `d[i * 64 + v * 4]`,
            //     then `fb` and `db` from the `b` offsets,
            //     each multiplied and added into `accv` with separate operations.
            // Why:
            //     The `a` product comes before the `b` product to match the scalar
            //     addition order, and separate multiply and add avoid FMA's single
            //     rounding.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // acc[v] = add4(acc[v], mul4(load4(fifo, a + v * 4), load4(d, i * 64 + v * 4)));
            // acc[v] = add4(acc[v], mul4(load4(fifo, b + v * 4), load4(d, i * 64 + 32 + v * 4)));
            // ```
            // SAFETY: `head` is masked to a multiple of 64 above, so `a <= 960` and `b <= 992`: both 32-float spans (`+ v * 4 + 4 <= + 32`) end inside `fifo` (1024). `d` offsets reach `7 * 64 + 32 + 28 + 4 = 512`, its length.
            unsafe {
                let fa = vld1q_f32(fifo.as_ptr().add(a + v * 4));
                let da = vld1q_f32(d.as_ptr().add(i * 64 + v * 4));
                *accv = vaddq_f32(*accv, vmulq_f32(fa, da));
                let fb = vld1q_f32(fifo.as_ptr().add(b + v * 4));
                let db = vld1q_f32(d.as_ptr().add(i * 64 + 32 + v * 4));
                *accv = vaddq_f32(*accv, vmulq_f32(fb, db));
            }
        }
    }
    // What:
    //     The final loop stores the eight accumulators to `out` at `v * 4`,
    //     writing all 32 samples.
    // Why:
    //     The sums stayed in registers; four-float stores initialise the
    //     uninitialised output block.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let v = 0; v < 8; v++) store4(out, v * 4, acc[v]);
    // ```
    for (v, accv) in acc.iter().enumerate() {
        // SAFETY: `out` holds 32 f32 slots; `v * 4 + 4 <= 32` for `v < 8`.
        unsafe { vst1q_f32(out.as_mut_ptr().cast::<f32>().add(v * 4), *accv) };
    }
}

/// What:
///     `window2_neon` is the two-channel NEON window:
///     it computes both channels' 32 outputs from their histories and the shared
///     window rows and writes them interleaved (`out[2 * j + ch]`).
///     Each output sums the same products in the same order as `window_neon`;
///     the window rows are loaded once for both channels and `vst2q_f32` stores each pair of vectors interleaved.
/// Why:
///     A stereo granule windows both channels at once;
///     sharing the window loads halves that memory traffic and the interleaving
///     store writes the stereo pairs in one instruction.
///
/// # Safety
///     NEON is baseline on AArch64;
///     the ring head is masked inside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function window2Neon(f0: Float32Array, f1: Float32Array, d: Float32Array, start: number, out: Float32Array): void;
/// ```
#[cfg(target_arch = "aarch64")]
pub(super) unsafe fn window2_neon(
    f0: &[f32; 1024],
    f1: &[f32; 1024],
    d: &[f32; 512],
    start: usize,
    out: &mut [MaybeUninit<f32>; 64],
) {
    /// What:
    ///     `use std::arch::aarch64::*;` brings the NEON intrinsics into scope for
    ///     the two-channel window and its interleaving store.
    /// Why:
    ///     The function loads both channels and stores with `vst2q_f32`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in to Rust's std::arch::aarch64 module.
    /// ```
    use std::arch::aarch64::*;
    // What:
    //     `head` masks `start` to a multiple of 64, making the bounds local as in
    //     `window_neon`.
    // Why:
    //     Same bound argument as `window_neon`: every 32-float span stays inside
    //     its history.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const head = start & ~63;
    // ```
    let head = start & !63;
    // What:
    //     `half` runs 0 and 1, selecting outputs 0..16 and 16..32 of the block.
    // Why:
    //     Each half needs eight accumulators (four for each channel);
    //     computing 16 outputs per trip keeps those eight registers live.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let half = 0; half < 2; half++) { ... }
    // ```
    for half in 0..2 {
        // What:
        //     `z` is four positive zeros and `l`, `r` are four accumulator vectors
        //     for the left and right channels of this half, all starting at `z`.
        // Why:
        //     Starting at `+0.0` matches the scalar sum on signed zeros;
        //     the allow mirrors the scalar zero-vector construction for the crate's
        //     minimum Rust version.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const z = vdupq_n_f32(0), l = [z, z, z, z], r = [z, z, z, z];
        // ```
        // SAFETY: a register constant.
        #[allow(unused_unsafe)]
        let z = unsafe { vdupq_n_f32(0.0) };
        let (mut l, mut r) = ([z; 4], [z; 4]);
        // What:
        //     `i` walks the 8 tap pairs; for each, both channels' four output
        //     groups `q` add their `a` and `b` products.
        // Why:
        //     The window rows `da` and `db` are loaded once per group and used for
        //     both `f0` and `f1`, while each channel's additions stay in the scalar
        //     order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 0; i < 8; i++) {
        //   const a = (head + i * 128) & 0x3c0, b = (head + i * 128 + 96) & 1023;
        //   for (let q = 0; q < 4; q++) {
        //     const v = half * 16 + q * 4;
        //     const da = load4(d, i * 64 + v), db = load4(d, i * 64 + 32 + v);
        //     l[q] = add4(l[q], mul4(load4(f0, a + v), da));
        //     r[q] = add4(r[q], mul4(load4(f1, a + v), da));
        //     l[q] = add4(l[q], mul4(load4(f0, b + v), db));
        //     r[q] = add4(r[q], mul4(load4(f1, b + v), db));
        //   }
        // }
        // ```
        for i in 0..8 {
            // What:
            //     `a` and `b` are this tap pair's circular history offsets with the
            //     same mask asymmetry as `window_neon`.
            // Why:
            //     They keep the four-float spans inside the 1,024-float histories.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const a = (head + i * 128) & 0x3c0;
            // const b = (head + i * 128 + 96) & 1023;
            // ```
            let a = (head + i * 128) & 0x3C0;
            let b = (head + i * 128 + 96) & 1023;
            // What:
            //     For each of the four output groups `q` in this half, add the `a`
            //     product and then the `b` product for both channels.
            // Why:
            //     `da`/`db` are shared loads for the two channels and the `a` term
            //     stays before the `b` term in each sum.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let q = 0; q < 4; q++) { ... }
            // ```
            for q in 0..4 {
                let v = half * 16 + q * 4;
                // What:
                //     The `unsafe` block loads four window weights `da`/`db`, then
                //     four history values per channel at `a + v` and `b + v`,
                //     multiplying and adding each pair separately into `l[q]` and
                //     `r[q]`.
                // Why:
                //     This is the same arithmetic and order as `window_neon` for
                //     each channel with the window loads shared.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const da = load4(d, i * 64 + v), db = load4(d, i * 64 + 32 + v);
                // l[q] = add4(l[q], mul4(load4(f0, a + v), da));
                // r[q] = add4(r[q], mul4(load4(f1, a + v), da));
                // l[q] = add4(l[q], mul4(load4(f0, b + v), db));
                // r[q] = add4(r[q], mul4(load4(f1, b + v), db));
                // ```
                // SAFETY: as in `window_neon`: `a <= 960` and `b <= 992` with
                // `v + 4 <= 32`, and the `d` offsets end by 512.
                unsafe {
                    let da = vld1q_f32(d.as_ptr().add(i * 64 + v));
                    let db = vld1q_f32(d.as_ptr().add(i * 64 + 32 + v));
                    l[q] = vaddq_f32(l[q], vmulq_f32(vld1q_f32(f0.as_ptr().add(a + v)), da));
                    r[q] = vaddq_f32(r[q], vmulq_f32(vld1q_f32(f1.as_ptr().add(a + v)), da));
                    l[q] = vaddq_f32(l[q], vmulq_f32(vld1q_f32(f0.as_ptr().add(b + v)), db));
                    r[q] = vaddq_f32(r[q], vmulq_f32(vld1q_f32(f1.as_ptr().add(b + v)), db));
                }
            }
        }
        // What:
        //     Store each output group `q` interleaved: `vst2q_f32` writes
        //     `float32x4x2_t(l[q], r[q])` as `[l, r, l, r, l, r, l, r]` at
        //     `out[2 * (half * 16 + q * 4)]`.
        // Why:
        //     The stereo decoder's PCM pairs each left sample with its right
        //     neighbour;
        //     one store writes eight interleaved floats per four outputs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let q = 0; q < 4; q++) {
        //   const at = 2 * (half * 16 + q * 4);
        //   storeInterleaved2(out, at, l[q], r[q]);
        // }
        // ```
        for q in 0..4 {
            let at = 2 * (half * 16 + q * 4);
            // SAFETY: `at + 8 <= 64`.
            unsafe {
                vst2q_f32(
                    out.as_mut_ptr().cast::<f32>().add(at),
                    float32x4x2_t(l[q], r[q]),
                );
            }
        }
    }
}
