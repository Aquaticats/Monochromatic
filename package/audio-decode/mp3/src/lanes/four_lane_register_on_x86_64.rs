//! What:
//!     The [`Four`] implementation for x86-64's SSE register type `std::arch::x86_64::__m128`,
//!     which holds four 32-bit floats side by side in one 128-bit register.
//!     SSE (Streaming SIMD Extensions) is part of the x86-64 baseline,
//!     so every x86-64 CPU has it
//!     and the decoder never asks whether these instructions are available.
//! Why:
//!     The 32-point cosine transform works on four time samples per register
//!     (`decode/synthesis/dct32.rs`),
//!     and the eight-lane type [`Two`](super::Two) is two of these registers.
//!     A worked example:
//!     the register holds `[1, 2, 3, 4]`;
//!     adding `[10, 20, 30, 40]` returns `[11, 22, 33, 44]` in one `addps` instruction,
//!     and reversing turns it into `[4, 3, 2, 1]`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Built in to Rust's std::arch::x86_64 module; there is no Node module for CPU SIMD registers.
//! // A __m128 holds four Float32 lanes and each intrinsic maps to one SSE instruction.
//! ```

/// What:
///     `super::Four` is the parent `lanes` module's four-lane register trait implemented here.
/// Why:
///     The `impl Four for __m128` block below must name the trait it implements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Four } from '../lanes.ts';
/// ```
use super::Four;
/// What:
///     `std::arch::x86_64::*` imports the x86-64 intrinsic functions and register types:
///     `_mm_loadu_ps` (load four floats),
///     `_mm_storeu_ps` (store four floats),
///     `_mm_set1_ps` (broadcast one float),
///     `_mm_add_ps`,
///     `_mm_sub_ps`,
///     `_mm_mul_ps`,
///     `_mm_max_ps`,
///     `_mm_shuffle_ps` (permute lanes) and the unpack/move shuffles used for a transpose.
///     The glob brings every name into scope because each method uses a differently named instruction.
/// Why:
///     Every method's body is one or two of these calls;
///     importing them once at the top keeps each body to the instruction it issues,
///     and a glob avoids one import line per method.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in to Rust's std::arch::x86_64 module.
/// ```
use std::arch::x86_64::*;

