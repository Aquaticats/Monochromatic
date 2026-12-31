//! What:
//!     The x86-64 AVX version of `hf_sums_scalar` from `inverse_filter.rs`:
//!     it computes the five covariance window sums of eight low bands at once.
//!     AVX is an x86-64 instruction set whose 256-bit registers hold eight 32-bit floats (`f32`).
//!     The scalar code loops over 32 bands,
//!     computing one band per pass;
//!     this kernel puts eight bands in the eight lanes of each vector and does the same products,
//!     additions and subtractions on all eight in one instruction.
//!     A worked example in numbers:
//!     in one 256-bit vector,
//!     lane 0 holds band 0's real slot `x[i].re`,
//!     lane 1 band 1's,
//!     lane 2 band 4's and so on;
//!     one `_mm256_mul_ps` squares all eight lanes in a single instruction instead of eight scalar multiplications,
//!     and one `_mm256_add_ps` adds them to the running sums of all eight bands.
//!     The kernel performs the operations in the same order as the scalar oracle and avoids fused multiply-add (FMA),
//!     so every bit of every sum matches `hf_sums_scalar`.
//! Why:
//!     The inverse filter runs once per channel per frame over the low bands;
//!     eight-way vector arithmetic makes it several times cheaper on x86-64,
//!     and the scalar function stays as the fallback and the bit-exact oracle test.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function hfSumsAvx(rows: Cpx[][], out: (number[])[]): void;
//! ```

/// What:
///     `Cpx` is the parent module's complex-number type `[f32; 2]`
///     (one real and one imaginary 32-bit float),
///     the element type of each row of the `rows` input.
/// Why:
///     `hf_sums_avx` reads the same low-band rows as the scalar oracle,
///     so it borrows the same type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Cpx } from '../dec.ts';
/// ```
use super::Cpx;

/// What:
///     `std::arch::x86_64` is the standard library module that exposes x86-64 SIMD intrinsics:
///     functions that map almost one to one onto processor instructions,
///     named `_mm_*` for 128-bit registers (SSE family) and `_mm256_*` for 256-bit registers
///     (the AVX family imported here).
///     The glob `*` imports every intrinsic this module uses:
///     load,
///     shuffle,
///     cast,
///     multiply,
///     add,
///     subtract,
///     set and store.
///     Intrinsic names are imported rather than written out in full because they are used
///     several times in the hot loop and a full path would hide the arithmetic;
///     each one is explained where it first appears.
/// Why:
///     Rust has no portable vector expression that guaranteed these exact instruction sequences;
///     the intrinsics module is the sanctioned way to call AVX,
///     and `UNSAFE.md` names this file
///     as the place that holds the one unsafe SIMD kernel of the SBR decoder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No 1:1 equivalent: TypeScript numbers are IEEE doubles without a vector type.
/// // WebAssembly SIMD or a native addon would be the equivalent.
/// ```
use std::arch::x86_64::*;

