//! What:
//!     The processor-specific twins of the `Radix2Fft` butterfly stages:
//!     AVX on x86-64 (`run_avx`,
//!     `stages_avx`,
//!     four butterflies per 256-bit operation) and NEON on aarch64 (`run_neon`,
//!     two butterflies per 128-bit operation).
//!     Each twin performs the scalar path's exact products and sums,
//!     with separate multiply and add
//!     and never a fused multiply-add,
//!     so the tests require bit-identical results.
//! Why:
//!     This FFT carries every IMDCT and both SBR QMF banks,
//!     about 46 percent of HE-AAC decode CPU in the original crate,
//!     so the stages are vectorised.
//!     AVX is detected at run time once per plan;
//!     NEON is baseline on aarch64.
//!     The twins sit in their own file so the scalar oracle in `dsp_radix2_fft` stays readable
//!     and each instruction set stays together.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // No 1:1 equivalent: TypeScript has no SIMD intrinsics; this is four or two complex lanes per register.
//! ```

/// Import the plan type these methods extend.
/// What:
///     `Radix2Fft` is the parent module's plan;
/// its private fields `n`,
/// `swaps` and `stw` are visible here because this is a child module.
/// Why:
///     Each twin takes `&self` on the plan and reads its twiddle table and swap list directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Radix2Fft } from './dsp_radix2_fft.ts';
/// ```
use super::Radix2Fft;

