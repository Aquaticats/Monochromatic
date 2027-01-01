//! What:
//!     The overlap window that joins two consecutive inverse transforms.
//!     Each AAC frame's inverse transform produces one half of the sound for its time slot,
//!     and a window fades the end of the previous transform out while fading the start of this one in.
//!     This file works in place on two `f32` buffers:
//!     `src0` is the previous frame's unwindowed second half,
//!     `src1` is this frame's unwindowed first half,
//!     and `win` is the rising half of the window followed by its falling mirror.
//!     For a half length `len` of 512 samples and a sine window,
//!     sample `t = 0` writes `dst[0] = src0[0] * win[1023] - src1[511] * win[0]`,
//!     and the mirror sample `dst[1023] = src0[0] * win[0] + src1[511] * win[1023]`.
//! Why:
//!     AAC's transform is lapped,
//!     so no single frame holds a whole sample of sound.
//!     Summing a falling windowed half with the next rising windowed half cancels the time-domain aliasing
//!     that a half-length inverse modified discrete cosine transform leaves behind (TDAC,
//!     time-domain alias cancellation).
//!     Splitting the two at the window's rising and falling values is one multiply-accumulate pass per sample
//!     instead of a copy,
//!     two multiplies and an add later.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function fmulWindow(
//!   dst: Float32Array,
//!   src0: Float32Array,
//!   src1: Float32Array,
//!   win: Float32Array,
//!   len: number,
//! ): void;
//! ```

/// What:
///     `fmul_window` overlaps the falling tail of `src0` with the rising head of `src1`
///     through the half window `win` and writes `2 * len` samples to `dst`.
///     `dst`,
///     `src0`,
///     `src1` and `win` are borrowed slices of `f32` (32-bit floating point numbers,
///     the same number type as a JavaScript `Float32Array` element);
///     `len` is a `usize`,
///     an unsigned integer as wide as a memory address on this machine,
///     the sibling of `u32` (32-bit fixed width) and `u64` (64-bit fixed width).
///     A `usize` is chosen because slice indexing and lengths in Rust always use it.
/// Why:
///     Every regular window transition in the filterbank ends in one call to this function,
///     and the SIMD twins live behind it so callers stay free of CPU checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fmulWindow(dst: Float32Array, src0: Float32Array, src1: Float32Array, win: Float32Array, len: number): void;
/// ```
#[inline]
pub fn fmul_window(
    dst: &mut [f32],
    src0: &[f32],
    src1: &[f32],
    win: &[f32],
    len: usize,
) {
    // What:
    //     `&mut dst[..2 * len]` is a mutable view of the first `2 * len` elements of `dst`,
    //     and `&src0[..len]` is a read-only view of the first `len` elements of `src0`.
    //     Rust's `&mut T` is an exclusive borrow (nobody else may read or write the same bytes while it lives),
    //     and `&T` is a shared read-only borrow;
    //     TypeScript has no borrows because the garbage collector keeps objects alive.
    // Why:
    //     Re-slicing once proves to the compiler and to the unsafe twins that every indexed access in this function is in bounds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const dstSlice = dst.subarray(0, 2 * len);
    // const src0Slice = src0.subarray(0, len);
    // ```
    let dst_slice = &mut dst[..2 * len];
    let src0_slice = &src0[..len];
    let src1_slice = &src1[..len];
    let win_slice = &win[..2 * len];
    // What:
    //     This comment block explains the safety contract of the `unsafe` keyword on this block:
    //     Rust's `unsafe` keyword says the following block does something the compiler cannot check,
    //     here pointer arithmetic for CPU vector registers.
    //     The two `cfg` twins are compiled only when the target CPU is x86-64 (SSE) or aarch64 (NEON)
    //     and the `simd` feature is on.
    // Why:
    //     The mirrored writes defeat the auto-vectoriser in the scalar loop,
    //     so an explicit four-lane twin runs the same products in the same order.
    // Gotcha:
    //     The twins are bit-identical to the scalar loop because they use separate multiply and add instructions
    //     in the same order and never a fused multiply-add.
    #[cfg(all(feature = "simd", target_arch = "x86_64"))]
    {
        crate::prof::count(crate::prof::Kernel::FmulWindow, true, len);
        // What:
        //     `unsafe { fmul_window_sse(...) }` calls the unsafe x86-64 twin with the four re-sliced views.
        // Why:
        //     The caller has already proved the exact lengths the twin's contract demands.
        // Gotcha:
        //     If the re-slicing at the top of `fmul_window` were changed to different lengths,
        //     the unsafe twin could read or write past the buffers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fmulWindowSse(dstSlice, src0Slice, src1Slice, winSlice, len);
        // ```
        // SAFETY: SSE2 is baseline on x86-64; the slices were re-bounded by `fmul_window` to
        // exactly the lengths `fmul_window_sse` reads and writes.
        unsafe { fmul_window_sse(dst_slice, src0_slice, src1_slice, win_slice, len) };
        // What:
        //     `return;` ends this branch early so the scalar fallback is not also compiled into the x86-64 path.
        // Why:
        //     Both the SIMD twin and the scalar fallback would otherwise run,
        //     writing the output twice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return;
    }
    #[cfg(all(feature = "simd", target_arch = "aarch64"))]
    {
        crate::prof::count(crate::prof::Kernel::FmulWindow, true, len);
        // What:
        //     `unsafe { fmul_window_neon(...) }` calls the unsafe aarch64 twin with the same four views.
        // Why:
        //     NEON is baseline on aarch64, and the lengths are the same ones `fmul_window` proved.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fmulWindowNeon(dstSlice, src0Slice, src1Slice, winSlice, len);
        // ```
        // SAFETY: NEON is baseline on aarch64; bounds as for `fmul_window_sse`.
        unsafe { fmul_window_neon(dst_slice, src0_slice, src1_slice, win_slice, len) };
        // What:
        //     Early return as in the x86-64 branch.
        // Why:
        //     Skip the scalar fallback after the NEON twin already wrote the output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        return;
    }
    // What:
    //     The `#[allow(unreachable_code)]` attribute stops Clippy from warning that on SIMD targets
    //     the SIMD branch always returns before this code is reached.
    //     `crate::prof::count(..., false, len)` records that the scalar path ran,
    //     and `fmul_window_scalar(..., 0)` does the whole overlap from index zero.
    // Why:
    //     CPUs without SIMD or builds with `--no-default-features` still need the same arithmetic,
    //     and the profiler wants to know which path a machine took.
    // Gotcha:
    //     `#[allow(...)]` here silences only the unreachable-code warning, not any arithmetic warning.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // prof.count(Kernel.FmulWindow, false, len);
    // fmulWindowScalar(dstSlice, src0Slice, src1Slice, winSlice, len, 0);
    // ```
    #[allow(unreachable_code)]
    {
        crate::prof::count(crate::prof::Kernel::FmulWindow, false, len);
        fmul_window_scalar(dst_slice, src0_slice, src1_slice, win_slice, len, 0);
    }
}

