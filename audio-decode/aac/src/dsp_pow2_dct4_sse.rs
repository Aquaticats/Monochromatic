//! What:
//!     The SSE twins of the three rotation loops of `Pow2Dct4`:
//!     `rotate_in_sse` (the pre-rotation),
//!     `post_sse` (the half-IMDCT post-rotation and scale) and `dct4_post_sse` (the DCT-IV post-rotation).
//!     Each one does four complex pairs per loop trip with 128-bit x86 SSE registers
//!     instead of the scalar bodies' one pair per trip.
//! Why:
//!     The QMF synthesis runs the DCT-IV twice per slot and the IMDCT runs the post-rotation on every block,
//!     so these three loops are among the hottest in HE-AAC decoding.
//!     SSE is part of the x86-64 baseline,
//!     so these functions need no runtime feature check.
//!     Each twin performs the same two products and one sum or difference per lane as its scalar counterpart,
//!     with separate multiply and add and never a fused multiply-add,
//!     so the tests can require bit-identical results.
//!     This module exists only on x86-64 with the `simd` feature,
//!     so other targets never compile it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // No 1:1 equivalent: TypeScript has no SIMD type; this is four lanes of float32 per register.
//! ```

/// What:
///     `MaybeUninit<T>` is a memory slot that may hold a not-yet-valid `T`;
///     the sibling `T` must always hold a valid value,
///     which the pre-rotation's scratch cannot afford to write before the loop overwrites it.
/// Why:
///     `rotate_in_sse` writes the `L/2` scratch slots of the pre-rotation that the caller left uninitialised.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a Float32Array is always zero-initialised, so the equivalent is \`new Float32Array(m)\`.
/// ```
use std::mem::MaybeUninit;

/// Import the plan type these methods extend.
/// What:
///     `Pow2Dct4` is the parent module's plan,
/// whose private tables `pre`,
/// `post` and length `l` this child module reads directly.
/// Why:
///     Each method takes `&self` on the plan and runs one of its rotations with SSE intrinsics.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Pow2Dct4 } from './dsp_pow2_dct4.ts';
/// ```
use super::Pow2Dct4;

