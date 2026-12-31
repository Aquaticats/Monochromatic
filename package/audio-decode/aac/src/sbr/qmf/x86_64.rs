// SPDX-License-Identifier: LGPL-3.0-or-later
//! What:
//!     x86-64 SSE and AVX versions of the five SBR QMF steps,
//!     each working on four or eight lanes of 32-bit floats at once with the processor's vector instructions.
//!     The AVX functions are marked `#[target_feature(enable = "avx")]` so the compiler may use
//!     AVX instructions in them,
//!     and every one of them is an exact twin of a scalar oracle in `scalar.rs`:
//!     same products,
//!     same add order,
//!     no fused multiply-add.
//! Why:
//!     The QMF banks run on every audio frame,
//!     and processing eight bands per instruction is what makes SBR decoding fast enough for real-time playback.
//!     The twins must produce bit-identical results to the scalar code,
//!     which the tests check with `to_bits()`;
//!     working with separate multiply and add keeps that true across CPU generations.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Built in to the Rust compiler's std::arch module; there is no Node module for CPU SIMD
//! // intrinsics, and WebAssembly SIMD is not this API.
//! ```
#![cfg(all(feature = "simd", target_arch = "x86_64"))]

/// What:
///     `std::arch::x86_64::*` imports the x86-64 intrinsic functions and SIMD register types
///     (`__m128`,
///     `__m256`):
///     operations like `_mm_loadu_ps` (load four floats),
///     `_mm256_add_ps` (add eight floats) and `_mm256_permute_ps` (shuffle lanes).
///     A glob import brings every name of the module into scope,
///     because the kernels use dozens of differently named instructions.
/// Why:
///     All SIMD functions in this file call these intrinsics;
///     importing them once here avoids a
///     `use` line inside every function body and keeps the unsafe calls easy to spot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in to Rust's std::arch::x86_64 module.
/// ```
use std::arch::x86_64::*;

/// What:
///     `Cpx` is the parent `qmf` module's complex-number type `[f32; 2]`,
///     and `Plans` is the parent's precomputed twiddles and window copies.
/// Why:
///     The kernels take the same inputs as the scalar oracles they mirror.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Cpx, Plans } from '../qmf.ts';
/// ```
use super::{
    Cpx,
    Plans,
};

