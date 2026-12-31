//! What:
//!     The 18 long-block IMDCT dot products computed directly,
//!     written once in portable Rust and three times in SIMD intrinsics:
//!     AVX on x86-64,
//!     NEON on AArch64,
//!     and wasm SIMD128 on wasm32.
//! Why:
//!     These functions turn one subband's 18 frequency lines into the 18 independent samples of the
//!     36-sample inverse MDCT;
//!     the other 18 samples are exact mirrors.
//!     The scalar body is the definition,
//!     and the three SIMD twins are written so every output still sums its terms in the same order,
//!     which lets tests assert equality bit for bit instead of a tolerance.
//!
//! What the sound gets:
//!     For output `j` with source row `n = IMDCT_N[j]`,
//!     the value is `sum over k = 0..18 of lines[k] * cos36[n][k]`.
//!     For example,
//!     output row `n = 0` with lines `[1, 0, 0, ...]` is just `cos36[0][0]`,
//!     about `0.6756`;
//!     the same single `1` at frequency line `k = 1` gives `cos36[0][1]`,
//!     about `0.4123`.
//!     Those 18 cosine-weighted sums become the first half of the long block's time samples,
//!     and the mirror rules give the other 18 without another multiply.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function imdct36Scalar(lines: Float32Array, out: Float32Array): void;
//! function imdct36Simd(lines: Float32Array, out: Float32Array): void;
//! ```

/// What:
///     `use super::cosine_and_window_tables::cos36_t;` imports the cached transposed long cosine
///     table from the sibling table module.
///     The table has shape `[[f32; 24]; 18]`:
///     18 rows for frequency lines `k`,
///     24 columns for output lanes,
///     with the last 6 columns padding.
/// Why:
///     Every one of the four kernels below reads this transposed table,
///     because its lane-per-output layout is what lets the scalar loop keep independent accumulators
///     and the SIMD loop load eight outputs in one instruction.
///     The sibling `Kernels::cos36` is row-major by output and stays the source the transpose copies once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cos36T } from './cosine_and_window_tables.ts';
/// ```
use super::cosine_and_window_tables::cos36_t;