/// What:
///     `impl Pow2Dct4` adds the three SSE methods to the plan type.
///     An inherent `impl` block in a child module can still define methods of the parent's type.
/// Why:
///     The methods use `std::arch::x86_64` intrinsics behind `#[target_feature(enable = "sse2")]`-level baseline SSE,
///     and keeping them in this file lets the scalar file stay free of instruction-set code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods of Pow2Dct4 defined in a separate module for the SIMD implementation.
/// ```
impl Pow2Dct4 {
    /// What:
    ///     `rotate_in_sse` is the SSE twin of the scalar pre-rotation:
    ///     it reads four packed input chunks at a time and writes four `[real, imaginary]` output pairs per trip.
    ///     `x` is the borrowed `L`-value input slice;
    ///     `v` is the mutable `L/2`-slot uninitialised output.
    /// Why:
    ///     Four lanes per trip cut the instruction count of the pre-rotation,
    ///     and every element is written exactly once,
    ///     covering the uninitialised slots.
    ///
    /// # Safety
    /// `x.len() == 2·v.len() == 2·self.pre.len()`,
    /// `v.len() % 4 == 0`.
    /// A trip at `p` reads `x[2p..2p+8]`,
    /// `x[l-8-2p..l-2p]`,
    /// `pre[p..p+4]` and writes `v[p..p+4]`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function rotateInSse(x: Float32Array, v: Float32Array): void {
    ///   for (let p = 0; p < m; p += 4) { /* gather four even and four mirrored odd x, rotate, scatter */ }
    /// }
    /// ```
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    #[inline(always)]
    pub(super) unsafe fn rotate_in_sse(
        &self,
        x: &[f32],
        v: &mut [MaybeUninit<[f32; 2]>],
    ) {
        // SAFETY: the caller upholds the # Safety contract above:
        // the feature check and exact slice bounds listed there.
        // What:     The `unsafe { ...
        // }` block is where Rust 2024 requires every call to an unsafe intrinsic and pointer operation.
        // Why:      The function's `# Safety` contract already gives the slice lengths and the four-lane multiple.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // No 1:1 equivalent: TS checks no array access at compile time.
        // ```
        unsafe {
            // What:     `use std::arch::x86_64::*;` imports every x86-64 intrinsic of the standard library,
            //           such as `_mm_loadu_ps`, `_mm_shuffle_ps`, `_mm_mul_ps` and `_mm_add_ps`.
            // Why:      The body is built from those intrinsic calls, so importing the module saves
            //           spelling `std::arch::x86_64::` before each one.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // Built in, so there is nothing to import: no SIMD ops exist in the language.
            // ```
            /// What:
            ///     `std::arch::x86_64` brings the x86_64 SIMD intrinsic functions used in this function body into
            /// scope.
            /// Why:
            ///     The loop below is written from those calls;
            ///     the import sits where that body needs it.
            use std::arch::x86_64::*;
            // What:
            //     `let (l, m) = (self.l,
            // self.l / 2);` copies the plan's length `L` and pair count `m = L/2` out of `self`.
            // Why:
            //     The loop bounds, the mirrored input offset and the `debug_assert` all need both numbers.
            let (l, m) = (self.l, self.l / 2);
            // What:
            //     `debug_assert!(x.len() == l && v.len() == m && self.pre.len() == m && m % 4 == 0);`
            //     checks the `# Safety` contract in debug builds only, and disappears in release builds.
            // Why:
            //     The unchecked pointer arithmetic below relies on exactly these lengths and the multiple of four.
            debug_assert!(x.len() == l && v.len() == m && self.pre.len() == m && m % 4 == 0);
            // What:
            //     `let xp = x.as_ptr();` is a raw pointer to the first input sample.
            //     `let pp = self.pre.as_ptr().cast::<f32>();` is a raw pointer to the first root component,
            //     re-typed from `[f32; 2]` pairs to plain `f32` so four consecutive floats can be loaded.
            //     `let vp = v.as_mut_ptr().cast::<f32>();` is a raw mutable pointer to the first output pair's floats.
            // Why:
            //     Raw pointers allow the four-wide loads and stores; casting the pair slice to `f32` lets one
            //     128-bit load read two complex pairs' worth of components.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const xp = 0, pp = 0, vp = 0; // byte offsets into the arrays
            // ```
            let xp = x.as_ptr();
            let pp = self.pre.as_ptr().cast::<f32>();
            let vp = v.as_mut_ptr().cast::<f32>();
            // What:
            //     `let mut p = 0;` starts the loop at pair index zero. `mut` lets each trip advance it by four.
            // Why:
            //     Four pairs are processed per trip, so `p` runs 0, 4, 8, ... while `p < m`.
            let mut p = 0;
            // What:
            //     `while p < m` repeats the four-lane step until every pair is written.
            // Why:
            //     `m` is a multiple of four by the `# Safety` contract, so the last trip ends exactly at `m`.
            while p < m {
                // What:
                //     `let a = _mm_loadu_ps(xp.add(2 * p));` loads four unaligned `f32`s from
                //     `x[2p]`, `x[2p+1]`, `x[2p+2]`, `x[2p+3]` into a 128-bit register.
                //     `xp.add(2 * p)` advances the raw pointer by that many `f32` elements;
                //     `_mm_loadu_ps` accepts any alignment.
                // Why:
                //     The four even input values `x[2p], x[2p+2], x[2p+4], x[2p+6]` are the even lanes
                //     of `a` and the next load `b`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const a = load4(x, 2 * p); // [x[2p], x[2p+1], x[2p+2], x[2p+3]]
                // ```
                let a = _mm_loadu_ps(xp.add(2 * p));
                // `let b = _mm_loadu_ps(xp.add(2 * p + 4));` loads the next four input floats.
                let b = _mm_loadu_ps(xp.add(2 * p + 4));
                // What:
                //     `_mm_shuffle_ps::<0b10_00_10_00>(a, b)` picks lanes 0 and 2 of `a` for the low two
                //     and lanes 0 and 2 of `b` for the high two, producing
                //     `[x[2p], x[2p+2], x[2p+4], x[2p+6]]`.
                // Why:
                //     Those four are the even inputs `yr` of the four pairs;
                // the shuffle gathers them into one register.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const yr = [a[0], a[2], b[0], b[2]];
                // ```
                let yr = _mm_shuffle_ps::<0b10_00_10_00>(a, b); // x[2p], x[2p+2], ...
                // What:
                //     `let c = _mm_loadu_ps(xp.add(l - 8 - 2 * p));` and
                //     `let d = _mm_loadu_ps(xp.add(l - 4 - 2 * p));` load the eight input floats around
                //     the mirrored end of the block.
                // Why:
                //     The mirrored odd inputs `x[L-1-2p], x[L-3-2p], x[L-5-2p], x[L-7-2p]` sit in reverse order there.
                let c = _mm_loadu_ps(xp.add(l - 8 - 2 * p));
                let d = _mm_loadu_ps(xp.add(l - 4 - 2 * p));
                // What:
                //     `_mm_shuffle_ps::<0b01_11_01_11>(d, c)` takes lanes 1 and 3 of `d` then lanes 1 and 3 of `c`,
                //     giving `[x[L-1-2p], x[L-3-2p], x[L-5-2p], x[L-7-2p]]`.
                // Why:
                //     The four odd mirrored inputs are the imaginary parts `yi` of the four pairs.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const yi = [d[1], d[3], c[1], c[3]];
                // ```
                let yi = _mm_shuffle_ps::<0b01_11_01_11>(d, c); // x[l-1-2p], x[l-3-2p], ...
                // What:
                //     `let p0 = _mm_loadu_ps(pp.add(2 * p));` loads the four floats of roots `p` and `p+1`;
                //     `let p1 = _mm_loadu_ps(pp.add(2 * p + 4));` loads roots `p+2` and `p+3`.
                // Why:
                //     Each root is stored as `[cos, sin]`, so the two loads hold the components of four pairs.
                let p0 = _mm_loadu_ps(pp.add(2 * p));
                let p1 = _mm_loadu_ps(pp.add(2 * p + 4));
                // What:
                //     `_mm_shuffle_ps::<0b10_00_10_00>(p0, p1)` gathers the four cosines `[c0, c1, c2, c3]`,
                //     and `_mm_shuffle_ps::<0b11_01_11_01>(p0, p1)` gathers the four sines `[s0, s1, s2, s3]`.
                // Why:
                //     The rotation needs the cosine vector and the sine vector separately to multiply them lane-wise.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const cs = [p0[0], p0[2], p1[0], p1[2]], sn = [p0[1], p0[3], p1[1], p1[3]];
                // ```
                let cs = _mm_shuffle_ps::<0b10_00_10_00>(p0, p1);
                let sn = _mm_shuffle_ps::<0b11_01_11_01>(p0, p1);
                // What:
                //     `let re = _mm_add_ps(_mm_mul_ps(yr, cs), _mm_mul_ps(yi, sn));` gives the four real parts
                //     `yr*c + yi*s`; `_mm_mul_ps` multiplies lane-wise and `_mm_add_ps` adds lane-wise.
                // Why:
                //     That is the scalar body's real-part formula on four lanes at once.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const re = [0, 1, 2, 3].map(i => yr[i] * cs[i] + yi[i] * sn[i]);
                // ```
                let re = _mm_add_ps(_mm_mul_ps(yr, cs), _mm_mul_ps(yi, sn));
                // What:
                //     `let im = _mm_sub_ps(_mm_mul_ps(yi, cs), _mm_mul_ps(yr, sn));` gives the four imaginary parts
                //     `yi*c - yr*s`, subtracting `yr*s` from `yi*c` lane-wise.
                // Why:
                //     That is the scalar body's imaginary-part formula on four lanes.
                let im = _mm_sub_ps(_mm_mul_ps(yi, cs), _mm_mul_ps(yr, sn));
                // What:
                //     `_mm_unpacklo_ps(re, im)` interleaves the low two lanes of `re` and `im` into
                //     `[re0, im0, re1, im1]`, the first two `[real, imaginary]` output pairs;
                //     `_mm_unpackhi_ps(re, im)` does the same for the high two lanes.
                //     `_mm_storeu_ps(vp.add(2 * p), ...)` stores those four floats at `v[p]`'s memory,
                //     and the next store writes `v[p+2]`'s four floats.
                // Why:
                //     The output layout is two `f32`s per pair, so the four real and imaginary parts must
                //     be interleaved before storing.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // v.set([re[0], im[0], re[1], im[1]], 2 * p);
                // v.set([re[2], im[2], re[3], im[3]], 2 * p + 4);
                // ```
                _mm_storeu_ps(vp.add(2 * p), _mm_unpacklo_ps(re, im));
                _mm_storeu_ps(vp.add(2 * p + 4), _mm_unpackhi_ps(re, im));
                // What:     `p += 4;` advances to the next four pairs.
                // Why:      Each trip of the `while` loop handles exactly four pairs.
                p += 4;
            }
        }
    }