/// What:
///     `ana_post_avx` is the AVX twin of `ana_post`:
///     it multiplies 32 complex transform outputs by their post-twiddles four complex values per trip,
///     using the `addsub` instruction to compute the real difference and imaginary sum in one op,
///     with the operands' sum order preserved exactly.
/// Why:
///     Four complex products per instruction replaces 32 scalar multiplications with eight trips;
///     no fused multiply-add means each product and sum rounds exactly as the scalar code does.
///     A worked example:
///     the four lanes hold `a[k..k+4]` as `[re0, im0, re1, im1, ...]`;
///     `_mm256_moveldup_ps(w)` puts each twiddle's real part in both halves of its lane pair and
///     `_mm256_movehdup_ps(w)` puts the imaginary part there,
///     so one multiply by `x` and one by the lane-swapped `x` give the four products,
///     and `addsub` subtracts even lanes and adds odd ones.
///
/// # Safety
///     AVX must be available on the CPU.
///     `a` must hold 64 complex values, `out` 32, and `p.ana_post` at least 32
///     (the callers in `qmf.rs` and the tests satisfy these bounds).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anaPostAvx(p: Plans, a: Cpx[], out: Cpx[]): void { /* four lanes per trip */ }
/// ```
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
#[target_feature(enable = "avx")]
pub(super) unsafe fn ana_post_avx(
    p: &Plans,
    a: &[Cpx; 64],
    out: &mut [Cpx; 32],
) {
    // What:     `unsafe { ... }` is the block that permits calling the intrinsic functions, whose
    //           soundness depends on the caller's AVX and length promises.
    // Why:      The intrinsics are unsafe because a wrong index can read or write memory the slice
    //           does not cover; the SAFETY comment records why the bounds are met.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // raw vector operations: only valid on CPU with AVX and in-bounds pointers
    // ```
    // SAFETY: the caller meets this function's # Safety contract: feature check and listed slice bounds.
    unsafe {
        // What:     `debug_assert!` checks in debug builds that the twiddle slice holds the 32
        //           entries the loop reads, and costs nothing in release builds.
        // Why:      The `# Safety` section speaks of LLVM-level assumptions; this makes a violated
        //           contract fail loudly in tests instead of reading out of bounds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.assert(p.anaPost.length >= 32);
        // ```
        debug_assert!(p.ana_post.len() >= 32);
        // What:     the three `.as_ptr()` calls take raw pointers to the start of `a`, `p.ana_post`
        //           and `out`; `.cast::<f32>()` reinterprets each `Cpx` pointer (a pair of floats) as
        //           an `f32` pointer so offsets count single floats.
        //           `let (ap, wp, op) = (...)` destructures the tuple into three names.
        // Why:      The vector loads want a flat array of floats, and raw pointer arithmetic below
        //           adds byte offsets in floats.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ap = floatPointer(a), wp = floatPointer(p.anaPost), op = floatPointer(out);
        // ```
        let (ap, wp, op) = (
            a.as_ptr().cast::<f32>(),
            p.ana_post.as_ptr().cast::<f32>(),
            out.as_mut_ptr().cast::<f32>(),
        );
        // What:     `k` is the band index of the loop, starting at 0 and stepping by 4 per trip;
        //           it is a `usize` because pointer offsets take the unsigned machine-width integer.
        // Why:      The loop condition `k < 32` leaves the last full group at `k = 28`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let k = 0;
        // ```
        let mut k = 0;
        // What:     `while k < 32` repeats the four-lane trip for the 32 bands.
        // Why:      It is a `while` loop rather than `for` because `k` advances by 4 inside.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (k < 32) {
        // ```
        while k < 32 {
            // What:     `_mm256_loadu_ps(ap.add(2 * k))` loads eight consecutive `f32`s starting at
            //           `a[k]`'s real part: four complex values of `a`.
            //           `_mm256_loadu_ps(wp.add(2 * k))` loads the matching four twiddles.
            //           The `u` means unaligned: the pointer may not be 32-byte aligned.
            // Why:      One vector load fetches all four complex numbers from the flat array.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const x = load8Floats(ap, 2 * k);
            // const w = load8Floats(wp, 2 * k);
            // ```
            let x = _mm256_loadu_ps(ap.add(2 * k));
            let w = _mm256_loadu_ps(wp.add(2 * k));
            // What:     `_mm256_permute_ps::<0b10_11_00_01>(x)` swaps each lane pair: lane 0 gets
            //           `x[1]`, lane 1 gets `x[0]`, and so on. The constant in angle brackets is the
            //           compile-time shuffle selector.
            // Why:      The complex product needs `im` where `re` was so the imaginary product can be
            //           formed in parallel with the real one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const xs = swapLanesInPairs(x);
            // ```
            let xs = _mm256_permute_ps::<0b10_11_00_01>(x);
            // What:     `_mm256_moveldup_ps(w)` copies each twiddle's even lane (the real part) into
            //           both lanes of its pair; `_mm256_movehdup_ps(w)` copies the odd lane (the
            //           imaginary part) into both. `_mm256_mul_ps` multiplies lane by lane, and
            //           `_mm256_addsub_ps(a, b)` adds the odd lanes and subtracts the even lanes of
            //           its first argument, giving `re0*re1 - im0*im1` in even lanes and
            //           `re0*im1 + im0*re1` in odd lanes.
            // Why:      That is the complex product for four values at once, with the scalar code's
            //           exact multiply and add order, so the result is bit-identical.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const t = addsub(mul(x, dupReal(w)), mul(xs, dupImag(w)));
            // ```
            let t = _mm256_addsub_ps(
                _mm256_mul_ps(x, _mm256_moveldup_ps(w)),
                _mm256_mul_ps(xs, _mm256_movehdup_ps(w)),
            );
            // What:     `_mm256_storeu_ps(op.add(2 * k), t)` writes the eight result floats back into
            //           `out[k..k+4]`; then `k += 4` moves to the next group.
            // Why:      Four complex products are done and stored per trip.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // store8Floats(op, 2 * k, t);
            // k += 4;
            // ```
            _mm256_storeu_ps(op.add(2 * k), t);
            k += 4;
        }
    }
}

