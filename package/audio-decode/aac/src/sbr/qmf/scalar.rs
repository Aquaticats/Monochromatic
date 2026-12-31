// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     The scalar versions of the five SBR QMF filterbank steps:
//!     the analysis post-twiddle,
//!     the analysis fold,
//!     the synthesis slot split,
//!     the synthesis butterfly and the synthesis window.
//!     Scalar means one ordinary arithmetic operation at a time,
//!     written with `for` loops,
//!     with no processor-specific instructions.
//! Why:
//!     These are the oracle functions the SIMD twins in `x86_64.rs` and `aarch64.rs` are tested against bit for bit,
//!     and they are also the fallback on CPUs without those instruction sets.
//!     Keeping them separate from the dispatch keeps the verification target unchanged by any speed work.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function anaPostScalar(p: Plans, a: Cpx[], out: Cpx[]): void;
//! export function anaFoldScalar(p: Plans, seg: Float32Array, a: Cpx[]): void;
//! export function splitSlotScalar(slot: Cpx[], xr: Float32Array, xi: Float32Array): void;
//! export function dctPostScalar(s0: Float32Array, s1: Float32Array, v: Float32Array): void;
//! export function qmfWindowScalar(o: Float32Array, vb: Float32Array, win: Float32Array): void;
//! ```

/// What:
///     `Cpx` is the parent module's complex-number type,
///     `[f32; 2]`,
///     one real and one imaginary `f32` (a 32-bit float;
///     its siblings `f64` and integer types differ in width and fraction).
///     `Plans` is the parent's precomputed twiddles and window copies,
///     and `cmul` is the parent's complex multiply.
/// Why:
///     The oracles read the same twiddles and windows the dispatch uses,
///     and need the complex multiplication for the post-twiddle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Cpx, Plans, cmul } from '../qmf.ts';
/// ```
use super::{
    Cpx,
    Plans,
    cmul,
};

/// What:
///     `ana_post_scalar` is the oracle for `ana_post`:
///     for each of the 32 bands `k`,
///     multiply the transform output `a[k]` by the post-twiddle
///     `p.ana_post[k]` and write the complex product into `out[k]`.
/// Why:
///     The direct loop is the definition the AVX twin must match to the bit;
///     a single complex multiply per band is also what the dispatch falls back to.
///     A worked example:
///     with `a[k] = [1, 0]` and the twiddle for band 1 of magnitude 2 at angle `-pi/128`,
///     the product is `[2*cos(-pi/128), 2*sin(-pi/128)] = [1.999, -0.049]`:
///     the magnitude doubles and the phase shifts slightly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anaPostScalar(p: Plans, a: Cpx[], out: Cpx[]): void {
///   for (let k = 0; k < 32; k++) out[k] = cmul(a[k], p.anaPost[k]);
/// }
/// ```
pub(super) fn ana_post_scalar(
    p: &Plans,
    a: &[Cpx; 64],
    out: &mut [Cpx; 32],
) {
    // What:     `out.iter_mut().enumerate()` walks the 32 output slots with their index `k`;
    //           `o` is `&mut Cpx`, and `*o = ...` writes through that mutable reference.
    //           `a[k]` and `p.ana_post[k]` are borrowed `Cpx` values copied into `cmul` (`Cpx` is
    //           a `Copy` array, so no ownership moves).
    // Why:      The loop writes each band once, and the index `k` selects the matching twiddle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let k = 0; k < 32; k++) out[k] = cmul(a[k], p.anaPost[k]);
    // ```
    for (k, o) in out.iter_mut().enumerate() {
        *o = cmul(a[k], p.ana_post[k]);
    }
}