    /// What:
    ///     `post_sse` is the SSE twin of the scalar half-IMDCT post-rotation and scale:
    ///     it turns four FFT pairs and their four mirrored partners into eight output samples per trip.
    ///     `v` is the borrowed `L/2` array of complex FFT pairs;
    ///     `out` is the mutable `L`-sample output;
    ///     `scale` is the `f32` factor applied to every sample.
    /// Why:
    ///     The IMDCT runs this rotation on every block,
    ///     and four pairs per trip with a packed sign flip and scale is the measured fast form on x86-64.
    ///
    /// # Safety
    /// `v.len() == self.post.len() == m`,
    /// `out.len() == 2m`,
    /// `m % 4 == 0`.
    /// A trip at `q` reads `v/post[q..q+4]` and `v/post[m-4-q..m-q]` and writes `out[2q..2q+8]`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function postSse(v: Float32Array, out: Float32Array, scale: number): void {
    ///   for (let q = 0; q < m; q += 4) { /* gather four pairs and their mirrors, rotate, negate, scale, scatter */ }
    /// }
    /// ```
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    #[inline(always)]
    pub(super) unsafe fn post_sse(
        &self,
        v: &[[f32; 2]],
        out: &mut [f32],
        scale: f32,
    ) {
        // SAFETY: the caller upholds the # Safety contract above:
        // the feature check and exact slice bounds listed there.
        // What:     The `unsafe { ... }` block holds the intrinsic and pointer calls under the `# Safety` contract.
        // Why:      The caller proved `v`, `post` and `out` lengths and the four-lane multiple.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // No 1:1 equivalent: TS checks no array access at compile time.
        // ```
        unsafe {
            // What:     `use std::arch::x86_64::*;` imports the x86-64 intrinsics
            //           (`_mm_loadu_ps`, `_mm_shuffle_ps`, `_mm_xor_ps`, `_mm_storeu_ps` and the arithmetic).
            // Why:      The loop body is written entirely in those intrinsic calls.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // Built in, so there is nothing to import: no SIMD ops exist in the language.
            // ```
            /// What:
            ///     `std::arch::x86_64` brings the x86_64 SIMD intrinsic functions used in this function body into
            /// scope.
            /// Why:
            ///     The loop below is written from those calls;
            ///     the import sits where that body needs it.
            use std::arch::x86_64::*;
            // What:
            //     `let m = self.l / 2;` is the number of FFT pairs, half the output length `l`.
            // Why:
            //     The loop bound `q < m` and the mirror offsets `m - 4 - q`, `m - 2 - q` use the pair count.
            let m = self.l / 2;
            // What:
            //     `debug_assert!(v.len() == m && self.post.len() == m && out.len() == 2 * m && m % 4 == 0);`
            //     checks the `# Safety` contract in debug builds.
            // Why:
            //     The pointer accesses below assume exactly these lengths and the multiple of four.
            debug_assert!(v.len() == m && self.post.len() == m && out.len() == 2 * m && m % 4 == 0);
            // What:
            //     `let vp = v.as_ptr().cast::<f32>();` points at the first FFT pair's floats;
            //     `let pp = self.post.as_ptr().cast::<f32>();` points at the first root's floats;
            //     `let op = out.as_mut_ptr();` is the mutable output pointer.
            // Why:
            //     Four-wide loads read consecutive floats, so the pair slices are viewed as `f32` arrays.
            let vp = v.as_ptr().cast::<f32>();
            let pp = self.post.as_ptr().cast::<f32>();
            let op = out.as_mut_ptr();
            // What:
            //     `let neg = _mm_set1_ps(-0.0);` builds a 128-bit register of four negative-zero values.
            //     `let sc = _mm_set1_ps(scale);` builds a register of four copies of `scale`.
            //     `_mm_set1_ps(x)` fills all four lanes with `x`.
            // Why:
            //     `_mm_xor_ps(value, neg)` flips the sign bit of every lane without any arithmetic difference,
            //     and `sc` scales all four outputs in one multiply.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const neg = [-0, -0, -0, -0], sc = [scale, scale, scale, scale];
            // ```
            let neg = _mm_set1_ps(-0.0);
            let sc = _mm_set1_ps(scale);
            // What:     `let mut q = 0;` starts the loop at pair index zero; it advances by four.
            // Why:      Four pairs are handled per trip.
            let mut q = 0;
            // What:     `while q < m` repeats the four-pair step until every pair is read and every sample written.
            // Why:      `m` is a multiple of four, so the last trip ends exactly at `m`.
            while q < m {
                // What:
                //     `let v0 = _mm_loadu_ps(vp.add(2 * q));` and `let v1 = _mm_loadu_ps(vp.add(2 * q + 4));`
                //     load the four pairs `q..q+4` as eight floats.
                // Why:
                //     The four pairs hold the real and imaginary parts the next shuffles separate.
                let v0 = _mm_loadu_ps(vp.add(2 * q));
                let v1 = _mm_loadu_ps(vp.add(2 * q + 4));
                // What:
                //     `_mm_shuffle_ps::<0b10_00_10_00>(v0, v1)` gathers the four real parts `[vr0..vr3]`;
                //     `_mm_shuffle_ps::<0b11_01_11_01>(v0, v1)` gathers the four imaginary parts.
                // Why:
                //     The rotation uses the real vector and the imaginary vector separately.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const vr = [v0[0], v0[2], v1[0], v1[2]], vi = [v0[1], v0[3], v1[1], v1[3]];
                // ```
                let vr = _mm_shuffle_ps::<0b10_00_10_00>(v0, v1);
                let vi = _mm_shuffle_ps::<0b11_01_11_01>(v0, v1);
                // What:
                //     `let p0 = _mm_loadu_ps(pp.add(2 * q));` and `let p1 = _mm_loadu_ps(pp.add(2 * q + 4));`
                //     load the four roots' floats; the two shuffles gather their cosines `c` and sines `s`.
                // Why:
                //     The even outputs multiply the forward pairs by their own roots' cosine and sine.
                let p0 = _mm_loadu_ps(pp.add(2 * q));
                let p1 = _mm_loadu_ps(pp.add(2 * q + 4));
                let c = _mm_shuffle_ps::<0b10_00_10_00>(p0, p1);
                let s = _mm_shuffle_ps::<0b11_01_11_01>(p0, p1);
                // What:     `let u0 = _mm_loadu_ps(vp.add(2 * (m - 4 - q)));` and `u1 = ...[2*(m - 2 - q)]`
                //           load the four mirrored pairs `m-4-q .. m-q` running backwards from the end.
                // Why:      The odd outputs use each pair's mirrored partner `m-1-q` and its root.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // // Mirrored entries m-1-q, m-2-q, m-3-q, m-4-q.
                // const u0 = loadPairs(v, m - 4 - q), u1 = loadPairs(v, m - 2 - q);
                // ```
                let u0 = _mm_loadu_ps(vp.add(2 * (m - 4 - q)));
                let u1 = _mm_loadu_ps(vp.add(2 * (m - 2 - q)));
                // What:
                //     `_mm_shuffle_ps::<0b00_10_00_10>(u1, u0)` gathers the four mirrored real parts in reverse
                //     order `[ur0..ur3]`; `_mm_shuffle_ps::<0b01_11_01_11>(u1, u0)` gathers their imaginary parts.
                // Why:
                //     Those vectors pair with the forward ones in output order.
                let ur = _mm_shuffle_ps::<0b00_10_00_10>(u1, u0);
                let ui = _mm_shuffle_ps::<0b01_11_01_11>(u1, u0);
                // What:
                //     `w0` and `w1` load the four mirrored roots' floats, and the shuffles gather
                //     their cosines `uc` and sines `us`.
                // Why:
                //     The odd outputs multiply the mirrored pairs by the mirrored roots' components.
                let w0 = _mm_loadu_ps(pp.add(2 * (m - 4 - q)));
                let w1 = _mm_loadu_ps(pp.add(2 * (m - 2 - q)));
                let uc = _mm_shuffle_ps::<0b00_10_00_10>(w1, w0);
                let us = _mm_shuffle_ps::<0b01_11_01_11>(w1, w0);
                // What:
                //     `let t = _mm_sub_ps(_mm_mul_ps(vr, s), _mm_mul_ps(vi, c));` computes the four
                //     even terms `vr*s - vi*c`.
                //     `let a = _mm_mul_ps(_mm_xor_ps(t, neg), sc);` flips their sign with the `neg` mask
                //     and multiplies by `scale`, giving the negated scaled even outputs.
                // Why:
                //     The IMDCT's even output is `-(vr*s - vi*c) * scale`; flipping the sign bit and
                //     scaling in two vector instructions keeps every lane exact.
                let t = _mm_sub_ps(_mm_mul_ps(vr, s), _mm_mul_ps(vi, c));
                let a = _mm_mul_ps(_mm_xor_ps(t, neg), sc);
                // What:
                //     `let u = _mm_add_ps(_mm_mul_ps(ur, uc), _mm_mul_ps(ui, us));` computes the four
                //     odd terms `ur*uc + ui*us`; `let b = _mm_mul_ps(_mm_xor_ps(u, neg), sc);`
                //     negates and scales them.
                // Why:
                //     The IMDCT's odd output is `-(ur*uc + ui*us) * scale`.
                let u = _mm_add_ps(_mm_mul_ps(ur, uc), _mm_mul_ps(ui, us));
                let b = _mm_mul_ps(_mm_xor_ps(u, neg), sc);
                // What:
                //     `_mm_unpacklo_ps(a, b)` interleaves `[a0, b0, a1, b1]` (the even/odd pair for
                //     output slots `2q..2q+4`); `_mm_unpackhi_ps(a, b)` gives `[a2, b2, a3, b3]`.
                //     The two `_mm_storeu_ps` calls write them to `out[2q..2q+8]`.
                // Why:
                //     The output is interleaved samples: each pair of `a` and `b` is two consecutive slots.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // out.set([a[0], b[0], a[1], b[1]], 2 * q);
                // out.set([a[2], b[2], a[3], b[3]], 2 * q + 4);
                // ```
                _mm_storeu_ps(op.add(2 * q), _mm_unpacklo_ps(a, b));
                _mm_storeu_ps(op.add(2 * q + 4), _mm_unpackhi_ps(a, b));
                // `q += 4;` advances to the next four pairs.
                q += 4;
            }
        }
    }