/// What:
///     `load_two_bands_at_slot` loads slot `i` of two band rows from `base` and returns their
///     four floats in one 128-bit register:
///     `[row a real, row a imaginary, row b real, row b imaginary]`.
///     `base: *const u8` is a raw pointer to the first byte of the `rows` slice;
///     a raw pointer is an address with no borrow or lifetime tracking,
///     so Rust requires `unsafe` to read through it.
///     `i: usize`,
///     `a: usize` and `b: usize` are the slot and band indices;
///     `base.add(...)` computes the byte offset by pointer arithmetic.
///     The return type `__m128` is a 128-bit SIMD register holding four `f32` lanes.
///     `#[target_feature(enable = "avx")]` compiles the function with AVX enabled,
///     which is why calling it is unsafe:
///     the caller must have checked the CPU has AVX.
///     `#[inline]` asks the compiler to paste the function into its caller to avoid a call per slot;
///     with both caller and callee carrying the same feature it can inline.
///     `unsafe fn` marks the whole function as requiring the safety contract in `# Safety`.
/// Why:
///     Both the main kernel and its slot gather need this exact two-band load;
///     a named function can replace the closure without changing the instruction sequence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadTwoBandsAtSlot(base: ArrayBuffer, i: number, a: number, b: number): Uint8Array {
///   // returns 16 bytes holding two 8-byte complex pairs; here as pseudo-SIMD
/// }
/// ```
///
/// # Safety
/// `base` must point to at least 8 rows of 40 `Cpx` values,
/// `a < 8`,
/// `b < 8` and `i < 40`,
/// and the CPU must support AVX.
#[inline]
#[target_feature(enable = "avx")]
unsafe fn load_two_bands_at_slot(
    base: *const u8,
    i: usize,
    a: usize,
    b: usize,
) -> __m128 {
    // What:     The inner `unsafe` block allows the three intrinsic calls.
    //           `_mm_loadu_si64(base.add(8 * (40 * a + i)))` reads 8 bytes (one `Cpx`: two `f32`)
    //           at row `a` slot `i`; `8` bytes per slot, `40` slots per row, so the byte offset is
    //           `8 * (40 * a + i)`. The `u` in `loadu` means unaligned: `Cpx` is 4-byte aligned,
    //           not 8-byte aligned, so the address may be off an 8-byte boundary.
    //           `_mm_loadu_si64` is an SSE2 family intrinsic that loads 64 bits into the low half
    //           of a 128-bit register; its siblings are `_mm_load_si128` (aligned 128-bit load)
    //           and `_mm_loadu_ps` (unaligned 128-bit float load).
    //           `_mm_unpacklo_epi64(left, right)` interleaves the low 64 bits of two registers:
    //           the result is `[left low 64 bits, right low 64 bits]`, eight 16-bit lanes or four
    //           32-bit lanes in one register.
    //           `_mm_castsi128_ps(x)` bit-casts a 128-bit integer register to a 128-bit float
    //           register without any instruction: the bits stay, the type changes; its sibling
    //           `_mm_castps_si128` goes the other way.
    //           `return` hands the float register back.
    // Why:      Each row's slot is 8 bytes; packing two bands' slots side by side lets the caller
    //           assemble all eight bands with two more shuffle steps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // unsafe {
    //   return castToFloat(interleaveLow64(loadUnaligned64(base, 8 * (40 * a + i)),
    //                                      loadUnaligned64(base, 8 * (40 * b + i))));
    // }
    // ```
    //
    // SAFETY: the caller meets this function's # Safety contract: bounds listed above.
    unsafe {
        return _mm_castsi128_ps(_mm_unpacklo_epi64(
            _mm_loadu_si64(base.add(8 * (40 * a + i))),
            _mm_loadu_si64(base.add(8 * (40 * b + i))),
        ));
    }
}