/// What:
///     `ana_fold_avx` is the AVX twin of `ana_fold`:
///     it folds the 320 windowed samples into 64 values eight at a time,
///     applying the window product while summing the five blocks of 64,
///     then reverses each group of eight lanes into ascending `n` order,
///     multiplies by the pre-twiddle and scatters each complex pair into its bit-reversed slot.
/// Why:
///     The fold is five vector multiplies and four adds per eight values instead of 64 scalar loops;
///     keeping the scalar add order (`256+m`,
///     `192+m`,
///     `128+m`,
///     `64+m`,
///     `m`) makes it bit-identical.
///     A worked example:
///     with `m = 0`,
///     `u` gathers the windowed samples at offsets 256,
///     192,
///     128,
///     64 and 0,
///     which is `u(63)` in the scalar oracle;
///     the lane reversal then puts it in the position the scalar code writes to `n = 63`.
///
/// # Safety
///     AVX must be available.
///     `seg` must hold at least 320 floats, `p.ana_win` at least 320,
///     `p.ana_pre` at least 64 complex values and `a` 64 complex values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anaFoldAvx(p: Plans, seg: Float32Array, a: Cpx[]): void { /* eight m per trip */ }
/// ```
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
#[target_feature(enable = "avx")]
pub(super) unsafe fn ana_fold_avx(
    p: &Plans,
    seg: &[f32],
    a: &mut [Cpx; 64],
) {
    // What:     `unsafe { ... }` is the block that permits the intrinsic calls.
    // Why:      The caller promises AVX and the slice lengths; the SAFETY line records that.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // raw vector operations guarded by the caller's contract
    // ```
    // SAFETY: the caller meets this function's # Safety contract: feature check and listed slice bounds.
    unsafe {
        // What:     `let (s, w) = (seg.as_ptr(), p.ana_win.as_ptr());` gets raw `*const f32`
        //           pointers to the segment and the reversed window.
        //           `pre` and `ap` are the pre-twiddle and output pointers cast to `f32`.
        // Why:      The trip reads eight consecutive samples at several offsets and writes pairs to
        //           bit-reversed slots, all through pointer arithmetic.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const s = seg.data, w = p.anaWin.data;
        // const pre = p.anaPre.data, ap = a.data;
        // ```
        let (s, w) = (seg.as_ptr(), p.ana_win.as_ptr());
        let (pre, ap) = (
            p.ana_pre.as_ptr().cast::<f32>(),
            a.as_mut_ptr().cast::<f32>(),
        );
        // What:     `rev` borrows the bit-reversal permutation from the Fourier plan as a slice of
        //           indices.
        // Why:      Each pre-twiddled value is stored at the bit-reversed slot the transform reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rev = p.fft64.bitrev();
        // ```
        let rev = p.fft64.bitrev();
        /// What:
        ///              `tz` is a nested helper function (a function declared inside this function,
        ///          so it can be called without any borrowing) that multiplies eight segment samples at
        ///          offset `k` by eight window weights and returns the vector product.
        ///          Its body is unsafe because it dereferences raw pointers,
        ///          with its own SAFETY note.
        /// Why:
        ///               The five terms of the fold are the same windowed product at different offsets;
        ///          one named helper avoids repeating the load-multiply expression five times while
        ///          keeping the same multiply order.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        ///function tz(k: number): Vec8 {
        ///  return mul(load8(s, k), load8(w, k)); // callers guarantee k + 8 <= 320
        ///}
        /// ```
        fn tz(
            s: *const f32,
            w: *const f32,
            k: usize,
        ) -> __m256 {
            // SAFETY: every call adds a multiple of 8 to k with k <= 256, so s.add(k) reads at
            // most index 263 and w.add(k) the same, well within the 320-float slices.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return mul(load8(s, k), load8(w, k));
            // ```
            return unsafe { _mm256_mul_ps(_mm256_loadu_ps(s.add(k)), _mm256_loadu_ps(w.add(k))) };
        }
        // What:     `m` is the fold block index from 0 to 63 in steps of 8.
        // Why:      Eight `m` values per vector trip cover all 64 fold values in eight trips.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let m = 0;
        // ```
        let mut m = 0;
        // What:     `while m < 64` runs the eight-lane trip for each group of eight fold values.
        // Why:      `m` advances by 8 at the bottom of the loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (m < 64) {
        // ```
        while m < 64 {
            // What:     `u` starts as `tz(256 + m)`, then adds `tz(192 + m)`, `tz(128 + m)`,
            //           `tz(64 + m)` and `tz(m)` in that order, so lane `t` holds the sum of the five
            //           windowed samples for one fold value.
            // Why:      Reversing the scalar's order `t[m] + t[64+m] + ...` would change the rounding;
            //           adding from the highest block down matches the scalar sum sequence
            //           `t[319-n] + t[255-n] + ...` because `m = 63 - n`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let u = tz(256 + m);
            // u = add(u, tz(192 + m));
            // u = add(u, tz(128 + m));
            // u = add(u, tz(64 + m));
            // u = add(u, tz(m));
            // ```
            let mut u = tz(s, w, 256 + m);
            u = _mm256_add_ps(u, tz(s, w, 192 + m));
            u = _mm256_add_ps(u, tz(s, w, 128 + m));
            u = _mm256_add_ps(u, tz(s, w, 64 + m));
            u = _mm256_add_ps(u, tz(s, w, m));
            // What:     `_mm256_permute2f128_ps::<0x01>(u, u)` swaps the two 128-bit halves of the
            //           eight-lane vector, and `_mm256_permute_ps::<0x1B>` reverses the four lanes
            //           inside each half. Together `r` is the eight lanes in reverse order, so lane
            //           `k` now holds `u(63 - m - k)`, i.e. fold value `n0 + k` where `n0 = 56 - m`.
            // Why:      The sum was computed in `m = 63 - n` order; reversing the lanes puts them in
            //           ascending `n` order so the pre-twiddle loads line up with contiguous memory.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const r = reverse8(u);
            // ```
            let r = _mm256_permute_ps::<0x1B>(_mm256_permute2f128_ps::<0x01>(u, u));
            // What:     `unpacklo_ps` and `unpackhi_ps` duplicate each float into a lane pair, giving
            //           the real/imaginary pairs of the complex values; `d0` and `d1` then hold the
            //           first four and last four duplicated values through two cross-lane permutes.
            // Why:      `u` is a real value that becomes `u * pre` as a complex multiply, which only
            //           needs the real value repeated in both lanes of each pair.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [lo, hi] = [unpackLo(r, r), unpackHi(r, r)];
            // const n0 = 56 - m;
            // const d0 = permute2f128(0x20, lo, hi), d1 = permute2f128(0x31, lo, hi);
            // ```
            let (lo, hi) = (_mm256_unpacklo_ps(r, r), _mm256_unpackhi_ps(r, r));
            let n0 = 56 - m;
            let d0 = _mm256_permute2f128_ps::<0x20>(lo, hi);
            let d1 = _mm256_permute2f128_ps::<0x31>(lo, hi);
            // What:     `e0` multiplies `d0` by eight floats of `p.ana_pre` starting at complex entry
            //           `n0` (two floats per complex value), and `e1` does the same for the next four
            //           entries starting at `2 * n0 + 8`; these are the pre-twiddled complex products.
            // Why:      One vector multiply applies the twiddle to four fold values at once.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const e0 = mul(d0, load8(pre, 2 * n0));
            // const e1 = mul(d1, load8(pre, 2 * n0 + 8));
            // ```
            let e0 = _mm256_mul_ps(d0, _mm256_loadu_ps(pre.add(2 * n0)));
            let e1 = _mm256_mul_ps(d1, _mm256_loadu_ps(pre.add(2 * n0 + 8)));
            /// What:
            ///              `slot` is a nested helper returning the address of the complex entry at
            ///          bit-reversed index `rev[n0 + h + q]` (each entry two floats,
            ///          cast to `f64` pointer so the 64-bit stores below copy one complex pair per store).
            /// Why:
            ///               The eight complex results go to scattered bit-reversed slots,
            ///          so each store needs its own computed address.
            ///
            /// In TS you'd write (pseudocode):
            /// ```ts
            ///function slot(h: number, q: number): pointer {
            ///  return ap + 2 * rev[n0 + h + q];
            ///}
            /// ```
            fn slot(
                ap: *mut f32,
                rev: &[u16],
                n0: usize,
                h: usize,
                q: usize,
            ) -> *mut f64 {
                // SAFETY: `rev` has 64 entries and `n0 + h + q` is at most 63, so the bit-reversed
                // index is at most 63 and the offset at most 126, within the 64-complex-value `a`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return ap + 2 * rev[n0 + h + q];
                // ```
                return unsafe { ap.add(2 * rev[n0 + h + q] as usize).cast::<f64>() };
            }
            // What:     the loop walks `(0, e0)` and `(4, e1)`; for each vector `e` it splits it into
            //           its low and high 128-bit halves as double-precision registers, and stores
            //           four 64-bit complex pairs with `_mm_storel_pd` (low 64 bits) and
            //           `_mm_storeh_pd` (high 64 bits) at the bit-reversed slots.
            // Why:      A 64-bit store moves one complex pair (two `f32`s) at a time; two per half
            //           times two halves is the four pairs of `e`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const [h, e] of [[0, e0], [4, e1]]) {
            //   const loPd = low128AsDouble(e), hiPd = high128AsDouble(e);
            //   store64(slot(h, 0), loPd); storeHigh64(slot(h, 1), loPd);
            //   store64(slot(h, 2), hiPd); storeHigh64(slot(h, 3), hiPd);
            // }
            // m += 8;
            // ```
            for (h, e) in [(0, e0), (4, e1)] {
                let lo_pd = _mm_castps_pd(_mm256_castps256_ps128(e));
                let hi_pd = _mm_castps_pd(_mm256_extractf128_ps::<1>(e));
                _mm_storel_pd(slot(ap, rev, n0, h, 0), lo_pd);
                _mm_storeh_pd(slot(ap, rev, n0, h, 1), lo_pd);
                _mm_storel_pd(slot(ap, rev, n0, h, 2), hi_pd);
                _mm_storeh_pd(slot(ap, rev, n0, h, 3), hi_pd);
            }
            // What:     `m += 8` advances to the next group of eight `m` values.
            // Why:      The loop ends after 64 values, eight per trip.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // m += 8;
            // ```
            m += 8;
        }
    }
}