/// What:
///     `ana_fold_scalar` is the oracle for `ana_fold`.
///     It multiplies the 320-sample segment `seg` by the reversed window `p.ana_win` into `t`,
///     then for each `n` from 0 to 63 sums the five windowed samples at offsets `n + 64j`
///     (read as `t[319 - n]`,
///     `t[255 - n]`,
///     `t[191 - n]`,
///     `t[127 - n]`,
///     `t[63 - n]`),
///     multiplies that sum by the pre-twiddle `p.ana_pre[n]`
///     and stores the complex result at `a[rev[n]]`,
///     the Fourier transform's bit-reversed slot.
/// Why:
///     This is the 640-tap analysis filter reduced to arithmetic the 64-point transform can use:
///     the five terms per fold value are the five nonzero window taps the exponential definition folds together,
///     and writing to bit-reversed order saves a permutation pass.
///     A worked example:
///     64 fold values instead of 32 bands × 320 weights cuts the multiply count
///     from 10240 to 320 window multiplies plus 64 twiddle multiplies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anaFoldScalar(p: Plans, seg: Float32Array, a: Cpx[]): void {
///   const t = new Float32Array(320);
///   for (let q = 0; q < 320; q++) t[q] = seg[q] * p.anaWin[q];
///   const rev = p.fft64.bitrev();
///   for (let n = 0; n < 64; n++) {
///     const u = t[319 - n] + t[255 - n] + t[191 - n] + t[127 - n] + t[63 - n];
///     a[rev[n]] = [u * p.anaPre[n][0], u * p.anaPre[n][1]];
///   }
/// }
/// ```
pub(super) fn ana_fold_scalar(
    p: &Plans,
    seg: &[f32],
    a: &mut [Cpx; 64],
) {
    // What:     with `x[n]` newest first (`x[n] = seg[319 - n]`), `z(n) = x(n) * c(2n)` is the
    //           time-ordered segment times the reversed window, and `u(n) = sum_j z(n + 64j)`.
    // Why:      The comment records the index derivation, so the `319 - n` etc. below are not
    //           mysterious offsets but the standard's fold written in reversed coordinates.
    //
    // The windowed product goes into `t`, a stack array of 320 f32 zeros allocated once per slot.
    let mut t = [0f32; 320];
    // What:     `.iter_mut().zip(seg).zip(&p.ana_win)` walks `t` with each segment sample and the
    //           matching reversed window weight; `*tq = x * c` writes their product.
    // Why:      Every windowed sample is used by five different fold sums, so computing it once
    //           here saves the AVX twin from recomputing the product per term.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let q = 0; q < 320; q++) t[q] = seg[q] * p.anaWin[q];
    // ```
    for ((tq, &x), &c) in t.iter_mut().zip(seg).zip(&p.ana_win) {
        *tq = x * c;
    }
    // What:     `p.fft64.bitrev()` returns the bit-reversal permutation as a slice of indices;
    //           `rev[n] as usize` converts an index to the unsigned machine-width integer `usize`
    //           (the siblings `u32`, `u64`, `i32` differ in width or sign; slice indexing needs `usize`).
    // Why:      The fold writes each value into the slot the Fourier transform expects it,
    //           avoiding a separate permutation pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rev = p.fft64.bitrev();
    // ```
    let rev = p.fft64.bitrev();
    // What:     `for n in 0..64` is a half-open numeric range: `n` takes 0 to 63.
    //           `u` is the sum of the five windowed samples at stride 64, in the standard's order.
    // Why:      One fold value `u(n)` per `n`, and the order of additions matters for bit-exactness.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let n = 0; n < 64; n++) {
    //   const u = t[319 - n] + t[255 - n] + t[191 - n] + t[127 - n] + t[63 - n];
    // ```
    for n in 0..64 {
        let u = t[319 - n] + t[255 - n] + t[191 - n] + t[127 - n] + t[63 - n];
        // What:     `a[rev[n] as usize] = [u * p.ana_pre[n][0], u * p.ana_pre[n][1]]` writes the
        //           pre-twiddled complex value into the bit-reversed slot;
        //           `p.ana_pre[n]` is `[real, imaginary]` and `u` is real, so each component is one
        //           product, the same as multiplying the real value by the complex factor.
        // Why:      The next step, `run_bitrev`, reads this slot at the bit-reversed index and runs
        //           the Fourier transform in place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   a[rev[n]] = [u * p.anaPre[n][0], u * p.anaPre[n][1]];
        // }
        // ```
        a[rev[n] as usize] = [u * p.ana_pre[n][0], u * p.ana_pre[n][1]];
    }
}