/// What:
///     `imdct36_avx` computes the 18 long-block dot products into `out[0..18]` using eight-lane AVX registers,
///     leaving `out[18..24]` as padding lanes.
///     Its siblings are [`imdct36_neon`] for AArch64,
///     [`imdct36_wasm`] for wasm SIMD128,
///     and [`imdct36_scalar`] for every CPU without one of those.
///     Each accumulator vector holds 8 output lanes,
///     and three vectors cover the 24 columns of `cos36_t`.
///     This is the **D6** form:
///     the natural loop reduces over `k` for one output at a time,
///     while this loop reduces over `k` outside and accumulates all outputs side by side.
/// Why:
///     The lane owns one output sample,
///     so each lane still adds its 18 terms in the original `k = 0..17` order with a separate multiply and add,
///     never a fused multiply-add that would round once instead of twice.
///     Float multiplication is commutative and exact,
///     so `c * x` here equals the scalar expression `x * c` bit for bit.
///     The test `imdct_simd_matches_scalar` pins that equality.
///
/// # Safety
///     The caller must have checked that the CPU supports AVX before calling this function,
///     because every intrinsic here executes an AVX instruction that would fault on an older CPU.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function imdct36Avx(lines: Float32Array, out: Float32Array): void {
///   let acc = [vec8(0), vec8(0), vec8(0)];
///   for (let k = 0; k < 18; k++) {
///     const x = splat8(lines[k]);
///     for (let v = 0; v < 3; v++) acc[v] = add8(acc[v], mul8(load8(cos36T[k], v), x));
///   }
///   for (let v = 0; v < 3; v++) store8(out, v, acc[v]);
/// }
/// ```
#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx")]
unsafe fn imdct36_avx(
    lines: &[f32],
    out: &mut [f32; 24],
) {
    /// What:
    ///     `use std::arch::x86_64::*;` imports the x86-64 intrinsic functions and types,
    ///     such as `_mm256_setzero_ps`,
    ///     `_mm256_loadu_ps`,
    ///     `_mm256_mul_ps` and `_mm256_add_ps`.
    ///     Its siblings are the portable `f32` arithmetic and the `std::arch::aarch64` or
    ///     `std::arch::wasm32` intrinsic modules;
    ///     this file compiles this import only on x86-64.
    /// Why:
    ///     The function body is built from those explicit AVX operations instead of compiler auto-vectorization,
    ///     so each output's addition order and separate multiply/add stay exactly as written.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in, using an AVX SIMD library whose intrinsics map to these names.
    /// ```
    use std::arch::x86_64::*;
    // What:
    //     `let Some(lines_rows) = lines.first_chunk::<18>() else { return; };` asks the slice for
    //     its first 18 elements as a fixed-size `&[f32; 18]` reference.
    //     `let ... else` is Rust's early-exit binding:
    //     if the slice has fewer than 18 elements,
    //     the `else` branch returns from the function without writing `out`;
    //     otherwise `lines_rows` is the borrowed fixed-size view.
    //     The `Some(...)` wrapper is `Option`'s present variant,
    //     and `&` means the array is borrowed, not copied.
    // Why:
    //     A variable-length `&[f32]` cannot tell the compiler its length,
    //     so the eighteen broadcasts below each carried a bounds check in the original code.
    //     Every caller passes exactly 18 lines,
    //     and the fixed-size reference removes those checks from the inner loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (lines.length < 18) return;
    // const linesRows = lines.subarray(0, 18);
    // ```
    let Some(lines_rows) = lines.first_chunk::<18>() else {
        return;
    };
    // What:
    //     `let ct = cos36_t();` borrows the cached transposed table as `&'static [[f32; 24]; 18]`.
    // Why:
    //     The row for frequency line `k` is the 24-lane vector of cosines this function multiplies
    //     by `lines_rows[k]`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ct = cos36T();
    // ```
    let ct = cos36_t();
    // What:
    //     `#[allow(unused_unsafe)]` silences a lint about the `unsafe` call in the next line,
    //     and `let mut acc = [unsafe { _mm256_setzero_ps() }; 3];` creates three all-zero
    //     8-lane float vectors.
    //     `_mm256_setzero_ps` returns the AVX register type `__m256`;
    //     the array repeat syntax `[value; 3]` fills 3 slots with that value.
    //     The `unsafe` block around `_mm256_setzero_ps()` is present for the crate's minimum Rust
    //     version 1.85 even though newer compilers consider it safe.
    // Why:
    //     Every output accumulator starts at positive zero,
    //     which matters for the sign of a zero result when every product is `-0.0`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const acc: Vec8[] = [vec8(0), vec8(0), vec8(0)];
    // ```
    // SAFETY: a register constant -- no memory access; the ISA is this fn's contract. Redundant from Rust 1.86 (safe target-feature calls), required at the crate's MSRV (1.85).
    #[allow(unused_unsafe)]
    let mut acc = [unsafe { _mm256_setzero_ps() }; 3];
    // What:
    //     `for (k, row) in ct.iter().enumerate()` walks the 18 table rows,
    //     giving each row's frequency index `k` and its borrowed 24-float slice `row`.
    // Why:
    //     The outer loop is over frequency lines so every output lane accumulates its terms in `k`
    //     order,
    //     while all output lanes advance together inside one iteration.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let k = 0; k < 18; k++) {
    //   const row = ct[k];
    // ```
    for (k, row) in ct.iter().enumerate() {
        // What:
        //     The `unsafe { ... }` block promises the AVX assumptions hold and groups the raw pointer
        //     loads and stores.
        //     `let x = _mm256_set1_ps(lines_rows[k]);` broadcasts the one scalar frequency line
        //     `lines_rows[k]` into all eight lanes of a vector named `x`.
        //     The `row.as_ptr().add(v * 8)` expression computes a raw pointer to lane group `v`
        //     inside `row`;
        //     `_mm256_loadu_ps` loads 8 unaligned `f32`s from it.
        //     `_mm256_mul_ps(c, x)` multiplies lanes,
        //     and `_mm256_add_ps(*accv, ...)` accumulates into the `v`-th output vector through the
        //     mutable reference `accv`.
        // Gotcha:
        //     `*accv` dereferences a mutable reference to the vector;
        //     assigning `*accv = ...` replaces the vector in the array slot.
        // Why:
        //     Each of the three vector accumulators receives its own 8 output lanes for this `k`,
        //     with separate multiply and add in the original order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   const x = splat8(linesRows[k]);
        //   for (let v = 0; v < 3; v++) {
        //     const c = load8(row, v * 8);
        //     acc[v] = add8(acc[v], mul8(c, x));
        //   }
        // }
        // ```
        // SAFETY: `row` is `[f32; 24]` (`cos36_t`); `v * 8 + 8 <= 24` for `v < 3`. AVX per this fn's contract.
        unsafe {
            let x = _mm256_set1_ps(lines_rows[k]);
            for (v, accv) in acc.iter_mut().enumerate() {
                let c = _mm256_loadu_ps(row.as_ptr().add(v * 8));
                *accv = _mm256_add_ps(*accv, _mm256_mul_ps(c, x));
            }
        }
    }
    // What:
    //     `for (v, accv) in acc.iter().enumerate()` walks the three finished vector accumulators,
    //     then inside `unsafe`, `_mm256_storeu_ps(out.as_mut_ptr().add(v * 8), *accv)` writes each
    //     8-float lane group into `out[v * 8 .. v * 8 + 8]`.
    // Why:
    //     The caller receives the 18 meaningful lane results in `out[0..18]` and the padding lanes
    //     in `out[18..24]`,
    //     matching the scalar function's output layout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let v = 0; v < 3; v++) store8(out, v * 8, acc[v]);
    // ```
    for (v, accv) in acc.iter().enumerate() {
        // What:
        //     The `unsafe` block stores one 8-lane vector at the raw pointer offset `v * 8`;
        //     `as_mut_ptr()` borrows `out`'s start pointer for writing,
        //     and `.add(v * 8)` advances it by `v` groups of eight floats.
        // Why:
        //     It writes the finished accumulators to the caller's fixed-size output array.
        //
        // SAFETY: `out` is `[f32; 24]`; `v * 8 + 8 <= 24` for `v < 3`.
        // In TS you'd write (pseudocode):
        // ```ts
        // store8(out, v * 8, accv);
        // ```
        unsafe { _mm256_storeu_ps(out.as_mut_ptr().add(v * 8), *accv) };
    }
}