/// What:
///     `split_slot_avx` is the AVX twin of `split_slot`:
///     it deinterleaves eight complex subbands per trip into a real array `xr` and a sign-alternated
///     imaginary array `xi`,
///     negating odd indices by XOR with the sign bit.
/// Why:
///     Eight complex numbers become eight real and eight imaginary values per trip,
///     and the XOR reproduces the scalar `-x` exactly,
///     including `-0.0` for `+0.0`.
///     A worked example:
///     the first load takes `[re0, im0, re1, im1 | re2, im2, re3, im3]` and the
///     second `[re4, im4, re5, im5 | re6, im6, re7, im7]`;
///     after the two permutes the shuffles pick
///     all eight real parts into one vector and all eight imaginary parts into another.
///
/// # Safety
///     AVX must be available.
///     `slot.len()` must be a multiple of 8 and at most 64, and `xr` and `xi` hold 64 floats each.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function splitSlotAvx(slot: Cpx[], xr: Float32Array, xi: Float32Array): void { /* eight per trip */ }
/// ```
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
#[target_feature(enable = "avx")]
pub(super) unsafe fn split_slot_avx(
    slot: &[Cpx],
    xr: &mut [f32; 64],
    xi: &mut [f32; 64],
) {
    // What:     the unsafe block permits the vector intrinsics under the caller's bounds promise.
    // Why:      Same reasoning as the other twins: raw loads and stores need the lengths checked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // raw vector operations
    // ```
    // SAFETY: the caller meets this function's # Safety contract: feature check and listed slice bounds.
    unsafe {
        // What:     `src` is the complex slot as a flat `f32` pointer; `rp` and `ip` are mutable
        //           pointers to the real and imaginary output arrays.
        // Why:      Eight interleaved complex values are 16 floats; the loads read them from `src`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const src = floatPointer(slot), rp = xr.data, ip = xi.data;
        // ```
        let (src, rp, ip) = (
            slot.as_ptr().cast::<f32>(),
            xr.as_mut_ptr(),
            xi.as_mut_ptr(),
        );
        // What:     `odd` is a vector with `+0.0` in even lanes and `-0.0` in odd lanes, made by
        //           `_mm256_setr_ps` (which takes the lanes in left-to-right order).
        // Why:      XOR with `-0.0` flips the sign bit of a float, exactly turning `x` into `-x`
        //           including `+0.0` into `-0.0`, as the scalar negation does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const odd = vec(0, -0, 0, -0, 0, -0, 0, -0);
        // ```
        let odd = _mm256_setr_ps(0.0, -0.0, 0.0, -0.0, 0.0, -0.0, 0.0, -0.0);
        // What:     `k` is the band index, starting at 0 and stepping by 8 per trip.
        // Why:      The loop runs while `k < slot.len()`; the caller guarantees a multiple of 8.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let k = 0;
        // ```
        let mut k = 0;
        // What:     `while k < slot.len()` deinterleaves eight bands per trip.
        // Why:      It stops exactly at the slot end because the length is a multiple of eight.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (k < slot.length) {
        // ```
        while k < slot.len() {
            // What:     `a` loads bands `k..k+4` and `b` loads bands `k+4..k+8` as eight floats each.
            // Why:      Two 8-float loads cover the 16 floats of eight complex values.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const a = load8(src, 2 * k), b = load8(src, 2 * k + 8);
            // ```
            let (a, b) = (
                _mm256_loadu_ps(src.add(2 * k)),
                _mm256_loadu_ps(src.add(2 * k + 8)),
            );
            // What:     `lo` takes the low 128-bit half of `a` and the low half of `b`:
            //           `[re0, im0, re1, im1 | re4, im4, re5, im5]`.
            //           `hi` takes the high halves: `[re2, im2, re3, im3 | re6, im6, re7, im7]`.
            //           The constants `0x20` and `0x31` select the halves.
            // Why:      The shuffles only work within 128-bit lanes, so the halves must be grouped
            //           this way for `_mm256_shuffle_ps` to pick alternating lanes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const lo = permute2f128(0x20, a, b), hi = permute2f128(0x31, a, b);
            // ```
            // [c0 c1 | c4 c5] and [c2 c3 | c6 c7]: the shuffles then yield k order.
            let lo = _mm256_permute2f128_ps::<0x20>(a, b);
            let hi = _mm256_permute2f128_ps::<0x31>(a, b);
            // What:     `_mm256_shuffle_ps::<0x88>(lo, hi)` gathers the even lanes (real parts) of
            //           `lo` and `hi` into `[re0..re3 | re4..re7]` and stores them to `xr[k..k+8]`.
            //           `_mm256_shuffle_ps::<0xDD>(lo, hi)` gathers the odd lanes (imaginary parts),
            //           XORs them with `odd` to negate the odd bands, and stores to `xi[k..k+8]`.
            // Why:      That produces the two real transform inputs in one pass per eight bands.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // store8(rp, k, shuffle(0x88, lo, hi));
            // store8(ip, k, xor(shuffle(0xDD, lo, hi), odd));
            // k += 8;
            // ```
            _mm256_storeu_ps(rp.add(k), _mm256_shuffle_ps::<0x88>(lo, hi));
            _mm256_storeu_ps(
                ip.add(k),
                _mm256_xor_ps(_mm256_shuffle_ps::<0xDD>(lo, hi), odd),
            );
            k += 8;
        }
    }
}