/// What:
///     `load_eight_bands_at_slot` gathers slot `i` of bands 0 to 7 from `base` into a pair of 256-bit vectors:
///     `(real parts in band order [0, 1, 4, 5, 2, 3, 6, 7], imaginary parts in the same order)`.
///     The order is the constant `LANE_BAND` in `hf_sums_avx`:
///     the shuffle places bands 0,
///     1,
///     4,
///     5 in the low 128 bits and 2,
///     3,
///     6,
///     7 in the high 128 bits,
///     so the output order is the two `__m128` halves as loaded.
///     `base: *const u8` and `i: usize` are the same raw pointer and slot index as above.
///     `#[target_feature(enable = "avx")]`,
///     `#[inline]`,
///     raw pointer and `unsafe fn` are chosen for the same reasons as `load_two_bands_at_slot`;
///     this function also needs AVX for its shuffles.
/// Why:
///     The main loop needs each slot's eight real parts in one vector and eight imaginary parts in
///     another so one arithmetic instruction covers eight bands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadEightBandsAtSlot(base: ArrayBuffer, i: number): [Float32Array, Float32Array];
/// ```
///
/// # Safety
/// `base` must point to at least 8 rows of 40 `Cpx` values,
/// `i < 40`,
/// and the CPU must support AVX.
#[inline]
#[target_feature(enable = "avx")]
unsafe fn load_eight_bands_at_slot(
    base: *const u8,
    i: usize,
) -> (__m256, __m256) {
    // What:     The inner `unsafe` block allows calling the safety contract's intrinsics and
    //           the `load_two_bands_at_slot` helper.
    //           `_mm256_set_m128(hi, lo)` combines two 128-bit registers into one 256-bit register:
    //           `lo` becomes the low 128 bits and `hi` the high 128 bits, in one instruction
    //           (the AVX family's 256-bit floating-point register type is `__m256`).
    //           `lo` is built from bands 0, 1 and 2, 3; `hi` from bands 4, 5 and 6, 7.
    //           `_mm256_shuffle_ps::<pattern>(a, b)` takes four floats from the two inputs of each
    //           128-bit half according to the 8-bit immediate `pattern`, separately for the low and
    //           high halves; the pattern `0b10_00_10_00` picks indices 0 and 2 of each input
    //           (the real parts) and `0b11_01_11_01` picks 1 and 3 (the imaginary parts).
    //           `::<...>` is a Rust turbofish: it passes the compile-time constant to the
    //           intrinsic; `0b...` is a binary literal.
    //           The tail expression returns the pair `(real vector, imaginary vector)`.
    // Why:      Reordering the bands into the fixed `LANE_BAND` order lets two loads per slot feed
    //           all eight lanes, and the caller later writes each lane back to its band index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // unsafe {
    //   const lo = setM128(loadTwoBandsAtSlot(base, i, 2, 3), loadTwoBandsAtSlot(base, i, 0, 1));
    //   const hi = setM128(loadTwoBandsAtSlot(base, i, 6, 7), loadTwoBandsAtSlot(base, i, 4, 5));
    //   return [shufflePs(lo, hi, 0b10_00_10_00), shufflePs(lo, hi, 0b11_01_11_01)];
    // }
    // ```
    //
    // SAFETY: the caller meets this function's # Safety contract: bounds listed above.
    unsafe {
        // What:     `lo` is the 256-bit register holding the low two 128-bit halves of bands 0-3.
        // Why:      It is one of the two inputs the real/imaginary shuffles read.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lo = setM128(loadTwoBandsAtSlot(base, i, 2, 3), loadTwoBandsAtSlot(base, i, 0, 1));
        // ```
        let lo = _mm256_set_m128(
            load_two_bands_at_slot(base, i, 2, 3),
            load_two_bands_at_slot(base, i, 0, 1),
        );
        // What:     `hi` holds the high two 128-bit halves for bands 4-7.
        // Why:      The two shuffles combine `lo` and `hi` into the eight real and eight imaginary
        //           lanes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hi = setM128(loadTwoBandsAtSlot(base, i, 6, 7), loadTwoBandsAtSlot(base, i, 4, 5));
        // ```
        let hi = _mm256_set_m128(
            load_two_bands_at_slot(base, i, 6, 7),
            load_two_bands_at_slot(base, i, 4, 5),
        );
        // What:     The tail expression returns the two shuffled vectors: real parts and imaginary
        //           parts in `LANE_BAND` order.
        // Why:      The main loop performs each step's products and sums lane by lane on them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [shufflePs(lo, hi, 0b10_00_10_00), shufflePs(lo, hi, 0b11_01_11_01)];
        // ```
        return (
            _mm256_shuffle_ps::<0b10_00_10_00>(lo, hi),
            _mm256_shuffle_ps::<0b11_01_11_01>(lo, hi),
        );
    }
}