/// What:
///     `imdct36_neon` is the AArch64 NEON twin of [`imdct36_avx`]:
///     it computes the same 18 long-block dot products into `out[0..18]` with four-lane NEON
///     registers and six accumulators.
///     Its siblings are [`imdct36_avx`],
///     [`imdct36_wasm`] and [`imdct36_scalar`];
///     NEON is baseline on AArch64,
///     so unlike AVX it needs no runtime feature check.
/// Why:
///     Each of the six accumulators owns four outputs,
///     and every lane keeps its 18 additions in `k` order using separate `vmulq_f32` and `vaddq_f32` instructions.
///     It never uses `vfmaq_f32` (the fused multiply-add),
///     because fused rounding would differ by one bit where the scalar code rounds after the multiply
///     and again after the add.
///     The test `imdct_simd_matches_scalar` pins the equality,
///     including under qemu-aarch64.
///
/// # Safety
///     NEON is baseline on AArch64;
///     the only obligation is that `lines` holds at least 18 elements,
///     which the function itself checks with `first_chunk::<18>()`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function imdct36Neon(lines: Float32Array, out: Float32Array): void {
///   let acc = Array.from({ length: 6 }, () => vec4(0));
///   for (let k = 0; k < 18; k++) {
///     const x = splat4(lines[k]);
///     for (let v = 0; v < 6; v++) acc[v] = add4(acc[v], mul4(load4(cos36T[k], v * 4), x));
///   }
///   for (let v = 0; v < 6; v++) store4(out, v * 4, acc[v]);
/// }
/// ```
#[cfg(target_arch = "aarch64")]
unsafe fn imdct36_neon(
    lines: &[f32],
    out: &mut [f32; 24],
) {
    /// What:
    ///     `use std::arch::aarch64::*;` imports the AArch64 NEON intrinsic functions and types,
    ///     such as `vdupq_n_f32`,
    ///     `vld1q_f32`,
    ///     `vmulq_f32` and `vaddq_f32`.
    ///     Its siblings are the x86-64 and wasm intrinsic modules and portable scalar arithmetic;
    ///     this import exists only on AArch64.
    /// Why:
    ///     The function needs explicit four-lane operations to keep each output's separate multiply
    ///     and add in the original order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in, using an AArch64 NEON SIMD library mapping to these intrinsics.
    /// ```
    use std::arch::aarch64::*;
    // What:
    //     `let Some(lines_rows) = lines.first_chunk::<18>() else { return; };` binds the first 18
    //     lines as a fixed `&[f32; 18]` or returns early when the slice is shorter.
    // Why:
    //     The fixed-size borrow removes bounds checks from the inner loop,
    //     and every real caller passes 18 lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (lines.length < 18) return;
    // const linesRows = lines.subarray(0, 18);
    // ```
    let Some(lines_rows) = lines.first_chunk::<18>() else {
        return;
    };
    // What:
    //     `let ct = cos36_t();` borrows the shared transposed long cosine table.
    // Why:
    //     Its 18 rows by 24 columns give one four-lane load per frequency line and accumulator.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ct = cos36T();
    // ```
    let ct = cos36_t();
    // What:
    //     `#[allow(unused_unsafe)]` silences the version-specific lint,
    //     and `let mut acc = [unsafe { vdupq_n_f32(0.0) }; 6];` makes six all-zero four-lane
    //     vectors.
    //     `vdupq_n_f32(0.0)` broadcasts the scalar `0.0` into all four NEON lanes,
    //     and `[value; 6]` repeats the register six times in an array.
    // Why:
    //     Six vectors of four lanes cover all 24 columns of `cos36_t`,
    //     starting from positive zero so zero-sign results match the scalar path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const acc: Vec4[] = Array.from({ length: 6 }, () => vec4(0));
    // ```
    // SAFETY: a register constant -- no memory access; the ISA is this fn's contract. Redundant from Rust 1.86 (safe target-feature calls), required at the crate's MSRV (1.85).
    #[allow(unused_unsafe)]
    let mut acc = [unsafe { vdupq_n_f32(0.0) }; 6];
    // What:
    //     `for (k, row) in ct.iter().enumerate()` walks the 18 frequency rows of the transposed
    //     table.
    // Why:
    //     `k` is the order every output lane accumulates its terms,
    //     and `row` is the cosine vector for frequency line `k`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let k = 0; k < 18; k++) {
    //   const row = ct[k];
    // ```
    for (k, row) in ct.iter().enumerate() {
        // What:
        //     The `unsafe` block holds the NEON loads and arithmetic.
        //     `vdupq_n_f32(lines_rows[k])` broadcasts frequency line `k` to four lanes in `x`;
        //     `vld1q_f32(row.as_ptr().add(v * 4))` loads lanes `v * 4 .. v * 4 + 4`;
        //     `vmulq_f32(c, x)` multiplies and `vaddq_f32(*accv, ...)` adds into the `v`-th
        //     accumulator.
        // Why:
        //     Every output lane receives the same multiply then add order as the scalar loop,
        //     across six independent vectors.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   const x = splat4(linesRows[k]);
        //   for (let v = 0; v < 6; v++) {
        //     const c = load4(row, v * 4);
        //     acc[v] = add4(acc[v], mul4(c, x));
        //   }
        // }
        // ```
        // SAFETY: `row` is `[f32; 24]` (`cos36_t`); `v * 4 + 4 <= 24` for `v < 6`.
        unsafe {
            let x = vdupq_n_f32(lines_rows[k]);
            for (v, accv) in acc.iter_mut().enumerate() {
                let c = vld1q_f32(row.as_ptr().add(v * 4));
                *accv = vaddq_f32(*accv, vmulq_f32(c, x));
            }
        }
    }
    // What:
    //     `for (v, accv) in acc.iter().enumerate()` walks the six finished accumulators and
    //     `vst1q_f32(out.as_mut_ptr().add(v * 4), *accv)` stores each four-lane vector into `out`.
    // Why:
    //     The 24 stored floats contain the 18 meaningful outputs followed by 6 padding lanes,
    //     ready for the caller's mirror and window step.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let v = 0; v < 6; v++) store4(out, v * 4, acc[v]);
    // ```
    for (v, accv) in acc.iter().enumerate() {
        // What:
        //     The `unsafe` store writes one four-float NEON vector to the output array at offset
        //     `v * 4`.
        // Why:
        //     It copies the finished dots to the caller without further arithmetic.
        //
        // SAFETY: `out` is `[f32; 24]`; `v * 4 + 4 <= 24` for `v < 6`.
        // In TS you'd write (pseudocode):
        // ```ts
        // store4(out, v * 4, accv);
        // ```
        unsafe { vst1q_f32(out.as_mut_ptr().add(v * 4), *accv) };
    }
}