/// What:
///     `dct_post_avx` is the AVX twin of `dct_post`:
///     it computes eight `i` per trip,
///     loading `s1` reversed and storing the mirrored upper half reversed,
///     with the same differences,
///     sums and factor `1/64` as the scalar oracle.
/// Why:
///     Eight butterflies per instruction,
///     bit-identical to the scalar loop.
///     A worked example:
///     `p1.add(56 - i)` loads `s1[56-i..64-i]`;
///     reversing its lanes gives lane `k` `s1[63-i-k]`,
///     which is the scalar's `s1[63 - i]` for `k = 0`.
///
/// # Safety
///     AVX must be available.
///     The caller passes fixed-size arrays `s0` and `s1` of 64 floats and `v` of 128.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dctPostAvx(s0: Float32Array, s1: Float32Array, v: Float32Array): void { /* eight per trip */ }
/// ```
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
#[target_feature(enable = "avx")]
pub(super) unsafe fn dct_post_avx(
    s0: &[f32; 64],
    s1: &[f32; 64],
    v: &mut [f32; 128],
) {
    // What:     the unsafe block permits the vector intrinsics.
    // Why:      The raw loads and stores rely on the fixed array lengths in the signature.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // raw vector operations
    // ```
    // SAFETY: the caller meets this function's # Safety contract: feature check and listed slice bounds.
    unsafe {
        /// What:
        ///              `rev` is a nested helper reversing the eight lanes of a vector,
        ///          used once for the `s1` load and once for the mirrored upper-half store.
        /// Why:
        ///               The mirrored indices `63 - i` and `127 - i` run backwards,
        ///          so both the load and store need the reverse-lane shuffle;
        ///          naming it once keeps that explanation in one place.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        ///function rev(x: Vec8): Vec8 { return permute(0x1B, permute2f128(0x01, x, x)); }
        /// ```
        fn rev(x: __m256) -> __m256 {
            // SAFETY: pure register operation on a passed vector; no memory access.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return reverse8(x);
            // ```
            return unsafe { _mm256_permute_ps::<0x1B>(_mm256_permute2f128_ps::<0x01>(x, x)) };
        }
        // What:     `p0` and `p1` are raw float pointers to `s0` and `s1`; `vp` points at `v`.
        //           `c` is the vector with all eight lanes set to `1.0 / 64.0`.
        // Why:      The multiply by `c` applies the standard's scale to eight outputs at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [p0, p1, vp] = [s0.data, s1.data, v.data];
        // const c = set1(1.0 / 64.0);
        // ```
        let (p0, p1, vp) = (s0.as_ptr(), s1.as_ptr(), v.as_mut_ptr());
        let c = _mm256_set1_ps(1.0 / 64.0);
        // What:     `i` is the loop index, starting at 0 and stepping by 8.
        // Why:      The loop runs while `i < 64` for the eight trips of the butterfly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let i = 0;
        // ```
        let mut i = 0;
        // What:     `while i < 64` computes eight lower-half and eight upper-half outputs per trip.
        // Why:      The fixed arrays make the bounds known at compile time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (i < 64) {
        // ```
        while i < 64 {
            // What:     `a` loads `s0[i..i+8]`; `b` loads `s1[56-i..64-i]` and reverses its lanes so
            //           lane `k` is `s1[63 - i - k]`. The inline comment records that.
            // Why:      This matches the scalar `s0[i]` and `s1[63 - i]` for each of the eight lanes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const a = load8(p0, i);
            // const b = rev(load8(p1, 56 - i)); // lane k: s1[63 - i - k]
            // ```
            let a = _mm256_loadu_ps(p0.add(i));
            let b = rev(_mm256_loadu_ps(p1.add(56 - i))); // lane k: s1[63 − i − k]
            // What:     the first store writes `(b - a) * c` to `v[i..i+8]`;
            //           the second writes the reversed `(b + a) * c` to `v[120-i..128-i]`, which is
            //           the mirrored upper half `v[127 - i]` down to `v[120 - i]`.
            //           Then `i += 8` advances to the next group.
            // Why:      Both halves of the butterfly are produced from one load of each input, with the
            //           scalar's difference and sum order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // store8(vp, i, mul(sub(b, a), c));
            // store8(vp, 120 - i, rev(mul(add(b, a), c)));
            // i += 8;
            // ```
            _mm256_storeu_ps(vp.add(i), _mm256_mul_ps(_mm256_sub_ps(b, a), c));
            _mm256_storeu_ps(vp.add(120 - i), rev(_mm256_mul_ps(_mm256_add_ps(b, a), c)));
            i += 8;
        }
    }
}