/// What:
///     `impl Radix2Fft` adds the AVX methods for x86-64 and the NEON method for aarch64.
/// Why:
///     The methods use `std::arch` intrinsics behind `#[target_feature]` attributes,
///     and the `#[cfg]` on each one keeps the other architecture's code out of the build.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Methods of Radix2Fft living in a separate SIMD module.
/// ```
impl Radix2Fft {
    /// What:
    ///     `run_avx` is the AVX copy of the whole FFT:
    ///     permutation (unless `permuted`),
    ///     first stage,
    ///     and then `stages_avx`.
    ///     For `n >= 8` it runs the first three stages fused,
    ///     eight points at a time in two registers;
    ///     for `n == 4` it runs the first stage four-wide.
    ///     `buf` is the mutable borrowed buffer of exactly `self.n` complex pairs;
    ///     `permuted` says
    ///     whether the bit reversal was already done.
    /// Why:
    ///     AVX handles four butterflies per 256-bit operation;
    ///     fusing the first three stages means one load and one store per four points instead of three of each,
    ///     with the same arithmetic
    ///     as the unfused stages because every round trip through memory is exact for `f32`.
    ///
    /// # Safety
    /// AVX must be available,
    /// and `buf.len() == self.n`.
    /// Each vector touches `buf[s + j .. s + j + 4]` and `buf[s + j + half .. +4]` with
    /// `s + 2·half <= n` and `j + 4 <= half`,
    /// and twiddles `stw[half - 2 + j .. +4]` with `2·half - 2 <= stw.len() = n - 2`.
    /// The `half == 2` stage reads and writes `buf[s..s+4]` for `s + 4 <= n` and the twiddles `stw[0..2]`.
    /// The fused pass reads and writes `buf[s..s + 8]` for `s + 8 <= n` and the twiddles `stw[0..6]`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function runAvx(buf: Float32Array, permuted: boolean): void {
    ///   if (n >= 8) { /* fused first three stages, then stagesAvx(buf, 8) */ return; }
    ///   if (n >= 4) { /* first stage four-wide */ } else permuteAndFirstStage(buf, permuted);
    ///   stagesAvx(buf, 2);
    /// }
    /// ```
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    #[target_feature(enable = "avx")]
    pub(super) unsafe fn run_avx(
        &self,
        buf: &mut [[f32; 2]],
        permuted: bool,
    ) {
        // SAFETY: the caller upholds the # Safety contract above:
        // the feature check and exact slice bounds listed there.
        // What:     The `unsafe { ...
        // }` block is where Rust 2024 requires every intrinsic and pointer call inside an `unsafe fn`.
        // Why:      The caller and the `# Safety` contract already guarantee AVX and the exact buffer length.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // No 1:1 equivalent: TS checks no memory access at compile time.
        // ```
        unsafe {
            // What:     `use std::arch::x86_64::*;` imports every x86-64 intrinsic
            //           (`_mm256_loadu_ps`, `_mm_loadu_ps`, `_mm_moveldup_ps`, `_mm_permute_ps`, ...).
            // Why:      The body is written from those intrinsic calls.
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
            //     `let n = self.n;` is the transform size and `let p = buf.as_mut_ptr().cast::<f32>();`
            //     is a raw pointer to the first real component, re-typed from `[f32; 2]` pairs to plain `f32`.
            // Why:
            //     The vector loads and stores work on consecutive floats; `n` bounds every loop.
            let n = self.n;
            let p = buf.as_mut_ptr().cast::<f32>();
            // What:
            //     `if n >= 8 { ... }` is the fused path for transforms of eight points or more.
            // Why:
            //     The fused pass reads blocks of eight points (sixteen floats) and needs `stw[0..6]`.
            if n >= 8 {
                // What: `if !permuted { for &(i, j) in &self.swaps { buf.swap(i as usize, j as usize); } }`
                //       applies the bit-reversal swaps from the plan when the input is not yet permuted.
                // Why: The fused stages expect bit-reversed input.
                if !permuted {
                    for &(i, j) in &self.swaps {
                        buf.swap(i as usize, j as usize);
                    }
                }
                // What:
                //     `let tw = self.stw.as_ptr().cast::<f32>();` points at the flat twiddle table's floats.
                //     `let w2 = _mm_loadu_ps(tw);` loads the first four floats: the two twiddle pairs `[cos0, sin0,
                // cos0, sin0]`
                //     of the half-2 stage (`stw[0]` is `[1,
                // 0]` twice in memory? Both pairs of the first stage are `[1, 0]`).
                //     `let (wr2, wi2) = (_mm_moveldup_ps(w2), _mm_movehdup_ps(w2));` duplicates the even lanes
                //     (cosines) and odd lanes (sines) into two registers.
                // Why:
                //     The complex multiply by a twiddle needs its cosine broadcast to the real lanes and its sine to
                // the imaginary ones;
                //     `_mm_moveldup_ps` copies lanes 0 and 2 to both even positions and `_mm_movehdup_ps` does the
                // same for lanes 1 and 3.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const w2 = load4(tw, 0), wr2 = [w2[0], w2[0], w2[2], w2[2]], wi2 = [w2[1], w2[1], w2[3], w2[3]];
                // ```
                let tw = self.stw.as_ptr().cast::<f32>();
                let w2 = _mm_loadu_ps(tw);
                let (wr2, wi2) = (_mm_moveldup_ps(w2), _mm_movehdup_ps(w2));
                // What:
                //     `let w4 = _mm256_loadu_ps(tw.add(4));` loads the eight floats of the half-4 stage's
                //     four twiddle pairs; `_mm256_moveldup_ps` and `_mm256_movehdup_ps` broadcast their
                //     cosines and sines into two 256-bit registers `wr4`, `wi4`.
                // Why:
                //     The third fused stage works four points per 256-bit register with those four twiddles.
                let w4 = _mm256_loadu_ps(tw.add(4));
                let (wr4, wi4) = (_mm256_moveldup_ps(w4), _mm256_movehdup_ps(w4));
                // What: `let mut s = 0;` starts the block index zero; `while s < n` walks blocks of eight points.
                // Why: Each trip handles the two halves of one eight-point block and advances `s` by 8.
                let mut s = 0;
                while s < n {
                    // What:
                    //     The first half of the block of eight, `a`, runs stages 1 and 2 on the four points
                    //     at `p.add(2 * s)`. `xa = _mm256_loadu_ps(...)` loads eight floats = four complex points.
                    //     `ya = _mm256_castpd_ps(_mm256_permute_pd::<0b0101>(_mm256_castps_pd(xa)))` swaps the
                    //     two `f32`s of each complex pair (reinterpreting as doubles for one `permute_pd`).
                    //     `ra = _mm256_blend_ps::<0b1100_1100>(_mm256_add_ps(xa, ya), _mm256_sub_ps(ya, xa))`
                    //     picks the sum into the even lane of each pair and the difference into the odd one.
                    //     `a_low = _mm256_castps256_ps128(ra)` and `a_high = _mm256_extractf128_ps::<1>(ra)`
                    //     split that result into its two 128-bit lanes.
                    //     `a_high_swapped = _mm_permute_ps::<0b10_11_00_01>(a_high)` swaps the real and imaginary
                    //     parts of the two upper points; `a_twiddled = _mm_addsub_ps(_mm_mul_ps(a_high, wr2),
                    // _mm_mul_ps(a_high_swapped, wi2))`
                    //     computes `b*cos` minus-plus `swap(b)*sin`, the same complex multiply as the scalar stage.
                    //     `a = _mm256_set_m128(_mm_sub_ps(a_low, a_twiddled), _mm_add_ps(a_low, a_twiddled))`
                    //     writes the low lane as `a_low - t` and the high lane as `a_low + t`, assembling one
                    //     256-bit register of four points.
                    // Why:
                    //     This is the scalar first stage followed by the half-2 butterflies, kept in one register
                    //     so those two stages cost one load and one store per four points instead of two each.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const xa = load8(p, 2 * s); const ya = swapPairs(xa);
                    // const ra = blendEven(sum(xa, ya), diff(ya, xa));
                    // const [aLow, aHigh] = split128(ra);
                    // const a = join128(sub(aLow, twiddle(aHigh, wr2, wi2)), add(aLow, twiddle(aHigh, wr2, wi2)));
                    // ```
                    let xa = _mm256_loadu_ps(p.add(2 * s));
                    let ya = _mm256_castpd_ps(_mm256_permute_pd::<0b0101>(_mm256_castps_pd(xa)));
                    let ra = _mm256_blend_ps::<0b1100_1100>(
                        _mm256_add_ps(xa, ya),
                        _mm256_sub_ps(ya, xa),
                    );
                    let a_low = _mm256_castps256_ps128(ra);
                    let a_high = _mm256_extractf128_ps::<1>(ra);
                    let a_high_swapped = _mm_permute_ps::<0b10_11_00_01>(a_high);
                    let a_twiddled =
                        _mm_addsub_ps(_mm_mul_ps(a_high, wr2), _mm_mul_ps(a_high_swapped, wi2));
                    let a = _mm256_set_m128(
                        _mm_sub_ps(a_low, a_twiddled),
                        _mm_add_ps(a_low, a_twiddled),
                    );
                    // What:
                    //     The second half, `b`, runs the same two stages on the next four points at
                    //     `p.add(2 * s + 8)` with the same `wr2`/`wi2` twiddle registers.
                    // Why:
                    //     The fused stage 3 below needs both halves of the eight-point block at once.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const b = stage12(load8(p, 2 * s + 8)); // same code as a
                    // ```
                    let xb = _mm256_loadu_ps(p.add(2 * s + 8));
                    let yb = _mm256_castpd_ps(_mm256_permute_pd::<0b0101>(_mm256_castps_pd(xb)));
                    let rb = _mm256_blend_ps::<0b1100_1100>(
                        _mm256_add_ps(xb, yb),
                        _mm256_sub_ps(yb, xb),
                    );
                    let b_low = _mm256_castps256_ps128(rb);
                    let b_high = _mm256_extractf128_ps::<1>(rb);
                    let b_high_swapped = _mm_permute_ps::<0b10_11_00_01>(b_high);
                    let b_twiddled =
                        _mm_addsub_ps(_mm_mul_ps(b_high, wr2), _mm_mul_ps(b_high_swapped, wi2));
                    let b = _mm256_set_m128(
                        _mm_sub_ps(b_low, b_twiddled),
                        _mm_add_ps(b_low, b_twiddled),
                    );
                    // What:
                    //     `bs = _mm256_permute_ps::<0b10_11_00_01>(b)` swaps the real and imaginary
                    //     parts of each of `b`'s four points;
                    //     `t = _mm256_addsub_ps(_mm256_mul_ps(b, wr4), _mm256_mul_ps(bs, wi4))` rotates
                    //     `b` by the half-4 stage's twiddles.
                    //     `_mm256_storeu_ps(p.add(2 * s), _mm256_add_ps(a, t))` writes the upper branch
                    //     `a + t` and the next store writes the lower branch `a - t` into the block.
                    // Why:
                    //     This is the third fused stage, the half-4 butterflies between the two four-point halves.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const t = twiddle4(b, wr4, wi4);
                    // store8(p, 2 * s, add(a, t)); store8(p, 2 * s + 8, sub(a, t));
                    // ```
                    let bs = _mm256_permute_ps::<0b10_11_00_01>(b);
                    let t = _mm256_addsub_ps(_mm256_mul_ps(b, wr4), _mm256_mul_ps(bs, wi4));
                    _mm256_storeu_ps(p.add(2 * s), _mm256_add_ps(a, t));
                    _mm256_storeu_ps(p.add(2 * s + 8), _mm256_sub_ps(a, t));
                    // `s += 8;` advances to the next eight-point block.
                    s += 8;
                }
                // What:     `self.stages_avx(p, 8);` runs the remaining stages from half-length 8 up.
                // Why:      The fused pass already covered stages of half-lengths 2 and 4.
                self.stages_avx(p, 8);
                // `return;` ends the `n >= 8` path.
                return;
            }
            // What:
            //     `if n >= 4 { ... }` handles the four-point case: it applies the swaps if needed,
            //     then runs the first stage four points per 256-bit operation.
            // Why:
            //     The plan is also used for `n = 4` in tests; the fused eight-point pass needs `n >= 8`.
            if n >= 4 {
                // `if !permuted { for &(i, j) in &self.swaps { buf.swap(i as usize, j as usize); } }`
                // applies the swaps when the input is not yet bit-reversed.
                if !permuted {
                    for &(i, j) in &self.swaps {
                        buf.swap(i as usize, j as usize);
                    }
                }
                // What: `let mut s = 0;` starts the first stage's four-point block index; `while s < n`
                //       walks blocks of four points (`s += 4`).
                // Why: Each trip loads four complex values and writes their first-stage sums and differences.
                let mut s = 0;
                while s < n {
                    // What:
                    //     `x = _mm256_loadu_ps(p.add(2 * s))` loads the four points of the block;
                    //     `y = _mm256_castpd_ps(_mm256_permute_pd::<0b0101>(_mm256_castps_pd(x)))` swaps the
                    //     real and imaginary parts of each point;
                    //     `r = _mm256_blend_ps::<0b1100_1100>(_mm256_add_ps(x, y), _mm256_sub_ps(y, x))` puts
                    //     `a0 + a1` in the even slot and `a0 - a1` in the odd one;
                    //     `_mm256_storeu_ps(p.add(2 * s), r)` stores the four results.
                    // Why:
                    //     Swapping each pair turns the four-wide addition into the scalar butterfly's exact sums:
                    //     in each 128-bit lane `x + y` is `[a0 + a1, a1 + a0]` and `y - x` is `[a0 - a1, a1 - a0]`,
                    //     and the blend keeps the first lane of each.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const x = load8(p, 2 * s), y = swapPairs(x);
                    // store8(p, 2 * s, blendEven(add(x, y), sub(y, x)));
                    // ```
                    let x = _mm256_loadu_ps(p.add(2 * s));
                    let y = _mm256_castpd_ps(_mm256_permute_pd::<0b0101>(_mm256_castps_pd(x)));
                    let r =
                        _mm256_blend_ps::<0b1100_1100>(_mm256_add_ps(x, y), _mm256_sub_ps(y, x));
                    _mm256_storeu_ps(p.add(2 * s), r);
                    // `s += 4;` advances to the next four-point block.
                    s += 4;
                }
            } else {
                // What:     `self.permute_and_first_stage(buf, permuted);` handles a two-point transform,
                //           which has only the first stage and the permutation.
                // Why:      The vector passes need at least four points; a two-point plan is already one butterfly.
                self.permute_and_first_stage(buf, permuted);
            }
            // What:     `self.stages_avx(p, 2);` runs stages from half-length 2 up (used by the `n == 4` path).
            // Why:      The `n >= 8` path returned after its own call with `half = 8`.
            self.stages_avx(p, 2);
        }
    }