/// What:
///     The scalar body of [`fmul_window`],
///     handling outputs with index `t >= from`.
///     `from` is the first sample index not already written by a SIMD twin,
///     so a twin of any length can call this to finish the tail.
///     `f32` is a 32-bit floating point number;
///     its siblings are `f64` (64-bit precision,
///     used for the oracle formulas) and `f16` (half precision).
///     `fmul_window` keeps `f32` because AAC's output is stored as 32-bit samples and the player's audio path uses them.
/// Why:
///     One loop serves the pure scalar build and the SIMD tails,
///     so the last samples of a vectorised call cannot drift from the scalar result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fmulWindowScalar(
///   dst: Float32Array, src0: Float32Array, src1: Float32Array, win: Float32Array,
///   len: number, from: number,
/// ): void;
/// ```
#[inline(always)]
fn fmul_window_scalar(
    dst: &mut [f32],
    src0: &[f32],
    src1: &[f32],
    win: &[f32],
    len: usize,
    from: usize,
) {
    // What:
    //     `for t in from..len` is a half-open range loop over the sample index.
    //     `t` counts the rising half (`0..len`) and `jj = 2 * len - 1 - t` its mirror in the falling half.
    // Why:
    //     The pair of outputs `dst[t]` and `dst[jj]` is computed from the same four values,
    //     so one loop iteration writes both ends of the window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let t = from; t < len; t++) {
    //   const jj = 2 * len - 1 - t;
    //   const s0 = src0[t];
    //   const s1 = src1[len - 1 - t];
    //   const wi = win[t];
    //   const wj = win[jj];
    //   dst[t] = s0 * wj - s1 * wi;
    //   dst[jj] = s0 * wi + s1 * wj;
    // }
    // ```
    for t in from..len {
        let jj = 2 * len - 1 - t;
        // What:
        //     `let (s0, s1) = (src0[t], src1[len - 1 - t])` and the same for the two window values
        //     read one value from each stream: the previous frame forward and this frame reversed.
        // Why:
        //     Reversing one input in the addend is what makes the two halves orthogonal,
        //     and the short names keep the four-line arithmetic readable.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const s0 = src0[t], s1 = src1[len - 1 - t];
        // const wi = win[t], wj = win[jj];
        // ```
        let (s0, s1) = (src0[t], src1[len - 1 - t]);
        let (wi, wj) = (win[t], win[jj]);
        // What:
        //     `dst[t]` and `dst[jj]` are the two output samples:
        //     `s0 * wj - s1 * wi` fades the old frame out, and `s0 * wi + s1 * wj` fades the new frame in.
        //     The subtraction is the rotated sign that cancels the transform's alias.
        // Why:
        //     These are the exact expressions of FFmpeg's `vector_fmul_window`,
        //     kept in the same multiply-before-add order so SIMD and scalar produce bit-identical results.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // dst[t] = s0 * wj - s1 * wi;
        // dst[jj] = s0 * wi + s1 * wj;
        // ```
        dst[t] = s0 * wj - s1 * wi;
        dst[jj] = s0 * wi + s1 * wj;
    }
}