/// What:
///     `imdct36_wasm` is the wasm SIMD128 twin of [`imdct36_neon`]:
///     the same 18 dot products in six four-lane `v128` accumulators with separate `f32x4_mul` and `f32x4_add`.
///     Its siblings are the AVX and NEON twins and the scalar function;
///     `simd128` is a compile-time feature,
///     so no runtime check is needed.
/// Why:
///     It gives wasm builds the same lane-per-output arithmetic and bit-for-bit results as the other architectures,
///     without fused multiply-add rounding.
///
/// # Safety
///     `simd128` is enabled at compile time;
///     the slice length is checked inside with `first_chunk::<18>()`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function imdct36Wasm(lines: Float32Array, out: Float32Array): void {
///   let acc = Array.from({ length: 6 }, () => vec4(0));
///   for (let k = 0; k < 18; k++) {
///     const x = splat4(lines[k]);
///     for (let v = 0; v < 6; v++) acc[v] = add4(acc[v], mul4(load4(cos36T[k], v * 4), x));
///   }
///   for (let v = 0; v < 6; v++) store4(out, v * 4, acc[v]);
/// }
/// ```
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
unsafe fn imdct36_wasm(
    lines: &[f32],
    out: &mut [f32; 24],
) {
    /// What:
    ///     `use std::arch::wasm32::*;` imports the wasm SIMD128 intrinsics,
    ///     such as `f32x4_splat`,
    ///     `v128_load`,
    ///     `f32x4_mul`,
    ///     `f32x4_add` and `v128_store`.
    ///     Its siblings are the x86-64 and AArch64 intrinsic modules and scalar arithmetic;
    ///     this file compiles it only when the wasm `simd128` feature is on.
    /// Why:
    ///     The body uses four-lane `v128` values directly to keep the multiply and add order exact.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // Built in, using a wasm SIMD library mapping to these intrinsics.
    /// ```
    use std::arch::wasm32::*;
    // What:
    //     `let Some(lines_rows) = lines.first_chunk::<18>() else { return; };` borrows 18 lines as
    //     a fixed array or returns early if the slice is shorter.
    // Why:
    //     The fixed length eliminates bounds checks in the loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (lines.length < 18) return;
    // const linesRows = lines.subarray(0, 18);
    // ```
    let Some(lines_rows) = lines.first_chunk::<18>() else {
        return;
    };
    // What:
    //     `let ct = cos36_t();` borrows the 18-by-24 transposed long table.
    // Why:
    //     Row `k` holds the 24 cosine lanes this function multiplies by line `k`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ct = cos36T();
    // ```
    let ct = cos36_t();
    // What:
    //     `let mut acc = [f32x4_splat(0.0); 6];` makes six four-lane vectors filled with positive
    //     zero.
    //     `f32x4_splat` fills all four lanes of a `v128` with one `f32`.
    // Why:
    //     Six vectors cover 24 columns and start from the same positive zero as the scalar loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const acc: Vec4[] = Array.from({ length: 6 }, () => vec4(0));
    // ```
    let mut acc = [f32x4_splat(0.0); 6];
    // What:
    //     `for (k, row) in ct.iter().enumerate()` walks the 18 frequency rows with index `k`.
    // Why:
    //     Each row supplies the cosine vector for frequency line `k`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let k = 0; k < 18; k++) {
    //   const row = ct[k];
    // ```
    for (k, row) in ct.iter().enumerate() {
        // What:
        //     `let x = f32x4_splat(lines_rows[k]);` broadcasts the scalar line to four lanes.
        //     The `unsafe` block loads the cosine lanes from `row` with `v128_load` and calls
        //     `f32x4_mul` and `f32x4_add`.
        // Why:
        //     The inner loop accumulates all six groups of four outputs in the scalar addition order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   const x = splat4(linesRows[k]);
        //   for (let v = 0; v < 6; v++) {
        //     const c = load4(row, v * 4);
        //     acc[v] = add4(acc[v], mul4(c, x));
        //   }
        // }
        // ```
        let x = f32x4_splat(lines_rows[k]);
        for (v, accv) in acc.iter_mut().enumerate() {
            // What:
            //     The `unsafe` load reads four `f32`s from `row` at offset `v * 4`,
            //     reinterpreted as a 16-byte `v128` by `.cast()`;
            //     `*accv = f32x4_add(*accv, f32x4_mul(c, x))` updates the `v`-th accumulator.
            // Why:
            //     That is the separated multiply and add that keeps the result bit-identical to the
            //     scalar path.
            //
            // SAFETY: `row` is `[f32; 24]`; `v * 4 + 4 <= 24` for `v < 6`.
            // In TS you'd write (pseudocode):
            // ```ts
            //   acc[v] = add4(acc[v], mul4(load4(row, v * 4), x));
            // ```
            let c = unsafe { v128_load(row.as_ptr().add(v * 4).cast()) };
            *accv = f32x4_add(*accv, f32x4_mul(c, x));
        }
    }
    // What:
    //     `for (v, accv) in acc.iter().enumerate()` walks the six accumulators and stores each one
    //     with `v128_store(out.as_mut_ptr().add(v * 4).cast(), *accv)`.
    // Why:
    //     The caller gets 18 meaningful outputs in the first 18 slots and 6 padding slots after them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let v = 0; v < 6; v++) store4(out, v * 4, acc[v]);
    // ```
    for (v, accv) in acc.iter().enumerate() {
        // What:
        //     The `unsafe` store writes four floats at offset `v * 4` in `out`.
        // Why:
        //     The result is now in the same layout the scalar function produces.
        //
        // SAFETY: `out` is `[f32; 24]`; `v * 4 + 4 <= 24` for `v < 6`.
        // In TS you'd write (pseudocode):
        // ```ts
        // store4(out, v * 4, accv);
        // ```
        unsafe { v128_store(out.as_mut_ptr().add(v * 4).cast(), *accv) };
    }
}