/// What:
///     `split_slot_scalar` is the oracle for `split_slot`:
///     for each band `k`,
///     copy the real part `x[0]` to `xr[k]`,
///     and copy the imaginary part to `xi[k]` unchanged when `k` is even and negated when `k` is odd.
/// Why:
///     The synthesis matrixing is two real DCT-IV transforms,
///     one of the real parts and one of the alternating-sign imaginary parts,
///     so this prepares their inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function splitSlotScalar(slot: Cpx[], xr: Float32Array, xi: Float32Array): void {
///   for (let k = 0; k < slot.length; k++) {
///     xr[k] = slot[k][0];
///     xi[k] = k % 2 === 1 ? -slot[k][1] : slot[k][1];
///   }
/// }
/// ```
pub(super) fn split_slot_scalar(
    slot: &[Cpx],
    xr: &mut [f32; 64],
    xi: &mut [f32; 64],
) {
    // What:     `slot.iter().enumerate()` yields `(k, x)` pairs; `x[0]` and `x[1]` read the two
    //           floats of the complex band value. `k & 1 == 1` tests the low bit, true for odd `k`;
    //           the `if` expression yields `-x[1]` for odd bands and `x[1]` for even ones.
    //           `-x[1]` on `+0.0` gives `-0.0` in IEEE arithmetic, which the tests check as a bit
    //           difference; the AVX twin reproduces it by flipping the sign bit.
    // Why:      `xr` and `xi` are the two real transform inputs, and leaving the outputs uninitialised
    //           past `slot.len()` keeps the caller's fill convention.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let k = 0; k < slot.length; k++) {
    //   xr[k] = slot[k][0];
    //   xi[k] = k % 2 === 1 ? -slot[k][1] : slot[k][1];
    // }
    // ```
    for (k, x) in slot.iter().enumerate() {
        xr[k] = x[0];
        xi[k] = if k & 1 == 1 { -x[1] } else { x[1] };
    }
}

/// What:
///     `dct_post_scalar` is the oracle for `dct_post`:
///     for `i` from 0 to 63,
///     `v[i] = (s1[63 - i] - s0[i]) / 64` and `v[127 - i] = (s1[63 - i] + s0[i]) / 64`.
/// Why:
///     This butterfly joins the two 64-point DCT-IV outputs into the 128 matrix values of one slot;
///     the `1.0 / 64.0` factor is the standard's scale and the split sums and differences
///     are what turn two cosine transforms into the standard's cosine-like matrix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dctPostScalar(s0: Float32Array, s1: Float32Array, v: Float32Array): void {
///   for (let i = 0; i < 64; i++) {
///     v[i] = (s1[63 - i] - s0[i]) / 64;
///     v[127 - i] = (s1[63 - i] + s0[i]) / 64;
///   }
/// }
/// ```
pub(super) fn dct_post_scalar(
    s0: &[f32; 64],
    s1: &[f32; 64],
    v: &mut [f32; 128],
) {
    // What:     `for i in 0..64` is the half-open range 0 to 63; inside each iteration the two
    //           indexed assignments fill the lower half `v[i]` and the mirrored upper half `v[127 - i]`.
    //           The multiplication by `1.0 / 64.0` is written as a multiply rather than a division
    //           so the rounding matches the AVX twin, which multiplies by the same constant.
    // Why:      Both halves come from one reversed `s1` value and one `s0` value, so computing the
    //           pair in one iteration halves the loads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < 64; i++) {
    //   v[i] = (s1[63 - i] - s0[i]) * (1.0 / 64.0);
    //   v[127 - i] = (s1[63 - i] + s0[i]) * (1.0 / 64.0);
    // }
    // ```
    for i in 0..64 {
        v[i] = (s1[63 - i] - s0[i]) * (1.0 / 64.0);
        v[127 - i] = (s1[63 - i] + s0[i]) * (1.0 / 64.0);
    }
}