/// What:
///     The SSE twin of [`fmul_window`],
///     written with x86-64 SSE intrinsics from `std::arch::x86_64`.
///     SIMD means single instruction,
///     multiple data:
///     one `_mm_mul_ps` multiplies four `f32` lanes at once.
///     `_mm_shuffle_ps::<0x1B>` reverses the four lanes of one register
///     because the second input is read backwards.
///     `t` counts rising-half samples in steps of four.
/// Why:
///     Four samples per loop iteration cut the instruction count of the window,
///     and the shuffle performs the mirror without an indexed load per lane.
///     The scalar tail in `fmul_window_scalar` runs for lengths that are not a multiple of four.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No direct TS equivalent; the scalar loop is the meaning, executed four lanes per x86 instruction.
/// function fmulWindowSse(dst: Float32Array, src0: Float32Array, src1: Float32Array, win: Float32Array, len: number): void;
/// ```
///
/// # Safety
/// `dst.len() == win.len() == 2 * len`,
/// `src0.len() == src1.len() == len`.
/// A trip at `t` (`t + 4 <= len`) touches `src0/win/dst[t..t + 4]`,
/// `src1[len - 4 - t..len - t]` and `win/dst[2 * len - 4 - t..2 * len - t]`.
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
unsafe fn fmul_window_sse(
    dst: &mut [f32],
    src0: &[f32],
    src1: &[f32],
    win: &[f32],
    len: usize,
) {
    // What:
    //     The inner `unsafe` block holds the intrinsic calls.
    //     Edition 2024 requires an explicit `unsafe` block inside an `unsafe fn`.
    //     The four `_mm_loadu_ps` calls load four unaligned `f32` values into x86 registers.
    // Why:
    //     Every pointer offset is a function of the loop counter and the slice lengths the caller checked,
    //     so this block meets the function's safety comment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Intrinsics have no TS type; they are x86 instructions.
    // ```
    // SAFETY: the caller meets this function's # Safety contract: feature check and listed slice bounds.
    unsafe {
        // What:
        //     `use std::arch::x86_64::*;` brings the SSE intrinsic functions and `__m128` register type into scope.
        //     A local `use` keeps the vendor types inside this function instead of importing them for every target.
        // Why:
        //     The module compiles on aarch64 too, where this function does not exist,
        //     and a top-level import of x86 intrinsics would fail to resolve there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // Built in, but compiler-specific; TS has no SIMD intrinsic module.
        // ```
        /// What:
        ///     `std::arch::x86_64::*` imports the x86-64 SSE intrinsic functions and the `__m128` register type.
        /// Why:
        ///     The SSE twin uses `_mm_loadu_ps`,
        ///     `_mm_shuffle_ps`,
        ///     `_mm_mul_ps` and their relatives inside this function only.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // Built in, but compiler-specific; TS has no SIMD intrinsic module.
        /// ```
        use std::arch::x86_64::*;
        // What:
        //     `let (d, s0p, s1p, w)` takes raw pointers to the four slices' first elements.
        //     `as_mut_ptr()` / `as_ptr()` is Rust's way to get a C-style pointer;
        //     a pointer can be offset by a byte or element count without bounds checks.
        // Why:
        //     Intrinsic load and store functions take pointers and an offset,
        //     which avoids re-checking slice bounds in every lane.
        // Gotcha:
        //     A raw pointer has no lifetime or length attached;
        //     the surrounding `unsafe` contract is what makes the offsets valid.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // No pointer type; typed array indexing is bounds-checked by the runtime.
        // ```
        let (d, s0p, s1p, w) = (dst.as_mut_ptr(), src0.as_ptr(), src1.as_ptr(), win.as_ptr());
        // What:
        //     `let mut t = 0;` starts the four-sample loop counter at zero bytes of offset.
        // Why:
        //     The loop consumes rising-half samples from the start;
        //     the scalar tail receives `t` where the vector loop stops.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let t = 0;
        // ```
        let mut t = 0;
        // What:
        //     `while t + 4 <= len` runs only while four full samples remain.
        // Why:
        //     One SSE load reads exactly four lanes,
        //     so a remainder shorter than four must be left to `fmul_window_scalar`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (t + 4 <= len) { ... t += 4; }
        // ```
        while t + 4 <= len {
            // What:
            //     `_mm_loadu_ps(s0p.add(t))` loads `src0[t..t + 4]` into a register,
            //     and `_mm_loadu_ps(w.add(t))` loads `win[t..t + 4]`.
            //     `s1p.add(len - 4 - t)` starts four elements before the reversed end of `src1`,
            //     and `_mm_shuffle_ps::<0x1B>` reverses the four lanes so `s1` holds `src1[len - 1 - t]` downwards.
            //     `wj` does the same with the falling half `win[2 * len - 4 - t..]`.
            // Why:
            //     Loading the reversed window and input is one unaligned load plus one shuffle
            //     instead of four scalar loads in reverse order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const s0 = load4(src0, t);
            // const wi = load4(win, t);
            // const s1 = reverse4(load4(src1, len - 4 - t));
            // const wj = reverse4(load4(win, 2 * len - 4 - t));
            // ```
            let s0 = _mm_loadu_ps(s0p.add(t));
            let wi = _mm_loadu_ps(w.add(t));
            let s1 = _mm_shuffle_ps::<0x1B>(
                _mm_loadu_ps(s1p.add(len - 4 - t)),
                _mm_loadu_ps(s1p.add(len - 4 - t)),
            );
            let wj = _mm_shuffle_ps::<0x1B>(
                _mm_loadu_ps(w.add(2 * len - 4 - t)),
                _mm_loadu_ps(w.add(2 * len - 4 - t)),
            );
            // What:
            //     `_mm_sub_ps(_mm_mul_ps(s0, wj), _mm_mul_ps(s1, wi))` is the scalar `s0 * wj - s1 * wi` on four lanes,
            //     stored with `_mm_storeu_ps(d.add(t), ...)` into the rising half.
            //     `hi = _mm_add_ps(_mm_mul_ps(s0, wi), _mm_mul_ps(s1, wj))` is the mirrored sum,
            //     and the second store writes it reversed with another shuffle into the falling half.
            // Why:
            //     Separate multiply and subtract/add mirror the scalar expressions exactly,
            //     which is why the result is bit-identical.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // store4(dst, t, sub4(mul4(s0, wj), mul4(s1, wi)));
            // const hi = add4(mul4(s0, wi), mul4(s1, wj));
            // store4(dst, 2 * len - 4 - t, reverse4(hi));
            // ```
            _mm_storeu_ps(d.add(t), _mm_sub_ps(_mm_mul_ps(s0, wj), _mm_mul_ps(s1, wi)));
            let hi = _mm_add_ps(_mm_mul_ps(s0, wi), _mm_mul_ps(s1, wj));
            _mm_storeu_ps(d.add(2 * len - 4 - t), _mm_shuffle_ps::<0x1B>(hi, hi));
            // What:
            //     `t += 4;` advances to the next four rising-half samples.
            // Why:
            //     Each iteration writes two groups of four outputs and consumes four input samples.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // t += 4;
            // ```
            t += 4;
        }
        // What:
        //     `fmul_window_scalar(dst, src0, src1, win, len, t)` finishes samples `t..len` with the scalar loop.
        // Why:
        //     Any remainder of one to three samples still needs the same arithmetic.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fmulWindowScalar(dst, src0, src1, win, len, t);
        // ```
        fmul_window_scalar(dst, src0, src1, win, len, t);
    }
}