/// What:
///     `imdct36_simd` chooses this architecture's SIMD dot-product twin at compile time:
///     AVX on x86-64,
///     NEON on AArch64,
///     SIMD128 on wasm32 with that feature,
///     and the scalar function on every other target.
///     Its siblings are the four underlying kernels it dispatches to.
///     On every architecture this crate ships,
///     the shipping long-subband path now calls the whole-subband kernel instead,
///     so this function stays as the dot-product oracle for `imdct_simd_matches_scalar`.
///     The simpler `imdct36_scalar` stays as the non-SIMD fallback.
/// Why:
///     One architecture-neutral entry point lets tests compare one SIMD result against one scalar
///     result without repeating the `#[cfg]` dispatch in every test.
///     It also keeps the older dot-product lane order as a second check on the whole-subband kernels.
///
/// # Safety
///     The caller must have checked [`crate::decode::isa::simd_available`],
///     because on x86-64 this function executes AVX instructions.
///     The shipping path asks `use_simd`,
///     which implies availability and applies the test-only override.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function imdct36Simd(lines: Float32Array, out: Float32Array): void {
///   // compile-time choice: AVX / NEON / wasm SIMD / scalar
/// }
/// ```
#[inline]
pub(super) unsafe fn imdct36_simd(
    lines: &[f32],
    out: &mut [f32; 24],
) {
    // What:
    //     Each `#[cfg(...)]` block only exists when compiling for that architecture and feature.
    //     On x86-64 the `unsafe { imdct36_avx(lines, out); }` block forwards the caller's AVX
    //     promise to the AVX kernel;
    //     the `SAFETY` comment beside it names that contract.
    // Why:
    //     A single function body dispatching at compile time means the tests call the same name on
    //     every host,
    //     and no unsupported intrinsic ever compiles on the wrong target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // On x86-64: imdct36Avx(lines, out);
    // ```
    #[cfg(target_arch = "x86_64")]
    // SAFETY: forwards this fn's contract (the caller checked `simd_available()`).
    unsafe {
        imdct36_avx(lines, out);
    }
    // What:
    //     On AArch64, `unsafe { imdct36_neon(lines, out) }` calls the NEON twin;
    //     NEON is baseline there but the function is still marked `unsafe` because its body uses
    //     intrinsics and a raw pointer store.
    // Why:
    //     AArch64 gets its four-lane twin without runtime detection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // On AArch64: imdct36Neon(lines, out);
    // ```
    #[cfg(target_arch = "aarch64")]
    // SAFETY: forwards this fn's contract (the caller checked `simd_available()`).
    unsafe {
        imdct36_neon(lines, out)
    }
    // What:
    //     On wasm32 with `simd128`, `unsafe { imdct36_wasm(lines, out) }` calls the wasm twin;
    //     the feature is fixed when the module is compiled.
    // Why:
    //     The wasm build gets the same exact lane order as the other SIMD targets.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // On wasm32 with simd128: imdct36Wasm(lines, out);
    // ```
    #[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
    // SAFETY: forwards this fn's contract (`simd128` is enabled).
    unsafe {
        imdct36_wasm(lines, out);
    }
    // What:
    //     The last block is compiled only on targets with none of the three SIMD twins;
    //     it calls `imdct36_scalar(lines, out)` with no `unsafe` because the scalar function is
    //     safe.
    // Why:
    //     The portable fallback keeps every other CPU correct.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Elsewhere: imdct36Scalar(lines, out);
    // ```
    #[cfg(not(any(
        target_arch = "x86_64",
        target_arch = "aarch64",
        all(target_arch = "wasm32", target_feature = "simd128")
    )))]
    imdct36_scalar(lines, out)
}