/// What:
///     `qmf_window_scalar` is the oracle for `qmf_window`.
///     It zeroes `o`,
///     then over the five block pairs `i` of the FIFO adds into each output sample
///     `o[j]` the products of two FIFO values and their window weights,
///     and finally scales every output sample by `1/32768`.
///     `vb` holds the twenty blocks of `bands` values (two blocks per pair at offsets
///     `2*vlen*i` and `2*vlen*i + 3*bands`) and `win` holds the ten blocks of weights.
/// Why:
///     The synthesis window blends ten overlapping slots so the slot edges do not click,
///     and the scale by 1/32768 undoes the analysis gain so the output is a +/-1.0 float sample.
///     A worked example:
///     for `bands = 64`,
///     `vlen = 128`,
///     the first pair `i = 0` reads `vb` offsets 0..64 and 192..256 with `win` offsets 0..64 and 64..128;
///     the remaining pairs continue at stride 256 in `vb` and 128 in `win`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function qmfWindowScalar(o: Float32Array, vb: Float32Array, win: Float32Array): void {
///   const bands = o.length, vlen = 2 * bands;
///   o.fill(0);
///   for (let i = 0; i < 5; i++) {
///     const va = vb.subarray(2 * vlen * i, 2 * vlen * i + bands);
///     const wa = win.subarray(2 * bands * i, 2 * bands * i + bands);
///     const vb2 = vb.subarray(2 * vlen * i + 3 * bands, 2 * vlen * i + 4 * bands);
///     const wb = win.subarray(2 * bands * i + bands, 2 * bands * i + 2 * bands);
///     for (let j = 0; j < bands; j++) {
///       o[j] += va[j] * wa[j];
///       o[j] += vb2[j] * wb[j];
///     }
///   }
///   for (let j = 0; j < bands; j++) o[j] *= 1 / 32768;
/// }
/// ```
pub(super) fn qmf_window_scalar(
    o: &mut [f32],
    vb: &[f32],
    win: &[f32],
) {
    // What:     `bands` is the output width (`o.len()`), and `vlen = 2 * bands` is the number of
    //           FIFO values per slot (128 for the full bank, 64 for the downsampled one).
    // Why:      Every FIFO and window offset below is computed from these two numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bands = o.length;
    // const vlen = 2 * bands;
    // ```
    let bands = o.len();
    let vlen = 2 * bands;
    // What:     `o.fill(0.0)` sets every output sample to zero before the accumulations.
    // Why:      The loop below adds into `o[j]`, so it must start from zero each slot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // o.fill(0);
    // ```
    o.fill(0.0);
    // What:     `for i in 0..5` runs over the five block pairs of the ten-block window.
    //           `&vb[2 * vlen * i..][..bands]` takes a slice starting at the pair's FIFO offset with
    //           `bands` entries; `va` is the first block and `vb2` the second (`+ 3 * bands`),
    //           `wa` and `wb` the matching window weight blocks.
    //           The two `let (..)` destructuring statements declare two bindings at once.
    // Why:      Each pair contributes two products per output sample, which together cover the two
    //           halves of the standard's window sum.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < 5; i++) {
    //   const va = vb.subarray(2 * vlen * i, 2 * vlen * i + bands);
    //   const wa = win.subarray(2 * bands * i, 2 * bands * i + bands);
    //   const vb2 = vb.subarray(2 * vlen * i + 3 * bands, 2 * vlen * i + 4 * bands);
    //   const wb = win.subarray(2 * bands * i + bands, 2 * bands * i + 2 * bands);
    // ```
    for i in 0..5 {
        let (va, wa) = (&vb[2 * vlen * i..][..bands], &win[2 * bands * i..][..bands]);
        let (vb2, wb) = (
            &vb[2 * vlen * i + 3 * bands..][..bands],
            &win[2 * bands * i + bands..][..bands],
        );
        // What:     `for j in 0..bands` adds the two products into `o[j]`, first the `va * wa`
        //           product then the `vb2 * wb` product, in that order.
        // Why:      The addition order is fixed so the SIMD twins can match bit for bit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   for (let j = 0; j < bands; j++) {
        //     o[j] += va[j] * wa[j];
        //     o[j] += vb2[j] * wb[j];
        //   }
        // ```
        for j in 0..bands {
            o[j] += va[j] * wa[j];
            o[j] += vb2[j] * wb[j];
        }
    }
    // What:     the last loop multiplies every output sample by `1.0 / 32768.0` through the mutable
    //           reference `x` from `.iter_mut()`.
    // Why:      The analysis bank lifted samples to +/-32768; this scale brings the result back to
    //           the +/-1.0 float range the player expects.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let j = 0; j < bands; j++) o[j] *= 1.0 / 32768.0;
    // ```
    for x in o.iter_mut() {
        *x *= 1.0 / 32768.0;
    }
}