/// What:
///     `qmf_window_sse` is the SSE (four-lane) twin of `qmf_window`:
///     it holds eight output columns in two registers across all ten products of the window sum,
///     multiplying by the scale at the end.
/// Why:
///     SSE is available on every x86-64 CPU,
///     so this path runs even without AVX;
///     processing eight columns at a time with fused reads keeps the output bits equal to the scalar
///     oracle's because each column's products are added in the same order (pair by pair,
///     `a0` and `a1`).
///
/// # Safety
///     `o.len()` must be a multiple of 8,
///     `vb.len()` at least `20 * o.len()`, and `win.len()` at least `10 * o.len()`.
///     The trip for columns `j..j+8` reads `vb[4b*i + j..][..8]`,
///     `vb[4b*i + 3b + j..][..8]`, `win[2b*i + j..][..8]` and `win[2b*i + b + j..][..8]` for `i < 5`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function qmfWindowSse(o: Float32Array, vb: Float32Array, win: Float32Array): void { /* 8 columns in 2 regs */ }
/// ```
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
pub(super) unsafe fn qmf_window_sse(
    o: &mut [f32],
    vb: &[f32],
    win: &[f32],
) {
    // What:     the unsafe block permits the SSE intrinsics under the caller's length promise.
    // Why:      The loads read up to the last byte of the re-bounded slices in `qmf_window`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // raw vector operations
    // ```
    // SAFETY: the caller meets this function's # Safety contract: feature check and listed slice bounds.
    unsafe {
        // What:     `b` is the output width; `op`, `v`, `w` are raw float pointers to `o`, `vb` and
        //           `win`; `scale` is a vector with all four lanes `1.0 / 32768.0`.
        // Why:      The scale and pointer bases are set up once for the whole window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const b = o.length, [op, v, w] = [o.data, vb.data, win.data];
        // const scale = set1_4(1.0 / 32768.0);
        // ```
        let b = o.len();
        let (op, v, w) = (o.as_mut_ptr(), vb.as_ptr(), win.as_ptr());
        let scale = _mm_set1_ps(1.0 / 32768.0);
        // What:     `j` is the first column of the current eight-column group, stepping by 8.
        // Why:      Two four-lane accumulators cover columns `j..j+4` and `j+4..j+8`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let j = 0;
        // ```
        let mut j = 0;
        // What:     `while j < b` loops over the column groups; `b` is a multiple of 8.
        // Why:      Each trip handles eight columns at once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (j < b) {
        // ```
        while j < b {
            // What:     `a0` and `a1` are two four-lane zero vectors, the accumulators for the two
            //           halves of the eight columns.
            // Why:      Holding the columns in registers avoids reloading `o` for each of the ten terms.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let a0 = zero4(), a1 = zero4();
            // ```
            let (mut a0, mut a1) = (_mm_setzero_ps(), _mm_setzero_ps());
            // What:     `for i in 0..5` walks the five block pairs; for each it computes the four
            //           addresses of the first and second FIFO block and their window weights, and
            //           adds the two products into `a0` (columns `j..j+4`) and `a1` (columns `j+4..j+8`).
            // Why:      The per-pair products are added in the scalar order, so each column's sum
            //           rounds bit-identically.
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
                a0 = _mm_add_ps(a0, _mm_mul_ps(_mm_loadu_ps(va), _mm_loadu_ps(wa)));
                a1 = _mm_add_ps(
                    a1,
                    _mm_mul_ps(_mm_loadu_ps(va.add(4)), _mm_loadu_ps(wa.add(4))),
                );
                a0 = _mm_add_ps(a0, _mm_mul_ps(_mm_loadu_ps(vc), _mm_loadu_ps(wc)));
                a1 = _mm_add_ps(
                    a1,
                    _mm_mul_ps(_mm_loadu_ps(vc.add(4)), _mm_loadu_ps(wc.add(4))),
                );
            }
            // What:     the two stores write `a0 * scale` to `o[j..j+4]` and `a1 * scale` to
            //           `o[j+4..j+8]`; `j += 8` advances to the next group.
            // Why:      The scale is applied once at the end instead of on every term.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // store4(op, j, mul(a0, scale));
            // store4(op, j + 4, mul(a1, scale));
            // j += 8;
            // ```
            _mm_storeu_ps(op.add(j), _mm_mul_ps(a0, scale));
            _mm_storeu_ps(op.add(j + 4), _mm_mul_ps(a1, scale));
            j += 8;
        }
    }
}