/// What:
///     `imdct36_scalar` is the portable definition of the 18 long-block dot products and the
///     fallback on targets without a SIMD twin.
///     It writes 24 floats to `out`:
///     the first 18 correspond to `IMDCT_N`,
///     and the last 6 are padding zeros.
///     Its siblings are the AVX,
///     NEON and wasm twins;
///     every one of them is tested against this function bit for bit.
/// Why:
///     The scalar loop is written with `k` on the outside and the 24 output accumulators side by side,
///     so it has the same independent-accumulator shape as the SIMD twins while using only Rust's
///     portable `f32` arithmetic.
///     It never reassociates the sum over `k`,
///     which keeps it equal to the one-output-at-a-time definition pinned by `imdct36_scalar_matches_serial`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function imdct36Scalar(lines: Float32Array, out: Float32Array): void {
///   for (let j = 0; j < 24; j++) out[j] = 0;
///   for (let k = 0; k < 18; k++) {
///     const x = lines[k];
///     for (let o = 0; o < 24; o++) out[o] += x * cos36T[k][o];
///   }
/// }
/// ```
#[inline]
pub(super) fn imdct36_scalar(
    lines: &[f32],
    out: &mut [f32; 24],
) {
    // What:
    //     `let Some(lines_rows) = lines.first_chunk::<18>() else { return; };` borrows the first 18
    //     lines as a fixed-size reference,
    //     returning early for a shorter slice.
    //     The fixed array type removes the bounds check from each of the 18 reads in the inner loop
    //     because every caller passes exactly 18 lines.
    // Why:
    //     The compiler can unroll or at least index the fixed array without a length check per read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (lines.length < 18) return;
    // const linesRows = lines.subarray(0, 18);
    // ```
    let Some(lines_rows) = lines.first_chunk::<18>() else {
        return;
    };
    // What:
    //     `let ct = cos36_t();` borrows the 18-by-24 transposed cosine table.
    //     Then `out.fill(0.0);` writes positive zero into all 24 output slots before accumulation.
    // Why:
    //     Starting every accumulator at `+0.0` makes a sum of zero products have the same zero sign
    //     as the one-output-at-a-time definition,
    //     and the table rows already list all 24 output lanes for each frequency line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ct = cos36T();
    // out.fill(0);
    // ```
    let ct = cos36_t();
    out.fill(0.0);
    // What:
    //     `for (k, row) in ct.iter().enumerate()` walks the 18 frequency rows with index `k`,
    //     and `let x = lines_rows[k];` copies the scalar frequency line into `x`.
    // Why:
    //     `k` is the common outer order for all 24 accumulators,
    //     so each output adds its terms in the same order as a serial dot product.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let k = 0; k < 18; k++) {
    //   const x = linesRows[k];
    // ```
    for (k, row) in ct.iter().enumerate() {
        // What:
        //     `let x = lines_rows[k];` reads one frequency line as a copied `f32`.
        // Why:
        //     Every output lane in this row multiplies by the same scalar.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   const x = linesRows[k];
        // ```
        let x = lines_rows[k];
        // What:
        //     `for (o, &c) in out.iter_mut().zip(row)` walks the 24 output slots mutably together with
        //     the 24 cosine values from `row`,
        //     copying each cosine value `c` out of the borrowed row.
        //     `*o += x * c;` adds the product `x * c` into the output slot through its mutable
        //     reference `o`;
        //     it is a plain multiply followed by a plain add, not a fused operation.
        // Why:
        //     The zip keeps both slices the same length and lets the compiler see 24 independent
        //     accumulators instead of one serial chain of 18 dependent adds per output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   for (let o = 0; o < 24; o++) out[o] += x * ct[k][o];
        // }
        // ```
        for (o, &c) in out.iter_mut().zip(row) {
            *o += x * c;
        }
    }
}