    /// What:
    ///     `stages_avx` runs the AVX butterfly stages from half-length `half` up to `n/2`.
    ///     `p` is the raw pointer to the transform's `n` complex values (as `2n` floats);
    ///     `half` is the first stage's half-length (`2` after the small path,
    ///     `8` after the fused path).
    /// Why:
    ///     Splitting the stage loop from `run_avx` lets the fused first-three-stages path resume the
    ///     same vector stages at half-length 8.
    ///
    /// # Safety
    /// AVX must be available,
    /// and `p` must point at the `n = self.n` complex values (`2n` floats) of the transform;
    /// the stages before `half` have run.
    /// Bounds as in `run_avx`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function stagesAvx(p: number, half: number): void {
    ///   while (half < n) { /* one pass of four-wide butterflies */ half *= 2; }
    /// }
    /// ```
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    #[target_feature(enable = "avx")]
    #[inline]
    pub(super) unsafe fn stages_avx(
        &self,
        p: *mut f32,
        mut half: usize,
    ) {
        // SAFETY: the caller upholds the # Safety contract above:
        // the feature check and exact slice bounds listed there.
        // What:     The `unsafe { ... }` block holds the pointer loads and stores under the `# Safety` contract.
        // Why:      The caller proved the buffer length and that the earlier stages already ran.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // No 1:1 equivalent: TS checks no memory access at compile time.
        // ```
        unsafe {
            // What:     `use std::arch::x86_64::*;` imports the AVX and SSE intrinsics used below.
            // Why:      The stage bodies are intrinsic calls.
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
            // `let n = self.n;` is the transform size that bounds both loops.
            let n = self.n;
            // `while half < n` runs one stage per trip and doubles `half` after each.
            while half < n {
                // What:
                //     `if half == 2` is the two-point stage, whose two butterflies fit one 128-bit register
                //     and whose twiddles are the same in every block.
                // Why:
                //     Loading the twiddle once outside the block loop saves a load per block.
                if half == 2 {
                    // What:
                    //     `let w = _mm_loadu_ps(self.stw.as_ptr().cast::<f32>());` loads the stage's
                    //     four floats (two twiddle pairs); `_mm_moveldup_ps` and `_mm_movehdup_ps` broadcast
                    //     their cosines `wr` and sines `wi`.
                    // Why:
                    //     The half-2 stage multiplies both butterflies by the same twiddle pair.
                    let w = _mm_loadu_ps(self.stw.as_ptr().cast::<f32>());
                    let (wr, wi) = (_mm_moveldup_ps(w), _mm_movehdup_ps(w));
                    // `let mut s = 0;` starts the block of four complex points at zero; `while s < n` walks all blocks.
                    let mut s = 0;
                    while s < n {
                        // What:
                        //     `pa = p.add(2 * s)` and `pb = p.add(2 * s + 4)` point at the two pairs of
                        //     complex points in this block; `a = _mm_loadu_ps(pa)` and `b = _mm_loadu_ps(pb)`
                        //     load them as two four-float registers.
                        // Why:
                        //     The two butterflies of this block read `a` and `b` and write their sums and
                        // differences back.
                        let pa = p.add(2 * s);
                        let pb = p.add(2 * s + 4);
                        let a = _mm_loadu_ps(pa);
                        let b = _mm_loadu_ps(pb);
                        // What:
                        //     `bs = _mm_permute_ps::<0b10_11_00_01>(b)` swaps the real and imaginary parts of both
                        // points;
                        //     `t = _mm_addsub_ps(_mm_mul_ps(b, wr), _mm_mul_ps(bs, wi))` computes
                        //     `b*cos -/+ swap(b)*sin`, the complex multiply by the twiddle;
                        //     `_mm_storeu_ps(pa, _mm_add_ps(a, t))` and `_mm_storeu_ps(pb, _mm_sub_ps(a, t))`
                        //     write the sums and differences.
                        // Why:
                        //     That is the scalar butterfly on both points at once, with `addsub` subtracting on the
                        //     even lanes and adding on the odd ones.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // const t = cmul(b, wr, wi); store4(pa, add(a, t)); store4(pb, sub(a, t));
                        // ```
                        let bs = _mm_permute_ps::<0b10_11_00_01>(b);
                        let t = _mm_addsub_ps(_mm_mul_ps(b, wr), _mm_mul_ps(bs, wi));
                        _mm_storeu_ps(pa, _mm_add_ps(a, t));
                        _mm_storeu_ps(pb, _mm_sub_ps(a, t));
                        // `s += 4;` advances to the next four-point block.
                        s += 4;
                    }
                } else {
                    // What:
                    //     `let wbase = self.stw.as_ptr().add(half - 2).cast::<f32>();` points at this stage's
                    //     first twiddle pair in the flat table; the offset `half - 2` matches `Radix2Fft::new`.
                    // Why:
                    //     The four-wide butterfly loop loads four consecutive twiddle pairs from `wbase`.
                    let wbase = self.stw.as_ptr().add(half - 2).cast::<f32>();
                    // `let mut s = 0;` starts the block index at zero; `while s < n` walks blocks of `2 * half` points.
                    let mut s = 0;
                    while s < n {
                        // `let mut j = 0;` starts the butterfly index inside this block;
                        // `while j < half` walks four per trip.
                        let mut j = 0;
                        while j < half {
                            // What:
                            //     `pa = p.add(2 * (s + j))` and `pb = p.add(2 * (s + j + half))` point at
                            //     the lower and upper complex points of this butterfly; the two `_mm256_loadu_ps`
                            //     calls load four complex points from each side as 256-bit registers `a` and `b`.
                            // Why:
                            //     Four butterflies of the stage run at once,
                            // one per lane pair of the 256-bit registers.
                            let pa = p.add(2 * (s + j));
                            let pb = p.add(2 * (s + j + half));
                            let a = _mm256_loadu_ps(pa);
                            let b = _mm256_loadu_ps(pb);
                            // What:
                            //     `w = _mm256_loadu_ps(wbase.add(2 * j));` loads four twiddle pairs (eight floats);
                            //     `wr = _mm256_moveldup_ps(w)` and `wi = _mm256_movehdup_ps(w)` broadcast their
                            //     cosines and sines.
                            // Why:
                            //     The complex multiply needs the cosine in the real lanes and the sine in the
                            // imaginary ones.
                            let w = _mm256_loadu_ps(wbase.add(2 * j));
                            let wr = _mm256_moveldup_ps(w);
                            let wi = _mm256_movehdup_ps(w);
                            // What:
                            //     `bs = _mm256_permute_ps::<0b10_11_00_01>(b)` swaps each point's real and imaginary
                            //     parts; `t = _mm256_addsub_ps(_mm256_mul_ps(b, wr), _mm256_mul_ps(bs, wi))`
                            //     computes four complex products at once; the two `_mm256_storeu_ps` calls write
                            //     `a + t` and `a - t`.
                            // Why:
                            //     This is the scalar butterfly's exact arithmetic on four lanes.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // const t = cmul4(b, wr, wi); store8(pa, add4(a, t)); store8(pb, sub4(a, t));
                            // ```
                            let bs = _mm256_permute_ps::<0b10_11_00_01>(b);
                            let t = _mm256_addsub_ps(_mm256_mul_ps(b, wr), _mm256_mul_ps(bs, wi));
                            _mm256_storeu_ps(pa, _mm256_add_ps(a, t));
                            _mm256_storeu_ps(pb, _mm256_sub_ps(a, t));
                            // `j += 4;` advances to the next four butterflies of the block.
                            j += 4;
                        }
                        // `s += 2 * half;` advances to the next block of the stage.
                        s += 2 * half;
                    }
                }
                // `half *= 2;` doubles the stage's half-length for the next trip.
                half *= 2;
            }
        }
    }