/// What:
///     `hf_sums_avx` computes the five covariance window sums `[r0, r1, i1, r2, i2]` for eight low bands at once,
///     yielding the same bits as `hf_sums_scalar` on each band:
///     lane `l` carries band `LANE_BAND[l]`;
///     slots `i`,
///     `i + 1` and `i + 2` are kept in three registered slot pairs `(a, b, c)`,
///     so each loop turn loads only one new slot.
///     `#[cfg(all(feature = "simd", target_arch = "x86_64"))]` is repeated from the module declaration for clarity;
///     `#[target_feature(enable = "avx")]` lets the body use AVX.
///     `unsafe fn` with a `# Safety` doc section carries the contract from `UNSAFE.md`:
///     AVX must be available,
///     `rows.len() >= 8` and `out.len() >= 8`,
///     and the reads are `rows[r][i]` for `r < 8` and `i < 40`.
/// Why:
///     `hf_inverse_filter` calls this kernel for every whole group of eight low bands after checking AVX,
///     and the oracle test `hf_sums_avx_matches_scalar` compares the bits with the scalar path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hfSumsAvx(rows: Cpx[][], out: (number[])[]): void
/// ```
///
/// # Safety
/// AVX must be available;
/// `rows.len() >= 8` and `out.len() >= 8`.
/// Reads `rows[r][i]` for `r < 8`,
/// `i < 40`.
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
#[target_feature(enable = "avx")]
pub(super) unsafe fn hf_sums_avx(
    rows: &[[Cpx; 40]],
    out: &mut [[f32; 5]],
) {
    // What:     The `unsafe` block allows every intrinsic call and raw-pointer read in the kernel;
    //           the comment states the caller checked the function's safety contract.
    // Why:      The intrinsics are `unsafe` because they require AVX and in-bounds pointers;
    //           confining them to one block makes the unchecked region small and visible.
    //
    // SAFETY: the caller meets this function's # Safety contract: feature check and listed slice bounds.
    unsafe {
        /// What:
        ///     `LANE_BAND` is the band index each of the eight lanes carries after the shuffle:
        ///     lane 0 band 0,
        ///     lane 1 band 1,
        ///     lane 2 band 4,
        ///     lane 3 band 5,
        ///     lane 4 band 2,
        ///     lane 5 band 3,
        ///     lane 6 band 6,
        ///     lane 7 band 7.
        ///     `[usize; 8]` is a fixed array of eight indices,
        ///     the length of an AVX register.
        /// Why:
        ///     `load_eight_bands_at_slot` shuffles bands into this order,
        ///     and the store loop at the end reads it to write each lane back to its own band.
        ///
        /// In TS you'd write (pseudocode):
        /// ```ts
        /// const LANE_BAND = [0, 1, 4, 5, 2, 3, 6, 7];
        /// ```
        const LANE_BAND: [usize; 8] = [0, 1, 4, 5, 2, 3, 6, 7];
        // What:     `debug_assert!(rows.len() >= 8 && out.len() >= 8);` checks the slice lengths in
        //           debug builds only and does nothing in release builds;
        //           the caller's safety contract already guarantees them in release.
        // Why:      A wrong length would make the raw-pointer reads in the loop go out of bounds;
        //           the assertion catches it in tests without costing release time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (DEBUG) assert(rows.length >= 8 && out.length >= 8);
        // ```
        debug_assert!(rows.len() >= 8 && out.len() >= 8);
        // What:     `rows.as_ptr()` returns a raw pointer to the first row;
        //           `.cast::<u8>()` reinterprets that pointer as a pointer to bytes,
        //           so adding `8 * (40 * a + i)` walks in units of 8-bit bytes.
        //           `*const u8` is a raw pointer to read-only bytes (siblings `*mut T` and a safe
        //           reference `&T`); it is used because the SIMD load intrinsics take raw addresses.
        // Why:      One byte address lets every load add an explicit byte offset matching the
        //           in-memory layout of `rows`, independent of Rust's reference rules.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const base = toByteAddress(rows);
        // ```
        let base = rows.as_ptr().cast::<u8>();
        // What:     `z` is a 256-bit vector of eight zeros, made by `_mm256_setzero_ps()`
        //           (an AVX intrinsic that clears all eight float lanes; its sibling
        //           `_mm_setzero_ps` makes a 128-bit zero vector).
        // Why:      All five running sums start at zero in every lane.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const z = zeroVector8();
        // ```
        let z = _mm256_setzero_ps();
        // What:     `(mut r0, mut r1, mut i1, mut r2, mut i2) = (z, z, z, z, z)` binds five mutable
        //           256-bit vector accumulators, each copied from `z` (a 256-bit register is `Copy`,
        //           so five independent registers start at zero).
        // Why:      They are the five window sums, each holding one value per band lane.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let [r0, r1, i1, r2, i2] = [z, z, z, z, z];
        // ```
        let (mut r0, mut r1, mut i1, mut r2, mut i2) = (z, z, z, z, z);
        // What:     `(mut a, mut b, mut c) = (load_eight_bands_at_slot(...), ...)` loads the
        //           first three slot pairs (slot 1, 2 and 3) as the rolling window of the loop.
        //           Each pair is `(real vector, imaginary vector)` from
        //           `load_eight_bands_at_slot`.
        // Why:      The loop needs slots `i`, `i + 1` and `i + 2` for its three correlations;
        //           carrying three pairs in registers means each turn loads only the new `i + 2`
        //           instead of loading three slots again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let a = loadEightBandsAtSlot(base, 1), b = loadEightBandsAtSlot(base, 2), c = loadEightBandsAtSlot(base, 3);
        // ```
        let (mut a, mut b, mut c) = (
            load_eight_bands_at_slot(base, 1),
            load_eight_bands_at_slot(base, 2),
            load_eight_bands_at_slot(base, 3),
        );
        // What:     `for i in 1..38` walks the 37 window slots, same range as the scalar oracle.
        // Why:      Every slot contributes to the five running sums.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let i = 1; i < 38; i++) {
        // ```
        for i in 1..38 {
            // What:     The `_mm256_mul_ps(x, y)` intrinsic multiplies the eight `f32` lanes of two
            //           256-bit vectors one for one (lane l of the result is x[l] times y[l]);
            //           `_mm256_add_ps(x, y)` adds the eight lanes, and `_mm256_sub_ps(x, y)`
            //           subtracts them. All three are AVX family intrinsics; their 128-bit siblings
            //           are `_mm_mul_ps`, `_mm_add_ps` and `_mm_sub_ps`.
            //           `a.0, a.1` are the real and imaginary vectors of the current slot pair.
            //           The five assignments below are the scalar formulas applied lane by lane:
            //           r0 += a.re*a.re + a.im*a.im;
            //           r1 += a.re*b.re + a.im*b.im;
            //           i1 += a.re*b.im - a.im*b.re;
            //           r2 += a.re*c.re + a.im*c.im;
            //           i2 += a.re*c.im - a.im*c.re.
            //           Each inner expression is written as separate multiply then add/sub,
            //           never a fused multiply-add, so the rounding matches the scalar oracle.
            // Why:      These five vector statements replace 37 scalar loop iterations of eight
            //           bands each with 37 vector iterations, one per slot.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // r0 = addPs(r0, addPs(mulPs(a.re, a.re), mulPs(a.im, a.im)));
            // ```
            r0 = _mm256_add_ps(
                r0,
                _mm256_add_ps(_mm256_mul_ps(a.0, a.0), _mm256_mul_ps(a.1, a.1)),
            );
            // What:     Adds the lane-wise lag-1 real product to `r1`.
            // Why:      `r1` is the real half of the lag-1 correlation for all eight bands.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // r1 = addPs(r1, addPs(mulPs(a.re, b.re), mulPs(a.im, b.im)));
            // ```
            r1 = _mm256_add_ps(
                r1,
                _mm256_add_ps(_mm256_mul_ps(a.0, b.0), _mm256_mul_ps(a.1, b.1)),
            );
            // What:     Adds the lane-wise lag-1 imaginary product `a.re*b.im - a.im*b.re` to `i1`.
            // Why:      `i1` is the imaginary half of the lag-1 correlation.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // i1 = addPs(i1, subPs(mulPs(a.re, b.im), mulPs(a.im, b.re)));
            // ```
            i1 = _mm256_add_ps(
                i1,
                _mm256_sub_ps(_mm256_mul_ps(a.0, b.1), _mm256_mul_ps(a.1, b.0)),
            );
            // What:     Adds the lane-wise lag-2 real product `a.re*c.re + a.im*c.im` to `r2`.
            // Why:      `r2` is the real half of the two-slot correlation the order-2 predictor needs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // r2 = addPs(r2, addPs(mulPs(a.re, c.re), mulPs(a.im, c.im)));
            // ```
            r2 = _mm256_add_ps(
                r2,
                _mm256_add_ps(_mm256_mul_ps(a.0, c.0), _mm256_mul_ps(a.1, c.1)),
            );
            // What:     Adds the lane-wise lag-2 imaginary product `a.re*c.im - a.im*c.re` to `i2`.
            // Why:      `i2` completes the lag-2 correlation with `r2`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // i2 = addPs(i2, subPs(mulPs(a.re, c.im), mulPs(a.im, c.re)));
            // ```
            i2 = _mm256_add_ps(
                i2,
                _mm256_sub_ps(_mm256_mul_ps(a.0, c.1), _mm256_mul_ps(a.1, c.0)),
            );
            // What:     `if i + 3 < 40` guards the rolling load: the next slot needed is `i + 3`,
            //           and a row has only 40 slots (indices 0 to 39), so the last iteration `i = 37`
            //           has `i + 3 = 40` and skips the load.
            //           Inside, the tuple assignment `(a, b, c) = (b, c, slot(i + 3))` shifts the
            //           rolling window: old `b` becomes `a`, old `c` becomes `b`,
            //           and the freshly loaded slot `i + 3` becomes `c`.
            // Why:      The next loop turn at `i + 1` needs slots `i + 1`, `i + 2` and `i + 3`,
            //           which are the new `a`, `b` and `c`; the guard prevents reading past row end.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (i + 3 < 40) { [a, b, c] = [b, c, loadEightBandsAtSlot(base, i + 3)]; }
            // ```
            if i + 3 < 40 {
                (a, b, c) = (b, c, load_eight_bands_at_slot(base, i + 3));
            }
        }
        // What:     `lanes` is a 5-row fixed array `[[0f32; 8]; 5]`, one row of eight lane values
        //           per running sum, initialized to zeros.
        //           `lanes.iter_mut().zip([r0, r1, i1, r2, i2])` walks each output row together with
        //           its vector: `dst` is `&mut [f32; 8]` and `v` the 256-bit register.
        // Why:      The five vector results must be written to memory to be read one lane at a
        //           time and put into each band's output row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lanes = Array.from({ length: 5 }, () => new Float32Array(8));
        // ```
        let mut lanes = [[0f32; 8]; 5];
        // What:     The loop stores each vector into its row with
        //           `_mm256_storeu_ps(dst.as_mut_ptr(), v)`: `_mm256_storeu_ps` writes eight `f32`
        //           lanes to an unaligned address (the sibling `_mm256_store_ps` requires 32-byte
        //           alignment, which a stack array of 8 floats need not have).
        //           `dst.as_mut_ptr()` gives the row's raw pointer, and `zip` supplies the five
        //           vector values in the same order as the five sum rows.
        // Why:      Each of the eight lanes is one band; storing to a row lets the final loop
        //           reorder them by `LANE_BAND`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let row = 0; row < 5; row++) storeUnaligned(lanes[row], [r0, r1, i1, r2, i2][row]);
        // ```
        for (dst, v) in lanes.iter_mut().zip([r0, r1, i1, r2, i2]) {
            _mm256_storeu_ps(dst.as_mut_ptr(), v);
        }
        // What:     `for (l, &band) in LANE_BAND.iter().enumerate()` walks the eight lanes with
        //           their lane index `l` and the band index `band` that lane holds.
        //           `out[band]` writes `[lanes[0][l], lanes[1][l], ..., lanes[4][l]]`:
        //           the five sums of that band, restored to `[r0, r1, i1, r2, i2]` row order.
        // Why:      The caller's `out` array is indexed by band, not by lane, so the shuffle order
        //           must be undone here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let l = 0; l < 8; l++) out[LANE_BAND[l]] = lanes.map(row => row[l]);
        // ```
        for (l, &band) in LANE_BAND.iter().enumerate() {
            out[band] = [
                lanes[0][l],
                lanes[1][l],
                lanes[2][l],
                lanes[3][l],
                lanes[4][l],
            ];
        }
    }
}