/// What:
///     The NEON twin of [`fmul_window`] for aarch64,
///     written with `std::arch::aarch64` intrinsics.
///     `vld1q_f32` loads four `f32` lanes,
///     `vmulq_f32` and `vsubq_f32` / `vaddq_f32` do the arithmetic,
///     and `vst1q_f32` stores four lanes.
///     The nested `rev4` helper reverses the four lanes with `vrev64q_f32` and `vextq_f32::<2>`.
/// Why:
///     It is the aarch64 counterpart of the SSE twin,
///     using the same number of lanes and the same operation order so both architectures decode identically.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No direct TS equivalent; the scalar loop is the meaning, executed four lanes per aarch64 instruction.
/// function fmulWindowNeon(dst: Float32Array, src0: Float32Array, src1: Float32Array, win: Float32Array, len: number): void;
/// ```
///
/// # Safety
/// As for `fmul_window_sse`.
#[cfg(all(feature = "simd", target_arch = "aarch64"))]
#[target_feature(enable = "neon")]
unsafe fn fmul_window_neon(
    dst: &mut [f32],
    src0: &[f32],
    src1: &[f32],
    win: &[f32],
    len: usize,
) {
    // What:
    //     The inner `unsafe` block enables the NEON intrinsics in edition 2024.
    //     The `#[target_feature(enable = "neon")]` attribute on the function tells LLVM it may emit NEON instructions.
    // Why:
    //     NEON is baseline on aarch64, and the lengths match the same safety contract as the SSE twin.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Intrinsics have no TS type; they are aarch64 instructions.
    // ```
    // SAFETY: the caller meets this function's # Safety contract: NEON is
    // baseline on aarch64 and every pointer offset stays within the listed slices.
    unsafe {
        // What:
        //     `use std::arch::aarch64::*;` brings the NEON intrinsic functions and `float32x4_t` into scope
        //     only inside this function, which is compiled only on aarch64.
        // Why:
        //     Other targets have no such module, so a top-level import would break them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // Built in, but compiler-specific; TS has no SIMD intrinsic module.
        // ```
        /// What:
        ///     `std::arch::aarch64::*` imports the NEON intrinsic functions and the `float32x4_t` register type.
        /// Why:
        ///     The NEON twin uses `vld1q_f32`,
        ///     `vmulq_f32`,
        ///     `vst1q_f32` and their relatives inside this function only.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// // Built in, but compiler-specific; TS has no SIMD intrinsic module.
        /// ```
        use std::arch::aarch64::*;
        /// What:
        ///     `rev4(v: float32x4_t) -> float32x4_t` reverses the four `f32` lanes of one register.
        ///     `vrev64q_f32` swaps each 64-bit pair's halves,
        ///     then `vextq_f32::<2>` rotates the vector by two lanes,
        ///     which turns `[a, b, c, d]` into `[d, c, b, a]`.
        /// Why:
        ///     The reversed input and window are loaded as ascending lanes,
        ///     and one register shuffle gives the descending order the formula needs.
        /// Gotcha:
        ///     It is `unsafe` only because all NEON intrinsics are in edition 2024's unsafe model;
        ///     it touches registers alone.
        ///
        /// # Safety
        ///
        /// NEON must be available (baseline on aarch64);
        /// register-only,
        /// no memory.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// function rev4(v: Float32Array): Float32Array { return v.slice().reverse(); }
        /// ```
        #[inline(always)]
        unsafe fn rev4(v: float32x4_t) -> float32x4_t {
            // What:
            //     `let r = vrev64q_f32(v);` swaps the two 32-bit lanes inside each 64-bit pair of the register.
            //     `return vextq_f32::<2>(r, r);` extracts the register starting two lanes later,
            //     rotating by 32 bits and completing the reversal.
            // Why:
            //     The two NEON instructions together give the same lane order as one x86 shuffle.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const r = swapPairs(v);
            // return rotateByTwoLanes(r);
            // ```
            // SAFETY: NEON is baseline on aarch64 and the operations touch registers only.
            unsafe {
                let r = vrev64q_f32(v);
                return vextq_f32::<2>(r, r);
            }
        }
        // What:
        //     Raw pointers to the four slices, as in `fmul_window_sse`.
        // Why:
        //     The NEON load and store intrinsics take pointers plus element offsets.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // No pointer type; typed array indexing is bounds-checked.
        // ```
        let (d, s0p, s1p, w) = (dst.as_mut_ptr(), src0.as_ptr(), src1.as_ptr(), win.as_ptr());
        // What:
        //     `let mut t = 0;` starts the four-lane loop at sample zero.
        // Why:
        //     The scalar tail takes over where this counter stops.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let t = 0;
        // ```
        let mut t = 0;
        // What:
        //     `while t + 4 <= len` iterates whole groups of four samples.
        // Why:
        //     One NEON load reads four lanes, so a shorter remainder goes to the scalar loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (t + 4 <= len) { ... t += 4; }
        // ```
        while t + 4 <= len {
            // What:
            //     `vld1q_f32(s0p.add(t))` loads `src0[t..t + 4]`;
            //     `vld1q_f32(w.add(t))` loads `win[t..t + 4]`;
            //     `rev4(vld1q_f32(...))` loads and reverses the second input and the falling window.
            // Why:
            //     Loading ascending and reversing in registers avoids descending address arithmetic.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const s0 = load4(src0, t);
            // const wi = load4(win, t);
            // const s1 = reverse4(load4(src1, len - 4 - t));
            // const wj = reverse4(load4(win, 2 * len - 4 - t));
            // ```
            let s0 = vld1q_f32(s0p.add(t));
            let wi = vld1q_f32(w.add(t));
            let s1 = rev4(vld1q_f32(s1p.add(len - 4 - t)));
            let wj = rev4(vld1q_f32(w.add(2 * len - 4 - t)));
            // What:
            //     The first `vst1q_f32` stores `s0 * wj - s1 * wi` to the rising half.
            //     The second computes `hi = s0 * wi + s1 * wj` and stores its reversal to the falling half.
            // Why:
            //     These are the same two expressions as the scalar loop, four lanes at a time.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // store4(dst, t, sub4(mul4(s0, wj), mul4(s1, wi)));
            // const hi = add4(mul4(s0, wi), mul4(s1, wj));
            // store4(dst, 2 * len - 4 - t, reverse4(hi));
            // ```
            vst1q_f32(d.add(t), vsubq_f32(vmulq_f32(s0, wj), vmulq_f32(s1, wi)));
            let hi = vaddq_f32(vmulq_f32(s0, wi), vmulq_f32(s1, wj));
            vst1q_f32(d.add(2 * len - 4 - t), rev4(hi));
            // What:
            //     `t += 4;` moves to the next four input samples.
            // Why:
            //     Each trip writes four outputs at both ends of the window.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // t += 4;
            // ```
            t += 4;
        }
        // What:
        //     `fmul_window_scalar(dst, src0, src1, win, len, t)` finishes the remaining samples.
        // Why:
        //     The tail shorter than four samples still needs the exact same arithmetic.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // fmulWindowScalar(dst, src0, src1, win, len, t);
        // ```
        fmul_window_scalar(dst, src0, src1, win, len, t);
    }
}