    /// What:
    ///     `run_neon` is the NEON copy of the whole FFT on aarch64:
    ///     it runs `permute_and_first_stage` and then every stage with two butterflies per 128-bit operation.
    ///     `buf` is the mutable borrowed buffer of exactly `self.n` complex pairs;
    ///     `permuted` says
    ///     whether the bit reversal was already done.
    /// Why:
    ///     NEON is baseline on aarch64 and handles two complex points per register;
    ///     the even-lane sign of the complex multiply is applied by flipping the sign bit,
    ///     which is exact,
    ///     so the sums match the scalar path bit for bit.
    ///
    /// # Safety
    /// `buf.len() == self.n`;
    /// bounds as for `run_avx` with two-wide vectors.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// function runNeon(buf: Float32Array, permuted: boolean): void {
    ///   permuteAndFirstStage(buf, permuted);
    ///   for (let half = 2; half < n; half *= 2) { /* two-wide butterflies */ }
    /// }
    /// ```
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    #[target_feature(enable = "neon")]
    pub(super) unsafe fn run_neon(
        &self,
        buf: &mut [[f32; 2]],
        permuted: bool,
    ) {
        // SAFETY: NEON is baseline on aarch64; `buf` has exactly `self.n` complex
        // entries and `stw` holds every stage's twiddles (see `# Safety`).
        // What:     The `unsafe { ...
        // }` block holds the NEON intrinsic and pointer calls under the `# Safety` contract.
        // Why:      The caller proved the buffer length and NEON is baseline on aarch64.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // No 1:1 equivalent: TS checks no memory access at compile time.
        // ```
        unsafe {
            // What:     `use std::arch::aarch64::*;` imports the NEON intrinsics
            //           (`vld1q_f32`, `vtrn1q_f32`, `vmulq_f32`, `veorq_u32`, `vst1q_f32`, ...).
            // Why:      The body is written from those calls.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // Built in, so there is nothing to import: no SIMD ops exist in the language.
            // ```
            /// What:
            ///     `std::arch::aarch64` brings the aarch64 SIMD intrinsic functions used in this function body into
            /// scope.
            /// Why:
            ///     The loop below is written from those calls;
            ///     the import sits where that body needs it.
            use std::arch::aarch64::*;
            // What:     `let n = self.n;` is the transform size; `self.permute_and_first_stage(buf, permuted);`
            //           runs the shared permutation and twiddle-free first stage.
            // Why:      NEON shares that opening with the scalar and AVX paths.
            let n = self.n;
            self.permute_and_first_stage(buf, permuted);
            // What:
            //     `let p = buf.as_mut_ptr() as *mut f32;` is a raw pointer to the first float of the buffer.
            // Why:
            //     The NEON loads and stores work on consecutive `f32` pairs.
            let p = buf.as_mut_ptr() as *mut f32;
            // What:
            //     `let mask = [0x8000_0000u32, 0, 0x8000_0000, 0];` is a four-lane mask whose even lanes
            //     have the sign bit set; `let neg_even = vld1q_u32(mask.as_ptr());` loads it into a register.
            // Why:
            //     XOR with this mask negates the even lanes exactly, which supplies the minus of the
            //     complex multiply's real part without a subtract on the odd lanes.
            let mask = [0x8000_0000u32, 0, 0x8000_0000, 0];
            let neg_even = vld1q_u32(mask.as_ptr());
            // `let mut half = 2;` starts the stage half-length at 2 (the first stage already ran).
            let mut half = 2;
            // `while half < n` runs one stage per trip and doubles `half` after each.
            while half < n {
                // What: `let wbase = self.stw.as_ptr().add(half - 2) as *const f32;` points at this
                //       stage's first twiddle pair in the flat table.
                // Why: The butterfly loop loads two consecutive twiddle pairs from there.
                let wbase = self.stw.as_ptr().add(half - 2) as *const f32;
                // `let mut s = 0;` starts the block index at zero; `while s < n` walks blocks of `2 * half` points.
                let mut s = 0;
                while s < n {
                    // `let mut j = 0;` starts the butterfly index inside the block;
                    // `while j < half` walks two per trip.
                    let mut j = 0;
                    while j < half {
                        // What:
                        //     `pa = p.add(2 * (s + j))` and `pb = p.add(2 * (s + j + half))` point at the
                        //     lower and upper complex points; `vld1q_f32` loads two complex points (four floats)
                        //     from each side into registers `a` and `b`.
                        // Why:
                        //     Two butterflies of the stage run at once,
                        // one complex point per 64-bit half of a 128-bit register.
                        let pa = p.add(2 * (s + j));
                        let pb = p.add(2 * (s + j + half));
                        let a = vld1q_f32(pa);
                        let b = vld1q_f32(pb);
                        // What:
                        //     `vld1q_f32(wbase.add(2 * j))` loads two twiddle pairs `[cos0, sin0, cos1, sin1]`;
                        //     `vtrn1q_f32(w, w)` and `vtrn2q_f32(w, w)` transpose the register with itself,
                        //     giving `wr = [cos0, cos0, cos1, cos1]` and `wi = [sin0, sin0, sin1, sin1]`.
                        // Why:
                        //     Each complex point needs its cosine in both the real and the imaginary lane.
                        let w = vld1q_f32(wbase.add(2 * j));
                        let wr = vtrn1q_f32(w, w);
                        let wi = vtrn2q_f32(w, w);
                        // What:
                        //     `x = vmulq_f32(b, wr)` multiplies the points by the cosines;
                        //     `y_rot = vmulq_f32(vrev64q_f32(b), wi)` multiplies swapped points (reversing
                        //     each 64-bit pair with `vrev64q_f32`) by the sines;
                        //     `y = vreinterpretq_f32_u32(veorq_u32(vreinterpretq_u32_f32(y_rot), neg_even))`
                        //     flips the even lanes' sign bits, giving the complex product's second term.
                        // Why:
                        //     This is `b*cos -/+ swap(b)*sin` in NEON registers.
                        let x = vmulq_f32(b, wr);
                        let y_rot = vmulq_f32(vrev64q_f32(b), wi);
                        let y = vreinterpretq_f32_u32(veorq_u32(
                            vreinterpretq_u32_f32(y_rot),
                            neg_even,
                        ));
                        // `t = vaddq_f32(x, y)` is the rotated upper point; the two `vst1q_f32` calls write
                        // `a + t` to `pa` and `a - t` to `pb`.
                        let t = vaddq_f32(x, y);
                        vst1q_f32(pa, vaddq_f32(a, t));
                        vst1q_f32(pb, vsubq_f32(a, t));
                        // `j += 2;` advances to the next two butterflies of the block.
                        j += 2;
                    }
                    // `s += 2 * half;` advances to the next block of the stage.
                    s += 2 * half;
                }
                // `half *= 2;` doubles the stage's half-length for the next trip.
                half *= 2;
            }
        }
    }
}