/// What:
///     `qmf_window_avx` is the AVX (eight-lane) twin of `qmf_window`:
///     one accumulator register holds all eight columns across the ten products,
///     and VEX encoding folds the unaligned window operand into the multiply.
/// Why:
///     Fewer registers and instructions than the SSE twin while still adding each column's products
///     in the scalar order,
///     so the results match bit for bit.
///
/// # Safety
///     AVX must be available, and the length bounds are the same as for `qmf_window_sse`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function qmfWindowAvx(o: Float32Array, vb: Float32Array, win: Float32Array): void { /* 8 in one reg */ }
/// ```
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
#[target_feature(enable = "avx")]
pub(super) unsafe fn qmf_window_avx(
    o: &mut [f32],
    vb: &[f32],
    win: &[f32],
) {
    // What:     the unsafe block permits the AVX intrinsics under the caller's bounds promise.
    // Why:      The loads and stores touch memory through raw pointers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // raw vector operations
    // ```
    // SAFETY: the caller meets this function's # Safety contract: feature check and listed slice bounds.
    unsafe {
        // What:     `b` is the output width, the three pointers point at the output, FIFO and window
        //           arrays, and `scale` is eight lanes of `1.0 / 32768.0`.
        // Why:      One accumulator per group of eight columns replaces the SSE twin's two.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const b = o.length, [op, v, w] = [o.data, vb.data, win.data];
        // const scale = set1(1.0 / 32768.0);
        // ```
        let b = o.len();
        let (op, v, w) = (o.as_mut_ptr(), vb.as_ptr(), win.as_ptr());
        let scale = _mm256_set1_ps(1.0 / 32768.0);
        // What:     `j` starts at 0 and steps by 8 over the output columns.
        // Why:      Every trip produces eight complete output samples.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let j = 0;
        // ```
        let mut j = 0;
        // What:     `while j < b` loops over the eight-column groups.
        // Why:      `b` is guaranteed to be a multiple of eight by the dispatch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (j < b) {
        // ```
        while j < b {
            // What:     `a` is an eight-lane zero accumulator for columns `j..j+8`.
            // Why:      It stays in a register across all ten products.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let a = zero8();
            // ```
            let mut a = _mm256_setzero_ps();
            // What:     the five pairs add two eight-lane products each into `a`, in the scalar order.
            // Why:      Two loads per term and one accumulator avoids the second register the SSE twin needs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let i = 0; i < 5; i++) {
            //   const va = v + 4 * b * i + j, wa = w + 2 * b * i + j;
            //   const vc = v + 4 * b * i + 3 * b + j, wc = w + 2 * b * i + b + j;
            //   a = add(a, mul(load8(va), load8(wa)));
            //   a = add(a, mul(load8(vc), load8(wc)));
            // }
            // ```
            for i in 0..5 {
                let (va, wa) = (v.add(4 * b * i + j), w.add(2 * b * i + j));
                let (vc, wc) = (v.add(4 * b * i + 3 * b + j), w.add(2 * b * i + b + j));
                a = _mm256_add_ps(a, _mm256_mul_ps(_mm256_loadu_ps(va), _mm256_loadu_ps(wa)));
                a = _mm256_add_ps(a, _mm256_mul_ps(_mm256_loadu_ps(vc), _mm256_loadu_ps(wc)));
            }
            // What:     the store writes `a * scale` to `o[j..j+8]`, and `j += 8` advances.
            // Why:      The scale is applied once per group.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // store8(op, j, mul(a, scale));
            // j += 8;
            // ```
            _mm256_storeu_ps(op.add(j), _mm256_mul_ps(a, scale));
            j += 8;
        }
    }
}