    /// What:
    ///     `dct4_post_sse` is the SSE twin of the scalar DCT-IV post-rotation:
    ///     it turns four FFT pairs and their four mirrored partners into eight DCT-IV outputs per trip,
    ///     with no sign flip and no scale.
    ///     `v` is the borrowed `L/2` FFT pairs and `out` is the mutable `L`-value output.
    /// Why:
    ///     The SBR QMF synthesis runs the DCT-IV twice per slot,
    ///     so this rotation is measured hot;
    ///     it shares the loads and shuffles of `post_sse`
    ///     and differs only in the arithmetic line.
    ///
    /// # Safety
    /// `v.len() == self.post.len() == m`,
    /// `out.len() == 2m`,
    /// `m % 4 == 0`.
    /// A trip at `q` reads `v/post[q..q+4]` and `v/post[m-4-q..m-q]` and writes `out[2q..2q+8]`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function dct4PostSse(v: Float32Array, out: Float32Array): void {
    ///   for (let q = 0; q < m; q += 4) { /* gather four pairs and mirrors, rotate, scatter */ }
    /// }
    /// ```
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    #[inline(always)]
    pub(super) unsafe fn dct4_post_sse(
        &self,
        v: &[[f32; 2]],
        out: &mut [f32],
    ) {
        // SAFETY: the caller upholds the # Safety contract above:
        // the feature check and exact slice bounds listed there.
        // What:     The `unsafe { ... }` block holds the intrinsic and pointer calls under the `# Safety` contract.
        // Why:      The caller proved the slice lengths and the four-lane multiple.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // No 1:1 equivalent: TS checks no array access at compile time.
        // ```
        unsafe {
            // What:     `use std::arch::x86_64::*;` imports the x86-64 intrinsics used by this rotation.
            // Why:      The loop body is written entirely in intrinsic calls.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // Built in, so there is nothing to import: no SIMD ops exist in the language.
            // ```
            /// What:
            ///     `std::arch::x86_64` brings the x86_64 SIMD intrinsic functions used in this function body into
            /// scope.
            /// Why:
            ///     The loop below is written from those calls;
            ///     the import sits where that body needs it.
            use std::arch::x86_64::*;
            // `let m = self.l / 2;` is the number of pairs, half the output length.
            let m = self.l / 2;
            // `debug_assert!(...);` checks the `# Safety` contract in debug builds.
            debug_assert!(v.len() == m && self.post.len() == m && out.len() == 2 * m && m % 4 == 0);
            // What:
            //     `vp`, `pp` and `op` are raw pointers to the FFT pairs, the post-rotation roots
            //     and the output samples; the first two are cast to `f32` for four-wide loads.
            // Why:
            //     The vector loads read consecutive floats from the pair storage.
            let vp = v.as_ptr().cast::<f32>();
            let pp = self.post.as_ptr().cast::<f32>();
            let op = out.as_mut_ptr();
            // `let mut q = 0;` starts the loop at pair index zero; it advances by four.
            let mut q = 0;
            // `while q < m` repeats the four-pair step until every pair is read and every sample written.
            while q < m {
                // What:
                //     The two loads read the four pairs `q..q+4`; the two shuffles gather
                //     their real parts `vr` and imaginary parts `vi`.
                // Why:
                //     The even output multiplies the forward pairs' real and imaginary parts by the root's cosine
                // and sine.
                let v0 = _mm_loadu_ps(vp.add(2 * q));
                let v1 = _mm_loadu_ps(vp.add(2 * q + 4));
                let vr = _mm_shuffle_ps::<0b10_00_10_00>(v0, v1);
                let vi = _mm_shuffle_ps::<0b11_01_11_01>(v0, v1);
                // What:
                //     The two loads of `pp` read the four roots `q..q+4`; the shuffles gather
                //     their cosines `c` and sines `s`.
                // Why:
                //     The even output is `vr*c + vi*s` with the forward root.
                let p0 = _mm_loadu_ps(pp.add(2 * q));
                let p1 = _mm_loadu_ps(pp.add(2 * q + 4));
                let c = _mm_shuffle_ps::<0b10_00_10_00>(p0, p1);
                let s = _mm_shuffle_ps::<0b11_01_11_01>(p0, p1);
                // What:
                //     `u0` and `u1` load the four mirrored pairs `m-4-q .. m-q`;
                //     the shuffles gather their real parts `ur` and imaginary parts `ui` in output order.
                // Why:
                //     The odd output uses each mirrored partner `m-1-q`.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // // Mirrored entries m-1-q, m-2-q, m-3-q, m-4-q.
                // const u0 = loadPairs(v, m - 4 - q), u1 = loadPairs(v, m - 2 - q);
                // ```
                let u0 = _mm_loadu_ps(vp.add(2 * (m - 4 - q)));
                let u1 = _mm_loadu_ps(vp.add(2 * (m - 2 - q)));
                let ur = _mm_shuffle_ps::<0b00_10_00_10>(u1, u0);
                let ui = _mm_shuffle_ps::<0b01_11_01_11>(u1, u0);
                // What:
                //     `w0` and `w1` load the four mirrored roots;
                // the shuffles gather their cosines `uc` and sines `us`.
                // Why:
                //     The odd output multiplies the mirrored pairs by the mirrored roots.
                let w0 = _mm_loadu_ps(pp.add(2 * (m - 4 - q)));
                let w1 = _mm_loadu_ps(pp.add(2 * (m - 2 - q)));
                let uc = _mm_shuffle_ps::<0b00_10_00_10>(w1, w0);
                let us = _mm_shuffle_ps::<0b01_11_01_11>(w1, w0);
                // What:
                //     `let a = _mm_add_ps(_mm_mul_ps(vr, c), _mm_mul_ps(vi, s));` computes the four
                //     even outputs `vr*c + vi*s`.
                //     `let b = _mm_sub_ps(_mm_mul_ps(ur, us), _mm_mul_ps(ui, uc));` computes the four
                //     odd outputs `ur*us - ui*uc`.
                // Why:
                //     Those are the scalar DCT-IV post-rotation's two product-sum formulas on four lanes.
                let a = _mm_add_ps(_mm_mul_ps(vr, c), _mm_mul_ps(vi, s));
                let b = _mm_sub_ps(_mm_mul_ps(ur, us), _mm_mul_ps(ui, uc));
                // What:
                //     `_mm_unpacklo_ps(a, b)` and `_mm_unpackhi_ps(a, b)` interleave even and odd outputs
                //     into two four-float stores at `out[2q]` and `out[2q+4]`.
                // Why:
                //     The output layout is two consecutive samples per pair, so `a` and `b` interleave.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // out.set([a[0], b[0], a[1], b[1]], 2 * q);
                // out.set([a[2], b[2], a[3], b[3]], 2 * q + 4);
                // ```
                _mm_storeu_ps(op.add(2 * q), _mm_unpacklo_ps(a, b));
                _mm_storeu_ps(op.add(2 * q + 4), _mm_unpackhi_ps(a, b));
                // `q += 4;` advances to the next four pairs.
                q += 4;
            }
        }
    }
}