/// What:
///     `impl Four for std::arch::x86_64::__m128` gives the four-lane SSE register every operation of
///     the [`Four`] trait using x86-64 intrinsics.
///     The `#[cfg(target_arch = "x86_64")]` keeps the block and its SSE instructions out of other targets.
///     `#[allow(clippy::inline_always)]` and `#[inline(always)]` let each method paste into its caller,
///     so a caller compiled for AVX can use the wider AVX instruction around these operations,
///     and `unused_unsafe` keeps a build where an intrinsic is a safe call from warning about the
///     documentation-carrying `unsafe` blocks.
///     SSE is baseline on x86-64 (every x86-64 CPU has it),
///     the loads and stores are of whole `[f32; 4]` arrays at any alignment,
///     and the other operations only read registers.
/// Why:
///     This is the portable four-lane vendor type made usable by the generic cosine transform and
///     the two-register eight-lane type without any run-time feature check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // __m128 implements Four using SSE intrinsics.
/// ```
#[cfg(target_arch = "x86_64")]
#[allow(clippy::inline_always, unused_unsafe)] // compiled for its caller's lanes
impl Four for std::arch::x86_64::__m128 {
    /// What:
    ///     `load` reads four consecutive `f32` values from the borrowed array `from` into a `__m128`
    ///     with the unaligned load `_mm_loadu_ps`;
    ///     `from.as_ptr()` takes a raw pointer to the first float.
    /// Why:
    ///     The decoder hands the transform four floats in an array;
    ///     one `movups` loads all four lanes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// load(from: Float32Array): __m128 { return load4Floats(from.dataPtr); }
    /// ```
    #[inline(always)]
    fn load(from: &[f32; 4]) -> Self {
        // What:     `unsafe { return _mm_loadu_ps(from.as_ptr()) }` calls the intrinsic inside an
        //           `unsafe` block because the compiler cannot prove the raw pointer spans four floats;
        //           `from.as_ptr()` returns a raw `*const f32`, and the explicit `return` returns it.
        // Why:      One unaligned 128-bit load copies the four lanes from the caller's array.
        // SAFETY:   SSE is baseline on x86-64 and `from` is a whole `[f32; 4]`, so the pointer points
        //           at four valid floats; `_mm_loadu_ps` reads exactly sixteen bytes at any alignment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return load4Floats(from.dataPtr);
        // ```
        unsafe { return _mm_loadu_ps(from.as_ptr()) }
    }
    /// What:
    ///     `store` writes the four lanes of `self` into the borrowed four-float array `to` with `_mm_storeu_ps`;
    ///     `to.as_mut_ptr()` takes a raw mutable pointer to the first float.
    /// Why:
    ///     The transform's results must land back in the caller's array for the next stage.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// store(to: Float32Array): void { store4Floats(to.dataPtr, this); }
    /// ```
    #[inline(always)]
    fn store(
        self,
        to: &mut [f32; 4],
    ) {
        // What:     `unsafe { _mm_storeu_ps(to.as_mut_ptr(), self) }` calls the unaligned store with
        //           the destination pointer and the source register; it has no explicit `return`
        //           because `_mm_storeu_ps` yields `()` (no value).
        // Why:      One 128-bit store writes all four lanes to the array in lane order.
        // SAFETY:   SSE is baseline on x86-64 and `to` is a whole `[f32; 4]`, so the mutable pointer
        //           covers four writable floats; `_mm_storeu_ps` writes exactly sixteen bytes at any alignment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // store4Floats(to.dataPtr, this);
        // ```
        unsafe { _mm_storeu_ps(to.as_mut_ptr(), self) }
    }
    /// What:
    ///     `all` builds a `__m128` with `x` copied into all four lanes with `_mm_set1_ps`.
    /// Why:
    ///     The cosine transform multiplies every lane by a constant scale and starts window sums at zero;
    ///     one broadcast instruction supplies the value in all four lanes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// all(x: number): __m128 { return splat4(x); }
    /// ```
    #[inline(always)]
    fn all(x: f32) -> Self {
        // What:     `unsafe { return _mm_set1_ps(x) }` calls the intrinsic that places `x` in every
        //           lane of a register and returns it explicitly.
        // Why:      A single register value replaces building a four-float array and loading it.
        // SAFETY:   SSE is baseline on x86-64; `_mm_set1_ps` only builds a register value and touches no memory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return splat4(x);
        // ```
        unsafe { return _mm_set1_ps(x) }
    }
    /// What:
    ///     `add` returns the lane-by-lane sum `self + o` with the SSE instruction `_mm_add_ps`,
    ///     each of the four additions rounding independently to `f32`.
    /// Why:
    ///     The cosine transform adds four lanes per instruction in the same lane order as the scalar code.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// add(o: __m128): __m128 { return add4(this, o); }
    /// ```
    #[inline(always)]
    fn add(
        self,
        o: Self,
    ) -> Self {
        // What:     `unsafe { return _mm_add_ps(self, o) }` passes both registers to the packed
        //           single-precision add and returns the result register.
        // Why:      One instruction adds all four lanes; each lane's rounding matches `Plain::add`.
        // SAFETY:   SSE is baseline on x86-64; `_mm_add_ps` only reads its two register arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return add4(this, o);
        // ```
        unsafe { return _mm_add_ps(self, o) }
    }
    /// What:
    ///     `sub` returns the lane-by-lane difference `self - o` with `_mm_sub_ps`,
    ///     each subtraction rounding independently.
    /// Why:
    ///     The cosine transform's odd half subtracts reflected inputs four samples at a time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sub(o: __m128): __m128 { return sub4(this, o); }
    /// ```
    #[inline(always)]
    fn sub(
        self,
        o: Self,
    ) -> Self {
        // What:     `unsafe { return _mm_sub_ps(self, o) }` subtracts the second register's lanes
        //           from the first's and returns the packed result.
        // Why:      One instruction subtracts all four lanes with the scalar code's rounding.
        // SAFETY:   SSE is baseline on x86-64; `_mm_sub_ps` only reads its two register arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return sub4(this, o);
        // ```
        unsafe { return _mm_sub_ps(self, o) }
    }
    /// What:
    ///     `mul` returns the lane-by-lane product `self * o` with `_mm_mul_ps`,
    ///     each product rounding independently.
    /// Why:
    ///     The transform and Layer I window multiply four samples by four weights per instruction.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// mul(o: __m128): __m128 { return mul4(this, o); }
    /// ```
    #[inline(always)]
    fn mul(
        self,
        o: Self,
    ) -> Self {
        // What:     `unsafe { return _mm_mul_ps(self, o) }` multiplies the two registers lane by lane
        //           and returns the packed product.
        // Why:      One instruction multiplies all four lanes with the scalar code's rounding.
        // SAFETY:   SSE is baseline on x86-64; `_mm_mul_ps` only reads its two register arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return mul4(this, o);
        // ```
        unsafe { return _mm_mul_ps(self, o) }
    }
    /// What:
    ///     `max` returns the lane-by-lane greater value with `_mm_max_ps`,
    ///     choosing `o`'s lane when either side is NaN or the two are equal (including `+0.0` and `-0.0`);
    ///     it is compiled only in test builds (`#[cfg(test)]`).
    /// Why:
    ///     The lane tests compare the hardware max rule with [`Plain`](super::Plain)'s test oracle.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// max(o: __m128): __m128 { return max4(this, o); }
    /// ```
    #[inline(always)]
    #[cfg(test)]
    fn max(
        self,
        o: Self,
    ) -> Self {
        // What:     `unsafe { return _mm_max_ps(self, o) }` calls the hardware maximum instruction,
        //           whose documented rule returns its second operand `o` when a lane is NaN or equal.
        // Why:      One instruction matches `Plain::max`'s NaN and signed-zero outcome across four lanes.
        // SAFETY:   SSE is baseline on x86-64; `_mm_max_ps` only reads its two register arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return max4(this, o);
        // ```
        unsafe { return _mm_max_ps(self, o) }
    }
    /// What:
    ///     `reversed` returns the four lanes in reverse order by shuffling `self` with itself,
    ///     using `_mm_shuffle_ps::<0x1B>`.
    ///     The immediate `0x1B` has its four two-bit lane selectors set to 3,
    ///     2,
    ///     1,
    ///     0 in order,
    ///     so the output lane `i` comes from input lane `i` reversed (`3 - i`).
    /// Why:
    ///     The eight-lane type reverses eight lanes by reversing each four-lane half and swapping the halves;
    ///     this is one half's reverse in one instruction.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// reversed(): __m128 { return shuffle(this, this, [3, 2, 1, 0]); }
    /// ```
    #[inline(always)]
    fn reversed(self) -> Self {
        // What:     `unsafe { return _mm_shuffle_ps::<0x1B>(self, self) }` takes two registers and a
        //           compile-time immediate selector; passing `self` twice and `0x1B` selects
        //           lanes 3, 2, 1, 0 and returns the new register.
        // Why:      One shuffle produces `[lane 3, lane 2, lane 1, lane 0]` without memory moves.
        // SAFETY:   SSE is baseline on x86-64; `_mm_shuffle_ps` only reads its register arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return shuffle(this, this, [3, 2, 1, 0]);
        // ```
        unsafe { return _mm_shuffle_ps::<0x1B>(self, self) }
    }
    /// What:
    ///     `transpose` turns four input registers (rows) into four output registers (columns):
    ///     output row `j` holds lane `j` of every input row.
    ///     It unpacks the low and high lane pairs of rows 0 and 1 and of rows 2 and 3,
    ///     then combines those pairs with two moves between the low and high halves of a register.
    ///     A worked example:
    ///     rows `[a, b, c, d]`,
    ///     `[e, f, g, h]`,
    ///     `[i, j, k, l]`,
    ///     `[m, n, o, p]` become `[a, e, i, m]`,
    ///     `[b, f, j, n]`,
    ///     `[c, g, k, o]`,
    ///     `[d, h, l, p]`.
    /// Why:
    ///     The cosine transform stores its 32 output values per lane into time-major output arrays;
    ///     transposing puts each lane's four values into consecutive slots of its row.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// transpose(x: __m128[]): __m128[] {
    ///   const [ab, ab2] = [unpackLo(x[0], x[1]), unpackHi(x[0], x[1])];
    ///   const [cd, cd2] = [unpackLo(x[2], x[3]), unpackHi(x[2], x[3])];
    ///   return [moveLH(ab, cd), moveHL(cd, ab), moveLH(ab2, cd2), moveHL(cd2, ab2)];
    /// }
    /// ```
    #[inline(always)]
    fn transpose(x: [Self; 4]) -> [Self; 4] {
        // What:     This `unsafe` block holds the whole transpose: `_mm_unpacklo_ps` interleaves the
        //           low two lanes of two registers (`[a, e, b, f]`) and `_mm_unpackhi_ps` interleaves
        //           the high two (`[c, g, d, h]`);
        //           the two `let (..)` lines name the four intermediate registers for rows 0/1 and 2/3.
        // Why:      Pairwise interleaving prepares each column's four lanes in two registers before the
        //           final half moves.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [ab, ab2] = [unpackLo(x[0], x[1]), unpackHi(x[0], x[1])];
        // const [cd, cd2] = [unpackLo(x[2], x[3]), unpackHi(x[2], x[3])];
        // ```
        // SAFETY:   SSE is baseline on x86-64; `x` is a `[Self; 4]` array of four registers, and all
        //           four instructions only read registers and write the returned registers.
        unsafe {
            let (ab, ab2) = (_mm_unpacklo_ps(x[0], x[1]), _mm_unpackhi_ps(x[0], x[1]));
            let (cd, cd2) = (_mm_unpacklo_ps(x[2], x[3]), _mm_unpackhi_ps(x[2], x[3]));
            // What:     `_mm_movelh_ps(ab, cd)` copies the low half of `ab` and the low half of `cd`
            //           into one register giving `[a, e, i, m]`;
            //           `_mm_movehl_ps(cd, ab)` takes the high half of `ab` and the high half of `cd`
            //           giving `[b, f, j, n]`; the second pair does the same for `ab2` and `cd2`.
            // Why:      These four moves put the four columns into the returned array in row order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return [moveLH(ab, cd), moveHL(cd, ab), moveLH(ab2, cd2), moveHL(cd2, ab2)];
            // ```
            return [
                _mm_movelh_ps(ab, cd),
                _mm_movehl_ps(cd, ab),
                _mm_movelh_ps(ab2, cd2),
                _mm_movehl_ps(cd2, ab2),
            ];
        }
    }
}