/// What:
///     The indexed reference form of [`fmul_window`],
///     kept only in test builds as the bit-exact oracle.
///     It repeats the same loop inline without re-slicing or SIMD,
///     so a test can compare every `f32` value's bit pattern (`to_bits()`).
/// Why:
///     The SIMD twins are trusted only because this simple form agrees with them bit for bit;
///     the `fmul_window_matches_reference` test drives both over a range of lengths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fmulWindowReference(dst: Float32Array, src0: Float32Array, src1: Float32Array, win: Float32Array, len: number): void {
///   for (let t = 0; t < len; t++) { /* same four products */ }
/// }
/// ```
#[cfg(test)]
pub(super) fn fmul_window_reference(
    dst: &mut [f32],
    src0: &[f32],
    src1: &[f32],
    win: &[f32],
    len: usize,
) {
    // What:
    //     `for t in 0..len` walks every rising-half sample from zero to `len - 1`.
    // Why:
    //     A plain scalar loop with no early exit is the easiest shape to verify against the x86 and ARM paths.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let t = 0; t < len; t++) {
    //   const jj = 2 * len - 1 - t;
    //   const s0 = src0[t], s1 = src1[len - 1 - t];
    //   const wi = win[t], wj = win[jj];
    //   dst[t] = s0 * wj - s1 * wi;
    //   dst[jj] = s0 * wi + s1 * wj;
    // }
    // ```
    for t in 0..len {
        let jj = 2 * len - 1 - t;
        let s0 = src0[t];
        let s1 = src1[len - 1 - t];
        let wi = win[t];
        let wj = win[jj];
        dst[t] = s0 * wj - s1 * wi;
        dst[jj] = s0 * wi + s1 * wj;
    }
}
